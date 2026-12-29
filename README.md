# Такт

**В разработке.** [Универсальный поиск и фокус](docs/guide.md#команды-в-тестовой-сборке) работают без плагина. Введите `> звук` для системных настроек или `> фокус 45` для сеанса тишины. В Flatpak системные действия доступны с включённой интеграцией.

[Попробовать без установки или установить](https://dreamw0rk.github.io/takt/) · [Оставить отзыв](https://github.com/dreamw0rk/takt/issues/new)

Приложение для ALT Atomic Niri на Rust, GTK 4 и gtk4-layer-shell. Открывается по **Super + P**, подхватывает цвета рабочего стола и избранное Niti. В одном окне можно найти приложение, посмотреть расписание, задать вопрос модели, достать запись из буфера или набросать заметку.

[Околица](https://github.com/dreamw0rk/okolitsa-shell) добавляет пункт запуска в командное меню. «Такт» работает и без этого плагина.

<img src="docs/selecta.png" width="46%" alt="Главное меню Такта в светлой теме"> <img src="docs/selecta-dark.png" width="46%" alt="Главное меню в тёмной теме Everforest">

Значок метронома в меню и заголовках следует активной теме значков GTK. Для автоматической смены светлого и тёмного варианта используйте «Околицу» 6.0.1 или новее с включённым разделом «Значки Околицы». Для других тем предусмотрен запасной значок hicolor. Видимые программы зависят от избранного Niti.

Встроенные значки инструментов используют палитру и контуры «Околицы». Одни и те же действия легко узнать в меню, поиске и настройках. Для них не требуется дополнительный набор значков. [Снимки экранов и меню Ctrl + K](docs/guide.md#изменения-063)

## Установка и обновление · 0.7.0

Нужны ALT Atomic Niri с пользовательским сеансом systemd и Wayland, GTK 4.16 или новее, gtk4-layer-shell, Fontconfig, Python 3 и свободная комбинация Super + P. Установщик ожидает блок `binds` в `~/.config/niri/binds.kdl` и проверяет конфигурацию через `niri validate`.

[Intel и AMD · x86_64](https://github.com/dreamw0rk/takt/releases/download/v0.7.0/takt-0.7.0-linux-x86_64.tar.gz) · [ARM64 · aarch64](https://github.com/dreamw0rk/takt/releases/download/v0.7.0/takt-0.7.0-linux-aarch64.tar.gz) · [SHA256SUMS](https://github.com/dreamw0rk/takt/releases/download/v0.7.0/SHA256SUMS)

Выберите архив по выводу `uname -m`. Скачайте его и файл `SHA256SUMS` в одну папку. В сеансе Niri выполните без `sudo`

```sh
archive="takt-0.7.0-linux-$(uname -m).tar.gz"
grep -F "  $archive" SHA256SUMS | sha256sum -c - &&
  tar -xzf "$archive" &&
  cd "${archive%.tar.gz}" &&
  sha256sum -c SHA256SUMS --quiet &&
  python3 install.py
```

Для локальной «Беседы» и перевода нужны curl, libgomp, OpenSSL 3 и libstdc++. Выполните `bash ~/.local/share/takt/model.sh`. Скрипт скачает [Qwen2.5 1.5B Instruct Q4_K_M](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/tree/91cad51170dc346986eccefdc2dd33a9da36ead9) объёмом 1,12 ГБ, проверит SHA-256 и сохранит модель в профиле. Для режима API модель скачивать не нужно. Переключение в **Ctrl + , → Беседа и переводчик**.

Для расписания нужны NitiEds и PyGObject, для истории буфера — wl-clipboard и cliphist, для хранения ключа API — secret-tool и служба секретов, для мини-приложений — bubblewrap. Запись истории буфера и чатов по умолчанию выключена.

Для удаления выполните `python3 ~/.local/share/takt/install.py --remove`. Сохранённые заметки, настройки, ключи и модель останутся в профиле.

## Быстрые действия

| После Super + P | Действие |
| --- | --- |
| `/` или ещё раз `Super + P` | Поиск приложений, окон и файлов, вычисления |
| `T`, `F`, `S`, `P`, `G` | Первые пять приложений из избранного Niti |
| `C` или `I` | Расписание или беседа |
| `M → V`, `M → N` | Буфер или черновик |
| `M → E`, `M → L` | Символы или переводчик |
| `M → B`, `M → D` | Салют или сводка |
| `Ctrl + K`, `Ctrl + ,` | Действия или настройки |

[Руководство по экранам, сочетаниям и данным](docs/guide.md)

## Сборка и проверка

В чистом клоне выполните `bash packaging/build.sh x86_64` или `bash packaging/build.sh aarch64`. Нужны Git, Python 3, Bash и Docker с поддержкой выбранной архитектуры. Скрипт собирает зафиксированную версию из HEAD в ALT Sisyphus со срезом пакетов за 26.12.2026. Архив и контрольные суммы появятся в `dist/`.

Для работы с Rust на ALT нужны Cargo, gcc, pkg-config, glib-compile-resources, libgtk4-devel, libgtk4-layer-shell-devel и fontconfig-devel. Используйте `cargo test --release --locked` и `cargo build --release --locked`. В распакованном релизе `python3 verify.py` проверяет установку и удаление во временном профиле с отключённым управлением службами. Команда `python3 test-api.py` проверяет протокол на локальном имитаторе без реального ключа.

Для проверки встроенной графики выполните `./takt check-icons` в сеансе Wayland. [Как обновить рисунки и палитры](icons/README.md).

## Происхождение

Интерфейс и быстрые действия развивают идеи [Ting](https://github.com/bobuk-io/ting/tree/e01914d443997aecc558a913d8233546270b0c3c) и [BobukKit](https://github.com/bobuk-io/BobukKit/tree/4841f4389da48660a58cf40fdff7fd733e8bccb0). Код «Такта» распространяется по [0BSD](LICENSE). Оригинальные уведомления см. в [LICENSE-Ting](LICENSE-Ting) и [LICENSE-BobukKit](LICENSE-BobukKit).

У шрифтов [Golos Text и IBM Plex Mono](fonts/), [словарей Slovnyk](lexicon/README.txt), [Unicode CLDR](LICENSE-Unicode), [llama.cpp](llama-LICENSE), [wtype](wtype-LICENSE) и [зависимостей Rust](packaging/third-party.txt) свои условия. Тексты лицензий Rust находятся в `packaging/rust-licenses.tar.gz`.
