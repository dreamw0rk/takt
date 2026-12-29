#!/usr/bin/env python3
"""Интерактивный запуск и установка «Такта» и «Околицы» для ALT Atomic Niri."""
import argparse
import ctypes
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile

# Same bytes as the two public GitHub releases. Never install a floating "latest".
RELEASES = {
    "takt": ("0.7.0", {
        "x86_64": "3681e3194ca8c48c934c6a548004ae90845e27add3b42951a95e35698ef51c9e",
        "aarch64": "708b2882f7291d7f2fd7638282932aedf54cb815430257b8476987c48d442a77",
    }),
    "okolitsa-shell": ("6.2.0", {
        "x86_64": "39d7bfe6ead7bff2bb45adad9a6bec6e5f098b412d7dee0797bba4f67b5e4561",
        "aarch64": "0722d188fd34781e407b583fb2bab8c494bb6e61f50e104bc262fd0f6127a8b7",
    }),
}
ACTIONS = {
    "try": "Открыть Такт без установки",
    "install": "Установить или обновить Такт",
    "plugin": "Установить или обновить Околицу",
    "check": "Проверить совместимость без установки",
    "remove": "Удалить Такт",
    "remove-plugin": "Удалить Околицу",
}
HOME = Path.home()
ARCH = platform.machine()
SHELL_STATE = HOME / ".local/state/okolitsa-shell/install.json"
TAKT_STATE = HOME / ".local/share/takt/installed.json"


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def available(*args):
    return subprocess.run(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                          timeout=12).returncode == 0


def desktop():
    require(sys.platform == "linux" and ARCH in RELEASES["takt"][1],
            "Нужен Linux x86_64 или aarch64. На Mac запускайте команду внутри ALT.")
    require(os.getuid() != 0, "Откройте терминал обычного пользователя без sudo.")
    require(sys.version_info >= (3, 12), "Для помощника нужен Python 3.12 или новее.")
    require(os.getenv("WAYLAND_DISPLAY") and os.getenv("XDG_RUNTIME_DIR"),
            "Откройте терминал в графическом сеансе Wayland.")
    require(os.getenv("DBUS_SESSION_BUS_ADDRESS") or
            (Path(os.environ["XDG_RUNTIME_DIR"]) / "bus").is_socket(),
            "Не найдена пользовательская шина D-Bus.")
    ctypes.CDLL("libgtk4-layer-shell.so.0", mode=ctypes.RTLD_GLOBAL)
    gtk = ctypes.CDLL("libgtk-4.so.1")
    require(gtk.gtk_get_minor_version() >= 16, "Требуется GTK 4.16 или новее.")
    print(f"Linux {ARCH} · GTK 4.{gtk.gtk_get_minor_version()} · Wayland", flush=True)


def installation(plugin):
    for program in ("niri", "systemctl"):
        require(shutil.which(program), f"Не найдена команда {program}.")
    require(available("systemctl", "--user", "show-environment"),
            "Недоступны службы systemd пользователя.")
    require(available("niri", "msg", "--json", "outputs"),
            "Запустите команду в терминале внутри Niri.")
    for name in ("config.kdl", "binds.kdl"):
        path = HOME / ".config/niri" / name
        require(path.is_file(), f"Нет файла {path}. Требуется профиль ALT Atomic Niri.")
    require(available("niri", "validate"), "Проверьте конфигурацию командой niri validate.")
    if not plugin:
        return
    require(shutil.which("sass") or shutil.which("dart-sass"), "Нужен Dart Sass.")
    require(available("systemctl", "--user", "is-active", "--quiet", "niti.service"),
            "Панель Niti не запущена.")
    for name in ("panel.json", "colors.scss", "styles/main.scss", "styles/.shipped"):
        path = HOME / ".config/niti-vala" / name
        require(path.is_file(), f"Нет {path}. Сначала запустите панель Niti.")
    require(available(sys.executable, "-c",
                      "import gi; gi.require_version('NitiPluginReg','1.0'); "
                      "gi.require_version('Gtk','4.0'); from gi.repository import Gtk,NitiPluginReg"),
            "Нужны PyGObject, GTK 4 и NitiPluginReg 1.0.")
    ctypes.CDLL("libniti-widget-1.0.so.0")
    print("Плагин рассчитан на NitiVala 7d88b11. Автоматическая проверка не гарантирует совместимость ABI.")


