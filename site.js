'use strict';
const $ = id => document.getElementById(id);
const products = {
  "takt": {
    "repo": "takt",
    "version": "0.7.0",
    "sizes": ["21.2", "14.8"],
    "shortcuts": [
      ["Super", "P"],
      ["/"],
      ["Ctrl", "K"]
    ],
    "images": {
      "selecta-dark": "#1c282c",
      "selecta": "#b7d8ef",
      "tools": "#1c282c",
      "tools-light": "#b7d8ef",
      "actions": "#b7d8ef",
      "actions-dark": "#1c282c",
      "results": "#b7d8ef",
      "calc": "#1c282c",
      "draft": "#1c282c",
      "chat": "#1c282c",
      "translator": "#1c282c",
      "symbols": "#1c282c",
      "layout": "#b7d8ef",
      "widget": "#0b1422",
      "settings": "#b7d8ef",
      "settings-dark": "#1c282c"
    },
    "highlights": ["actions", "symbols", "draft"]
  },
  "okolitsa": {
    "repo": "okolitsa-shell",
    "version": "6.2.0",
    "sizes": ["20.6", "20.2"],
    "shortcuts": [
      ["Super", "Alt", "Space"],
      ["Super", "G"]
    ],
    "images": {
      "menu": "#829ab0",
      "grid": "#2d353b",
      "themes": "#241e33",
      "control": "#94b4bc",
      "apps": "#829ab0",
      "calendar": "#b7d8ef"
    },
    "highlights": ["grid", "control", "themes"],
    "englishImages": {
      "menu": "#7e96a9",
      "takt-tools": "#7e96a9",
      "themes": "#7e96a9",
      "control": "#94b4bc",
      "apps": "#7e96a9",
      "language": "#7e96a9",
      "grid": "#2d353b"
    },
    "englishHighlights": ["takt-tools", "control", "themes"]
  }
};
const helperHash = '3c197bce2b240a910b6f4765296f3da6e1c2544db5651c3c2e73bdcaf6475567';
const root = document.documentElement;
const system = window.matchMedia('(prefers-color-scheme: dark)');
const modes = [...document.querySelectorAll('[data-mode]')];
const viewer = $('viewer');
const pad = n => String(n).padStart(2,'0');
const releaseRoot = 'https://github.com/dreamw0rk/';
let current, slides, index, timer, strings, highlights;

const languageButtons = document.querySelectorAll('[data-lang]');
const coverPath = id => 'assets/' + id + (root.lang === 'en' ? '-cover.en.svg' : '-cover.svg');

function translatePage(language) {
  root.lang = language;
  strings = messages[language];
  for (const node of document.querySelectorAll('[data-i18n]')) {
    node.textContent = strings[node.dataset.i18n];
  }
  for (const node of document.querySelectorAll('[data-label]')) {
    node.setAttribute('aria-label', strings[node.dataset.label]);
  }
  for (const button of languageButtons) {
    button.setAttribute('aria-pressed', String(button.dataset.lang === language));
  }
  for (const id of Object.keys(products)) $(id + '-name').textContent = strings[id].name;
  closeMenu();
}

for (const button of languageButtons) button.onclick = () => {
  const lang = button.dataset.lang;
  try { localStorage.setItem('takt-lang', lang); } catch {}
  const url = new URL(location.href);
  url.searchParams.set('lang', lang);
  history.replaceState(null, '', url);
  route();
};

function darkAppearance() {
  return root.dataset.theme ? root.dataset.theme === 'dark' : system.matches;
}

