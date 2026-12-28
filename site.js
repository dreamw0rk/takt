'use strict';
const $ = id => document.getElementById(id);
const products = {
  takt: {
    name: 'Такт', repo: 'takt', version: '0.6.3', sizes: ['20,6', '14,2'],
    tagline: 'Поиск и быстрые команды',
    subtitle: 'Лаунчер для ALT Atomic Niri',
    lead: 'Открывайте приложения, ищите окна, смотрите расписание и делайте заметки с клавиатуры.',
    shortcuts: [[['Super','P'],'Меню'], [['/'],'Поиск'], [['Ctrl','K'],'Действия']],
    images: [
      ['selecta-dark','Главное меню · Everforest','#1c282c','Избранные приложения, расписание, беседа и инструменты'],
      ['selecta','Главное меню · Светлая тема','#b7d8ef','Избранное и подсказки клавиш в светлой теме'],
      ['tools','Инструменты · Everforest','#1c282c','Меню инструментов с цветными значками'],
      ['tools-light','Инструменты · Светлая тема','#b7d8ef','Клавиши выбора инструмента в светлой теме'],
      ['actions','Быстрые действия','#b7d8ef','Меню действий по Ctrl + K'],
      ['actions-dark','Действия · Everforest','#1c282c','Тёмное меню действий поверх главного окна'],
      ['results','Поиск команд','#b7d8ef','Результаты поиска по части слова'],
      ['calc','Калькулятор','#1c282c','Вычисление 12,5 × 24 в строке поиска'],
      ['draft','Черновик','#1c282c','Пример заметки с планом поездки'],
      ['chat','Беседа','#1c282c','Подсказки для начала диалога с локальной моделью'],
      ['translator','Переводчик','#1c282c','Выбор исходного языка и языка перевода'],
      ['symbols','Символы','#1c282c','Поиск эмодзи, категории и код Unicode'],
      ['layout','Управление окнами','#b7d8ef','Размеры колонок и сохранение раскладки окон Niri'],
      ['widget','Сводка','#0b1422','Часы, неделя, загрузка процессора и памяти'],
      ['settings','Настройки · Светлая тема','#b7d8ef','Назначения клавиш и настройки инструментов'],
      ['settings-dark','Настройки · Everforest','#1c282c','Настройки приложения в тёмной теме']
    ],
    highlights: ['actions', 'symbols', 'draft'],
    bundle: 'Нативная версия 0.6.3 для ALT Atomic Niri. Скачайте архив и SHA256SUMS в одну папку, затем следуйте инструкции.',
    try: 'Выполните команду в терминале Niri для запуска без установки. Нажмите Esc для выхода. Заметки и настройки могут сохраниться.',
    install: 'Выполните команду в терминале и подтвердите установку или обновление. «Такт» добавит ярлык и сочетание Super + P. Модель ИИ загружается отдельно.',
    remove: 'Запустите команду в терминале и подтвердите удаление. «Такт» уберёт ярлык, службы и сочетание Super + P. Заметки и настройки сохранятся.',
    tests: ['В главном меню нажмите / и найдите приложение по имени.', 'Откройте «Инструменты» клавишей M, затем нажмите E для поиска эмодзи.', 'Откройте меню действий через Ctrl + K и закройте повторным нажатием.'],
    needs: 'Для запуска нужны Wayland с поддержкой layer-shell, GTK 4.16 или новее и gtk4-layer-shell. Для установки нужны Niri, systemd пользователя и свободная комбинация Super + P. Проверьте, что в ~/.config/niri/binds.kdl есть блок binds.',
    changes: 'Пробный запуск распаковывает приложение во временную папку. Он не создаёт привязок и служб. Для проверки чата, виджета и буфера установите приложение. Запись истории бесед и буфера по умолчанию отключена.',
    rollback: 'После пробного запуска достаточно закрыть окно. Для удаления установленной версии выполните python3 ~/.local/share/takt/install.py --remove. Данные пользователя, ключи и загруженная модель останутся в профиле.'
  },
  okolitsa: {
    niti: 'В настройках Niri выберите «Расширения → Добавить плагин по ссылке». Вставьте адрес и сверьте отпечаток ключа.',
    name: 'Околица', repo: 'okolitsa-shell', version: '6.0.1', sizes: ['19,8','19,4'],
    tagline: 'Панель, меню и избранное',
    subtitle: 'Оформление для ALT Atomic Niri',
    lead: 'Плагин для Niti. Настраивайте каждый из 14 компонентов отдельно и сохраняйте свою палитру.',
    shortcuts: [[['Super','Alt','Space'],'Команды'],[['Super','G'],'Сетка']],
    images: [
      ['menu','Командное меню','#829ab0','Поиск команд и переход к разделам рабочего стола'],
      ['grid','Сетка приложений','#2d353b','Закреплённые приложения и значки в теме Everforest'],
      ['themes','Выбор темы','#241e33','Галерея палитр из дополнительного набора Omarchy'],
      ['control','Управление оформлением','#94b4bc','Окно виджета с четырнадцатью переключателями'],
      ['apps','Избранное','#829ab0','Избранные приложения и быстрые клавиши в командном меню'],
      ['calendar','Календарь','#b7d8ef','События, почта и календарь месяца в светлой теме']
    ],
    highlights: ['grid', 'control', 'themes'],
    bundle: 'Комплект 6.0.1 для ручной установки без виджета управления. Если нужен подписанный виджет 6.1.0, выберите «Через Niti» выше.',
    install: 'Помощник установит профиль 6.0.1 или обновит его без смены режима. При первой установке сохраняется штатное окно настроек. Панель и сетка могут перезапуститься.',
    remove: 'Команда удалит оформление из профиля. Панель перезапустится. Сам виджет отключите и удалите через «Расширения» в Niri. Галерея останется.',
    tests: ['Откройте меню через Super + Alt + Пробел и найдите «Настройки».','Нажмите Super + G. Проверьте подписи приложений и работу избранного по Ctrl + D.','Смените светлое оформление на тёмное и проверьте значки. Верните свою тему.'],
    needs: 'Сборка рассчитана на NitiVala 7d88b11 и NiriSettings b391763 с пакетами ALT Sisyphus от 26.12.2026. Нужны запущенная панель Niti, NitiPluginReg, libpeas 2, Dart Sass, PyGObject и GTK 4. Проверка зависимостей не гарантирует совместимость с другой версией Niti.',
    changes: 'После установки нажмите кнопку с тремя ползунками на панели. Виджет 6.1.0 открывает командное меню сразу. Подключение оформления требует отдельного подтверждения. Виджет запрашивает доступ к файлам профиля, сеансовой шине D-Bus и запуску команд. Через терминал устанавливается профиль 6.0.1 со штатным окном настроек Niti.',
    rollback: 'Для временного отключения выполните ~/.local/bin/okolitsa-shell off. Включить обратно можно через ~/.local/bin/okolitsa-shell on. В виджете нажмите «Удалить оформление», затем отключите и удалите сам виджет в разделе «Расширения». Для установки через терминал используйте команду удаления ниже.'
  }
};
const helperHash = '5bca342816705cb43302d7b855ceb24ab08a347162fb108866c3d4df96c85c45';
const root = document.documentElement;
const system = window.matchMedia('(prefers-color-scheme: dark)');
const modes = [...document.querySelectorAll('[data-mode]')];
const viewer = $('viewer');
const pad = n => String(n).padStart(2,'0');
const releaseRoot = 'https://github.com/dreamw0rk/';
let current, slides, index, timer;

