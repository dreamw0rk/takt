#!/usr/bin/env python3
"""Refresh the checked-in GTK artwork from an okolitsa-shell checkout.

Run from icons with fonttools and skia-pathops. A normal Cargo build only
needs the generated SVG masks and palettes, not Python or a shell checkout.
"""
from pathlib import Path
import runpy
import sys

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.svgLib.path import parse_path
import pathops

HERE = Path(__file__).resolve().parent
shell = runpy.run_path(str(Path(sys.argv[1]) / "icons.py"))
paths = {key: shell["PATHS"][key] for key in """
    apps windows settings keys package search display image terminal folder
    right left check calendar lock switch sliders update plus close copy
    eye book palette up down
""".split()}

# Same 24-unit grid as the shell. Each action gets a distinct shape.
paths.update({
    "chat": "M5 4h14q2 0 2 2v10q0 2-2 2h-7l-6 4v-4H5q-2 0-2-2V6q0-2 2-2ZM7 9h10M7 13h6",
    "notes": "M6 3h12q2 0 2 2v14q0 2-2 2H6ZM3 8h5m-5 4h5m-5 4h5M11 8h5m-5 4h5m-5 4h3",
    "clipboard": "M9 5H6q-2 0-2 2v12q0 2 2 2h12q2 0 2-2V7q0-2-2-2h-3M9 3h6v4H9zM8 12h8m-8 4h5",
    "smile": "M21.5 12a9.5 9.5 0 1 1-19 0 9.5 9.5 0 1 1 19 0ZM8 14q4 5 8 0M9 9v1m6-1v1",
    "translate": "M2 6h12M8 3v3m4 0Q11 14 3 17M5 9q2 4 6 6m1 6 5-12 5 12m-8-4h6",
    "tools": "M3 3h7v7H3zM21 6.5a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0ZM10 17.5a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0ZM14 17.5h7M17.5 14v7",
    "link": "M9.5 14.5l5-5M8 10l-4 4a4.25 4.25 0 0 0 6 6l4-4m2-2 4-4a4.25 4.25 0 0 0-6-6l-4 4",
    "layout": "M3 4h18v16H3zM12 4v16m0-8h9",
    "history": "M3 5v5h5M3 10a9 9 0 1 1 1 7M12 7v5l4 2",
    "salute": "M3 21 7 8l9 9ZM6 12l6 6M13 7l1-4m3 8 4-2M18 5l1-1m1 11h1M9 3v1",
    "widgets": "M3 3h8v7H3zM15 3h6v12h-6zM3 14h8v7H3zM15 19h6",
    "home": "M2 11 12 3l10 8M5 9v12h5v-7h4v7h5V9",
    "file": "M5 3h9l5 5v13H5ZM14 3v6h5M9 13h6m-6 4h4",
    "text": "M3 5h18M3 10h12M3 15h18M3 20h9",
    "list": "M3 5h1M3 12h1M3 19h1M9 5h12M9 12h12M9 19h12",
    "star": "m12 2 3 6.5 7 1-5 5 1.1 7-6.1-3.4-6.1 3.4 1.1-7-5-5 7-1Z",
    "server": "M3 4h18v6H3zM3 14h18v6H3zM7 7h1m-1 10h1",
    "minus": "M5 12h14",
    "hidden": "M3 3l18 18M5.5 6.8Q3.2 9.1 2 12s3 7 10 7q2.4 0 4.4-.9M9 5.4Q10.5 5 12 5c7 0 10 7 10 7q-.9 2.1-2.5 3.8M10 10a3 3 0 0 0 4 4",
    "trash": "M3 6h18M9 6V3h6v3M5 6l1 15h12l1-15M10 10v7m4-7v7",
    "calculator": "M5 2.5h14v19H5zM8 6.5h8M9 11h.1m5.9 0h.1M9 14.5h.1m5.9 0v3.5m-6 0h.1",
    "third": "M3 4h18v16H3ZM9 4v16M6 9v6",
    "half": "M3 4h18v16H3ZM12 4v16M6 9h3v6H6z",
    "two-thirds": "M3 4h18v16H3ZM15 4v16M6 9h6v6H6z",
    "expand": "M3 9V4h5m8 0h5v5m0 6v5h-5m-8 0H3v-5",
    "center": "M7 5h10v14H7ZM2 12h5m10 0h5M12 2v3m0 14v3",
    "send-window": "M14 5H3v14h11M10 12h12m-4-4 4 4-4 4",
    "save": "M3 3h14l4 4v14H3ZM8 3v6h8V3M7 21v-7h10v7",
    "restore": "M4 4v6h6M4 10a9 9 0 1 1 1.5 8M10 10h7v6h-7Z",
})

def filled(d):
    # GTK uses the filled alpha mask for symbolic SVGs. Expand the stroke once.
    path = pathops.Path()
    parse_path(d, TransformPen(path.getPen(), (100, 0, 0, 100, 0, 0)))
    path.stroke(196, pathops.LineCap.ROUND_CAP, pathops.LineJoin.ROUND_JOIN, 4)
    path.convertConicsToQuads(1)
    path.simplify()
    pen = SVGPathPen(None, ntos=lambda x: str(round(x)))
    path.draw(pen)
    return pen.getCommands()

for name, path in sorted(paths.items()):
    (HERE / f"takt-{name}-symbolic.svg").write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 2400 2400">'
        f'<path fill="#2e3436" fill-rule="evenodd" d="{filled(path)}"/></svg>\n')

for mode in ("light", "dark"):
    rules = []
    for key, (fg, bg, dark, light) in shell["PALETTE"].items():
        if mode == "dark":
            fg, bg = light, dark
        rules.append(f".takt image.takt-tile.{key} {{ color:{fg}; background-color:{bg}; border-color:alpha({fg},.27); }}")
    (HERE / f"{mode}.css").write_text("\n".join(rules) + "\n")
