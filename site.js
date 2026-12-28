'use strict';
const $ = id => document.getElementById(id);
const products = {
  takt: {
    name: 'Такт', repo: 'takt', version: '0.6.3', sizes: ['20,6', '14,2'],
    lead: 'Лаунчер для управления с клавиатуры. Поиск приложений, расписание, чат, переводчик и заметки в одном окне.',
    shortcuts: [[['Super','P'],'Меню'], [['M'],'Инструменты']],
    images: [
      ['selecta-dark','Главное меню','#1c282c'],
      ['tools','Инструменты','#1c282c'],
      ['symbols','Символы','#1c282c'],
      ['actions','Быстрые действия','#b7d8ef'],
      ['selecta','Светлая тема','#b7d8ef'],
      ['tools-light','Светлые значки','#b7d8ef']
    ],
    try: 'Вставьте команду в терминал в сеансе Niri. «Такт» откроется без установки. Esc закроет окно. Заметки и изменения настроек могут сохраниться.',
    install: 'Выполните команду в терминале и подтвердите установку или обновление. «Такт» добавит ярлык и сочетание Super + P. Модель ИИ загружается отдельно.',
    remove: 'Запустите команду в терминале и подтвердите удаление. «Такт» уберёт ярлык, службы и сочетание Super + P. Заметки и настройки сохранятся.',
    tests: ['В главном меню нажмите / и найдите приложение по имени.', 'Откройте «Инструменты» клавишей M, затем нажмите E для поиска эмодзи.', 'Откройте меню действий через Ctrl + K и закройте повторным нажатием.'],
    needs: 'Для запуска нужны Wayland с поддержкой layer-shell, GTK 4.16 или новее и gtk4-layer-shell. Для установки нужны Niri, systemd пользователя и свободная комбинация Super + P. Проверьте, что в ~/.config/niri/binds.kdl есть блок binds.',
    changes: 'Пробный запуск распаковывает приложение во временную папку. Он не создаёт привязок и служб. Для проверки чата, виджета и буфера установите приложение. Запись истории бесед и буфера по умолчанию отключена.',
    rollback: 'После пробного запуска достаточно закрыть окно. Для удаления установленной версии выполните python3 ~/.local/share/takt/install.py --remove. Данные пользователя, ключи и загруженная модель останутся в профиле.'
  },
  okolitsa: {
    niti: 'В настройках Niri откройте «Расширения → Добавить плагин по ссылке». Вставьте адрес и сверьте отпечаток. После установки нажмите кнопку с тремя ползунками и выберите оформление.',
    name: 'Околица', repo: 'okolitsa-shell', version: '6.0.1', sizes: ['19,8','19,4'],
    lead: 'Плагин Niti для ALT Atomic Niri. Панель, командное меню, избранное и значки в едином стиле. «Околица» работает отдельно от «Такта».',
    shortcuts: [[['Super','Alt','Space'],'Команды'],[['Super','G'],'Сетка']],
    images: [['menu','Командное меню','#829ab0'], ['grid','Приложения и избранное','#2d353b']],
    install: 'Сначала проверьте совместимость Niti. Первая установка сохранит штатное окно настроек. После подтверждения панель и сетка приложений могут перезапуститься.',
    remove: 'Команда удалит оформление из профиля. Панель перезапустится. Сам виджет отключите и удалите через «Расширения» в Niri. Галерея останется.',
    tests: ['Откройте меню через Super + Alt + Пробел и найдите «Настройки».','Нажмите Super + G. Проверьте подписи приложений и работу избранного по Ctrl + D.','Смените светлое оформление на тёмное и проверьте значки. Верните свою тему.'],
    needs: 'Сборка рассчитана на NitiVala 7d88b11 и NiriSettings b391763 с пакетами ALT Sisyphus от 26.12.2026. Нужны запущенная панель Niti, NitiPluginReg, libpeas 2, Dart Sass, PyGObject и GTK 4. Проверка зависимостей не гарантирует совместимость с другой версией Niti.',
    changes: 'При первой установке помощник запускает manage.py install --styles-only. В профиль добавятся стили, значки, сочетание клавиш, кнопка меню и пользовательские библиотеки Niti. При обновлении сохраняется выбранный режим. Порядок установки галереи с 19 темами и 76 обоями описан в инструкции.',
    rollback: 'Для временного отключения выполните ~/.local/bin/okolitsa-shell off. Включить обратно можно через ~/.local/bin/okolitsa-shell on. В виджете нажмите «Удалить оформление», затем отключите и удалите сам виджет в разделе «Расширения». Для установки через терминал используйте команду удаления ниже.'
  }
};
const helperHash = '5bca342816705cb43302d7b855ceb24ab08a347162fb108866c3d4df96c85c45';
let current, index = 0, timer;
const modes = [...document.querySelectorAll('[data-mode]')];
const count = n => String(n).padStart(2,'0');

