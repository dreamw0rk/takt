# Takt for ALT Atomic Niri

[Русский](../README.md) · [Screenshots](https://dreamw0rk.github.io/takt/?lang=en#gallery) · [Native downloads](https://github.com/dreamw0rk/takt/releases/tag/v0.7.0) · [Flatpak preview](https://github.com/dreamw0rk/takt/releases/tag/v0.7.0-flatpak.1)

Takt is a keyboard launcher written in Rust and GTK 4. Search for an app or window, check your calendar, keep a scratchpad, or use a local model or an OpenAI-compatible API. Go to **Settings → General → Interface language** and select **Save**. The UI language is independent of the translator target. Choose System default, Русский or English. Unsupported locales fall back to English.

## Preview · Pocket

Press M then K in the launcher or run `takt pocket`. Drag items into the shelf, paste with Ctrl + V, or choose files with Ctrl + O. Drag a row or the group handle to another app. Ctrl + A selects all. Ctrl + C copies. Delete removes references from the shelf. Ctrl + M collapses it and Ctrl + W closes it.

Original files stay in place. Images and text may need private temporary files for a mixed transfer. Finish copying before clearing or closing the shelf. A normal close removes these files. Pocket does not keep a clipboard history.

## Preview · Command search

Type `>` in search for commands. Try `> wallpaper`, `> focus 45`, `> focus stop` or `> updates`. Takt handles system commands and focus independently. The optional Okolitsa profile adds theme and wallpaper actions such as `> theme nord`. Focus uses the Niti notification service and user systemd. It preserves an existing Do Not Disturb setting and recognizes an older active Okolitsa timer. Use `takt focus status` to check the current session.

Open the palette with `takt commands` or Ctrl + K → Commands. Use `> tomorrow` for the next day. Choose `> translate` or `> explain` to insert selected text for review. The selection is never sent automatically. Limited Flatpak sessions use Takt’s own commands only.

## Try it

Open the [download page](https://dreamw0rk.github.io/takt/?lang=en) and select **Try it**. Choose **Copy command** and run the command in a terminal in your Niri session. The helper needs Python 3.12+, curl and sha256sum. It checks the archive and launches Takt from a temporary folder without adding a shortcut or installing services. Notes and settings may persist.

## Install the native package

Use a normal user session on ALT Atomic Niri with Wayland, user systemd, GTK 4.16+, gtk4-layer-shell, Fontconfig and Python 3. The installer needs a free Super + P shortcut and a `binds` block in `~/.config/niri/binds.kdl`.

Download the archive for [Intel/AMD](https://github.com/dreamw0rk/takt/releases/download/v0.7.0/takt-0.7.0-linux-x86_64.tar.gz) or [ARM64](https://github.com/dreamw0rk/takt/releases/download/v0.7.0/takt-0.7.0-linux-aarch64.tar.gz) and [SHA256SUMS](https://github.com/dreamw0rk/takt/releases/download/v0.7.0/SHA256SUMS) into the same directory. Run these commands there without sudo.

```sh
archive="takt-0.7.0-linux-$(uname -m).tar.gz"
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

The [Flatpak preview](https://github.com/dreamw0rk/takt/releases/tag/v0.7.0-flatpak.1) uses a separate profile and does not bind Super + P automatically. Host commands are disabled by default. Opening installed apps and controlling Niri windows require explicit permission to execute commands outside the sandbox. [Flatpak installation and permission details in Russian](install.md#flatpak).

## License

Takt is licensed under [0BSD](../LICENSE). See [third-party notices](third-party.md) for separately licensed components.

[Report a problem](https://github.com/dreamw0rk/takt/issues/new/choose) · [Okolitsa, the optional Niti extension](https://github.com/dreamw0rk/okolitsa-shell)
