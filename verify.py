"""Validate the native bundle in a disposable Takt profile, leaving Niri running."""
from pathlib import Path
import os, json, subprocess, shutil, tempfile, importlib.util

root=Path(__file__).resolve().parent
home=Path.home()
catalog=home/".local/share/okolitsa-themes/catalog.json"
if os.environ.get("WAYLAND_DISPLAY"):
    subprocess.run([root/"takt","check-fonts"],check=True)
    subprocess.run([root/"takt","check-icons"],check=True)
if catalog.is_file():
    for name,item in json.loads(catalog.read_bytes()).items():
        css="".join(f"${k}: {v};\n" for k,v in item["palette"].items())
        pair=subprocess.check_output([root/"takt","check-theme"],text=True,input=css)
        print(name,pair.strip())
    print("OK theme contrast")
with tempfile.TemporaryDirectory() as d:
    user=Path(d)
    n=user/".config/niri"
    n.mkdir(parents=True)
    path=n/"binds.kdl"
    original='binds {\n    Mod+G { spawn "niti-appgrid"; }\n}\n'
    path.write_text(original)
    (n/"config.kdl").write_text('include "binds.kdl"\n')
    os.environ.update(HOME=d,XDG_CONFIG_HOME=str(user/".config"))
    spec=importlib.util.spec_from_file_location("installer",root/"install.py")
    mod=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    assert mod.home==user
    mod.unit=lambda *args: None
    mod.apply(False)
    assert path.read_text().count("Mod+P")==1
    artwork = mod.base/"takt.svg"
    assert artwork.read_bytes() == (root/"takt.svg").read_bytes()
    assert "Actions=Search;Focus;Pocket;" in mod.desktop.read_text().splitlines()
    assert f'Exec="{mod.app}" commands focus' in mod.desktop.read_text().splitlines()
    assert f'Exec="{mod.app}" pocket' in mod.desktop.read_text().splitlines()
    assert "Icon=org.okolitsa.Takt" in mod.desktop.read_text().splitlines()
    fallback=user/".local/share/icons/hicolor/scalable/apps/org.okolitsa.Takt.svg"
    assert fallback.read_bytes() == artwork.read_bytes()
    u=user/".config/takt/scratchpad.md"
    u.write_text("Example")
    mod.apply(False)
    assert artwork.read_bytes() == (root/"takt.svg").read_bytes()
    mod.apply(True)
    assert not any(p.exists() for p in (artwork, fallback, mod.desktop))
    assert path.read_text()==original and u.read_text()=="Example"
    assert not list((mod.base/"fonts").glob("*"))
    assert not (user/".local/bin/takt").exists()
    print("OK isolated install, update, rollback, notes preserved")

