#!/bin/bash
# Run inside a disposable ALT build environment matching the target architecture.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=$(realpath "$1")
cargo test --locked --release -j4
cargo build --locked --release -j4
strip -o "$out/takt" target/release/takt
cp -L /usr/bin/{wtype,wl-copy} /usr/lib64/libgtk4-layer-shell.so.0 "$out/"
cp /usr/share/doc/wl-clipboard-*/COPYING "$out/wl-clipboard-LICENSE"
cp packaging/flatpak/Gtk4LayerShell-LICENSE "$out/"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/llama"
cp -L /usr/bin/llama-server /usr/lib64/{libllama-server-impl.so,libllama-common.so.1,libllama.so.1,libggml.so.1,libggml-base.so.1,libmtmd.so.1} /usr/lib/llama/libggml-cpu*.so "$work/llama/"
if [[ $(uname -m) == x86_64 ]];then
    cp "$work/llama/libggml-cpu-x64.so" "$work/llama/libggml-cpu.so"
fi
tar -C "$work" -czf "$out/llama-core.tar.gz" llama
bash packaging/flatpak/stage.sh "$work/takt" "$out"
tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -C "$work" -cf - takt |
    gzip -n >"$out/takt-0.8.0-alt-root-$(uname -m).tar.gz"
