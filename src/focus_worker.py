"""Takt's transient desktop process. Runs on the host after the launcher closes."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import threading
import time


def dnd(op):
    value = subprocess.check_output(
        ["niti", "--dnd", op], timeout=4, text=True, stderr=subprocess.DEVNULL
    ).strip()
    if value not in ("on", "off"):
        raise RuntimeError("Niti DND unavailable")
    return value


def focus(minutes, cancelled, token):
    if not 1 <= minutes <= 180:
        raise ValueError("Expected 1–180 minutes")
    marker = Path(os.environ["XDG_RUNTIME_DIR"]) / "takt-focus.json"
    previous = dnd("status")
    owned = False
    try:
        if cancelled.is_set():
            return
        if previous == "off":
            if dnd("on") != "on":
                raise RuntimeError("Cannot enable DND")
            owned = True
        deadline = time.time() + minutes * 60
        with tempfile.NamedTemporaryFile(dir=marker.parent, mode="w", delete=False) as stream:
            json.dump(dict(until=int(deadline), minutes=minutes, pid=os.getpid(), token=token), stream)
        os.replace(stream.name, marker)
        while not cancelled.wait(min(2, max(0, deadline - time.time()))):
            if time.time() >= deadline:
                break
            if dnd("status") != "on":
                # A manual change ends the session and transfers control back to Niti.
                owned = False
                break
    finally:
        try:
            if owned and dnd("status") == "on":
                dnd("off")
        finally:
            marker.unlink(missing_ok=True)


if __name__ == "__main__":
    stop = threading.Event()
    for sig in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sig, lambda *_: stop.set())
    focus(int(sys.argv[1]), stop, sys.argv[2])
    try:
        subprocess.run(["notify-send", "-a", "Takt", sys.argv[3]], timeout=3, check=False)
    except (OSError, subprocess.SubprocessError):
        pass
