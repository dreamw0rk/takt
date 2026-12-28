"""Regenerate src/emoji-ru.tsv from the two Unicode CLDR release-48 XML files."""
import sys
import xml.etree.ElementTree as xml
from pathlib import Path
root=Path(sys.argv[1])
items={}
for name in ["annotations","annotationsDerived"]:
    for node in xml.parse(root/"common"/name/"ru.xml").iter("annotation"):
        value=(node.text or "").strip()
        if value in ("","↑↑↑"):continue
        key=node.attrib["cp"].replace("\ufe0f","")
        data=items.setdefault(key,["",""])
        data[0 if node.get("type")=="tts" else 1]=value.replace(" | "," ").replace("\t"," ")
target=Path(__file__).with_name("src")/"emoji-ru.tsv"
with target.open("w",encoding="utf-8") as fp:
    for key,(title,tags) in sorted(items.items()):
        if title:fp.write(f"{key}\t{title}\t{tags}\n")
