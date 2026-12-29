<p align="center">
  <img src="docs/cover.svg" width="100%" alt="Такт — лаунчер для ALT Atomic Niri">
</p>

<p align="center">
  <a href="https://dreamw0rk.github.io/takt/"><strong>Попробовать без установки</strong></a> ·
  <a href="https://github.com/dreamw0rk/takt/releases/tag/v0.7.0">Выпуск 0.7.0</a> ·
  <a href="docs/gallery.md">Галерея</a> ·
  <a href="docs/guide.md">Руководство</a> ·
  <a href="#лицензия">Лицензия</a> ·
  <a href="docs/quickstart.en.md">English</a>
</p>

**Такт** — клавиатурный лаунчер для ALT Atomic Niri на Rust и GTK 4. Нажмите <kbd>Super</kbd> + <kbd>P</kbd>, чтобы открыть избранное, найти окно, проверить расписание или записать мысль. Всё это доступно в одном окне, которое подхватывает цвета рабочего стола.

<p align="center">
  <a href="docs/selecta.png"><img src="docs/selecta.png" width="49%" alt="Главное меню Такта в светлой теме"></a>
  <a href="docs/selecta-dark.png"><img src="docs/selecta-dark.png" width="49%" alt="Главное меню Такта в тёмной теме Everforest"></a>
</p>

**Язык интерфейса** · По умолчанию «Такт» следует языку сеанса. В [настройках](docs/guide.md#язык-интерфейса) можно выбрать русский или английский независимо от языка переводчика.

## Быстрый старт

Откройте [страницу установки](https://dreamw0rk.github.io/takt/), выберите **Попробовать** и скопируйте команду в терминал внутри Niri. Помощник выберет архитектуру, проверит SHA-256 и запустит «Такт» из временной папки. Для выхода нажмите <kbd>Esc</kbd>.

Чтобы проверить калькулятор, нажмите <kbd>/</kbd>, введите `12,5 * 24` и нажмите <kbd>Enter</kbd>. При наличии wl-clipboard в буфере обмена окажется **300**.

## Установка

| Вариант | Когда выбрать |
| --- | --- |
| [Нативная версия 0.7.0](docs/install.md#нативная-версия-070) | Для ежедневной работы с Niri, запуска приложений, управления окнами и общего избранного с Niti. Устанавливается в профиль пользователя без `sudo`. |
| [Flatpak · 0.7.0, тест 1](docs/install.md#flatpak) | Для отдельного профиля. По умолчанию команды хоста отключены. Интеграцию с Niri и запуск установленных программ можно разрешить на один запуск. |

**Нативные архивы** · [Intel и AMD · x86_64](https://github.com/dreamw0rk/takt/releases/download/v0.7.0/takt-0.7.0-linux-x86_64.tar.gz) · [ARM64 · aarch64](https://github.com/dreamw0rk/takt/releases/download/v0.7.0/takt-0.7.0-linux-aarch64.tar.gz) · [SHA256SUMS](https://github.com/dreamw0rk/takt/releases/download/v0.7.0/SHA256SUMS)

[Требования, обновление и удаление](docs/install.md) · [Все сборки Flatpak](https://github.com/dreamw0rk/takt/releases/tag/v0.7.0-flatpak.1)

## Что попробовать

В нативной версии нажмите <kbd>Super</kbd> + <kbd>P</kbd>, отпустите клавиши и выберите действие. Стрелка в таблице означает последовательное нажатие.

| Клавиши | Действие |
| --- | --- |
| <kbd>/</kbd> | Поиск по приложениям, окнам и файлам, вычисления и перевод единиц |
| <kbd>C</kbd> | Расписание на день, неделю, месяц или год |
| <kbd>I</kbd> | Беседа с локальной моделью или через API |
| <kbd>M</kbd> → <kbd>N</kbd> | Черновик с автосохранением |
| <kbd>M</kbd> → <kbd>V</kbd> | История буфера обмена |
| <kbd>M</kbd> → <kbd>E</kbd> | Поиск эмодзи и символов |
| <kbd>M</kbd> → <kbd>L</kbd> | Переводчик и русско-английский словарь |
| <kbd>M</kbd> → <kbd>W</kbd> | Размеры и раскладки окон Niri |
| <kbd>M</kbd> → <kbd>D</kbd> | Настройка сводки рабочего стола |
| <kbd>M</kbd> → <kbd>B</kbd> | Запуск «Салюта» |

[![Быстрые действия в Такте](docs/actions.png)](docs/gallery.md)

<kbd>Ctrl</kbd> + <kbd>K</kbd> открывает меню действий, <kbd>Ctrl</kbd> + <kbd>,</kbd> — настройки. Закрепить или открепить приложение в поиске можно через <kbd>Ctrl</kbd> + <kbd>D</kbd>.

## Модель и данные

Для локальной беседы и перевода «Такт» использует Qwen2.5 1.5B через llama.cpp. Модель размером около 1,12 ГБ загружается [отдельно](docs/install.md#модель-и-дополнительные-функции). Для внешнего API скачивать её не нужно.

Запись истории бесед и буфера по умолчанию выключена. При выборе внешнего API текст запроса и контекст диалога отправляются выбранному поставщику. [Где хранятся данные](docs/guide.md#данные).

## Околица и системные темы

«Такт» работает самостоятельно. [Околица](https://github.com/dreamw0rk/okolitsa-shell) добавляет нативный «Такт» в командное меню Niti и предоставляет светлый и тёмный варианты значка метронома. Для 55 встроенных значков дополнительный пакет не требуется.

## Документация

- [Галерея](docs/gallery.md) · [Клавиши и возможности](docs/guide.md)
- [Сборка и проверка](docs/build.md) · [Исходники Flatpak](https://github.com/dreamw0rk/takt/tree/flatpak) · [Отрисовка значков](icons/README.md)
- [История выпусков](CHANGELOG.md) · [Как помочь проекту](CONTRIBUTING.md) · [Сообщить об ошибке](https://github.com/dreamw0rk/takt/issues/new/choose)

## Лицензия

Код «Такта» распространяется по [0BSD](LICENSE). Интерфейс и быстрые действия развивают идеи [Ting](https://github.com/bobuk-io/ting/tree/e01914d443997aecc558a913d8233546270b0c3c) и [BobukKit](https://github.com/bobuk-io/BobukKit/tree/4841f4389da48660a58cf40fdff7fd733e8bccb0). [Лицензии и уведомления сторонних проектов](docs/third-party.md).
