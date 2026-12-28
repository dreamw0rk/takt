#!/bin/bash
# Use a locked release binary built on ALT and the native, matching CPU libraries.
set -euo pipefail
cd "$(dirname "$0")/../.."
id=io.github.dreamw0rk.Takt
dest=$1
libs=$2
app="$dest/share/takt"
install -Dm755 "$libs/takt" "$dest/bin/takt"
install -Dm755 "$libs/wl-copy" "$dest/bin/wl-copy"
install -Dm755 packaging/flatpak/takt-model "$dest/bin/takt-model"
install -Dm644 "$libs/libgtk4-layer-shell.so.0" "$dest/lib/libgtk4-layer-shell.so.0"
install -Dm755 "$libs/wtype" "$app/wtype"
install -Dm644 takt.svg "$dest/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 takt.svg "$app/takt.svg"
install -Dm644 "packaging/flatpak/$id.desktop" "$dest/share/applications/$id.desktop"
install -Dm644 "packaging/flatpak/$id.metainfo.xml" "$dest/share/metainfo/$id.metainfo.xml"
install -dm755 "$app"/{fonts,lexicon} "$dest/share/licenses/$id"
install -m644 fonts/* "$app/fonts"
install -m644 lexicon/* "$app/lexicon"
install -m644 LICENSE* llama-LICENSE wtype-LICENSE "$libs/"*-LICENSE packaging/{rust-licenses.tar.gz,third-party.txt} "$dest/share/licenses/$id/"
tar xzf "$libs/llama-core.tar.gz" --no-same-owner -C "$app"
test -x "$app/llama/llama-server"
test -s "$app/llama/libggml-cpu.so"
