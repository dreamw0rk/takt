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
    "takt": ("0.8.0", {
        "x86_64": "06bef1ebcf5e521af3a058589a384b0d6f27cb99427ae6a8b7ce6b1128ae1550",
        "aarch64": "ccfe8e4e244a98e2eba7922f7f1eac3dc4b1a2c981d408a483cbc05b8da14ea8",
    }),
    "okolitsa-shell": ("6.3.0", {
        "x86_64": "06011585f363f0f202427ff24de4e0d9d733283f3fa4ece4557d0519ec320eac",
        "aarch64": "0b5854d9f8235aeb7357f969f3f230d96f8ed71bad26b5fc6022e78adf28ada1",
    }),
}
ACTIONS = {
    "try": ("Открыть Такт без установки", "Try Takt without installing"),
    "install": ("Установить или обновить Такт", "Install or update Takt"),
    "plugin": ("Установить или обновить Околицу", "Install or update Okolitsa"),
    "check": ("Проверить совместимость без установки", "Check compatibility without installing"),
    "remove": ("Удалить Такт", "Uninstall Takt"),
    "remove-plugin": ("Удалить Околицу", "Remove Okolitsa styling"),
}
HOME = Path.home()
ARCH = platform.machine()
SHELL_STATE = HOME / ".local/state/okolitsa-shell/install.json"
TAKT_STATE = HOME / ".local/share/takt/installed.json"


def system_language():
    locale = os.getenv("LC_ALL") or os.getenv("LC_MESSAGES") or os.getenv("LANG", "")
    if locale in ("C", "POSIX"):
        return "en"
    for tag in [*os.getenv("LANGUAGE", "").split(":"), locale]:
        base = tag.lower().split(".", 1)[0].split("@", 1)[0].replace("-", "_").split("_", 1)[0]
        if base in ("ru", "en"):
            return base
    return "en"


language = system_language()


def tr(ru, en):
    return ru if language == "ru" else en


def action_title(action):
    return tr(*ACTIONS[action])


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def available(*args):
    return subprocess.run(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                          timeout=12).returncode == 0


def desktop():
    require(sys.platform == "linux" and ARCH in RELEASES["takt"][1],
            tr("Нужен Linux x86_64 или aarch64. На Mac запускайте команду внутри ALT.", "Linux on x86_64 or aarch64 is required. On a Mac, run this command inside ALT."))
    require(os.getuid() != 0, tr("Откройте терминал обычного пользователя без sudo.", "Open a terminal as a regular user without sudo."))
    require(sys.version_info >= (3, 12), tr("Для помощника нужен Python 3.12 или новее.", "This helper requires Python 3.12 or later."))
    require(os.getenv("WAYLAND_DISPLAY") and os.getenv("XDG_RUNTIME_DIR"),
            tr("Откройте терминал в графическом сеансе Wayland.", "Open a terminal in a Wayland desktop session."))
    require(os.getenv("DBUS_SESSION_BUS_ADDRESS") or
            (Path(os.environ["XDG_RUNTIME_DIR"]) / "bus").is_socket(),
            tr("Не найдена пользовательская шина D-Bus.", "No user D-Bus session found."))
    ctypes.CDLL("libgtk4-layer-shell.so.0", mode=ctypes.RTLD_GLOBAL)
    gtk = ctypes.CDLL("libgtk-4.so.1")
    require(gtk.gtk_get_minor_version() >= 16, tr("Требуется GTK 4.16 или новее.", "GTK 4.16 or later is required."))
    print(f"Linux {ARCH} · GTK 4.{gtk.gtk_get_minor_version()} · Wayland", flush=True)


