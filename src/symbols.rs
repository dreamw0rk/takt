//! Unicode picker. Search uses the bundled CLDR Russian annotations plus English
//! emoji names, shortcodes and physical keyboard variants. No network access.
use super::*;
use std::{collections::HashMap, rc::Weak};
const COLS: usize = 10;
const PAGE: usize = 60;
fn groups() -> [&'static str; 12] {
    [
        tr!("Недавние", "Recent"),
        tr!("Эмоции", "Smileys"),
        tr!("Люди и жесты", "People and gestures"),
        tr!("Природа", "Nature"),
        tr!("Еда и напитки", "Food and drink"),
        tr!("Путешествия", "Travel"),
        tr!("Занятия", "Activities"),
        tr!("Предметы", "Objects"),
        tr!("Знаки", "Signs"),
        tr!("Флаги", "Flags"),
        tr!("Типографика", "Typography"),
        tr!("Математика", "Math"),
    ]
}
pub fn tones() -> [&'static str; 6] {
    [
        tr!("Стандартный", "Default"),
        tr!("Светлый", "Light"),
        tr!("Умеренно светлый", "Medium light"),
        tr!("Средний", "Medium"),
        tr!("Умеренно тёмный", "Medium dark"),
        tr!("Тёмный", "Dark"),
    ]
}

