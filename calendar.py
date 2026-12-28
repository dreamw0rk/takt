"""Read a date range via the same Evolution Data Server adapter as Niti."""
import gi
import json
import sys
gi.require_version('NitiEds', '1.0')
from gi.repository import GLib, NitiEds

service = NitiEds.EdsService.get_default()
service.acquire()
loop = GLib.MainLoop()
result = None

def done(sender, task, *args):
    global result
    try:
        service.fetch_range_finish(task)
        result = [dict(name=e.props.summary or 'Событие',
                       start=e.props.start.to_local().format('%F %H:%M'),
                       end=(e.props.end or e.props.start).to_local().format('%F %H:%M'),
                       all=e.props.all_day) for e in service.props.events if e.props.start]
    finally:
        loop.quit()

def fetch():
    first, last = [GLib.DateTime.new_local(*map(int, s.split('-')), 0, 0, 0) for s in sys.argv[1:]]
    service.fetch_range(first, last, True, done)
    return False

GLib.idle_add(fetch)
GLib.timeout_add_seconds(8, loop.quit)
loop.run()
service.release()
if result is None:
    sys.exit(1)
print(json.dumps(result))