def installation(plugin):
    for program in ("niri", "systemctl"):
        require(shutil.which(program), tr(f"Не найдена команда {program}.", f"Missing command: {program}."))
    require(available("systemctl", "--user", "show-environment"),
            tr("Недоступны службы systemd пользователя.", "The systemd user service manager is unavailable."))
    require(available("niri", "msg", "--json", "outputs"),
            tr("Запустите команду в терминале внутри Niri.", "Run the command in a terminal inside Niri."))
    for name in ("config.kdl", "binds.kdl"):
        path = HOME / ".config/niri" / name
        require(path.is_file(), tr(f"Нет файла {path}. Требуется профиль ALT Atomic Niri.", f"Missing {path}. An ALT Atomic Niri profile is required."))
    require(available("niri", "validate"), tr("Проверьте конфигурацию командой niri validate.", "Run niri validate to check your configuration."))
    if not plugin:
        return
    require(shutil.which("sass") or shutil.which("dart-sass"), tr("Нужен Dart Sass.", "Dart Sass is required."))
    require(available("systemctl", "--user", "is-active", "--quiet", "niti.service"),
            tr("Панель Niti не запущена.", "The Niti panel is not running."))
    for name in ("panel.json", "colors.scss", "styles/main.scss", "styles/.shipped"):
        path = HOME / ".config/niti-vala" / name
        require(path.is_file(), tr(f"Нет {path}. Сначала запустите панель Niti.", f"Missing {path}. Start the Niti panel first."))
    require(available(sys.executable, "-c",
                      "import gi; gi.require_version('NitiPluginReg','1.0'); "
                      "gi.require_version('Gtk','4.0'); from gi.repository import Gtk,NitiPluginReg"),
            tr("Нужны PyGObject, GTK 4 и NitiPluginReg 1.0.", "PyGObject, GTK 4 and NitiPluginReg 1.0 are required."))
    ctypes.CDLL("libniti-widget-1.0.so.0")
    print(tr("Плагин рассчитан на NitiVala 7d88b11. Автоматическая проверка не гарантирует совместимость ABI.", "This plugin targets NitiVala 7d88b11. This check cannot guarantee ABI compatibility."))


def package(repo, archive, tmp):
    version, sums = RELEASES[repo]
    folder = f"{repo}-{version}-linux-{ARCH}"
    if archive is None:
        require(shutil.which("curl"), tr("Для загрузки нужен curl.", "Install curl to download the archive."))
        url = f"https://github.com/dreamw0rk/{repo}/releases/download/v{version}/{folder}.tar.gz"
        archive = tmp / "release.tar.gz"
        print(tr(f"Загрузка {folder}.tar.gz", f"Downloading {folder}.tar.gz"), flush=True)
        subprocess.run(["curl", "-q", "-fsSL", "--proto", "=https", "--proto-redir", "=https",
                        "--max-time", "300", "--retry", "2", "--max-filesize", "33554432",
                        "-o", archive, url], check=True)
    # Only extract from the same private file that was verified.
    else:
        require(archive.is_file() and archive.stat().st_size <= 33554432, tr("Проверьте путь и файл архива.", "Check the archive path and file size."))
        archive = Path(shutil.copyfile(archive, tmp / "release.tar.gz"))
    with archive.open("rb") as stream:
        require(hashlib.file_digest(stream, "sha256").hexdigest() == sums[ARCH],
                tr("SHA-256 не совпадает. Проверьте проект, версию и архитектуру архива.", "SHA-256 mismatch. Check the project, version and CPU architecture."))
        stream.seek(0)
        with tarfile.open(fileobj=stream, mode="r:gz") as kit:
            for item in kit:
                require(item.isfile() and item.name.startswith(folder + "/"),
                        tr("Неожиданный файл в архиве.", "Unexpected file in the archive."))
                kit.extract(item, path=tmp, filter="data")
    print(tr("Контрольная сумма SHA-256 совпала.", "SHA-256 checksum verified."), flush=True)
    return tmp / folder


def confirm(text):
    require(sys.stdin.isatty(), tr("Для изменения профиля запустите помощник в интерактивном терминале.", "To change your profile, run this helper in an interactive terminal."))
    print(text)
    if input(tr("Продолжить? [д/Н] ", "Continue? [y/N] ")).strip().lower() not in ("д", "да", "y", "yes"):
        print(tr("Отменено.", "Cancelled."))
        raise SystemExit(0)


