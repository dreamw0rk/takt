# Установка и обновление

[Пробный запуск](https://dreamw0rk.github.io/takt/) · [Нативный выпуск](https://github.com/dreamw0rk/takt/releases/tag/v0.8.0) · [Flatpak](#flatpak)

## Пробный запуск

В разделе «Попробовать» на [странице установки](https://dreamw0rk.github.io/takt/) скопируйте команду и выполните её в терминале ALT. Для помощника нужны Python 3.12 или новее, curl и sha256sum. Команда сверяет SHA-256 помощника, затем помощник проверяет скачанный архив. Можно заранее открыть [исходный код помощника](https://github.com/dreamw0rk/takt/blob/gh-pages/get.py).

Приложение работает из временного каталога. После выхода из «Такта» он удаляется. Привязки и службы не устанавливаются. Заметки и изменения настроек могут сохраниться в пользовательском профиле. Для проверки ограничений системы сначала выберите «Проверить».

## Нативная версия 0.8.0

Для установки и обновления используйте одну и ту же команду. Если установщик обнаружит ваши изменения в управляемых файлах, он остановится и укажет файл. Сохраните изменения перед обновлением.

Нужны ALT Atomic Niri с пользовательским сеансом systemd и Wayland, GTK 4.16 или новее, gtk4-layer-shell, Fontconfig, Python 3 и свободная комбинация Super + P. Установщик ожидает блок `binds` в `~/.config/niri/binds.kdl` и проверяет конфигурацию через `niri validate`.

[Intel и AMD · x86_64](https://github.com/dreamw0rk/takt/releases/download/v0.8.0/takt-0.8.0-linux-x86_64.tar.gz) · [ARM64 · aarch64](https://github.com/dreamw0rk/takt/releases/download/v0.8.0/takt-0.8.0-linux-aarch64.tar.gz) · [SHA256SUMS](https://github.com/dreamw0rk/takt/releases/download/v0.8.0/SHA256SUMS)

Для нативной установки выберите архив по выводу `uname -m`. Скачайте его и файл `SHA256SUMS` в одну папку. В сеансе Niri выполните без `sudo`

```sh
archive="takt-0.8.0-linux-$(uname -m).tar.gz"
grep -F "  $archive" SHA256SUMS | sha256sum -c - &&
  tar -xzf "$archive" &&
  cd "${archive%.tar.gz}" &&
  sha256sum -c SHA256SUMS --quiet &&
  python3 install.py
```

## Модель и дополнительные функции

Для локальной «Беседы» и перевода нужны curl, libgomp, OpenSSL 3 и libstdc++. Выполните `bash ~/.local/share/takt/model.sh`. Скрипт скачает [Qwen2.5 1.5B Instruct Q4_K_M](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/tree/91cad51170dc346986eccefdc2dd33a9da36ead9) объёмом 1,12 ГБ, проверит SHA-256 и сохранит модель в профиле. Для режима API модель скачивать не нужно. Переключение в **Ctrl + , → Беседа и переводчик**.

Для расписания нужны NitiEds и PyGObject, для истории буфера — wl-clipboard и cliphist, для хранения ключа API — secret-tool и служба секретов, для мини-приложений — bubblewrap. Запись истории буфера и чатов по умолчанию выключена.

## Удаление нативной версии

Для удаления выполните `python3 ~/.local/share/takt/install.py --remove`. Сохранённые заметки, настройки, ключи и модель останутся в профиле.

## Flatpak

[Тестовый выпуск 0.8.0](https://github.com/dreamw0rk/takt/releases/tag/v0.8.0-flatpak.1) опубликован отдельно от нативной версии. Выберите **один** вариант, соответствующий процессору и доступной платформе.

| Платформа | Архитектура | Файл |
| --- | --- | --- |
| ALT GNOME 20261209 | Intel / AMD | [alt-x86_64.flatpak](https://github.com/dreamw0rk/takt/releases/download/v0.8.0-flatpak.1/takt-0.8.0-alt-x86_64.flatpak) |
| GNOME 51 | Intel / AMD | [gnome-x86_64.flatpak](https://github.com/dreamw0rk/takt/releases/download/v0.8.0-flatpak.1/takt-0.8.0-gnome-x86_64.flatpak) |
| GNOME 51 | ARM64 | [gnome-aarch64.flatpak](https://github.com/dreamw0rk/takt/releases/download/v0.8.0-flatpak.1/takt-0.8.0-gnome-aarch64.flatpak) |

Скачайте [контрольные суммы Flatpak](https://github.com/dreamw0rk/takt/releases/download/v0.8.0-flatpak.1/SHA256SUMS) в каталог с пакетом. Для нативных архивов и Flatpak используются разные файлы SHA256SUMS. [Инструкция по подключению платформы, проверке и установке](https://github.com/dreamw0rk/takt/blob/v0.8.0-flatpak.1/packaging/flatpak/README.md).

После установки запустите приложение из меню или выполните

```sh
flatpak run io.github.dreamw0rk.Takt
```

По умолчанию команды хоста отключены. Доступны инструменты, заметки, калькулятор, символы и календарная сетка. Для запуска программ хоста, событий Niti и управления окнами требуется отдельное разрешение. Оно позволяет выполнять команды вне песочницы с вашими правами. Включайте его только при необходимости по инструкции к выпуску.

Профиль Flatpak находится в `~/.var/app/io.github.dreamw0rk.Takt/`. Сочетание Super + P автоматически не назначается. Удалить приложение можно командой `flatpak uninstall --user io.github.dreamw0rk.Takt`.
