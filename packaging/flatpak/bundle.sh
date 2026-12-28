#!/bin/bash
# In a disposable Linux environment with the SDK and platform already installed.
set -euo pipefail
id=io.github.dreamw0rk.Takt
arch=$(uname -m)
target=$1
libs=$(realpath "$2")
out=$(realpath "$3")
case "$target" in
 alt) platform=org.altlinux.GNOME; version=20261209; remote=https://alt-hub.altlinux.team/doc/repos/alt-hub-community.flatpakrepo ;;
 gnome) platform=org.gnome; version=51; remote=https://dl.flathub.org/repo/flathub.flatpakrepo ;;
 *) exit 2 ;;
esac
dir=$(mktemp -d)
trap 'rm -rf -- "$dir"' EXIT
flatpak build-init --arch="$arch" "$dir/build" "$id" "$platform.Sdk" "$platform.Platform" "$version"
bash "$(dirname "$0")/stage.sh" "$dir/build/files" "$libs"
if [[ "$arch" == aarch64 && "$target" == gnome ]]; then
    # ALT ARM binaries use /lib64. GNOME supplies the loader under /lib.
    for bin in bin/takt bin/wl-copy share/takt/wtype share/takt/llama/llama-server; do
        patchelf --set-interpreter /lib/ld-linux-aarch64.so.1 "$dir/build/files/$bin"
    done
fi
flatpak build-finish --command=takt --socket=wayland --device=dri --share=network \
 --filesystem=xdg-config/niti-vala:ro --filesystem=xdg-config/niti/launcher-pinned.json:ro "$dir/build"
flatpak build-export ${ICON_VALIDATOR_FLAGS:-} --arch="$arch" "$dir/repo" "$dir/build" stable
flatpak build-bundle --arch="$arch" --runtime-repo="$remote" "$dir/repo" "$out/takt-0.6.3-$target-$arch.flatpak" "$id" stable
cp "$dir/build/metadata" "$out/$target-$arch.metadata"