def run(action, archive):
    desktop()
    if action == "check":
        print(tr("Пробный запуск — базовые требования выполнены.", "Trial launch requirements met."))
        ok = True
        for plugin, name in [(False, tr("Такт", "Takt")), (True, tr("Околица", "Okolitsa"))]:
            try:
                installation(plugin)
                print(tr(f"{name} — базовые требования выполнены.", f"{name} — basic requirements met."))
            except (OSError, RuntimeError, subprocess.SubprocessError) as exc:
                print(f"{name} — {exc}")
                ok = False
        return 0 if ok else 1
    plugin = action in ("plugin", "remove-plugin")
    if action == "remove":
        require(TAKT_STATE.is_file(), tr("В профиле нет записи об установке Такта.", "No Takt installation found in your profile."))
        confirm(tr("Будут удалены приложение и привязка Super + P. Пользовательские данные останутся.", "This removes Takt and the Super + P shortcut. Your data will be kept."))
        subprocess.run([sys.executable, TAKT_STATE.parent / "install.py", "--remove"], check=True)
        return 0
    if action == "remove-plugin":
        require(SHELL_STATE.is_file(), tr("В профиле нет записи об установке Околицы.", "No Okolitsa installation found in your profile."))
        confirm(tr("Удалить Околицу и вернуть прежнее оформление? Панель Niti перезапустится.", "Remove Okolitsa styling and restore the previous appearance? The Niti panel will restart."))
    elif action != "try":
        installation(plugin)
        if plugin:
            update = SHELL_STATE.is_file()
            detail = (tr("Сохранится режим сетки. Перед обновлением закройте «Настройки» через Ctrl+Q.", "Your current grid mode will be preserved. Quit Settings with Ctrl+Q before updating.") if update else
                      tr(
                      "Профиль получит стили, значки и единый виджет меню и настроек. "
                      "Штатное окно настроек сохранится. Галерея и оформление входа не устанавливаются.",
                      "This adds styles, icons and a single widget for commands and controls to your profile. The standard settings window stays in place. The theme gallery and login screen are installed separately."))
            confirm(tr(f"{action_title(action)} 6.3.0. {detail}\nПанель может перезапуститься. Меню — Super + Alt + Пробел.", f"{action_title(action)} 6.3.0. {detail}\nThe panel may restart. Open the menu with Super + Alt + Space."))
        else:
            confirm(tr("Такт 0.8.0 добавит ярлык, Super + P и файлы служб пользователя. Модель ИИ отдельно.", "Takt 0.8.0 adds an app entry, the Super + P shortcut and user service files. The AI model is a separate download."))
    with tempfile.TemporaryDirectory(prefix="takt-") as d:
        folder = package("okolitsa-shell" if plugin else "takt", archive, Path(d))
        if plugin:
            args = (["uninstall"] if action == "remove-plugin" else ["upgrade"]
                    if SHELL_STATE.is_file() else ["install", "--styles-only"])
            cmd = [sys.executable, "manage.py", *args]
        else:
            subprocess.run([folder / "takt", "check-icons"], check=True, cwd=folder)
            if action == "try":
                print(tr("Пробный запуск. M — инструменты, Esc — выход. Заметки и настройки могут сохраниться.", "Trial launch. Press M for tools or Esc to quit. Notes and settings may be saved."), flush=True)
                cmd = [folder / "takt"]
            else:
                cmd = [sys.executable, "install.py"]
        subprocess.run(cmd, cwd=folder, check=True)
    return 0


def main():
    global language
    os.umask(0o077)
    bootstrap = argparse.ArgumentParser(add_help=False)
    bootstrap.add_argument("--language", choices=("ru", "en"), default=language)
    opts, _ = bootstrap.parse_known_args()
    language = opts.language
    p = argparse.ArgumentParser(description=tr(__doc__, "Try or install Takt and Okolitsa on ALT Atomic Niri."))
    p.add_argument("--language", choices=("ru", "en"), help=tr("Язык помощника", "Helper language"))
    p.add_argument("action", nargs="?", choices=list(ACTIONS))
    p.add_argument("--archive", type=Path, help=tr("Путь к уже скачанному архиву релиза", "Path to a previously downloaded release archive"))
    args = p.parse_args()
    if not args.action:
        for i, action in enumerate(ACTIONS, 1):
            print(f"{i}. {action_title(action)}")
        choice = input(tr("Введите номер или нажмите Enter для выхода. ", "Enter a number or press Enter to quit. ")).strip()
        if not choice:
            return 0
        require(choice in [str(i) for i in range(1, len(ACTIONS)+1)], tr("Неверный номер.", "Invalid selection."))
        args.action = list(ACTIONS)[int(choice)-1]
    return run(args.action, args.archive)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (EOFError, KeyboardInterrupt):
        sys.exit(tr("Отменено.", "Cancelled."))
    except (OSError, RuntimeError, tarfile.TarError, subprocess.SubprocessError) as exc:
        sys.exit(tr(f"Не удалось завершить действие. {exc}", f"Could not finish the operation. {exc}"))