function updateTheme() {
  const dark = darkAppearance();
  root.dataset.appearance = dark ? 'dark' : 'light';
  const label = dark ? strings.lightTheme : strings.darkTheme;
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

function screenshotPath(file) {
  return (root.lang === 'en' ? 'assets/en/' : 'assets/') + file + '.png';
}

function imageAt(n) {
  const images = slides;
  index = (n + images.length) % images.length;
  const [file,title,bg,alt] = images[index];
  const path = screenshotPath(file);
  $('screen').src = path;
  $('screen').alt = alt;
  $('enlarge').style.backgroundColor = bg;
  $('enlarge').setAttribute('aria-label',strings.enlarge + ' ' + alt);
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
  $('all').querySelector('span').textContent = more ? strings.collapse : strings.all + ' (' + num + ')';
  for (const el of items) el.hidden = !more && !highlights.includes(el.dataset.file);
}
function buildGallery(expanded) {
  const buttons = slides.map(([file,title,bg,alt],n) => {
    const button = document.createElement('button');
    button.className = 'shot';
    button.dataset.file = file;
    if (file === highlights[0]) button.classList.add('featured');
    const frame = document.createElement('span');
    frame.style.backgroundColor = bg;
    const img = document.createElement('img');
    img.loading = 'lazy';
    img.decoding = 'async';
    img.alt = alt;
    img.src = screenshotPath(file);
    frame.append(img);
    const caption = document.createElement('span');
    caption.textContent = title;
    caption.append($('enlarge').querySelector('svg').cloneNode(true));
    button.append(frame,caption);
    button.onclick = () => openImage(n);
    return button;
  });
  $('shots').replaceChildren(...buttons);
  toggleGallery(expanded);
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
  $('show').querySelector('span').textContent = open ? strings.hideCommand : strings.showCommand;
}
function resetStatus() {
  clearTimeout(timer);
  $('status').textContent = '';
  for (const id of ['copycmd','copyrepo']) {
    $(id).querySelector('span').textContent = strings[id];
    $(id).querySelector('use').setAttribute('href','#copy');
  }
}
async function copyValue(button, element, message) {
  const value = element.textContent;
  resetStatus();
  try {
    await navigator.clipboard.writeText(value);
    if (element.textContent !== value || !button.offsetWidth) return;
    button.querySelector('span').textContent = strings.copied;
    button.querySelector('use').setAttribute('href','#check');
    $('status').textContent = strings[message];
    timer = setTimeout(resetStatus,4000);
  } catch {
    if (element === $('snippet')) expand(true);
    const range = document.createRange();
    range.selectNodeContents(element);
    const selection = getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    $('status').textContent = strings.manualCopy;
  }
}
$('copycmd').onclick = () => copyValue($('copycmd'),$('snippet'),'commandCopied');
$('copyrepo').onclick = () => copyValue($('copyrepo'),$('source'),'urlCopied');
$('show').onclick = () => expand($('command').hidden);

function selectMode(mode) {
  const p = strings[current];
  const action = current === 'okolitsa' ? ({install:'plugin',remove:'remove-plugin'}[mode] || mode) : mode;
  resetStatus();
  $('description').textContent = mode === 'check' ? strings.check : p[mode];
  for (const button of modes) {
    button.hidden = (button.dataset.mode === 'try' && current !== 'takt')
      || (button.dataset.mode === 'niti' && current !== 'okolitsa');
    if (button.dataset.mode === 'install') button.textContent = current === 'takt' ? strings.installMode : strings.terminalMode;
    button.setAttribute('aria-pressed', String(button.dataset.mode === mode));
  }
  const catalog = mode === 'niti';
  $('catalog').hidden = !catalog;
  $('terminal').hidden = catalog;
  $('requirements').hidden = catalog;
  if (catalog) expand(false);
  $('snippet').textContent = [
    '(', '  set -e', '  f=$(mktemp)', '  trap \'rm -f -- "$f"\' EXIT',
    '  curl -qfsSL --proto "=https" --proto-redir "=https" https://dreamw0rk.github.io/takt/get.py?v=3c197bce2b24 -o "$f"',
    '  echo "' + helperHash + '  $f" | sha256sum -c -',
    '  python3 "$f" --language ' + (strings === messages.en ? 'en' : 'ru') + ' ' + action, ')'
  ].join('\n');
}
for (const button of modes) button.onclick = () => selectMode(button.dataset.mode);
$('go-remove').onclick = () => {
  selectMode('remove');
  modes.at(-1).focus({preventScroll: true});
};
function render(id) {
  // A language change should keep the selected action, screenshot and expanded sections.
  const sameProject = current === id;
  const mode = sameProject ? modes.find(item => item.getAttribute('aria-pressed') === 'true').dataset.mode : null;
  const expanded = sameProject && $('all').getAttribute('aria-expanded') === 'true';
  const previous = sameProject ? slides[index][0] : null;
  current = id;
  root.dataset.project = id;
  const p = strings[id];
  const product = products[id];
  const english = root.lang === 'en';
  const plugin = id === 'okolitsa';
  const repo = releaseRoot + product.repo;
  const release = repo + '/releases/download/v' + product.version + '/';
  const other = plugin ? 'takt' : 'okolitsa';
  $(other).removeAttribute('aria-current');
  $(id).setAttribute('aria-current','page');
  document.title = p.name + ' · ALT Atomic Niri';
  document.querySelector('meta[name=description]').content = p.subtitle + '. ' + p.lead;
  document.querySelector('meta[property="og:title"]').content = document.title;
  document.querySelector('meta[property="og:description"]').content = p.lead;
  document.querySelector('meta[property="og:image"]').content = new URL(screenshotPath(plugin ? 'menu' : 'actions'), location.href);
  for (const link of document.querySelectorAll('link[hreflang]')) {
    link.href = '?lang=' + link.hreflang + (plugin ? '&project=okolitsa' : '');
  }
  $('cover').src = coverPath(id);
  document.querySelector('link[rel=icon]').href = 'assets/' + id + '.svg';
  $('title').textContent = p.name;
  $('release').textContent = 'v' + product.version;
  $('release').href = (plugin ? $('source').textContent : repo) + '/releases/tag/v' + product.version;
  $('release').setAttribute('aria-label', strings.release + ' ' + $('release').textContent);
  $('flatpak').hidden = plugin;
  $('themes').hidden = !plugin;
  $('bundle-note').textContent = p.bundle;
  $('language-note').textContent = p.languageNote;
  $('repo').href = repo;
  const docs = repo + '/blob/main/docs/';
  const quickstart = docs + 'quickstart.en.md';
  $('manual').href = english && !plugin ? quickstart + '#install-the-native-package' : docs + (plugin ? 'manual' : 'install') + '.md';
  $('manual').textContent = english && plugin ? strings.manualRussian : strings.manual;
  $('guide').href = english ? quickstart : docs + 'guide.md';
  if (plugin) {
    $('niti-guide').href = english ? quickstart + '#install-from-the-niti-catalog' : repo + '/tree/niti-6.2.0/packaging/niti';
  }
  $('license').href = repo + '/blob/main/' + (plugin ? 'NOTICE' : 'LICENSE');
  $('license').textContent = plugin ? 'GPL-3.0-or-later' : '0BSD';
  $('hash').href = release + 'SHA256SUMS';
  for (const [i,arch] of ['x86_64','aarch64'].entries()) {
    $(arch).href = release + product.repo + '-' + product.version + '-linux-' + arch + '.tar.gz';
    const size = product.sizes[i];
    $(arch).querySelector('span').textContent = (english ? size : size.replace('.',',')) + ' ' + strings.unit;
  }
  $('report').href = repo + '/issues/new?' + new URLSearchParams({
    title: '[' + (plugin ? 'Niti' : product.version) + '] ',
    body: [strings.version + ' — ' + p.name + ' ' + product.version, ...strings.report].join('\n\n')
  });
  for (const target of ['subtitle','tagline','lead','needs','changes','rollback']) $(target).textContent = p[target];
  $('keys').replaceChildren();
  for (const [i,keys] of product.shortcuts.entries()) {
    const group = document.createElement('span');
    for (const key of keys) {
      if (group.children.length) group.append(' + ');
      const kbd = document.createElement('kbd');
      kbd.textContent = key;
      group.append(kbd);
    }
    group.append(' ' + p.shortcuts[i]);
    $('keys').append(group);
  }
  $('tests').replaceChildren(...p.tests.map(t => {
    const li = document.createElement('li');
    li.textContent = t;
    return li;
  }));
  $('other').querySelector('img').src = coverPath(other);
  $('sibling').textContent = plugin ? strings.tryTakt : strings.seeOkolitsa;
  $('mobile-links').replaceChildren(...[...document.querySelectorAll('.links a')].map(link => {
    const copy = link.cloneNode(true);
    copy.removeAttribute('id');
    return copy;
  }));
  expand(sameProject && !$('command').hidden);
  selectMode(mode || (plugin ? 'niti' : 'try'));
  updateTheme();
  const first = plugin ? 'menu' : darkAppearance() ? 'selecta-dark' : 'selecta';
  const images = english && product.englishImages ? product.englishImages : product.images;
  highlights = english && product.englishHighlights ? product.englishHighlights : product.highlights;
  // Match by file ID because the English gallery includes additional views.
  const lead = sameProject ? slides[0][0] : first;
  const keys = [...new Set([lead, ...highlights, ...Object.keys(images)])];
  slides = keys.map(file => {
    const [title,alt] = p.images[file];
    const color = english && file === 'widget' ? '#1c282c' : images[file];
    return [file,title,color,alt];
  });
  buildGallery(expanded);
  imageAt(Math.max(0, keys.indexOf(previous)));
}

function closeMenu() {
  $('mobile-links').hidden = true;
  $('menu').setAttribute('aria-expanded','false');
  $('menu').setAttribute('aria-label',strings.openMenu);
}
$('menu').onclick = () => {
  if (!$('mobile-links').hidden) {closeMenu(); return;}
  $('mobile-links').hidden = false;
  $('menu').setAttribute('aria-expanded','true');
  $('menu').setAttribute('aria-label',strings.closeMenu);
};
document.addEventListener('click',e => {
  if (!e.target.closest('#menu')) closeMenu();
});
window.matchMedia('(min-width: 931px)').addEventListener('change',closeMenu);

function route() {
  const url = new URL(location.href);
  const byHash = ['#takt','#okolitsa'].includes(url.hash);
  const id = byHash ? url.hash.slice(1) : url.searchParams.get('project') === 'okolitsa' ? 'okolitsa' : 'takt';
  if (byHash) url.hash = '';
  if (id === 'okolitsa') url.searchParams.set('project',id);
  else url.searchParams.delete('project');
  if (location.href !== url.href) history.replaceState(null,'',url);
  const explicit = url.searchParams.get('lang');
  const language = explicit === 'ru' || explicit === 'en' ? explicit : root.lang;
  const changed = strings !== messages[language];
  if (changed) translatePage(language);
  for (const project of Object.keys(products)) {
    const link = new URL(url);
    link.hash = project;
    if (project === 'okolitsa') link.searchParams.set('project', project);
    else link.searchParams.delete('project');
    $(project).href = link;
  }
  $('other').href = $(id === 'takt' ? 'okolitsa' : 'takt').href;
  if (id !== current || changed) render(id);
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
