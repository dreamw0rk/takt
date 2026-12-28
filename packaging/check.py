#!/usr/bin/env python3
"""Check the checkout and, optionally, the two published native archives."""
import argparse
import ast
import hashlib
from pathlib import Path, PurePosixPath
import re
import subprocess
import tarfile
import tomllib
from urllib.parse import unquote, urlsplit
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]
MACHINES = {"x86_64": 62, "aarch64": 183}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def source_checks():
    tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT)
    files = {ROOT / name.decode() for name in tracked.split(b"\0") if name}
    for path in sorted(files):
        if path.suffix == ".py":
            ast.parse(path.read_text(), filename=str(path))
        elif path.suffix == ".sh":
            subprocess.run(["bash", "-n", path], check=True)
        elif path.suffix == ".svg":
            ElementTree.parse(path)
        elif path.suffix == ".md":
            for md, html in re.findall(r'\]\(([^ )]+)\)|(?:src|href)="([^"]+)"', path.read_text()):
                link = urlsplit(md or html)
                if link.scheme or link.netloc:
                    continue
                target = (path.parent / unquote(link.path)).resolve() if link.path else path
                require(target in files or (target.is_relative_to(ROOT) and target.is_dir()),
                        f"{path.name}: missing {md or html}")
    used = set()
    for path in (ROOT / "src").glob("*.rs"):
        used.update(re.findall(r'"(takt-[a-z0-9-]+-symbolic)"', path.read_text()))
    icons = {p.stem for p in files if p.parent == ROOT / "icons" and p.suffix == ".svg"}
    require(icons == used, f"Missing or unused symbols: {sorted(icons ^ used)}")
    print(f"OK source files, local links and {len(icons)} symbolic icons")


def checksums(content):
    result = {}
    for line in content.splitlines():
        digest, name = line.split("  ", 1)
        require(re.fullmatch("[a-f0-9]{64}", digest) and name not in result,
                f"Invalid or duplicate checksum: {line}")
        result[name] = digest
    return result


def check_release(directory):
    sums = checksums((directory / "SHA256SUMS").read_text())
    for arch, machine in MACHINES.items():
        folder = f"takt-{PACKAGE['version']}-linux-{arch}"
        archive = directory / (folder + ".tar.gz")
        with archive.open("rb") as stream:
            require(hashlib.file_digest(stream, "sha256").hexdigest() == sums[archive.name],
                    f"Checksum mismatch: {archive.name}")
        with tarfile.open(archive, "r:gz") as tar:
            members = {}
            for entry in tar:
                prefix, _, name = entry.name.partition("/")
                require(entry.isfile() and prefix == folder and name and name not in members
                        and not name.startswith("/") and ".." not in PurePosixPath(name).parts,
                        f"Unexpected archive member: {entry.name}")
                members[name] = entry
            listing = tar.extractfile(members.pop("SHA256SUMS")).read().decode()
            expected = checksums(listing)
            require(expected.keys() == members.keys(), f"Incomplete file list: {archive.name}")
            for name, entry in members.items():
                with tar.extractfile(entry) as stream:
                    digest = hashlib.file_digest(stream, "sha256").hexdigest()
                    require(digest == expected[name], f"Checksum mismatch: {name}")
            for name in ["takt", "wtype"]:
                entry = members[name]
                header = tar.extractfile(entry).read(20)
                require(entry.mode & 0o111 and header[:6] == b"\x7fELF\x02\x01"
                        and int.from_bytes(header[18:20], "little") == machine,
                        f"Invalid {arch} executable: {name}")
            for name in ["install.py", "takt.svg", "model.sh", "llama-core.tar.gz", "LICENSE"]:
                require(name in members, f"Missing {name} in {archive.name}")
        print(f"OK {archive.name}: SHA-256, contents and architecture")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--release", type=Path, help="Directory with archives and SHA256SUMS")
    args = parser.parse_args()
    source_checks()
    if args.release:
        check_release(args.release)