def package(repo, archive, tmp):
    version, sums = RELEASES[repo]
    folder = f"{repo}-{version}-linux-{ARCH}"
    if archive is None:
        require(shutil.which("curl"), "Для загрузки нужен curl.")
        url = f"https://github.com/dreamw0rk/{repo}/releases/download/v{version}/{folder}.tar.gz"
        archive = tmp / "release.tar.gz"
        print(f"Загрузка {folder}.tar.gz", flush=True)
        subprocess.run(["curl", "-q", "-fsSL", "--proto", "=https", "--proto-redir", "=https",
                        "--max-time", "300", "--retry", "2", "--max-filesize", "33554432",
                        "-o", archive, url], check=True)
    # Only extract from the same private file that was verified.
    else:
        require(archive.is_file() and archive.stat().st_size <= 33554432, "Проверьте путь и файл архива.")
        archive = Path(shutil.copyfile(archive, tmp / "release.tar.gz"))
    with archive.open("rb") as stream:
        require(hashlib.file_digest(stream, "sha256").hexdigest() == sums[ARCH],
                "SHA-256 не совпадает. Проверьте проект, версию и архитектуру архива.")
        stream.seek(0)
        with tarfile.open(fileobj=stream, mode="r:gz") as kit:
            for item in kit:
                require(item.isfile() and item.name.startswith(folder + "/"),
                        "Неожиданный файл в архиве.")
                kit.extract(item, path=tmp, filter="data")
    print("Контрольная сумма SHA-256 совпала.", flush=True)
    return tmp / folder


def confirm(text):
    require(sys.stdin.isatty(), "Для изменения профиля запустите помощник в интерактивном терминале.")
    print(text)
    if input("Продолжить? [д/Н] ").strip().lower() not in ("д", "да", "y", "yes"):
        print("Отменено.")
        raise SystemExit(0)


def run(action, archive):
    desktop()
    if action == "check":
        print("Пробный запуск — базовые требования выполнены.")
        ok = True
        for plugin, name in [(False, "Такт"), (True, "Околица")]:
            try:
                installation(plugin)
                print(f"{name} — базовые требования выполнены.")
            except (OSError, RuntimeError, subprocess.SubprocessError) as exc:
                print(f"{name} — {exc}")
                ok = False
        return 0 if ok else 1
    plugin = action in ("plugin", "remove-plugin")
    if action == "remove":
        require(TAKT_STATE.is_file(), "В профиле нет записи об установке Такта.")
        confirm("Будут удалены приложение и привязка Super + P. Пользовательские данные останутся.")
        subprocess.run([sys.executable, TAKT_STATE.parent / "install.py", "--remove"], check=True)
        return 0
    if action == "remove-plugin":
        require(SHELL_STATE.is_file(), "В профиле нет записи об установке Околицы.")
        confirm("Удалить Околицу и вернуть прежнее оформление? Панель Niti перезапустится.")
    elif action != "try":
        installation(plugin)
        if plugin:
            update = SHELL_STATE.is_file()
            detail = ("Сохраняется прежний режим установки." if update else
                      "Профиль получит стили, значки, виджет, меню и пользовательские библиотеки Niti. "
                      "Штатное окно настроек сохранится. Галерея и оформление входа не устанавливаются.")
            confirm(f"{ACTIONS[action]} 6.2.0. {detail}\nПанель может перезапуститься. Меню — Super + Alt + Пробел.")
        else:
            confirm("Такт 0.7.0 добавит ярлык, Super + P и файлы служб пользователя. Модель ИИ отдельно.")
    with tempfile.TemporaryDirectory(prefix="takt-") as d:
        folder = package("okolitsa-shell" if plugin else "takt", archive, Path(d))
        if plugin:
            args = (["uninstall"] if action == "remove-plugin" else ["upgrade"]
                    if SHELL_STATE.is_file() else ["install", "--styles-only"])
            cmd = [sys.executable, "manage.py", *args]
        else:
            subprocess.run([folder / "takt", "check-icons"], check=True, cwd=folder)
            if action == "try":
                print("Пробный запуск. M — инструменты, Esc — выход. Заметки и настройки могут сохраниться.", flush=True)
                cmd = [folder / "takt"]
            else:
                cmd = [sys.executable, "install.py"]
        subprocess.run(cmd, cwd=folder, check=True)
    return 0


def main():
    os.umask(0o077)
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("action", nargs="?", choices=list(ACTIONS))
    p.add_argument("--archive", type=Path, help="Путь к уже скачанному архиву релиза")
    args = p.parse_args()
    if not args.action:
        for i, title in enumerate(ACTIONS.values(), 1):
            print(f"{i}. {title}")
        choice = input("Введите номер или нажмите Enter для выхода. ").strip()
        if not choice:
            return 0
        require(choice in [str(i) for i in range(1, len(ACTIONS)+1)], "Неверный номер.")
        args.action = list(ACTIONS)[int(choice)-1]
    return run(args.action, args.archive)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (EOFError, KeyboardInterrupt):
        sys.exit("Отменено.")
    except (OSError, RuntimeError, tarfile.TarError, subprocess.SubprocessError) as exc:
        sys.exit(f"Не удалось завершить действие. {exc}")
