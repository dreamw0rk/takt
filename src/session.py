"""Embedded host adapter for Takt. Only fixed action IDs cross the desktop boundary."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

# label, translation, matching keywords. Page IDs are the NiriSettings UI contract.
PAGES = {
    "net": ("Сеть", "Network", "wifi wi-fi ethernet vpn интернет"),
    "bluetooth": ("Bluetooth", "Bluetooth", "устройства devices"),
    "notifications": ("Уведомления", "Notifications", "баннеры banners"),
    "appearance": ("Внешний вид", "Appearance", "оформление шрифты fonts color"),
    "wallpapers": ("Выбрать обои", "Choose wallpaper", "обои фон background wallpapers"),
    "displays": ("Дисплеи", "Displays", "мониторы экран monitor screen scale"),
    "nightlight": ("Ночной свет", "Night light", "температура temperature"),
    "audio": ("Звук", "Sound", "audio громкость микрофон volume microphone"),
    "power": ("Питание", "Power", "энергосбережение сон battery sleep"),
    "powermenu": ("Меню питания", "Power menu", "выключение shutdown"),
    "keyboard": ("Клавиатура", "Keyboard", "раскладка layout"),
    "default-apps": ("Приложения по умолчанию", "Default apps", "programs"),
    "online-accounts": ("Сетевые учётные записи", "Online accounts", "аккаунты"),
    "users": ("Пользователи", "Users", "пароль password"),
    "layouts": ("Макеты окон", "Window layouts", "windows раскладка"),
    "settings": ("Менеджер окон", "Window manager", "niri рамки borders"),
    "vala-wip": ("Рабочий стол", "Desktop", "панель док panel dock"),
    "vala-wip-quickcenter": ("Быстрое меню", "Quick menu", "шторка quick center"),
    "luch": ("Луч", "Luch", "трансляция casting stream"),
    "printer": ("Печать и сканы", "Printers and scanners", "принтер печать скан"),
    "extensions": ("Расширения", "Extensions", "плагины plugins околица okolitsa"),
    "search": ("Поиск", "Search", "поиск search settings"),
    "sharing": ("Общий доступ", "Sharing", "connections подключения"),
    "diag": ("Диагностика", "Diagnostics", "журнал logs"),
    "about": ("О системе", "About", "версия ядро kernel version"),
}
NIRI = {"net", "appearance", "wallpapers", "layouts", "nightlight", "users", "default-apps", "powermenu", "settings"}
ACTIONS = {
    "niri/screenshot": ("Выбрать область", "Capture area", "camera", "скриншот screenshot region"),
    "niri/screenshot-window": ("Снимок окна", "Capture active window", "windows", "скриншот активное окно screenshot"),
    "niri/screenshot-screen": ("Весь экран", "Capture screen", "display", "скриншот screenshot"),
    "niri/open-overview": ("Обзор рабочих столов", "Workspace overview", "windows", "окна workspaces"),
    "popup/QuickCenter": ("Быстрые настройки", "Quick settings", "sliders", "шторка toggles"),
    "popup/Calendar": ("Календарь Niti", "Niti calendar", "calendar", "дата date"),
    "popup/Hotkeys": ("Горячие клавиши", "Keyboard shortcuts", "keys", "hotkeys shortcuts"),
    "updates/show": ("Обновления системы", "System updates", "update", "обновить update"),
}
UNITS = ("takt-focus", "okolitsa-focus")
THEME_ID = re.compile(r"(?:theme/(?:00-okolitsa|omarchy-[a-z0-9_-]{1,80})|wall/(?:next|prev))")


def page(key):
    if key in ("displays", "about"):
        return key
    return ("tuner-niri-" if key in NIRI else "tuner-niti-") + key


def invoke(args, timeout=4):
    return subprocess.run(args, check=True, capture_output=True, timeout=timeout).stdout


def timer():
    """An active unit wins over a stale or missing runtime marker, including during startup."""
    if not os.getenv("XDG_RUNTIME_DIR") or not shutil.which("systemctl"):
        return None
    for name in UNITS:
        probe = subprocess.run(["systemctl", "--user", "is-active", "--quiet", name+".service"],
                               timeout=2, capture_output=True)
        if probe.returncode == 0:
            remaining = 0
            try:
                info = json.loads((Path(os.environ["XDG_RUNTIME_DIR"])/(name+".json")).read_bytes())
                remaining = max(1, min(180, (int(info["until"]) - int(time.time()) + 59)//60))
            except (OSError, KeyError, TypeError, ValueError, OverflowError):
                pass
            return dict(unit=name, remaining=remaining)
        if probe.returncode not in (3, 4):
            return None
    if not shutil.which("systemd-run") or not shutil.which("niti"):
        return None
    if invoke(["niti", "--dnd", "status"]).strip() not in (b"on", b"off"):
        return None
    return dict(unit=None, remaining=0)


def change_timer(arg, lang, worker):
    status = timer()
    if status is None:
        return False
    if arg == "status":
        print(json.dumps(status))
        return True
    if arg == "stop":
        if not status["unit"]:
            return False
        invoke(["systemctl", "--user", "stop", status["unit"]+".service"], 12)
        return True
    if status["unit"] or not re.fullmatch("[0-9]{1,3}", arg) or not 1 <= int(arg) <= 180:
        return False
    # systemd atomically reserves the unit name for both native and Flatpak clients.
    marker = Path(os.environ["XDG_RUNTIME_DIR"])/"takt-focus.json"
    token = str(time.monotonic_ns())
    invoke(["systemd-run", "--user", "--quiet", "--collect", "--unit=takt-focus.service",
            "--service-type=exec", "--property=PartOf=graphical-session.target",
            sys.executable, "-I", "-B", "-c", worker, arg, token,
            "Фокус завершён" if lang == "ru" else "Focus ended"], 8)
    for _ in range(60):
        try:
            if json.loads(marker.read_bytes()).get("token") == token:
                return True
        except (OSError, ValueError, AttributeError):
            pass
        time.sleep(.1)
    # Do not leave an unconfirmed start muting the desktop.
    invoke(["systemctl", "--user", "stop", "takt-focus.service"], 12)
    return False


def profile(args):
    """The optional theme provider never receives the query or generic system actions."""
    root = Path.home()/".local"
    new = root/"bin/okolitsa-shell"
    old = root/"share/okolitsa-shell/desktop_commands.py"
    if new.is_file() and os.access(new, os.X_OK):
        try:
            return invoke([new, "actions", *args], 12 if args[0]=="run" else 1.5)
        except subprocess.CalledProcessError as error:
            if error.returncode != 2:
                raise
    if old.is_file():
        return invoke([sys.executable, "-I", "-B", old, *args], 12 if args[0]=="run" else 1.5)
    raise FileNotFoundError("No theme provider")


def catalog():
    rows = []
    if shutil.which("niri-settings") and shutil.which("nitisetctl"):
        for key, (ru, en, tags) in PAGES.items():
            rows.append(dict(id="settings/"+key, ru=ru, en=en, icon="sliders",
                             keywords="настройки settings "+key+" "+tags))
    for key, (ru, en, icon, tags) in ACTIONS.items():
        if shutil.which("niri" if key.startswith("niri/") else "niti"):
            rows.append(dict(id=key, ru=ru, en=en, icon=icon, keywords=tags))
    try:
        status = timer()
        if status is not None:
            active = bool(status["unit"])
            rows.append(dict(id="timer/stop" if active else "timer/25", icon="moon",
                             ru="Завершить фокус" if active else "Фокус на 25 мин",
                             en="End focus" if active else "Focus for 25 min",
                             keywords="фокус focus тихий режим тишина quiet do not disturb dnd",
                             remaining=status["remaining"]))
    except (OSError, subprocess.SubprocessError):
        pass
    return rows


def themes():
    result = []
    try:
        data = json.loads(profile(["list"]))
        if isinstance(data, dict) and data.get("version")==1 and isinstance(data.get("commands"), list):
            for row in data["commands"][:256]:
                if (isinstance(row, dict) and isinstance(row.get("id"), str)
                        and THEME_ID.fullmatch(row["id"])
                        and all(isinstance(row.get(k), str) for k in ("ru","en","icon"))):
                    result.append(row)
    except (OSError, ValueError, subprocess.SubprocessError):
        pass
    return result


def execute(key, lang, worker):
    kind, _, value = key.partition("/")
    if kind=="timer":
        return change_timer(value, lang, worker)
    if THEME_ID.fullmatch(key):
        profile(["run", key])
        return True
    if kind=="settings" and value in PAGES:
        # Explicit activation also presents a hidden --background window.
        subprocess.Popen(["niri-settings"], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL, start_new_session=True)
        invoke(["nitisetctl", "ui", "open", page(value)], 20)
        return True
    if key not in ACTIONS:
        return False
    if kind=="niri":
        invoke(["niri","msg","action",value])
    else:
        args = ["--toggle-popover", "systeminfo"] if kind=="updates" else ["--open-window", value]
        if invoke(["niti", *args]).strip().startswith(b"ERR"):
            return False
    return True


def main(args, worker):
    try:
        if args in (["list"], ["themes"]):
            print(json.dumps(dict(version=1, commands=catalog() if args==["list"] else themes())))
            return 0
        if len(args)==3 and args[0]=="run" and args[2] in ("ru","en"):
            return 0 if execute(args[1],args[2],worker) else 1
    except (OSError, subprocess.SubprocessError, ValueError):
        return 1
    return 2
