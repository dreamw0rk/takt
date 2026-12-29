# Takt for ALT Atomic Niri

[Русский](../README.md) · [Screenshots](gallery.md) · [Native downloads](https://github.com/dreamw0rk/takt/releases/tag/v0.6.3) · [Flatpak preview](https://github.com/dreamw0rk/takt/releases/tag/v0.6.3-flatpak.2)

Takt is a keyboard launcher written in Rust and GTK 4. Search for an app or window, check your calendar, keep a scratchpad, or use a local model or an OpenAI-compatible API. In the preview build, go to **Settings → General → Interface language** and select **Save**. The UI language is independent of the translator target. Choose System default, Русский or English. Unsupported locales fall back to English. The published stable build still uses Russian.

## Try it

Open the [download page](https://dreamw0rk.github.io/takt/) and select **Попробовать**. Copy the command with **Скопировать команду** and run it in a terminal in your Niri session. The helper needs Python 3.12+, curl and sha256sum. It checks the archive and launches Takt from a temporary folder without adding a shortcut or installing services. Notes and settings may persist.

## Install the native package

Use a normal user session on ALT Atomic Niri with Wayland, user systemd, GTK 4.16+, gtk4-layer-shell, Fontconfig and Python 3. The installer needs a free Super + P shortcut and a `binds` block in `~/.config/niri/binds.kdl`.

Download the archive for [Intel/AMD](https://github.com/dreamw0rk/takt/releases/download/v0.6.3/takt-0.6.3-linux-x86_64.tar.gz) or [ARM64](https://github.com/dreamw0rk/takt/releases/download/v0.6.3/takt-0.6.3-linux-aarch64.tar.gz) and [SHA256SUMS](https://github.com/dreamw0rk/takt/releases/download/v0.6.3/SHA256SUMS) into the same directory. Run these commands there without sudo.

```sh
archive="takt-0.6.3-linux-$(uname -m).tar.gz"
grep -F "  $archive" SHA256SUMS | sha256sum -c - &&
  tar -xzf "$archive" &&
  cd "${archive%.tar.gz}" &&
  sha256sum -c SHA256SUMS --quiet &&
  python3 install.py
```

## Keyboard shortcuts

Press **Super + P**, release both keys, then press the keys in order.

| Keys | Action |
| --- | --- |
| `/` | Search or calculate |
| `C` / `I` | Schedule / chat |
| `M` → `N` / `M` → `V` | Scratchpad / clipboard |
| `M` → `E` / `M` → `L` | Symbols / translator |
| `Ctrl + K` / `Ctrl + ,` | Actions / settings |

Calendar events require NitiEds and PyGObject. Clipboard history needs wl-clipboard and cliphist. Both clipboard and chat history are disabled by default.

For local chat run `bash ~/.local/share/takt/model.sh` to fetch and verify the optional Qwen2.5 1.5B model (about 1.12 GB). In API mode, prompts and conversation context go to your configured provider. API key storage uses secret-tool and a secret service.

To uninstall, run `python3 ~/.local/share/takt/install.py --remove`. User data and the downloaded model are kept.

## Flatpak

The [Flatpak preview](https://github.com/dreamw0rk/takt/releases/tag/v0.6.3-flatpak.2) uses a separate profile and does not bind Super + P automatically. Host commands are disabled by default. Opening installed apps and controlling Niri windows require explicit permission to execute commands outside the sandbox. [Flatpak installation and permission details in Russian](install.md#flatpak).

## License

Takt is licensed under [0BSD](../LICENSE). See [third-party notices](third-party.md) for separately licensed components.

[Report a problem](https://github.com/dreamw0rk/takt/issues/new/choose) · [Okolitsa, the optional Niti extension](https://github.com/dreamw0rk/okolitsa-shell)