function darkAppearance() {
  return root.dataset.theme ? root.dataset.theme === 'dark' : system.matches;
}

function updateTheme() {
  const dark = darkAppearance();
  root.dataset.appearance = dark ? 'dark' : 'light';
  const label = dark ? 'Включить светлую тему' : 'Включить тёмную тему';
  $('theme').querySelector('use').setAttribute('href',dark ? '#sun' : '#moon');
  $('theme').setAttribute('aria-label',label);
  $('theme').title = label;
  document.querySelector('meta[name=theme-color]').content = getComputedStyle(root).getPropertyValue('--paper').trim();
}
function changeTheme() {
  updateTheme();
  if (current !== 'takt') return;
  const pairs = [['selecta','selecta-dark'],['tools-light','tools'],['actions','actions-dark'],['settings','settings-dark']];
  const images = slides;
  const pair = pairs.find(files => files.includes(images[index][0]));
  if (pair) imageAt(images.findIndex(([file]) => file === pair[Number(darkAppearance())]));
}
$('theme').onclick = () => {
  root.dataset.theme = darkAppearance() ? 'light' : 'dark';
  try { localStorage.setItem('takt-theme',root.dataset.theme); } catch {}
  changeTheme();
};
system.addEventListener('change',() => { if (!root.dataset.theme) changeTheme(); });

