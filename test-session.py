"""Offline tests of Takt's command provider, with no desktop or systemd needed."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import unittest
from unittest.mock import Mock, call, patch

sys.path.insert(0, str(Path(__file__).resolve().parent/"src"))
import focus_worker as worker
import session


class Desktop(unittest.TestCase):
    def setUp(self):
        self.tmp = self.enterContext(tempfile.TemporaryDirectory())
        self.enterContext(patch.dict(os.environ, HOME=self.tmp, XDG_RUNTIME_DIR=self.tmp))
        self.enterContext(patch.object(session.shutil, "which", side_effect=lambda name: name))

    def test_standalone(self):
        with patch.object(session, "timer", return_value={"unit": None, "remaining": 0}):
            ids = [row["id"] for row in session.catalog()]
        self.assertEqual(len(ids), len(set(ids)))
        self.assertEqual(len([key for key in ids if key.startswith("settings/")]), 25)
        self.assertTrue({"timer/25","settings/audio","updates/show","niri/screenshot"} <= set(ids))
        self.assertEqual(session.themes(), [])
        self.assertEqual(session.page("net"), "tuner-niri-net")
        self.assertEqual(session.page("audio"), "tuner-niti-audio")
        self.assertEqual(session.page("displays"), "displays")

    def test_old_provider_can_only_supply_appearance(self):
        rows = [{"id":key,"ru":"Тема","en":"Theme","icon":"palette"} for key in
                ("theme/omarchy-nord","wall/prev","timer/stop","settings/audio",
                 "niri/quit","shell/run","theme/../bin")]
        with patch.object(session, "profile", return_value=json.dumps(dict(version=1, commands=rows))):
            self.assertEqual([r["id"] for r in session.themes()], ["theme/omarchy-nord","wall/prev"])
        for broken in (b"oops", b'{"version":2,"commands":[]}', b'{"version":1,"commands":null}'):
            with patch.object(session, "profile", return_value=broken):
                self.assertEqual(session.themes(), [])
        with patch.object(session,"profile",side_effect=subprocess.TimeoutExpired("provider", 1)):
            self.assertEqual(session.themes(), [])

    def test_fixed_routes(self):
        with patch.object(session, "invoke", return_value=b"OK") as run:
            for key in ("niri/quit","shell/run","theme/a b","wall/../../","popup/QuickCenterPower","settings/exec"):
                self.assertFalse(session.execute(key, "en", ""))
            run.assert_not_called()
            self.assertTrue(session.execute("niri/screenshot-window","en",""))
            run.assert_called_once_with(["niri","msg","action","screenshot-window"])

    def test_legacy_unit_blocks_second_start(self):
        def probe(argv, **_):
            return Mock(returncode=0 if argv[-1]=="okolitsa-focus.service" else 3)
        with patch.object(subprocess,"run",side_effect=probe), patch.object(session,"invoke") as run:
            self.assertEqual(session.timer()["unit"], "okolitsa-focus")
            self.assertFalse(session.change_timer("25","en",""))
            run.assert_not_called()
            self.assertTrue(session.change_timer("stop","en",""))
            run.assert_called_once_with(["systemctl","--user","stop","okolitsa-focus.service"], 12)

    def test_duration_is_checked_on_dispatch(self):
        with patch.object(session, "timer", return_value={"unit":None}), patch.object(session,"invoke") as run:
            for bad in ("0", "181", "01;ls", "-4", "1234", "5.5", "١٠", "5\n"):
                self.assertFalse(session.change_timer(bad,"ru",""))
            run.assert_not_called()

    def test_early_stop_restores_only_owned_dnd(self):
        for start, actions in [("on", [call("status")]),
                               ("off", [call("status"),call("on"),call("status"),call("off")])]:
            with patch.object(worker, "dnd", side_effect=[start,"on","on","off"]) as dnd:
                stop = threading.Event()
                stop.wait = Mock(return_value=True)
                worker.focus(1, stop, "test")
                self.assertEqual(dnd.call_args_list, actions)
                self.assertFalse((Path(self.tmp)/"takt-focus.json").exists())

    def test_manual_override(self):
        with patch.object(worker, "dnd", side_effect=["off","on","off"]) as dnd:
            worker.focus(1, Mock(wait=Mock(return_value=False), is_set=Mock(return_value=False)), "test")
            self.assertEqual(dnd.call_args_list,[call("status"),call("on"),call("status")])


if __name__ == "__main__":
    unittest.main()
