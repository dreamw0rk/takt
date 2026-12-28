# Такт для Flatpak

Тестовая сборка для Wayland. Если протокол layer shell недоступен для приложений Flatpak, «Такт» использует обычное окно GTK. В Niri оно открывается плавающим. В этом режиме полноэкранные эффекты и размещение сводки на слое рабочего стола ограничены, а символы вставляются вручную через Ctrl + V после копирования. Идентификатор — `io.github.dreamw0rk.Takt`. Нативная версия и её профиль остаются на месте. Окно приложения и управление рассчитаны на Niri.

## Установка

Выберите один файл из [тестового выпуска](https://github.com/dreamw0rk/takt/releases/tag/v0.6.3-flatpak.2). Скачайте рядом с ним `SHA256SUMS` и сверьте сумму выбранного файла.

На x86_64 для проверки сборки на базе ALT Hub подключите [ALT Hub Community](https://alt-hub.altlinux.team/doc/). В каталог пакет ещё не включён.

```sh
flatpak remote-add --user --if-not-exists alt-hub-community https://alt-hub.altlinux.team/doc/repos/alt-hub-community.flatpakrepo
file=takt-0.6.3-alt-x86_64.flatpak
grep -F "  $file" SHA256SUMS | sha256sum -c - &&
  flatpak install --user "./$file"
```

Для ARM64 и x86_64 доступны отдельные сборки с платформой GNOME 51. Требуется Flathub с этой платформой. Сам «Такт» распространяется на GitHub.

```sh
file="takt-0.6.3-gnome-$(uname -m).flatpak"
grep -F "  $file" SHA256SUMS | sha256sum -c - &&
  flatpak install --user "./$file"
```

## Режимы

В стандартном режиме доступны поиск по инструментам, калькулятор, ссылки, заметки, календарная сетка без событий Niti, символы, переводчик, беседы и эффекты. Для просмотра файлов Flatpak видит только разрешённые пути. Разрешены Wayland, DRI, сеть для модели и API, чтение настроек NitiVala и списка избранного. Разрешений на запуск команд хоста в манифесте нет.

```sh
flatpak run io.github.dreamw0rk.Takt
```

Для разового включения интеграции закройте открытое окно и выполните команду ниже. **Это широкое разрешение. Приложение сможет выполнять команды от вашего имени вне песочницы.** Следующий обычный запуск снова ограничен. Не требуется менять постоянные разрешения.

```sh
flatpak run --talk-name=org.freedesktop.Flatpak --env=TAKT_HOST=1 io.github.dreamw0rk.Takt
```

В этом режиме доступны запуск программ через GIO, управление окнами, избранное и события Niti. Нужны Python 3, PyGObject и соответствующие утилиты хоста. Для истории буфера нужны wl-paste и cliphist. История и виджет включаются в настройках и используют временные службы systemd пользователя. Они могут продолжить работу после закрытия окна до отключения в настройках или завершения сеанса. Чтобы остановить их вручную, выполните `systemctl --user stop takt-flatpak-clipboard.service takt-flatpak-widget.service`.

Для отдельного разрешения на поиск в документах можно добавить `--filesystem=xdg-documents:ro` перед идентификатором. Мини-приложения зависят от поддержки вложенного bubblewrap. Работа связки ключей зависит от настроек порталов и libsecret. В пакет не входят модель, ключи API и личные данные.

## Клавиши и данные

Для запуска из Niri добавьте в блок `binds` свободное сочетание. Например, если Super + P уже занято нативной версией, выберите Super + Shift + P. Предварительно проверьте, что сочетание свободно. Установщик Flatpak не меняет конфигурацию Niri.

```kdl
Mod+Shift+P repeat=false { spawn "flatpak" "run" "io.github.dreamw0rk.Takt"; }
```

Данные находятся в `~/.var/app/io.github.dreamw0rk.Takt/`. Чтобы загрузить локальную модель Qwen2.5 1.5B Q4_K_M, выполните `flatpak run --command=takt-model io.github.dreamw0rk.Takt`. Загрузка около 1,12 ГБ с проверкой SHA-256. Сервер слушает только 127.0.0.1 на порту 17869 и останавливается при выходе из «Такта».

Для удаления выполните `flatpak uninstall --user io.github.dreamw0rk.Takt`. По умолчанию профиль сохранится.

## Сборка

Рецепт `io.github.dreamw0rk.Takt.yml` рассчитан на org.altlinux.GNOME.Platform и Sdk ветки 20261209. В нём используется закреплённый архив готового дерева приложения с SHA-256. Все исходники «Такта» и сценарии подготовки находятся в этой ветке. Для пересборки архива в одноразовом окружении ALT Sisyphus от 26.12.2026 используйте зависимости из `packaging/build.sh`, а также wl-clipboard, flatpak, patchelf и appstream.

```sh
mkdir -p /tmp/takt-build
bash packaging/flatpak/prepare.sh /tmp/takt-build
bash packaging/flatpak/bundle.sh alt /tmp/takt-build /tmp/takt-build
```

Для GNOME 51 укажите `gnome` вместо `alt`. Предварительно установите соответствующие Platform и Sdk. Для проверки рецепта ALT Hub из отдельного каталога с манифестом выполните `hub build --with-bundle --ostree -o /tmp/takt-hub io.github.dreamw0rk.Takt.yml`. При замене архива обновите его адрес и SHA-256 в манифесте.

Проверка из терминала в сеансе Niri — передайте аргументы `check-mode`, `check-desktop`, `check-icons` и `check-fonts` после идентификатора приложения. Команда `check-desktop` выводит только количество приложений, окон и записей избранного.