function imageAt(n) {
  const images = slides;
  index = (n + images.length) % images.length;
  const [file,title,bg,alt] = images[index];
  const path = 'assets/' + file + '.png';
  $('screen').src = path;
  $('screen').alt = alt;
  $('enlarge').style.backgroundColor = bg;
  $('enlarge').setAttribute('aria-label','Увеличить снимок. ' + alt);
  $('enlarge').dataset.file = file;
  $('caption').textContent = title;
  $('position').textContent = pad(index+1) + ' / ' + pad(images.length);
  if (viewer.open) {
    $('viewer-index').textContent = $('position').textContent;
    $('viewer-title').textContent = title;
    $('big').alt = alt;
    $('big').src = path;
    $('original').href = path;
  }
}
function openImage(n) {
  viewer.showModal();
  imageAt(n);
}
function toggleGallery(more) {
  const items = $('shots').children;
  const num = items.length;
  $('all').setAttribute('aria-expanded',String(more));
  $('all').querySelector('span').textContent = more ? 'Свернуть' : 'Все снимки (' + num + ')';
  for (const el of items) el.hidden = !more && !products[current].highlights.includes(el.dataset.file);
}
function buildGallery() {
  const buttons = slides.map(([file,title,bg,alt],n) => {
    const button = document.createElement('button');
    button.className = 'shot';
    button.dataset.file = file;
    if (file === products[current].highlights[0]) button.classList.add('featured');
    const frame = document.createElement('span');
    frame.style.backgroundColor = bg;
    const img = document.createElement('img');
    img.loading = 'lazy';
    img.decoding = 'async';
    img.alt = alt;
    img.src = 'assets/' + file + '.png';
    frame.append(img);
    const caption = document.createElement('span');
    caption.textContent = title;
    caption.append($('enlarge').querySelector('svg').cloneNode(true));
    button.append(frame,caption);
    button.onclick = () => openImage(n);
    return button;
  });
  $('shots').replaceChildren(...buttons);
  toggleGallery(false);
}
$('all').onclick = () => toggleGallery($('all').getAttribute('aria-expanded') !== 'true');
$('enlarge').onclick = () => openImage(index);
$('close').onclick = () => viewer.close();
viewer.onclick = event => { if (event.target === viewer) viewer.close(); };
$('prev').onclick = $('previous-image').onclick = () => imageAt(index-1);
$('next').onclick = $('next-image').onclick = () => imageAt(index+1);
document.addEventListener('keydown',e => {
  if (e.key === 'Escape' && !$('mobile-links').hidden) {
    closeMenu();
    $('menu').focus();
  }
  if (!viewer.open && !e.target.closest('.showcase')) return;
  if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
    e.preventDefault();
    imageAt(index + (e.key === 'ArrowLeft' ? -1 : 1));
  }
});
for (const frame of [$('canvas'), $('enlarge')]) {
  let start;
  frame.addEventListener('touchstart', e => {
    start = e.touches.length === 1 ? e.touches[0] : null;
  }, {passive:true});
  frame.addEventListener('touchend',e => {
    if (!start || e.touches.length) return;
    const dx = e.changedTouches[0].clientX - start.clientX;
    const dy = e.changedTouches[0].clientY - start.clientY;
    if (Math.abs(dx) > 52 && Math.abs(dx) > 1.6 * Math.abs(dy)) {
      if (e.cancelable) e.preventDefault();
      imageAt(index + (dx < 0 ? 1 : -1));
    }
    start = null;
  },{passive:false});
}

function expand(open) {
  $('command').hidden = !open;
  $('show').setAttribute('aria-expanded',String(open));
  $('show').querySelector('span').textContent = open ? 'Скрыть команду' : 'Показать команду';
}
function resetStatus() {
  clearTimeout(timer);
  $('status').textContent = '';
  for (const [id, label] of [['copycmd','Скопировать команду'],['copyrepo','Скопировать ссылку']]) {
    $(id).querySelector('span').textContent = label;
    $(id).querySelector('use').setAttribute('href','#copy');
  }
}
async function copyValue(button, element, text) {
  const value = element.textContent;
  resetStatus();
  try {
    await navigator.clipboard.writeText(value);
    if (element.textContent !== value || !button.offsetWidth) return;
    button.querySelector('span').textContent = 'Скопировано';
    button.querySelector('use').setAttribute('href','#check');
    $('status').textContent = text;
    timer = setTimeout(resetStatus,4000);
  } catch {
    if (element === $('snippet')) expand(true);
    const range = document.createRange();
    range.selectNodeContents(element);
    const selection = getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    $('status').textContent = 'Скопируйте выделенный текст вручную.';
  }
}
$('copycmd').onclick = () => copyValue($('copycmd'),$('snippet'),'Команда скопирована. Вставьте её в терминал внутри ALT.');
$('copyrepo').onclick = () => copyValue($('copyrepo'),$('source'),'Ссылка скопирована. Вставьте её в настройках Niri.');
$('show').onclick = () => expand($('command').hidden);

