//! A single, private, plain text page with optimistic concurrency on the file.
use super::*;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::rc::Weak;

const DEFAULT: u8 = 17;
const MIN: u8 = 12;
const MAX: u8 = 30;
fn size(n: u8) -> u8 {
    if (MIN..=MAX).contains(&n) { n } else { DEFAULT }
}

#[derive(Default, Debug, PartialEq)]
struct Page {
    text: String,
    etag: Option<String>,
}
fn read_page(path: &Path) -> io::Result<Page> {
    if path.is_symlink() {
        return Err(io::Error::other(tr!(
            "Файл является ссылкой",
            "The file is a symbolic link"
        )));
    }
    match gio::File::for_path(path).load_contents(None::<&gio::Cancellable>) {
        Ok((bytes, etag)) => {
            let text = String::from_utf8(bytes.to_vec()).map_err(io::Error::other)?;
            if text.contains('\0') {
                return Err(io::Error::other(tr!("Недопустимый текст", "Invalid text")));
            }
            Ok(Page {
                text,
                etag: etag.map(|s| s.to_string()),
            })
        }
        Err(e) if e.matches(gio::IOErrorEnum::NotFound) => Ok(Page::default()),
        Err(e) => Err(io::Error::other(e.to_string())),
    }
}
fn create(path: &Path, text: &str) -> io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}
fn save_page(path: &Path, base: &Page, text: &str) -> io::Result<Page> {
    let current = read_page(path)?;
    if current.text == text {
        return Ok(current);
    }
    if current != *base {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            tr!("Файл изменён", "File changed"),
        ));
    }
    if let Some(tag) = base.etag.as_ref() {
        let etag = gio::File::for_path(path)
            .replace_contents(
                text.as_bytes(),
                Some(tag),
                false,
                gio::FileCreateFlags::PRIVATE | gio::FileCreateFlags::REPLACE_DESTINATION,
                None::<&gio::Cancellable>,
            )
            .map_err(|e| {
                if e.matches(gio::IOErrorEnum::WrongEtag) {
                    io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        tr!("Файл изменён", "File changed"),
                    )
                } else {
                    io::Error::other(e.to_string())
                }
            })?;
        Ok(Page {
            text: text.into(),
            etag: etag.map(|s| s.to_string()),
        })
    } else {
        fs::create_dir_all(path.parent().unwrap())?;
        create(path, text)?;
        read_page(path)
    }
}
fn contents(buf: &g::TextBuffer) -> String {
    buf.text(&buf.start_iter(), &buf.end_iter(), true)
        .to_string()
}
fn stats(s: &str) -> String {
    let words = s
        .split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count();
    tr_format!(
        "{words} сл.   ·   {} зн.",
        "{words} words   ·   {} chars",
        s.chars().count()
    )
}
fn matches(buf: &g::TextBuffer, q: &str) -> Vec<(i32, i32)> {
    let mut found = vec![];
    if q.is_empty() {
        return found;
    }
    let mut it = buf.start_iter();
    while let Some((a, b)) = it.forward_search(q, g::TextSearchFlags::CASE_INSENSITIVE, None) {
        if b.offset() <= it.offset() {
            break;
        }
        found.push((a.offset(), b.offset()));
        it = b;
    }
    found
}
pub struct Pad {
    ui: Weak<Ui>,
    view: g::TextView,
    search: g::Box,
    find: g::Entry,
    results: g::Label,
    found: RefCell<Vec<(i32, i32)>>,
    index: Cell<usize>,
    page: RefCell<Page>,
    path: RefCell<PathBuf>,
    status: g::Label,
    counts: g::Label,
    filename: g::Label,
    placeholder: g::Label,
    zoom: g::Button,
    css: g::CssProvider,
    point: Cell<u8>,
    sync: Cell<bool>,
    dirty: Cell<bool>,
    version: Cell<u64>,
    previous: g::Button,
    next: g::Button,
    minus: g::Button,
    plus: g::Button,
}
fn button(name: &str, help: &str) -> g::Button {
    let b = g::Button::from_icon_name(name);
    b.add_css_class("icon-button");
    b.set_cursor_from_name(Some("pointer"));
    b.set_tooltip_text(Some(help));
    b.update_property(&[g::accessible::Property::Label(help)]);
    b
}
impl Ui {
    pub fn notes(self: &App) {
        let path = cfg("scratchpad.md");
        let original = match read_page(&path) {
            Ok(p) => p,
            Err(_) => {
                self.body.append(&label(
                    tr!(
                        "Не удалось прочитать черновик",
                        "Could not read the scratchpad"
                    ),
                    "title",
                ));
                self.body.append(&wrap(
                    tr!("Проверьте права на файл черновика и кодировку UTF-8. Содержимое не изменено.", "Check file permissions and UTF-8 encoding. The contents are unchanged."),
                    "muted",
                    60,
                ));
                self.body
                    .append(&self.action(tr!("Повторить", "Retry"), "notes", ""));
                return;
            }
        };
        let head = line(6);
        head.add_css_class("schedule-top");
        head.append(&app_icon());
        head.append(&label(tr!("Черновик", "Scratchpad"), "desk-title"));
        let status = label(
            if original.etag.is_some() {
                tr!("Сохранено", "Saved")
            } else {
                tr!("Автосохранение", "Autosave")
            },
            "note-status",
        );
        status.set_tooltip_text(Some(&cfg("scratchpad.md").to_string_lossy()));
        status.set_hexpand(true);
        head.append(&status);
        let minus = button(
            "takt-minus-symbolic",
            tr!("Уменьшить текст · Ctrl −", "Decrease text size · Ctrl −"),
        );
        let plus = button(
            "takt-plus-symbolic",
            tr!("Увеличить текст · Ctrl +", "Increase text size · Ctrl +"),
        );
        let zoom = g::Button::with_label("17");
        zoom.add_css_class("note-size");
        zoom.set_tooltip_text(Some(tr!(
            "Вернуть исходный размер · Ctrl 0",
            "Reset text size · Ctrl 0"
        )));
        let copy = button(
            "takt-copy-symbolic",
            tr!("Скопировать весь текст", "Copy all text"),
        );
        let lookup = button(
            "takt-search-symbolic",
            tr!("Поиск · Ctrl F", "Find · Ctrl F"),
        );
        for b in [&minus, &zoom, &plus, &lookup, &copy] {
            head.append(b)
        }
        self.body.append(&head);
        self.body.append(&g::Separator::new(H));
        let bar = line(6);
        bar.add_css_class("findbar");
        bar.set_visible(false);
        let query = entry(tr!("Найти в черновике", "Find in scratchpad"), "");
        query.update_property(&[g::accessible::Property::Label(tr!(
            "Найти в черновике",
            "Find in scratchpad"
        ))]);
        let results = label("", "note-count");
        let prev = button(
            "takt-up-symbolic",
            tr!(
                "Предыдущее совпадение · Shift Enter",
                "Previous match · Shift Enter"
            ),
        );
        let next = button(
            "takt-down-symbolic",
            tr!("Следующее совпадение · Enter", "Next match · Enter"),
        );
        let dismiss = button(
            "takt-close-symbolic",
            tr!("Закрыть поиск · Esc", "Close search · Esc"),
        );
        bar.append(&query);
        bar.append(&results);
        bar.append(&prev);
        bar.append(&next);
        bar.append(&dismiss);
        self.body.append(&bar);
        let area = g::Overlay::new();
        let view = g::TextView::builder()
            .wrap_mode(g::WrapMode::WordChar)
            .left_margin(20)
            .right_margin(20)
            .top_margin(14)
            .bottom_margin(22)
            .build();
        view.add_css_class("pad-page");
        view.update_property(&[g::accessible::Property::Label(tr!(
            "Текст черновика",
            "Scratchpad text"
        ))]);
        let css = g::CssProvider::new();
        #[allow(deprecated)]
        view.style_context().add_provider(&css, 920);
        let buf = view.buffer();
        buf.set_text(&original.text);
        buf.set_enable_undo(true);
        buf.set_max_undo_levels(150);
        buf.place_cursor(&buf.end_iter());
        let scroll = scroller(&view, 316);
        scroll.set_vexpand(true);
        area.set_child(Some(&scroll));
        area.set_vexpand(true);
        let placeholder = label(tr!("Начните писать…", "Start writing…"), "pad-placeholder");
        placeholder.set_valign(Align::Start);
        placeholder.set_margin_top(14);
        placeholder.set_margin_start(20);
        placeholder.set_can_target(false);
        placeholder.set_visible(original.text.is_empty());
        area.add_overlay(&placeholder);
        self.body.append(&area);
        let counts = label(&stats(&original.text), "note-count");
        counts.set_margin_end(14);
        // Keep the count in this page's own footer, beside its key legend.
        let local_footer = line(8);
        local_footer.append(&counts);
        let file = label("scratchpad.md", "note-count");
        file.set_hexpand(true);
        file.set_xalign(1.);
        file.set_tooltip_text(Some(&cfg("scratchpad.md").to_string_lossy()));
        local_footer.append(&file);
        self.body.append(&local_footer);
        let pad = Rc::new(Pad {
            ui: Rc::downgrade(self),
            view: view.clone(),
            search: bar,
            find: query.clone(),
            results,
            found: Default::default(),
            index: 0.into(),
            page: original.into(),
            path: path.into(),
            status,
            counts,
            filename: file,
            placeholder,
            zoom: zoom.clone(),
            css,
            point: size(self.config.borrow().note_size).into(),
            sync: false.into(),
            dirty: false.into(),
            version: 0.into(),
            previous: prev.clone(),
            next: next.clone(),
            minus: minus.clone(),
            plus: plus.clone(),
        });
        pad.style();
        let weak = Rc::downgrade(&pad);
        for (b, cmd) in [
            (minus, "minus"),
            (plus, "plus"),
            (zoom, "reset"),
            (copy, "copy"),
            (lookup, "find"),
            (dismiss, "dismiss"),
            (next, "next"),
            (prev, "prev"),
        ] {
            let w = weak.clone();
            b.connect_clicked(move |_| {
                if let Some(p) = w.upgrade() {
                    p.command(cmd)
                }
            });
        }
        let w = weak.clone();
        query.connect_changed(move |_| {
            if let Some(p) = w.upgrade() {
                p.search_text(true)
            }
        });
        let w = weak.clone();
        buf.connect_changed(move |_| {
            if let Some(p) = w.upgrade() {
                p.changed()
            }
        });
        // A layer surface gets its final width after presentation. Measuring
        // against a provisional wrap width can hide line one on a short page.
        let w = weak.clone();
        let adj = scroll.vadjustment();
        after(150, move || {
            if let Some(p) = w.upgrade()
                && p.version.get() == 0
                && !p.search.is_visible()
            {
                let end = p.view.iter_location(&p.view.buffer().end_iter());
                let bottom = end.y() + end.height() + p.view.top_margin();
                if bottom as f64 <= adj.page_size() {
                    adj.set_value(0.);
                } else {
                    p.view.scroll_mark_onscreen(&p.view.buffer().get_insert());
                }
            }
        });
        view.grab_focus();
        self.scratch.replace(Some(pad));
        glib::timeout_add_local(Duration::from_millis(950), move || {
            let Some(p) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            p.external();
            glib::ControlFlow::Continue
        });
    }
}
impl Pad {
    fn style(&self) {
        let n = self.point.get();
        self.zoom.set_label(&n.to_string());
        self.minus.set_sensitive(n > MIN);
        self.plus.set_sensitive(n < MAX);
        self.css.load_from_string(&format!(
            "textview.pad-page {{font:400 {n}px \"Golos Text\",sans-serif;}}"
        ));
        self.view.set_pixels_below_lines((n / 3).into());
        self.view.set_pixels_inside_wrap((n / 3).into());
    }
    fn changed(self: &Rc<Self>) {
        let buf = self.view.buffer();
        self.placeholder.set_visible(buf.char_count() == 0);
        if self.sync.get() {
            return;
        }
        self.dirty.set(true);
        self.status.set_text(tr!("Сохраняю…", "Saving…"));
        let version = self.version.get() + 1;
        self.version.set(version);
        let w = Rc::downgrade(self);
        after(200, move || {
            if let Some(p) = w.upgrade()
                && p.version.get() == version
            {
                p.finish();
                if p.search.is_visible() {
                    p.search_text(false)
                }
            }
        });
    }
    pub fn finish(&self) -> bool {
        if !self.dirty.get() {
            return true;
        }
        let text = contents(&self.view.buffer());
        self.counts.set_text(&stats(&text));
        let path = self.path.borrow().clone();
        let result = save_page(&path, &self.page.borrow(), &text);
        let page = match result {
            Ok(page) => {
                self.status.set_text(tr!("Сохранено", "Saved"));
                page
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                // Keep both writers' versions. Never overwrite an external edit.
                let name = format!("scratchpad-{}.md", Local::now().format("%Y%m%d-%H%M%S-%6f"));
                let backup = cfg(&name);
                let Ok(page) = create(&backup, &text).and_then(|_| read_page(&backup)) else {
                    self.status.set_text(tr!("Ошибка записи", "Write error"));
                    return false;
                };
                self.path.replace(backup);
                self.filename.set_text(&name);
                self.filename
                    .set_tooltip_text(Some(&cfg(&name).to_string_lossy()));
                self.status
                    .set_tooltip_text(Some(&cfg(&name).to_string_lossy()));
                self.status.set_text(tr!("Сохранена копия", "Copy saved"));
                if let Some(u) = self.ui.upgrade() {
                    u.say(&tr_format!(
                        "Файл изменён в другом окне. Ваши правки сохранены в файле {name}.",
                        "Another window changed this file. Your edits were saved to {name}."
                    ))
                }
                page
            }
            Err(_) => {
                self.status.set_text(tr!("Ошибка записи", "Write error"));
                if let Some(u) = self.ui.upgrade() {
                    u.say(tr!(
                        "Проверьте доступ к файлу. Скопируйте текст перед выходом.",
                        "Check file access. Copy the text before closing."
                    ))
                }
                return false;
            }
        };
        self.page.replace(page);
        self.dirty.set(false);
        true
    }
    fn external(&self) {
        if self.dirty.get() {
            return;
        }
        let Ok(current) = read_page(&self.path.borrow()) else {
            return;
        };
        if current == *self.page.borrow() {
            return;
        }
        let buf = self.view.buffer();
        let position = buf.cursor_position();
        self.sync.set(true);
        buf.set_text(&current.text);
        buf.place_cursor(&buf.iter_at_offset(position.min(buf.char_count())));
        self.sync.set(false);
        self.counts.set_text(&stats(&current.text));
        self.status.set_text(tr!("Обновлено", "Updated"));
        self.page.replace(current);
        if self.search.is_visible() {
            self.search_text(true)
        }
    }
    fn search_text(&self, jump: bool) {
        let q = self.find.text();
        let results = matches(&self.view.buffer(), q.as_str());
        let n = results.len();
        self.previous.set_sensitive(n > 1);
        self.next.set_sensitive(n > 1);
        self.found.replace(results);
        self.index.set(0);
        if n == 0 {
            self.results.set_text(if q.is_empty() {
                ""
            } else {
                tr!("Не найдено", "No matches")
            });
            return;
        }
        self.locate(0, jump)
    }
    fn locate(&self, idx: usize, jump: bool) {
        let hits = self.found.borrow();
        if hits.is_empty() {
            return;
        }
        let i = idx % hits.len();
        self.index.set(i);
        self.results
            .set_text(&format!("{} / {}", i + 1, hits.len()));
        if jump {
            let (a, b) = hits[i];
            let buf = self.view.buffer();
            let mut begin = buf.iter_at_offset(a);
            buf.select_range(&begin, &buf.iter_at_offset(b));
            self.view.scroll_to_iter(&mut begin, 0.12, false, 0., 0.);
        }
    }
    fn command(&self, cmd: &str) {
        match cmd {
            "plus" | "minus" | "reset" => {
                let n = match cmd {
                    "plus" => (self.point.get() + 1).min(MAX),
                    "minus" => (self.point.get() - 1).max(MIN),
                    _ => DEFAULT,
                };
                self.point.set(n);
                self.style();
                if let Some(u) = self.ui.upgrade() {
                    u.update(|c| c.note_size = n);
                }
                self.view.grab_focus();
            }
            "find" => {
                self.search.set_visible(true);
                self.find.grab_focus();
                self.find.select_region(0, -1);
                self.search_text(true)
            }
            "dismiss" => {
                self.search.set_visible(false);
                self.view.grab_focus();
            }
            "next" => self.locate(self.index.get() + 1, true),
            "prev" => self.locate(
                self.index.get() + self.found.borrow().len().saturating_sub(1),
                true,
            ),
            "copy" => {
                let full = contents(&self.view.buffer());
                if !full.is_empty()
                    && run(
                        "timeout",
                        &["4", "wl-copy", "--type", "text/plain;charset=utf-8"],
                        Some(full.as_bytes()),
                    )
                    .is_some()
                {
                    self.status.set_text(tr!("Скопировано", "Copied"))
                }
            }
            _ => {}
        }
    }
    pub fn keypress(&self, k: gdk::Key, ch: &str, ctrl: bool, shift: bool) -> bool {
        use gdk::Key as K;
        if ctrl {
            match ch {
                "f" => {
                    self.command("find");
                    return true;
                }
                "s" => {
                    self.finish();
                    return true;
                }
                "g" if self.search.is_visible() => {
                    self.command(if shift { "prev" } else { "next" });
                    return true;
                }
                _ => {}
            }
            if ch == "=" || k == K::KP_Add || k == K::plus {
                self.command("plus");
                return true;
            }
            if ch == "-" || k == K::KP_Subtract || k == K::minus {
                self.command("minus");
                return true;
            }
            if ch == "0" || k == K::KP_0 {
                self.command("reset");
                return true;
            }
        }
        if self.search.is_visible() {
            if k == K::Escape {
                self.command("dismiss");
                return true;
            }
            let focus = gtk::prelude::RootExt::focus(&self.view.root().unwrap());
            if k == K::F3
                || (matches!(k, K::Return | K::KP_Enter)
                    && focus.is_some_and(|x| x.is_ancestor(&self.find) || x == self.find))
            {
                self.command(if shift { "prev" } else { "next" });
                return true;
            }
        }
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_conflict() {
        let dir = std::env::temp_dir().join(format!(
            "takt-{}-{}",
            std::process::id(),
            Local::now().timestamp_micros()
        ));
        let f = dir.join("scratchpad.md");
        let first = save_page(&f, &Page::default(), "Привет!").unwrap();
        let second = save_page(&f, &first, "Изменение").unwrap();
        assert!(save_page(&f, &first, "Устаревшее").is_err());
        assert_eq!(second, read_page(&f).unwrap());
        fs::remove_file(&f).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn scale() {
        assert_eq!((size(0), size(18), size(90)), (17, 18, 17))
    }
}
