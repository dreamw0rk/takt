# Сборка и проверка

## Нативный архив

В чистом клоне выполните `bash packaging/build.sh x86_64` или `bash packaging/build.sh aarch64`. Нужны Git, Python 3, Bash и Docker с поддержкой выбранной архитектуры. Скрипт собирает зафиксированную версию из HEAD в ALT Sisyphus со срезом пакетов за 26.12.2026. Архив и контрольные суммы появятся в `dist/`.

Для работы с Rust на ALT нужны Cargo, gcc, pkg-config, glib-compile-resources, libgtk4-devel, libgtk4-layer-shell-devel и fontconfig-devel. Используйте `cargo test --release --locked` и `cargo build --release --locked`. В распакованном релизе `python3 verify.py` проверяет установку и удаление во временном профиле с отключённым управлением службами. Команда `python3 test-api.py` проверяет протокол на локальном имитаторе без реального ключа.

Для проверки встроенной графики выполните `./takt check-icons` в сеансе Wayland. [Как обновить рисунки и палитры](../icons/README.md).

Для создания архива из исходников опубликованного выпуска переключитесь на соответствующий тег. Выберите одну архитектуру или соберите обе последовательно.

```sh
bash packaging/build.sh x86_64
bash packaging/build.sh aarch64
(cd dist && sha256sum -c SHA256SUMS)
```

Сборка использует `Cargo.lock`. Процесс включает тесты Rust. Для отдельной проверки отрисовки анимации используйте пустой каталог. Тест создаёт в нём три файла с несжатыми кадрами.

```sh
TAKT_RENDER="$(mktemp -d)" cargo test --locked --release salute::tests::film -- --ignored --exact
```

## Проверка репозитория

Из корня клона выполните `python3 packaging/check.py` с Python 3.11 или новее. Для проверки нативных архивов по опубликованным контрольным суммам используйте `python3 packaging/check.py --release dist`. Эта проверка читает архивы без запуска содержащихся в них файлов.

## Flatpak

Рецепт и изменения для песочницы ведутся в отдельной [ветке flatpak](https://github.com/dreamw0rk/takt/tree/flatpak). Для воспроизведения тестового выпуска используйте [инструкцию из тега](https://github.com/dreamw0rk/takt/tree/v0.7.0-flatpak.1/packaging/flatpak).

[Проверка ALT Hub на x86_64](https://github.com/dreamw0rk/takt/actions/workflows/alt-hub.yml) запускает hub-tools со сборочным манифестом и проверяет ограниченный режим. В этом рецепте используется архив собранного дерева приложения с фиксированной контрольной суммой.