function selectMode(mode) {
  const p = products[current];
  const action = current === 'okolitsa' ? ({install:'plugin',remove:'remove-plugin'}[mode] || mode) : mode;
  resetStatus();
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
}
for (const button of modes) button.onclick = () => selectMode(button.dataset.mode);
$('go-remove').onclick = () => {
  selectMode('remove');
  modes.at(-1).focus({preventScroll: true});
};
function render(id) {
  current = id;
  root.dataset.project = id;
  const p = products[id];
  const plugin = id === 'okolitsa';
  const repo = releaseRoot + p.repo;
  const release = repo + '/releases/download/v' + p.version + '/';
  const other = plugin ? 'takt' : 'okolitsa';
  $(other).removeAttribute('aria-current');
  $(id).setAttribute('aria-current','page');
  document.title = p.name + ' · ALT Atomic Niri';
  document.querySelector('link[rel=icon]').href = 'assets/' + id + '.svg';
  $('title').textContent = p.name;
  $('release').textContent = 'v' + (plugin ? '6.1.0' : p.version);
  $('release').href = plugin ? $('source').textContent + '/releases/tag/v6.1.0' : repo + '/releases/tag/v' + p.version;
  $('release').setAttribute('aria-label', 'Выпуск ' + $('release').textContent);
  $('flatpak').hidden = plugin;
  $('themes').hidden = !plugin;
  $('bundle-note').textContent = p.bundle;
  $('repo').href = repo;
  $('manual').href = repo + '/blob/main/docs/' + (plugin ? 'manual' : 'install') + '.md';
  $('guide').href = repo + '/blob/main/docs/guide.md';
  $('license').href = repo + '/blob/main/' + (plugin ? 'NOTICE' : 'LICENSE');
  $('license').textContent = plugin ? 'GPL-3.0-or-later' : '0BSD';
  $('hash').href = release + 'SHA256SUMS';
  for (const [i,arch] of ['x86_64','aarch64'].entries()) {
    $(arch).href = release + p.repo + '-' + p.version + '-linux-' + arch + '.tar.gz';
    $(arch).querySelector('span').textContent = p.sizes[i] + ' МиБ';
  }
  $('report').href = repo + '/issues/new?' + new URLSearchParams({
    title: '[' + (plugin ? 'Niti' : p.version) + '] ',
    body: ['Версия приложения или виджета — ' + p.name + ' ' + (plugin ? '(6.1.0 или 6.0.1)' : p.version),'Версия ALT и Niri','Архитектура (uname -m)','Способ установки','Шаги для повторения','Ожидаемый результат','Что произошло'].join('\n\n')
  });
  for (const target of ['subtitle','tagline','lead','needs','changes','rollback']) $(target).textContent = p[target];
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
    const li = document.createElement('li');
    li.textContent = t;
    return li;
  }));
  $('other').href = $(other).getAttribute('href');
  $('other').querySelector('img').src = 'assets/' + other + '-cover.svg';
  $('sibling').textContent = plugin ? 'Попробовать «Такт»' : 'Посмотреть «Околицу»';
  $('mobile-links').replaceChildren(...[...document.querySelectorAll('.links a')].map(link => {
    const copy = link.cloneNode(true);
    copy.removeAttribute('id');
    return copy;
  }));
  expand(false);
  selectMode(plugin ? 'niti' : 'try');
  updateTheme();
  const first = plugin ? 'menu' : darkAppearance() ? 'selecta-dark' : 'selecta';
  const order = [first,...p.highlights];
  slides = order.map(key => p.images.find(([f]) => f === key))
    .concat(p.images.filter(([f]) => !order.includes(f)));
  buildGallery();
  imageAt(0);
}

function closeMenu() {
  $('mobile-links').hidden = true;
  $('menu').setAttribute('aria-expanded','false');
  $('menu').setAttribute('aria-label','Открыть навигацию');
}
$('menu').onclick = () => {
  if (!$('mobile-links').hidden) {closeMenu(); return;}
  $('mobile-links').hidden = false;
  $('menu').setAttribute('aria-expanded','true');
  $('menu').setAttribute('aria-label','Закрыть навигацию');
};
document.addEventListener('click',e => {
  if (!e.target.closest('#menu')) closeMenu();
});
window.matchMedia('(min-width: 821px)').addEventListener('change',closeMenu);

function route() {
  const url = new URL(location.href);
  const byHash = ['#takt','#okolitsa'].includes(url.hash);
  const id = byHash ? url.hash.slice(1) : url.searchParams.get('project') === 'okolitsa' ? 'okolitsa' : 'takt';
  if (byHash) url.hash = '';
  if (id === 'okolitsa') url.searchParams.set('project',id);
  else url.searchParams.delete('project');
  if (location.href !== url.href) history.replaceState(null,'',url);
  if (id !== current) render(id);
  if (byHash) window.scrollTo(0,0);
}
function choose(id) {
  history.pushState(null,'',$(id).href);
  route();
  window.scrollTo(0,0);
  $(id).focus({preventScroll:true});
}
for (const link of [$('takt'),$('okolitsa'),$('other')]) link.onclick = e => {
  if (e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return;
  e.preventDefault();
  choose(link.hash.slice(1));
};
window.addEventListener('popstate',route);
window.addEventListener('hashchange',route);
route();