struct Symbol {
    base: String,
    name: String,
    tags: String,
    query: String,
    group: usize,
}
fn normalize(q: &str) -> String {
    q.to_lowercase().replace('ё', "е").replace('\u{fe0f}', "")
}
fn points(s: &str) -> String {
    s.chars()
        .map(|c| format!("U+{:04X}", c as u32))
        .collect::<Vec<_>>()
        .join(" ")
}
pub(crate) fn toned(s: &str, tone: u8) -> &str {
    if tone == 0 {
        return s;
    }
    let Some(e) = emojis::get(s) else { return s };
    let Some(set) = e.skin_tones() else { return s };
    set.filter(|x| x.skin_tone().is_some_and(|t| t as u8 == tone))
        .next()
        .map_or(s, |v| v.as_str())
}
fn category(group: emojis::Group) -> usize {
    use emojis::Group::*;
    match group {
        SmileysAndEmotion => 1,
        PeopleAndBody => 2,
        AnimalsAndNature => 3,
        FoodAndDrink => 4,
        TravelAndPlaces => 5,
        Activities => 6,
        Objects => 7,
        Symbols => 8,
        Flags => 9,
    }
}
fn catalog() -> Vec<Symbol> {
    let names: HashMap<_, _> = include_str!("emoji-ru.tsv")
        .lines()
        .filter_map(|s| {
            let mut row = s.splitn(3, '\t');
            Some((row.next()?, (row.next()?, row.next()?)))
        })
        .collect();
    let mut list = vec![];
    for e in emojis::iter() {
        let v = e.unicode_version();
        if (v.major(), v.minor()) > (16, 0) {
            continue;
        }
        let base = e.as_str();
        let key = normalize(base);
        let (name, tags) = names.get(key.as_str()).copied().unwrap_or((e.name(), ""));
        let name = match base {
            "🐈" => "кот",
            "🐱" => "мордочка кота",
            "🐕" => "собака",
            "😀" => "широкая улыбка",
            _ => name,
        };
        let group = category(e.group());
        let query = normalize(&format!(
            "{name} {tags} {} {} {} {}",
            e.name(),
            e.shortcodes().collect::<Vec<_>>().join(" "),
            groups()[group],
            points(base)
        ));
        list.push(Symbol {
            base: base.into(),
            name: if i18n::english() { e.name() } else { name }.into(),
            tags: if i18n::english() {
                e.shortcodes().collect::<Vec<_>>().join(" ")
            } else {
                tags.into()
            },
            query,
            group,
        });
    }
    for line in include_str!("characters.tsv").lines() {
        let mut r = line.split('\t');
        if let (Some(id), Some(s), Some(name), Some(tags)) =
            (r.next(), r.next(), r.next(), r.next())
        {
            let english = r.next().unwrap_or(name);
            let group = id.parse().unwrap();
            let query = normalize(&format!(
                "{name} {english} {tags} {} {}",
                groups()[group],
                points(s)
            ));
            list.push(Symbol {
                base: s.to_owned(),
                name: if i18n::english() { english } else { name }.into(),
                tags: if i18n::english() {
                    tags.split_whitespace()
                        .filter(|s| s.is_ascii())
                        .collect::<Vec<_>>()
                        .join(" ")
                } else {
                    tags.into()
                },
                query,
                group,
            });
        }
    }
    list
}
fn score(x: &Symbol, query: &str, other: &str) -> Option<usize> {
    if query.starts_with("u+") && points(&x.base).to_lowercase() == query {
        return Some(0);
    }
    if normalize(&x.base) == query {
        return Some(0);
    }
    let name = normalize(&x.name);
    [query, other]
        .iter()
        .enumerate()
        .filter_map(|(i, &q)| {
            let rank = if name == q || emojis::get(&x.base).is_some_and(|e| e.name() == q) {
                0
            } else if name.starts_with(q) {
                1
            } else if x.query.split_whitespace().any(|s| s == q) {
                2
            } else if q
                .split_whitespace()
                .all(|w| x.query.split_whitespace().any(|s| s.starts_with(w)))
            {
                3
            } else if q.chars().count() >= 3 && x.query.contains(q) {
                4
            } else {
                return None;
            };
            Some(rank + 5 * i)
        })
        .min()
}
fn remember(recent: &mut Vec<String>, s: &str) {
    recent.retain(|v| v != s);
    recent.insert(0, s.into());
    recent.truncate(24)
}
fn symbol_label(s: &str, cls: &str) -> g::Label {
    let v = label(s, cls);
    v.set_width_chars(1);
    v.set_max_width_chars(2);
    v.set_xalign(0.5);
    v.set_ellipsize(g::pango::EllipsizeMode::End);
    v
}
pub struct Panel {
    ui: Weak<Ui>,
    entries: Vec<Symbol>,
    indices: RefCell<Vec<usize>>,
    selection: Cell<usize>,
    category: Cell<usize>,
    tone: Cell<u8>,
    selector: g::DropDown,
    search: g::Entry,
    tabs: Vec<g::Button>,
    grid: g::Grid,
    prev: g::Button,
    next: g::Button,
    pages: g::Label,
    selected: g::Label,
    caption: g::Label,
    code: g::Label,
    tags: g::Label,
    copy: g::Button,
    paste: g::Button,
}
impl Ui {
    pub fn symbol_panel(self: &App) {
        let c = self.config.borrow().clone();
        let header = line(8);
        header.add_css_class("schedule-top");
        header.append(&app_icon());
        let title = label(tr!("Символы", "Symbols"), "desk-title");
        title.set_hexpand(true);
        header.append(&title);
        header.append(&label(tr!("Оттенок кожи", "Skin tone"), "muted"));
        let tone = g::DropDown::from_strings(&tones());
        tone.set_selected(c.skin_tone.min(5) as u32);
        tone.add_css_class("lang-choice");
        tone.set_tooltip_text(Some(tr!(
            "Следующий оттенок · Ctrl T",
            "Next skin tone · Ctrl T"
        )));
        tone.update_property(&[g::accessible::Property::Label(tr!(
            "Оттенок кожи для жестов и людей",
            "Skin tone for gestures and people"
        ))]);
        header.append(&tone);
        self.body.append(&header);
        self.body.append(&g::Separator::new(H));
        let search = entry(
            tr!(
                "Найти по названию, эмодзи или коду Unicode",
                "Search by name, emoji or Unicode code"
            ),
            "",
        );
        search.set_icon_from_icon_name(g::EntryIconPosition::Primary, Some("takt-search-symbolic"));
        search.add_css_class("search");
        search.update_property(&[g::accessible::Property::Label(tr!(
            "Поиск символов",
            "Search symbols"
        ))]);
        self.body.append(&search);
        self.input.replace(Some(search.clone()));
        let layout = line(15);
        layout.set_vexpand(true);
        let rail = col(1);
        rail.set_size_request(157, -1);
        rail.set_hexpand(false);
        let mut tabs = vec![];
        for group in groups() {
            let b = g::Button::new();
            b.add_css_class("sym-tab");
            b.set_cursor_from_name(Some("pointer"));
            b.set_focusable(false);
            let t = label(group, "");
            t.set_hexpand(true);
            b.set_child(Some(&t));
            rail.append(&b);
            tabs.push(b)
        }
        layout.append(&rail);
        layout.append(&g::Separator::new(V));
        let pane = col(5);
        pane.set_hexpand(true);
        pane.set_vexpand(true);
        let grid = g::Grid::builder()
            .row_homogeneous(true)
            .column_homogeneous(true)
            .column_spacing(3)
            .row_spacing(3)
            .hexpand(true)
            .vexpand(true)
            .build();
        pane.append(&grid);
        let pagination = line(8);
        let pages = label("", "sym-pages");
        pages.set_hexpand(true);
        pagination.append(&pages);
        let prev = g::Button::from_icon_name("takt-left-symbolic");
        let next = g::Button::from_icon_name("takt-right-symbolic");
        for (b, hint) in [
            (&prev, tr!("Назад · Page Up", "Previous · Page Up")),
            (&next, tr!("Далее · Page Down", "Next · Page Down")),
        ] {
            b.set_tooltip_text(Some(hint));
            b.add_css_class("icon-button");
            b.set_focusable(false);
            b.set_cursor_from_name(Some("pointer"));
            pagination.append(b)
        }
        pane.append(&pagination);
        layout.append(&pane);
        self.body.append(&layout);
        self.body.append(&g::Separator::new(H));
        let detail = line(12);
        detail.set_size_request(-1, 53);
        let selected = symbol_label("", "sym-large");
        selected.set_size_request(48, -1);
        detail.append(&selected);
        let about = col(2);
        about.set_hexpand(true);
        let caption = label("", "sym-name");
        let code = label("", "sym-code");
        let tags = label("", "sym-tags");
        for l in [&caption, &code, &tags] {
            l.set_ellipsize(g::pango::EllipsizeMode::End);
            l.set_max_width_chars(46);
            about.append(l)
        }
        detail.append(&about);
        let copy = g::Button::with_label(tr!("Копировать", "Copy"));
        let paste = g::Button::with_label(tr!("Вставить", "Paste"));
        paste.add_css_class("primary");
        for b in [&copy, &paste] {
            b.set_cursor_from_name(Some("pointer"));
            b.set_valign(Align::Center);
            detail.append(b)
        }
        self.body.append(&detail);
        let p = Rc::new(Panel {
            ui: Rc::downgrade(self),
            entries: catalog(),
            indices: Default::default(),
            selection: 0.into(),
            category: 1.into(),
            tone: c.skin_tone.min(5).into(),
            selector: tone.clone(),
            search: search.clone(),
            tabs,
            grid,
            prev,
            next,
            pages,
            selected,
            caption,
            code,
            tags,
            copy,
            paste,
        });
        for (idx, b) in p.tabs.iter().enumerate() {
            let weak = Rc::downgrade(&p);
            b.connect_clicked(move |_| {
                if let Some(p) = weak.upgrade() {
                    p.group(idx)
                }
            });
        }
        for (b, cmd) in [
            (&p.prev, "prev"),
            (&p.next, "next"),
            (&p.copy, "copy"),
            (&p.paste, "paste"),
        ] {
            let w = Rc::downgrade(&p);
            b.connect_clicked(move |_| {
                if let Some(p) = w.upgrade() {
                    p.action(cmd)
                }
            });
        }
        let weak = Rc::downgrade(&p);
        tone.connect_selected_notify(move |t| {
            if let Some(p) = weak.upgrade() {
                let tone = t.selected().min(5) as u8;
                p.tone.set(tone);
                if let Some(ui) = p.ui.upgrade() {
                    ui.update(|c| c.skin_tone = tone);
                }
                p.render();
                p.search.grab_focus();
            }
        });
        let weak = Rc::downgrade(&p);
        search.connect_changed(move |e| {
            e.set_icon_from_icon_name(
                g::EntryIconPosition::Secondary,
                (!e.text().is_empty()).then_some("takt-close-symbolic"),
            );
            if let Some(p) = weak.upgrade() {
                p.refresh()
            }
        });
        search.connect_icon_release(|e, pos| {
            if pos == g::EntryIconPosition::Secondary {
                e.set_text("");
                e.grab_focus();
            }
        });
        let w = Rc::downgrade(&p);
        let wheel = g::EventControllerScroll::new(
            g::EventControllerScrollFlags::VERTICAL | g::EventControllerScrollFlags::DISCRETE,
        );
        wheel.connect_scroll(move |_, _, y| {
            if let Some(p) = w.upgrade() {
                p.action(if y > 0. { "next" } else { "prev" })
            }
            glib::Propagation::Stop
        });
        p.grid.add_controller(wheel);
        p.refresh();
        search.grab_focus();
        self.symbols.replace(Some(p));
    }
}
impl Panel {
    fn group(self: &Rc<Self>, idx: usize) {
        self.category.set(idx);
        if self.search.text().is_empty() {
            self.refresh()
        } else {
            self.search.set_text("")
        }
        self.search.grab_focus();
    }
    fn refresh(self: &Rc<Self>) {
        let Some(ui) = self.ui.upgrade() else { return };
        let q = normalize(self.search.text().trim());
        let index: Vec<usize> = if !q.is_empty() {
            let alt = swap(&q);
            let mut v: Vec<_> = self
                .entries
                .iter()
                .enumerate()
                .filter_map(|(i, s)| score(s, &q, &alt).map(|rank| (rank, i)))
                .collect();
            v.sort_unstable();
            if let Some((first, _)) = v.first() {
                let limit = if *first <= 2 {
                    2
                } else if *first < 5 {
                    4
                } else {
                    9
                };
                v.retain(|(rank, _)| *rank <= limit);
            }
            v.into_iter().map(|(_, i)| i).collect()
        } else if self.category.get() == 0 {
            ui.config
                .borrow()
                .recent
                .iter()
                .filter_map(|s| self.entries.iter().position(|x| &x.base == s))
                .collect()
        } else {
            self.entries
                .iter()
                .enumerate()
                .filter(|(_, s)| s.group == self.category.get())
                .map(|(i, _)| i)
                .collect()
        };
        for (i, b) in self.tabs.iter().enumerate() {
            let active = q.is_empty() && i == self.category.get();
            if active {
                b.add_css_class("current")
            } else {
                b.remove_css_class("current")
            }
            b.update_state(&[g::accessible::State::Selected(Some(active))])
        }
        self.indices.replace(index);
        self.selection.set(0);
        self.render()
    }
    fn render(self: &Rc<Self>) {
        while let Some(c) = self.grid.first_child() {
            self.grid.remove(&c)
        }
        let idx = self.indices.borrow();
        let n = idx.len();
        let page = self.selection.get() / PAGE;
        if n == 0 {
            let msg = if self.search.text().is_empty() {
                tr!(
                    "Здесь появятся недавно использованные знаки",
                    "Recently used symbols will appear here"
                )
            } else {
                tr!(
                    "Ничего не найдено. Попробуйте другое название.",
                    "Nothing found. Try another name."
                )
            };
            let l = wrap(msg, "muted", 38);
            l.set_halign(Align::Center);
            self.grid.attach(&l, 0, 0, 10, 6);
        } else {
            // Empty cells keep a partial last page on the same 10 × 6 grid.
            for i in 0..PAGE {
                let x = (i % COLS) as i32;
                let y = (i / COLS) as i32;
                let absolute = page * PAGE + i;
                if let Some(id) = idx.get(absolute) {
                    let row = &self.entries[*id];
                    let shown = toned(&row.base, self.tone.get());
                    let weak = Rc::downgrade(self);
                    let b = btn("", "sym-cell", move || {
                        if let Some(p) = weak.upgrade() {
                            p.select(absolute);
                            p.search.grab_focus();
                        }
                    });
                    b.set_focusable(false);
                    b.set_tooltip_text(Some(&row.name));
                    b.update_property(&[g::accessible::Property::Label(&row.name)]);
                    b.set_child(Some(&symbol_label(shown, "sym-glyph")));
                    let weak = Rc::downgrade(self);
                    let dbl = g::GestureClick::new();
                    dbl.connect_pressed(move |_, times, _, _| {
                        if times == 2
                            && let Some(p) = weak.upgrade()
                        {
                            p.select(absolute);
                            p.action("paste")
                        }
                    });
                    b.add_controller(dbl);
                    self.grid.attach(&b, x, y, 1, 1)
                } else {
                    self.grid.attach(&line(0), x, y, 1, 1)
                }
            }
        }
        self.prev.set_sensitive(page > 0);
        self.next.set_sensitive((page + 1) * PAGE < n);
        self.pages.set_text(&if n == 0 {
            String::new()
        } else {
            tr_format!(
                "{}–{} из {}",
                "{}–{} of {}",
                page * PAGE + 1,
                ((page + 1) * PAGE).min(n),
                n
            )
        });
        drop(idx);
        self.detail()
    }
    fn detail(&self) {
        let cur = self.selection.get();
        for i in 0..PAGE {
            if let Some(cell) = self
                .grid
                .child_at((i % COLS) as i32, (i / COLS) as i32)
                .and_downcast::<g::Button>()
            {
                let focused = i == cur % PAGE;
                if focused {
                    cell.add_css_class("chosen")
                } else {
                    cell.remove_css_class("chosen")
                }
                cell.update_state(&[g::accessible::State::Selected(Some(focused))])
            }
        }
        let idx = self.indices.borrow();
        let current = idx.get(cur).map(|i| &self.entries[*i]);
        self.copy.set_sensitive(current.is_some());
        self.paste.set_sensitive(current.is_some());
        if let Some(row) = current {
            let text = toned(&row.base, self.tone.get());
            self.selected.set_text(text);
            self.caption.set_text(&row.name);
            self.caption.set_tooltip_text(Some(&row.name));
            self.code.set_text(&points(text));
            self.code.set_tooltip_text(Some(&points(text)));
            self.tags
                .set_text(&format!("{}  ·  {}", groups()[row.group], row.tags));
            self.tags.set_tooltip_text(Some(&row.tags))
        } else {
            for l in [&self.selected, &self.caption, &self.code, &self.tags] {
                l.set_text("")
            }
        }
    }
    fn select(self: &Rc<Self>, idx: usize) {
        let old = self.selection.replace(idx);
        if idx / PAGE != old / PAGE {
            self.render()
        } else {
            self.detail()
        }
    }
    fn action(self: &Rc<Self>, cmd: &str) {
        let Some(ui) = self.ui.upgrade() else { return };
        let pos = self.selection.get();
        let n = self.indices.borrow().len();
        if n == 0 {
            return;
        }
        match cmd {
            "prev" => {
                if pos >= PAGE {
                    self.select(pos - PAGE)
                }
                return;
            }
            "next" => {
                if (pos / PAGE + 1) * PAGE < n {
                    self.select((pos + PAGE).min(n - 1))
                }
                return;
            }
            _ => {}
        }
        let entry = &self.entries[self.indices.borrow()[pos]];
        if cmd == "forget" {
            ui.update(|c| c.recent.retain(|s| s != &entry.base));
            self.refresh();
            return;
        }
        let text = toned(&entry.base, self.tone.get());
        if transfer(text, &ui, cmd != "copy", cmd == "stay") {
            ui.update(|c| remember(&mut c.recent, &entry.base));
        }
    }
    pub fn keypress(
        self: &Rc<Self>,
        k: gdk::Key,
        ch: &str,
        ctrl: bool,
        shift: bool,
        alt: bool,
    ) -> bool {
        use gdk::Key as K;
        if k == K::Escape && !self.search.text().is_empty() {
            self.search.set_text("");
            return true;
        }
        if ctrl && ch == "t" {
            self.selector
                .set_selected((self.selector.selected() + 1) % tones().len() as u32);
            return true;
        }
        if ctrl && ch == "f" {
            self.search.grab_focus();
            self.search.select_region(0, -1);
            return true;
        }
        if ctrl && matches!(k, K::Left | K::Right) {
            self.group(
                (self.category.get() + if k == K::Right { 1 } else { groups().len() - 1 })
                    % groups().len(),
            );
            return true;
        }
        if k == K::BackSpace && ctrl && shift {
            self.action("forget");
            return true;
        }
        if k == K::BackSpace && !ctrl && self.search.text().is_empty() {
            if let Some(ui) = self.ui.upgrade() {
                ui.back()
            }
            return true;
        }
        let n = self.indices.borrow().len();
        if n == 0 {
            return false;
        }
        let i = self.selection.get();
        match k {
            K::Left => self.select((i + n - 1) % n),
            K::Right => self.select((i + 1) % n),
            K::Up => self.select(if i >= COLS {
                i - COLS
            } else {
                ((n - 1) / COLS * COLS + i).min(n - 1)
            }),
            K::Down => self.select(if i + COLS < n { i + COLS } else { i % COLS }),
            K::Page_Up => self.action("prev"),
            K::Page_Down => self.action("next"),
            K::Return | K::KP_Enter => self.action(if ctrl {
                "copy"
            } else if alt {
                "stay"
            } else {
                "paste"
            }),
            _ => return false,
        }
        true
    }
}
pub fn transfer(text: &str, ui: &App, paste: bool, stay: bool) -> bool {
    if run(
        "timeout",
        &["4", "wl-copy", "--type", "text/plain;charset=utf-8"],
        Some(text.as_bytes()),
    )
    .is_none()
    {
        ui.say(tr!("Не удалось скопировать текст", "Could not copy text"));
        return false;
    }
    if paste && !gtk4_layer_shell::is_supported() {
        ui.say(tr!(
            "Текст скопирован. Вставьте его вручную через Ctrl + V.",
            "Text copied. Press Ctrl + V to paste."
        ));
        if !stay {
            ui.close()
        }
        return true;
    }
    if paste {
        if stay {
            ui.win.set_keyboard_mode(KeyboardMode::None)
        }
        if Command::new(crate::platform::asset("wtype"))
            .args(["-s", "150", "-M", "ctrl", "v", "-m", "ctrl"])
            .spawn()
            .is_err()
        {
            ui.win.set_keyboard_mode(KeyboardMode::Exclusive);
            ui.say(tr!(
                "Текст скопирован. Вставьте его вручную.",
                "Text copied. Paste it manually."
            ));
            return true;
        }
        if stay {
            let x = ui.clone();
            after(330, move || {
                x.win.set_keyboard_mode(KeyboardMode::Exclusive);
                if let Some(e) = x.input.borrow().as_ref() {
                    e.grab_focus();
                }
            })
        }
    }
    if !stay {
        ui.close()
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn localized() {
        let data = catalog();
        assert!(data.len() > 1700);
        for (q, ch) in [
            ("кот", "🐈"),
            ("cat", "🐈"),
            ("rjn", "🐈"),
            ("рубль", "₽"),
            ("u+1f600", "😀"),
        ] {
            let row = data.iter().find(|x| x.base == ch).unwrap();
            assert!(score(row, q, &swap(q)).is_some(), "{q}");
        }
    }
    #[test]
    fn unicode_order() {
        let data = catalog();
        let first = data
            .iter()
            .filter_map(|s| score(s, "u+1f680", "u+1f680").map(|r| (r, &s.base)))
            .min_by_key(|x| x.0)
            .unwrap();
        assert_eq!(first.1, "🚀");
    }
    #[test]
    fn variants() {
        assert_eq!(toned("👍", 3), "👍🏽");
        assert_eq!(toned("♥", 2), "♥");
        assert_eq!(points("👍🏽"), "U+1F44D U+1F3FD");
        let mut r = vec!["y".into(), "x".into()];
        remember(&mut r, "x");
        assert_eq!(r, ["x", "y"]);
    }
}
