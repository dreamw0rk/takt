#!/usr/bin/python3
"""Install Takt for the current Niri user. Retain user documents on removal."""
from pathlib import Path
import argparse, hashlib, json, os, secrets, shutil, subprocess, tarfile, tempfile, re

home=Path.home()
folder=Path(__file__).resolve().parent
base=home/".local/share/takt"
record=base/"installed.json"
app=home/".local/bin/takt"
units=home/".config/systemd/user"
config=home/".config/takt"
niri=home/".config/niri"
bindings=niri/"binds.kdl"
app_id="org.okolitsa.Takt"
desktop=home/".local/share/applications"/(app_id+".desktop")
fallback=home/".local/share/icons/hicolor/scalable/apps"/(app_id+".svg")
services=["takt-ai.service","takt-clipboard.service","takt-widget.service"]
line=f'    Mod+P repeat=false hotkey-overlay-title="Такт" {{ spawn "{app}"; }} // takt-launcher\n'

def require_arch(header, name):
    """ELFCLASS64, little endian, native e_machine."""
    machine = os.uname().machine
    expected = {"aarch64": 183, "x86_64": 62}.get(machine)
    if (not expected or len(header) < 20 or header[:6] != b"\x7fELF\x02\x01"
            or int.from_bytes(header[18:20], "little") != expected):
        raise SystemExit(f"Файл {name} не подходит для {machine}. Проверьте архитектуру архива.")


def put(f,b,mode=0o600):
    f.parent.mkdir(exist_ok=True,parents=True)
    with tempfile.NamedTemporaryFile(dir=f.parent,delete=False) as tmp:
        tmp.write(b)
    os.chmod(tmp.name,mode)
    os.replace(tmp.name,f)

def unit(*args):
    subprocess.run(["systemctl","--user",*args],check=True,timeout=20)

def apply(remove):
    if not remove:
        for name in ("takt","wtype"):
            with (folder/name).open("rb") as src:
                require_arch(src.read(20),name)
    files=json.loads(record.read_text()) if record.exists() else {}
    for name,sha in files.items():
        f=home/name
        if f.is_symlink() or not f.is_file() or hashlib.sha256(f.read_bytes()).hexdigest()!=sha:
            raise SystemExit(f"Проверьте локальные изменения в {f}")
    if remove and not files:
        raise SystemExit("Такт не установлен")
    original=bindings.read_text()
    if bindings.is_symlink() or ("// takt-launcher" in original and line not in original):
        raise SystemExit("Проверьте настройки клавиш Niri")
    text=original.replace(line,"")
    if not remove:
        if re.search(r"(?im)^\s*(?:Mod|Super)\+P(?:\s|\{)",text):
            raise SystemExit("Super+P уже занято")
        m=re.search(r"(?m)^[ \t]*binds[ \t]*\{[ \t]*\n",text)
        if not m:raise SystemExit("Не найден блок binds")
        text=text[:m.end()]+line+text[m.end():]
    with tempfile.TemporaryDirectory() as d:
        check=Path(d)/"niri"
        shutil.copytree(niri,check,symlinks=True)
        put(check/"binds.kdl",text.encode())
        subprocess.run(["niri","validate","-c",check/"config.kdl"],check=True)
    if remove:
        unit("disable","--now",*services[1:])
        unit("stop",services[0])
        if bindings.read_text()!=original:raise SystemExit("Настройки Niri изменились")
        put(bindings,text.encode())
        for name in files:(home/name).unlink()
        record.unlink()
    else:
        items={app:(folder/"takt").read_bytes(),desktop:f"""[Desktop Entry]
Type=Application
Name=Такт
Comment=Быстрый запуск, расписание, беседа, буфер и черновик
Exec="{app}"
Icon={app_id}
Terminal=false
Categories=Utility;
Keywords=Takt;Ting;Launcher;
""".encode()}
        for name in ["takt.svg","wtype","model.sh","install.py"]:
            items[base/name]=(folder/name).read_bytes()
        items[fallback]=items[base/"takt.svg"]
        for name in ["GolosText-Regular.ttf","GolosText-Medium.ttf","IBMPlexMono-Medium.otf",
                     "Golos-OFL.txt","IBM-Plex-LICENSE.txt"]:
            items[base/"fonts"/name]=(folder/"fonts"/name).read_bytes()
        for name in ("ru-en.dict","en-ru.dict","COPYING","README.txt"):
            items[base/"lexicon"/name]=(folder/"lexicon"/name).read_bytes()
        items[base/"LICENSE-Unicode"]=(folder/"LICENSE-Unicode").read_bytes()
        for name in services:items[units/name]=(folder/name).read_bytes()
        with tarfile.open(folder/"llama-core.tar.gz") as a:
            for m in a.getmembers():
                if m.isfile() and Path(m.name).parent==Path("llama"):
                    contents=a.extractfile(m).read()
                    require_arch(contents[:20],m.name)
                    items[base/m.name]=contents
        if base/"llama/llama-server" not in items:
            raise SystemExit("В архиве нет llama-server")
        for path,b in items.items():
            if path.is_symlink() or (path.exists() and str(path.relative_to(home)) not in files and path.read_bytes()!=b):
                raise SystemExit(f"Этот файл уже существует — {path}")
        if bindings.read_text()!=original:raise SystemExit("Настройки Niri изменились")
        if not (base/"local.token").exists():put(base/"local.token",(secrets.token_urlsafe(40)+"\n").encode())
        for f,b in items.items():
            if not f.exists() or f.read_bytes()!=b:
                put(f,b,0o700 if f.name in ("takt","wtype","llama-server","model.sh") else 0o600)
        for name in ["date.yaml","text.yaml"]:
            dest=config/"micro"/name
            if not dest.exists():put(dest,(folder/name).read_bytes())
        if not (base/"binds.before").exists():put(base/"binds.before",original.encode())
        put(record,json.dumps({str(p.relative_to(home)):hashlib.sha256(b).hexdigest() for p,b in items.items()},indent=2).encode())
        if text!=original:put(bindings,text.encode())
    unit("daemon-reload")
    subprocess.run(["niri","validate"],check=True)
    print("Такт удалён. Пользовательские данные сохранены." if remove else "Такт установлен. Нажмите Super+P.")

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--remove",action="store_true")
    if os.getuid()==0:raise SystemExit("Запустите в сеансе Niri без sudo")
    os.umask(0o077)
    apply(parser.parse_args().remove)
