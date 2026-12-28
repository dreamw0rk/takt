#!/usr/bin/env python3
"""Package the files in the Git index plus the selected native build."""
import argparse
import gzip
import hashlib
import io
from pathlib import Path
import subprocess
import tarfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("arch", choices=["aarch64", "x86_64"])
parser.add_argument("artifacts", type=Path)
args = parser.parse_args()
arch = args.arch
artifacts = args.artifacts.resolve()
root = Path(__file__).resolve().parent.parent


def check_elf(data, name):
    machine = {"x86_64": 62, "aarch64": 183}[arch]
    if data[:6] != b"\x7fELF\x02\x01" or int.from_bytes(data[18:20], "little") != machine:
        raise ValueError(f"{name} does not match {arch}")


tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=root).decode().split("\0")
files = {p: root / p for p in tracked if p}
project = "takt-0.6.3"
for name in ["takt", "wtype"]:
    files[name] = artifacts / name
    check_elf(files[name].read_bytes(), name)
files["llama-core.tar.gz"] = artifacts / "llama-core.tar.gz"
with tarfile.open(files["llama-core.tar.gz"]) as tar:
    for required in ["llama/llama-server", "llama/libggml-cpu.so"]:
        if not tar.getmember(required).isfile():
            raise ValueError(required)
    for entry in tar:
        if entry.isdir() and entry.name == "llama":
            continue
        if not entry.isfile() or Path(entry.name).parent != Path("llama"):
            raise ValueError(entry.name)
        check_elf(tar.extractfile(entry).read(20), entry.name)

folder = f"{project}-linux-{arch}"
out = root / "dist"
out.mkdir(exist_ok=True)
archive = out / f"{folder}.tar.gz"
checksums = []
with archive.open("wb") as raw, gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as gz, \
        tarfile.open(fileobj=gz, mode="w|") as tar:
    def add(name, body, mode):
        info = tarfile.TarInfo(f"{folder}/{name}")
        info.mode, info.size = mode, len(body)
        tar.addfile(info, io.BytesIO(body))

    for name, path in sorted(files.items()):
        if path.is_symlink() or not path.is_file():
            raise ValueError(name)
        data = path.read_bytes()
        checksums.append(f"{hashlib.sha256(data).hexdigest()}  {name}\n")
        add(name, data, 0o755 if path.stat().st_mode & 0o111 else 0o644)
    add("SHA256SUMS", "".join(checksums).encode(), 0o644)
with (out / "SHA256SUMS").open("w") as fp:
    for path in sorted(out.glob(f"{project}-linux-*.tar.gz")):
        print(hashlib.sha256(path.read_bytes()).hexdigest(), path.name, sep="  ", file=fp)
print(archive)