function imageAt(n) {
  const images = products[current].images;
  index = (n + images.length) % images.length;
  const [file,caption,bg] = images[index];
  $('screen').src = 'assets/' + file + '.png';
  $('screen').alt = products[current].name + ' — ' + caption;
  $('enlarge').style.backgroundColor = bg;
  $('enlarge').dataset.tall = String(file.startsWith('tools'));
  $('caption').textContent = caption;
  $('position').textContent = count(index+1) + ' / ' + count(images.length);
  $('viewer-title').textContent = caption;
  if ($('viewer').open) bigImage();
}
function bigImage() {
  $('big').src = $('screen').src;
  $('big').alt = $('screen').alt;
}
function expand(open) {
  $('command').hidden = !open;
  $('show').setAttribute('aria-expanded', String(open));
  $('show').textContent = open ? 'Скрыть команду' : 'Показать команду';
}
function selectMode(mode) {
  const p = products[current];
  const action = current === 'okolitsa' ? ({install:'plugin',remove:'remove-plugin'}[mode] || mode) : mode;
  $('description').textContent = mode === 'check'
    ? 'Команда проверит архитектуру, сеанс и основные зависимости обоих проектов. Программы не устанавливаются. Проверка не гарантирует совместимость всех версий Niti.'
    : p[mode];
  for (const button of modes) {
    button.hidden = (button.dataset.mode === 'try' && current !== 'takt')
      || (button.dataset.mode === 'niti' && current !== 'okolitsa');
    if (button.dataset.mode === 'install') button.textContent = current === 'takt' ? 'Установить' : 'Терминал';
    button.setAttribute('aria-pressed', String(button.dataset.mode === mode));
  }
  const catalog = mode === 'niti';
  $('catalog').hidden = !catalog;
  $('terminal').hidden = catalog;
  $('requirements').hidden = catalog;
  if (catalog) expand(false);
  $('snippet').textContent = [
    '(', '  set -e', '  f=$(mktemp)', '  trap \'rm -f -- "$f"\' EXIT',
    '  curl -qfsSL --proto "=https" --proto-redir "=https" https://dreamw0rk.github.io/takt/get.py -o "$f"',
    '  echo "' + helperHash + '  $f" | sha256sum -c -',
    '  python3 "$f" ' + action, ')'
  ].join('\n');
  $('status').textContent = '';
  clearTimeout(timer);
  $('copycmd').querySelector('span').textContent = 'Скопировать команду';
}
function render(project) {
  current = project;
  const p = products[current];
  const root = 'https://github.com/dreamw0rk/' + p.repo;
  const download = root + '/releases/download/v' + p.version + '/';
  for (const id of Object.keys(products)) {
    if (id === current) $(id).setAttribute('aria-current','page');
    else $(id).removeAttribute('aria-current');
  }
  document.title = p.name + ' · ALT Atomic Niri';
  $('title').textContent = p.name;
  $('flatpak').hidden = project !== 'takt';
  $('release').textContent = 'v' + p.version;
  $('release').href = root + '/releases/tag/v' + p.version;
  $('manual-heading').textContent = project === 'okolitsa' ? 'Комплект 6.0.1 вручную' : 'Скачать вручную';
  if (project === 'okolitsa') {
    $('release').textContent = 'v6.1.0';
    $('release').href = $('source').textContent + '/releases/tag/v6.1.0';
  }
  $('repo').href = root;
  $('manual').href = root + '/blob/v' + p.version + '/README.md';
  $('hash').href = download + 'SHA256SUMS';
  for (const [i,arch] of ['x86_64','aarch64'].entries()) {
    $(arch).href = download + p.repo + '-' + p.version + '-linux-' + arch + '.tar.gz';
    $(arch).querySelector('span').textContent = p.sizes[i] + ' МиБ';
  }
  $('report').href = root + '/issues/new?' + new URLSearchParams({
    title: '[' + (project === 'okolitsa' ? 'Niti' : p.version) + '] ',
    body: ['Версия ' + p.name + ' ' + (project === 'okolitsa' ? '(6.1.0 или 6.0.1)' : p.version),'Версия ALT и Niri','Архитектура (uname -m)','Способ установки','Шаги для повторения','Ожидаемый результат','Что произошло'].join('\n\n')
  });
  for (const id of ['lead','needs','changes','rollback']) $(id).textContent = p[id];
  $('keys').replaceChildren();
  for (const [keys,name] of p.shortcuts) {
    const group = document.createElement('span');
    for (const key of keys) {
      if (group.children.length) group.append(' + ');
      const kbd = document.createElement('kbd');
      kbd.textContent = key;
      group.append(kbd);
    }
    group.append(' ' + name);
    $('keys').append(group);
  }
  $('tests').replaceChildren(...p.tests.map(t => {
    const li = document.createElement('li');li.textContent=t;return li;
  }));
  expand(false);
  selectMode(current === 'takt' ? 'try' : 'niti');
  imageAt(0);
}
function route() {
  if (location.hash === '#okolitsa' || location.hash === '#takt' || !location.hash) {
    render(location.hash === '#okolitsa' ? 'okolitsa' : 'takt');
    window.scrollTo(0,0);
  }
}
function choose(id) {
  const url = new URL(location.href);
  url.hash = id;
  if (id === 'okolitsa') url.searchParams.set('project',id);
  else url.searchParams.delete('project');
  history.pushState(null,'',url);
  route();
}
for (const id of Object.keys(products)) $(id).onclick = e => {
  if (e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
  e.preventDefault();
  choose(id);
};
window.addEventListener('popstate',route);
window.addEventListener('hashchange',route);
for (const b of modes) b.onclick = () => selectMode(b.dataset.mode);
$('prev').onclick = () => imageAt(index-1);
$('next').onclick = () => imageAt(index+1);
$('enlarge').onclick = () => {bigImage(); $('viewer').showModal();};
$('close').onclick = () => $('viewer').close();
$('viewer').onclick = e => {if (e.target === $('viewer')) $('viewer').close();};
$('show').onclick = () => expand($('command').hidden);
$('go-remove').onclick = () => {selectMode('remove');modes.at(-1).focus();};
document.addEventListener('keydown', e => {
  if (!$('viewer').open && !e.target.closest('.gallery')) return;
  if (e.key === 'ArrowLeft') imageAt(index-1);
  if (e.key === 'ArrowRight') imageAt(index+1);
});
$('copyrepo').onclick = async () => {
  try {
    await navigator.clipboard.writeText($('source').textContent);
    $('status').textContent = 'Ссылка скопирована. Вставьте её в настройках Niri.';
    clearTimeout(timer);
    timer = setTimeout(() => { $('status').textContent = ''; }, 4000);
  } catch {
    const range = document.createRange();
    range.selectNodeContents($('source'));
    const selection = getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    $('status').textContent = 'Скопируйте выделенный адрес вручную.';
  }
};
$('copycmd').onclick = async () => {
  const value = $('snippet').textContent;
  try {
    await navigator.clipboard.writeText(value);
    if ($('snippet').textContent !== value) return;
    $('copycmd').querySelector('span').textContent = 'Скопировано';
    $('status').textContent = 'Вставьте команду в терминал внутри ALT.';
    clearTimeout(timer);
    timer = setTimeout(() => {
      $('copycmd').querySelector('span').textContent = 'Скопировать команду';
      $('status').textContent = '';
    }, 4000);
  } catch {
    expand(true);
    const range = document.createRange();range.selectNodeContents($('snippet'));
    const selection = getSelection();selection.removeAllRanges();selection.addRange(range);
    $('status').textContent = 'Не удалось скопировать автоматически. Скопируйте выделенный текст вручную.';
  }
};
render(location.hash === '#okolitsa' || new URLSearchParams(location.search).get('project') === 'okolitsa' ? 'okolitsa' : 'takt');
