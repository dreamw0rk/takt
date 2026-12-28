#!/usr/bin/env bash
# Run in a checkout. Build committed files only, with no host files mounted.
set -euo pipefail
cd "$(dirname "$0")/.."
case ${1:-$(uname -m)} in
    x86_64|amd64) arch=x86_64; platform=amd64 ;;
    aarch64|arm64) arch=aarch64; platform=arm64 ;;
    *) echo "Usage: bash packaging/build.sh x86_64|aarch64" >&2; exit 2 ;;
esac
git diff --quiet HEAD -- || { echo "Commit tracked changes first." >&2; exit 1; }
base=registry.altlinux.org/sisyphus/base@sha256:4851fdb6596a6c4a83e7fe0017556ebb589f1877119a53e8613872ef6de4aa99
work=$(mktemp -d)
c=
cleanup() {
    if [[ -n "$c" ]]; then docker rm -f "$c" >/dev/null || true; fi
    rm -rf -- "$work"
}
trap cleanup EXIT
c=$(docker run -d --platform linux/"$platform" "$base" sleep infinity)
docker exec "$c" mkdir /project /artifacts
git archive HEAD | docker exec -i -w /project "$c" tar xf -
docker exec -i -w /project "$c" bash -se <<'BUILD'
set -o pipefail
sed -i '/^rpm /s|http://ftp.altlinux.org/pub/distributions/ALTLinux Sisyphus/|https://rsync.altlinux.org/pub/distributions/archive/sisyphus/date/2026/12/26 |' /etc/apt/sources.list.d/alt.list
grep -q "^rpm .*2026/12/26 $(uname -m) classic" /etc/apt/sources.list.d/alt.list
apt-get update
apt-get install -y pkg-config gcc rust rust-cargo libgtk4-devel libgtk4-layer-shell-devel \
    fontconfig-devel llama.cpp-cpu wtype
cargo build --locked --release -j4
cargo test --locked --release -j4
strip -o /artifacts/takt target/release/takt
cp -L /usr/bin/wtype /artifacts/
mkdir llama
cp -L /usr/bin/llama-server /usr/lib64/{libllama-server-impl.so,libllama-common.so.1,libllama.so.1,libggml.so.1,libggml-base.so.1,libmtmd.so.1} /usr/lib/llama/libggml-cpu*.so llama/
if [[ $(uname -m) == x86_64 ]]; then
    cp llama/libggml-cpu-x64.so llama/libggml-cpu.so
fi
test -f llama/libggml-cpu.so
tar -czf /artifacts/llama-core.tar.gz llama
BUILD
docker cp "$c":/artifacts/. "$work/"
python3 packaging/bundle.py "$arch" "$work"
