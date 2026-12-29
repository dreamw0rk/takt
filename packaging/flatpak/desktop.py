"""List or activate visible desktop entries via GIO, only in opt-in mode."""
import sys, json
from pathlib import Path
from gi.repository import Gio

request = sys.argv[1]
if request != "--list":
    if not request or "/" in request or request.startswith("-"):
        sys.exit(1)
    item = Gio.DesktopAppInfo.new(request + ".desktop")
    sys.exit(0 if item and item.should_show() and item.launch([], None) else 1)
try:
    pins = json.loads((Path.home()/".config/niti/launcher-pinned.json").read_text())
    if not isinstance(pins, list):
        pins = []
except (ValueError, OSError):
    pins = []
names = {"kitty":"Терминал", "org.plafon.NitiSettings":"Настройки",
         "org.plafon.Diski":"Диски Niti", "org.gnome.DiskUtility":"Диски GNOME"}
if sys.argv[2:3] == ["en"]:
    names = {"kitty": "Terminal", "org.plafon.NitiSettings": "Settings",
             "org.plafon.Diski": "Niti Disks", "org.gnome.DiskUtility": "GNOME Disks"}
rows = []
seen = set()
for app in Gio.AppInfo.get_all():
    key = (app.get_id() or "").removesuffix(".desktop")
    if not key or key in ("org.okolitsa.Takt","io.github.dreamw0rk.Takt") or not app.should_show():
        continue
    title = names.get(key, app.get_display_name())
    signature = (title.casefold(), app.get_commandline() or key)
    if signature in seen:
        continue
    seen.add(signature)
    icon = app.get_icon()
    ident = icon.get_names()[0] if isinstance(icon, Gio.ThemedIcon) and icon.get_names() else "application-x-executable"
    rows.append([title, key, ident, "★" if key in pins else "", key+" "+app.get_display_name()])
rows.sort(key=lambda row: (pins.index(row[1]) if row[1] in pins else len(pins), row[0].casefold()))
print(json.dumps(rows,ensure_ascii=False))
