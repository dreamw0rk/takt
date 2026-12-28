#!/bin/bash
set -eu
umask 077
dir="$HOME/.local/share/takt/models"
mkdir -p "$dir"
cd "$dir"
model=qwen2.5-1.5b-instruct-q4_k_m.gguf
digest=6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e
if test -f "$model" && echo "$digest  $model" | sha256sum -c -; then exit 0; fi
if test -f "$model.part" && echo "$digest  $model.part" | sha256sum -c --status -; then
    mv "$model.part" "$model"
    exit 0
fi
curl -fLsS --proto '=https' --retry 4 --retry-all-errors -C - --max-time 900 -o "$model.part" "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/91cad51170dc346986eccefdc2dd33a9da36ead9/$model"
if ! echo "$digest  $model.part" | sha256sum -c -; then
    rm -f -- "$model.part"
    exit 1
fi
mv "$model.part" "$model"
