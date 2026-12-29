//! A local history browser. Never query Wayland or cliphist while recording is off.
use super::*;
use regex::Regex;
use std::rc::Weak;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Text,
    Link,
    Color,
    File,
    Image,
    Binary,
}
impl Kind {
    fn caption(self) -> &'static str {
        match self {
            Self::Text => tr!("Текст", "Text"),
            Self::Link => tr!("Ссылка", "Link"),
            Self::Color => tr!("Цвет", "Color"),
            Self::File => tr!("Файл", "File"),
            Self::Image => tr!("Изображение", "Image"),
            Self::Binary => tr!("Данные", "Data"),
        }
    }
    fn symbol(self) -> &'static str {
        match self {
            Self::Text => "takt-text-symbolic",
            Self::Link => "takt-link-symbolic",
            Self::Color => "takt-palette-symbolic",
            Self::File => "takt-file-symbolic",
            Self::Image => "takt-image-symbolic",
            Self::Binary => "takt-package-symbolic",
        }
    }
}
fn color(s: &str) -> Option<gdk::RGBA> {
    let hex = s.trim().strip_prefix('#')?;
    if !matches!(hex.len(), 3 | 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    gdk::RGBA::parse(s.trim()).ok()
}
#[derive(Clone, Debug)]
struct Clip {
    id: u64,
    kind: Kind,
    title: String,
    index: String,
}
fn parse(line: &str) -> Option<Clip> {
    static IMAGE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(png|jpeg|jpg|gif|webp|bmp|tiff?)\b\s+(\d+)x(\d+)").unwrap()
    });
    let (n, raw) = line.split_once('\t')?;
    let id = n.parse().ok()?;
    let s = raw.trim();
    let (kind, title) = if s.starts_with("[[ binary data ") {
        if let Some(cap) = IMAGE.captures(s) {
            (
                Kind::Image,
                format!("{}  {} × {}", cap[1].to_uppercase(), &cap[2], &cap[3]),
            )
        } else {
            (Kind::Binary, tr!("Двоичные данные", "Binary data").into())
        }
    } else if color(s).is_some() {
        (Kind::Color, s.to_string())
    } else if let Ok(url) = url::Url::parse(s)
        && url.scheme() == "file"
    {
        let path = url.to_file_path().ok();
        (
            Kind::File,
            path.and_then(|p| p.file_name().map(|f| f.to_string_lossy().to_string()))
                .unwrap_or_else(|| s.into()),
        )
    } else if !s.chars().any(char::is_whitespace)
        && let Ok(url) = url::Url::parse(s)
        && matches!(url.scheme(), "http" | "https")
        && url.host().is_some()
    {
        (
            Kind::Link,
            format!(
                "{}{}",
                url.host_str().unwrap(),
                url.path().trim_end_matches('/')
            ),
        )
    } else {
        (
            Kind::Text,
            if s.is_empty() {
                tr!("Пробельные символы", "Whitespace").into()
            } else {
                s.chars().take(130).collect()
            },
        )
    };
    let index = format!("{} {} {}", kind.caption(), title, s)
        .to_lowercase()
        .replace('ё', "е");
    Some(Clip {
        id,
        kind,
        title,
        index,
    })
}
fn history(op: &str, id: Option<u64>) -> Option<Vec<u8>> {
    let db = data("clipboard.db");
    if !db.exists() {
        return if op == "list" { Some(Vec::new()) } else { None };
    }
    let input = id.map(|x| format!("{x}\t\n"));
    run(
        "timeout",
        &[
            "4",
            "cliphist",
            "-db-path",
            &db.to_string_lossy(),
            "-preview-width",
            "4096",
            op,
        ],
        input.as_deref().map(str::as_bytes),
    )
}
fn count(s: &str) -> String {
    tr_format!(
        "{} зн.   ·   {} сл.   ·   {} стр.",
        "{} chars   ·   {} words   ·   {} lines",
        s.chars().count(),
        s.split_whitespace().count(),
        s.lines().count().max(1)
    )
}
fn size(n: usize) -> String {
    if n < 1024 {
        tr_format!("{n} Б", "{n} B")
    } else if n < 1024 * 1024 {
        tr_format!("{:.1} КБ", "{:.1} KB", n as f64 / 1024.)
    } else {
        tr_format!("{:.1} МБ", "{:.1} MB", n as f64 / 1048576.)
    }
}
fn swatch(value: gdk::RGBA, small: bool) -> g::Box {
    let b = line(0);
    b.set_size_request(if small { 19 } else { -1 }, if small { 19 } else { 112 });
    b.set_valign(Align::Center);
    let css = g::CssProvider::new();
    css.load_from_string(&format!(
        "box {{background:{};border-radius:{}px;}}",
        value,
        if small { 4 } else { 7 }
    ));
    #[allow(deprecated)]
    b.style_context().add_provider(&css, 900);
    b
}
fn picture(bytes: &[u8]) -> Option<(g::Picture, String)> {
    if bytes.len() > 24 * 1024 * 1024 {
        return None;
    }
    let fmt = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "png"
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        "jpeg"
    } else if bytes.starts_with(b"GIF8") {
        "gif"
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        "webp"
    } else {
        return None;
    };
    let loader = g::gdk_pixbuf::PixbufLoader::with_type(fmt).ok()?;
    let dim = Rc::new(Cell::new((0, 0)));
    let d = dim.clone();
    loader.connect_size_prepared(move |loader, w, h| {
        d.set((w, h));
        let f = (834. / (w.max(1) as f64))
            .min(506. / (h.max(1) as f64))
            .min(1.);
        loader.set_size(
            (w as f64 * f).round().max(1.) as i32,
            (h as f64 * f).round().max(1.) as i32,
        );
    });
    loader.write(bytes).ok()?;
    loader.close().ok()?;
    let buffer = loader.pixbuf()?;
    let pic = g::Picture::for_paintable(&gdk::Texture::for_pixbuf(&buffer));
    pic.set_can_shrink(true);
    pic.set_content_fit(g::ContentFit::Contain);
    pic.set_vexpand(true);
    let (w, h) = dim.get();
    Some((pic, format!("{w} × {h}   ·   {}", fmt.to_uppercase())))
}
pub struct Panel {
    ui: Weak<Ui>,
    search: g::Entry,
    list: g::Box,
    scroll: g::ScrolledWindow,
    preview: g::Box,
    details: g::Label,
    heading: g::Label,
    indicator: g::Label,
    items: RefCell<Vec<Clip>>,
    visible: RefCell<Vec<usize>>,
    buttons: RefCell<Vec<g::Button>>,
    titles: RefCell<Vec<g::Label>>,
    cursor: Cell<usize>,
    filter: g::DropDown,
    remove: g::Button,
    copy: g::Button,
    paste: g::Button,
    confirm: g::Box,
    token: Cell<u64>,
    loading: Cell<bool>,
}
impl Ui {
    pub fn clipboard_panel(self: &App) {
        let header = line(8);
        header.add_css_class("schedule-top");
        header.append(&app_icon());
        header.append(&label(tr!("Буфер", "Clipboard"), "desk-title"));
        let indicator = label("", "result-type");
        indicator.set_hexpand(true);
        header.append(&indicator);
        self.body.append(&header);
        self.body.append(&g::Separator::new(H));
        if !self.config.borrow().clipboard {
            let state = col(8);
            state.add_css_class("buffer-off");
            state.append(&label(tr!("История выключена", "History is off"), "title"));
            state.append(&wrap(tr!("После включения «Такт» сохранит на этом компьютере до 150 последних копирований. В историю могут попасть пароли и другие личные данные.", "When enabled, Takt saves up to 150 recent clipboard items on this computer. These may include passwords and other sensitive information."),"explain",49));
            let settings = self.action(
                tr!("Настроить историю", "Set up history"),
                "settings",
                "primary",
            );
            settings.set_halign(Align::Start);
            settings.set_margin_top(7);
            state.append(&settings);
            self.body.append(&state);
            chrome::key_hints(
                &self.footer,
                tr!(
                    "Ctrl ,  Настройки     Esc  Закрыть",
                    "Ctrl ,  Settings     Esc  Close"
                ),
            );
            return;
        }
        let refresh = g::Button::from_icon_name("takt-update-symbolic");
        refresh.add_css_class("icon-button");
        refresh.set_tooltip_text(Some(tr!(
            "Обновить историю · Ctrl R",
            "Refresh history · Ctrl R"
        )));
        header.append(&refresh);
        let bar = line(10);
        bar.add_css_class("clip-find");
        bar.append(&icon("takt-search-symbolic", 18));
        let search = entry(tr!("Поиск в буфере", "Search clipboard"), "");
        search.add_css_class("search");
        search.update_property(&[g::accessible::Property::Label(tr!(
            "Поиск в буфере",
            "Search clipboard"
        ))]);
        bar.append(&search);
        let filter = g::DropDown::from_strings(&[
            tr!("Все типы", "All types"),
            tr!("Текст", "Text"),
            tr!("Ссылки", "Links"),
            tr!("Цвета", "Colors"),
            tr!("Файлы", "Files"),
            tr!("Изображения", "Images"),
            tr!("Данные", "Data"),
        ]);
        filter.add_css_class("clip-filter");
        filter.set_tooltip_text(Some(tr!("Тип записи", "Item type")));
        bar.append(&filter);
        self.body.append(&bar);
        let layout = line(15);
        layout.set_vexpand(true);
        let list = col(1);
        let scroll = scroller(&list, 324);
        scroll.set_hexpand(false);
        scroll.set_vexpand(true);
        scroll.set_size_request(312, -1);
        layout.append(&scroll);
        layout.append(&g::Separator::new(V));
        let right = col(11);
        right.set_hexpand(true);
        right.set_margin_start(3);
        right.set_margin_end(3);
        let context = line(8);
        let heading = label("", "clip-type");
        heading.set_hexpand(true);
        context.append(&heading);
        let remove = g::Button::from_icon_name("takt-trash-symbolic");
        remove.add_css_class("icon-button");
        remove.set_tooltip_text(Some(tr!(
            "Удалить эту запись · Ctrl Shift Backspace",
            "Delete this item · Ctrl Shift Backspace"
        )));
        context.append(&remove);
        right.append(&context);
        let preview = col(9);
        preview.set_vexpand(true);
        right.append(&preview);
        let details = label("", "clip-detail");
        right.append(&details);
        let commands = line(8);
        let copy = g::Button::with_label(tr!("Копировать", "Copy"));
        let paste = g::Button::with_label(tr!("Вставить", "Paste"));
        copy.set_tooltip_text(Some(tr!(
            "Копировать и закрыть · Ctrl Enter",
            "Copy and close · Ctrl Enter"
        )));
        paste.set_tooltip_text(Some(tr!(
            "Вставить в предыдущее окно · Enter",
            "Paste into the previous window · Enter"
        )));
        paste.add_css_class("primary");
        let spacer = line(0);
        spacer.set_hexpand(true);
        commands.append(&spacer);
        commands.append(&copy);
        commands.append(&paste);
        let confirm = line(8);
        confirm.set_visible(false);
        let prompt = label(tr!("Удалить запись?", "Delete this item?"), "");
        prompt.set_hexpand(true);
        confirm.append(&prompt);
        let cancel = g::Button::with_label(tr!("Отмена", "Cancel"));
        let yes = g::Button::with_label(tr!("Удалить", "Delete"));
        for b in [&copy, &paste, &cancel, &yes, &remove, &refresh] {
            b.set_cursor_from_name(Some("pointer"))
        }
        yes.add_css_class("primary");
        confirm.append(&cancel);
        confirm.append(&yes);
        right.append(&confirm);
        right.append(&commands);
        confirm
            .bind_property("visible", &commands, "visible")
            .invert_boolean()
            .sync_create()
            .build();
        layout.append(&right);
        self.body.append(&layout);
        self.input.replace(Some(search.clone()));
        let panel = Rc::new(Panel {
            ui: Rc::downgrade(self),
            search: search.clone(),
            filter: filter.clone(),
            list,
            scroll,
            heading,
            preview,
            details,
            indicator,
            remove: remove.clone(),
            copy: copy.clone(),
            paste: paste.clone(),
            confirm,
            cursor: 0.into(),
            items: Default::default(),
            visible: Default::default(),
            buttons: Default::default(),
            titles: Default::default(),
            token: 0.into(),
            loading: false.into(),
        });
        let weak = Rc::downgrade(&panel);
        for (button, cmd) in [
            (refresh, "refresh"),
            (copy, "copy"),
            (paste, "paste"),
            (remove, "remove"),
            (cancel, "cancel"),
            (yes, "yes"),
        ] {
            let w = weak.clone();
            button.connect_clicked(move |_| {
                if let Some(p) = w.upgrade() {
                    p.action(cmd)
                }
            });
        }
        let w = weak.clone();
        filter.connect_selected_notify(move |_| {
            if let Some(p) = w.upgrade() {
                p.filter_rows(None)
            }
        });
        let w = weak.clone();
        search.connect_changed(move |e| {
            e.set_icon_from_icon_name(
                g::EntryIconPosition::Secondary,
                (!e.text().is_empty()).then_some("takt-close-symbolic"),
            );
            if let Some(p) = w.upgrade() {
                p.filter_rows(None)
            }
        });
        search.connect_icon_release(|e, pos| {
            if pos == g::EntryIconPosition::Secondary {
                e.set_text("");
                e.grab_focus();
            }
        });
        search.grab_focus();
        panel.reload();
        self.clips.replace(Some(panel));
        let mut modified = stamp();
        glib::timeout_add_local(Duration::from_millis(800), move || {
            let Some(p) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let new = stamp();
            if new != modified && !p.confirm.is_visible() && !p.loading.get() {
                modified = new;
                p.reload()
            }
            glib::ControlFlow::Continue
        });
    }
}
fn stamp() -> Option<std::time::SystemTime> {
    fs::metadata(data("clipboard.db")).ok()?.modified().ok()
}
impl Panel {
    fn current(&self) -> Option<Clip> {
        let i = *self.visible.borrow().get(self.cursor.get())?;
        self.items.borrow().get(i).cloned()
    }
    fn reload(self: &Rc<Self>) {
        if self.loading.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        background(
            || {
                history("list", None).map(|bytes| {
                    String::from_utf8_lossy(&bytes)
                        .lines()
                        .filter_map(parse)
                        .take(150)
                        .collect::<Vec<_>>()
                })
            },
            move |items| {
                let Some(p) = weak.upgrade() else { return };
                p.loading.set(false);
                let keep = p.current().map(|x| x.id);
                let Some(items) = items else {
                    if let Some(u) = p.ui.upgrade() {
                        u.say(tr!(
                            "Не удалось прочитать историю. Проверьте cliphist и обновите список.",
                            "Could not read history. Check cliphist and refresh the list."
                        ))
                    }
                    return;
                };
                p.items.replace(items);
                p.filter_rows(keep);
            },
        )
    }
    fn filter_rows(self: &Rc<Self>, keep: Option<u64>) {
        self.confirm.set_visible(false);
        let query = self.search.text().trim().to_lowercase().replace('ё', "е");
        let alt = swap(&query);
        let kind = self.filter.selected();
        let all = self.items.borrow();
        let mut ids = vec![];
        let mut selected = 0;
        self.buttons.borrow_mut().clear();
        self.titles.borrow_mut().clear();
        clear(&self.list);
        for (i, x) in all.iter().enumerate() {
            if kind != 0 && x.kind as u32 + 1 != kind {
                continue;
            }
            if !x.index.contains(&query) && !x.index.contains(&alt) {
                continue;
            }
            if Some(x.id) == keep {
                selected = ids.len()
            }
            let idx = ids.len();
            ids.push(i);
            let weak = Rc::downgrade(self);
            let button = btn("", "clip-row", move || {
                if let Some(p) = weak.upgrade() {
                    p.select(idx)
                }
            });
            button.set_focusable(false);
            let row = line(12);
            if let Some(col) = color(&x.title) {
                row.append(&swatch(col, true))
            } else {
                row.append(&icons::tile(x.kind.symbol(), 20))
            }
            let body = col(2);
            body.set_hexpand(true);
            let title = label(&x.title, "clip-label");
            title.set_max_width_chars(22);
            title.set_ellipsize(g::pango::EllipsizeMode::End);
            self.titles.borrow_mut().push(title.clone());
            body.append(&title);
            body.append(&label(x.kind.caption(), "clip-kind"));
            row.append(&body);
            button.set_child(Some(&row));
            button.update_property(&[g::accessible::Property::Label(&format!(
                "{}, {}",
                x.kind.caption(),
                x.title
            ))]);
            let dbl = g::GestureClick::new();
            let weak = Rc::downgrade(self);
            dbl.connect_pressed(move |_, n, _, _| {
                if n == 2
                    && let Some(p) = weak.upgrade()
                {
                    p.select(idx);
                    p.action("paste")
                }
            });
            button.add_controller(dbl);
            self.list.append(&button);
            self.buttons.borrow_mut().push(button);
        }
        self.indicator.set_text(&if ids.len() == all.len() {
            format!("{} / 150", all.len())
        } else {
            tr_format!("{} из {}", "{} of {}", ids.len(), all.len())
        });
        let empty = ids.is_empty();
        self.visible.replace(ids);
        if empty {
            let no = col(6);
            no.add_css_class("no-results");
            no.append(&label(
                if all.is_empty() {
                    tr!("Пока нет записей", "No items yet")
                } else {
                    tr!("Совпадений нет", "No matches")
                },
                "title",
            ));
            no.append(&wrap(
                if all.is_empty() {
                    tr!(
                        "Здесь появятся следующие копирования.",
                        "Items you copy will appear here."
                    )
                } else {
                    tr!(
                        "Смените тип или измените запрос.",
                        "Try another type or search term."
                    )
                },
                "muted",
                27,
            ));
            self.list.append(&no)
        }
        drop(all);
        self.scroll.vadjustment().set_value(0.);
        self.select(selected);
        if selected > 0 {
            let weak = Rc::downgrade(self);
            after(35, move || {
                if let Some(p) = weak.upgrade() {
                    p.follow()
                }
            })
        }
    }
    fn follow(&self) {
        if let Some(row) = self.buttons.borrow().get(self.cursor.get())
            && let Some(r) = row.compute_bounds(&self.list)
        {
            self.scroll
                .vadjustment()
                .clamp_page(r.y() as f64, (r.y() + r.height()) as f64)
        }
    }
    fn select(self: &Rc<Self>, n: usize) {
        self.cursor.set(n);
        self.confirm.set_visible(false);
        for (i, b) in self.buttons.borrow().iter().enumerate() {
            if i == n {
                b.add_css_class("chosen")
            } else {
                b.remove_css_class("chosen")
            }
            b.update_state(&[g::accessible::State::Selected(Some(i == n))])
        }
        self.follow();
        let ticket = self.token.get() + 1;
        self.token.set(ticket);
        clear(&self.preview);
        self.details.set_text("");
        let selected = self.current();
        for b in [&self.remove, &self.copy, &self.paste] {
            b.set_visible(selected.is_some())
        }
        let Some(item) = selected else {
            self.heading.set_text("");
            return;
        };
        self.heading.set_text(item.kind.caption());
        let weak = Rc::downgrade(self);
        after(46, move || {
            if !weak.upgrade().is_some_and(|p| p.token.get() == ticket) {
                return;
            }
            background(
                move || history("decode", Some(item.id)),
                move |value| {
                    if let Some(p) = weak.upgrade()
                        && p.token.get() == ticket
                    {
                        p.render(value)
                    }
                },
            )
        });
    }
    fn render(&self, bytes: Option<Vec<u8>>) {
        clear(&self.preview);
        let Some(bytes) = bytes else {
            self.preview.append(&label(
                tr!("Запись уже недоступна", "This item is no longer available"),
                "muted",
            ));
            return;
        };
        if let Ok(text) = std::str::from_utf8(&bytes)
            && !text.contains('\0')
        {
            self.details
                .set_text(&format!("{}   ·   {}", count(text), size(bytes.len())));
            if self.current().is_some_and(|item| item.kind == Kind::Text)
                && let Some(first) = text.lines().map(str::trim).find(|x| !x.is_empty())
                && let Some(title) = self.titles.borrow().get(self.cursor.get())
            {
                title.set_text(&first.chars().take(180).collect::<String>());
            }
            if let Some(tone) = color(text) {
                self.preview.append(&swatch(tone, false));
                let v = label(text.trim(), "clip-hex");
                v.set_selectable(true);
                self.preview.append(&v);
                let rgb = format!(
                    "RGB   {}   {}   {}",
                    (tone.red() * 255.).round(),
                    (tone.green() * 255.).round(),
                    (tone.blue() * 255.).round()
                );
                let v = label(&rgb, "clip-detail");
                v.set_selectable(true);
                self.preview.append(&v);
            } else {
                let content = col(7);
                let value: String = text.chars().take(24000).collect();
                let display = wrap(&value, "clip-content", 43);
                display.set_selectable(true);
                display.set_hexpand(true);
                content.append(&display);
                if value.len() < text.len() {
                    content.append(&wrap(
                        tr!(
                            "В предпросмотре показано начало. Скопируется вся запись.",
                            "Preview shows the beginning. Copying includes the entire item."
                        ),
                        "muted",
                        38,
                    ))
                }
                let scroll = scroller(&content, 184);
                scroll.set_vexpand(true);
                self.preview.append(&scroll)
            }
        } else if let Some((pic, dims)) = picture(&bytes) {
            // Don't let a source bitmap's intrinsic size grow the layer surface.
            let bounds = g::Overlay::new();
            let spacer = col(0);
            spacer.set_vexpand(true);
            spacer.set_hexpand(true);
            bounds.set_child(Some(&spacer));
            bounds.add_overlay(&pic);
            bounds.set_measure_overlay(&pic, false);
            bounds.set_vexpand(true);
            self.preview.append(&bounds);
            self.details
                .set_text(&format!("{dims}   ·   {}", size(bytes.len())))
        } else {
            self.details.set_text(&size(bytes.len()));
            self.preview.append(&wrap(
                tr!(
                    "Для этого формата предпросмотр недоступен.",
                    "No preview available for this format."
                ),
                "muted",
                36,
            ))
        }
    }
    fn action(self: &Rc<Self>, cmd: &str) {
        let Some(ui) = self.ui.upgrade() else { return };
        if cmd == "refresh" {
            self.reload();
            return;
        }
        let Some(row) = self.current() else { return };
        match cmd {
            "cancel" | "remove" => {
                self.confirm.set_visible(cmd == "remove");
                self.search.grab_focus();
            }
            "yes" => {
                self.confirm.set_visible(false);
                if history("delete", Some(row.id)).is_none() {
                    ui.say(tr!(
                        "Не удалось удалить запись",
                        "Could not delete the item"
                    ));
                    return;
                }
                self.reload()
            }
            _ => {
                let Some(input) = history("decode", Some(row.id)) else {
                    ui.say(tr!(
                        "Запись уже недоступна",
                        "This item is no longer available"
                    ));
                    self.reload();
                    return;
                };
                let mut args = Vec::new();
                if cmd == "plain" {
                    if std::str::from_utf8(&input).is_err() || input.contains(&0) {
                        ui.say(tr!(
                            "В этой записи нет обычного текста",
                            "This item contains no plain text"
                        ));
                        return;
                    }
                    args.extend(["--type", "text/plain;charset=utf-8"]);
                } else if row.kind == Kind::File {
                    args.extend(["--type", "text/uri-list"])
                }
                if run(
                    "timeout",
                    &[&["5", "wl-copy"][..], &args].concat(),
                    Some(&input),
                )
                .is_none()
                {
                    ui.say(tr!(
                        "Не удалось поместить запись в буфер",
                        "Could not copy the item to the clipboard"
                    ));
                    return;
                }
                ui.close();
                if cmd != "copy" && gtk4_layer_shell::is_supported() {
                    let _ = Command::new(crate::platform::asset("wtype"))
                        .args(["-s", "150", "-M", "ctrl", "v", "-m", "ctrl"])
                        .spawn();
                }
            }
        }
    }
    pub fn keypress(self: &Rc<Self>, key: gdk::Key, c: &str, ctrl: bool, shift: bool) -> bool {
        use gdk::Key as K;
        if self.confirm.is_visible() {
            return match key {
                K::Return | K::KP_Enter => {
                    self.action("yes");
                    true
                }
                K::Escape => {
                    self.action("cancel");
                    true
                }
                _ => false,
            };
        }
        if self.filter.has_focus() {
            return false;
        }
        if ctrl && c == "r" {
            self.reload();
            return true;
        }
        if ctrl && c == "f" {
            self.search.grab_focus();
            self.search.select_region(0, -1);
            return true;
        }
        if key == K::Escape && !self.search.text().is_empty() {
            self.search.set_text("");
            return true;
        }
        if key == K::BackSpace && !ctrl && self.search.text().is_empty() {
            if let Some(ui) = self.ui.upgrade() {
                ui.back()
            }
            return true;
        }
        let n = self.visible.borrow().len();
        if n == 0 {
            return false;
        }
        if ctrl && shift && key == K::BackSpace {
            self.action("remove");
            return true;
        }
        let i = self.cursor.get();
        match key {
            K::Down => self.select((i + 1) % n),
            K::Up => self.select((i + n - 1) % n),
            K::Page_Down => self.select((i + 6).min(n - 1)),
            K::Page_Up => self.select(i.saturating_sub(6)),
            K::Return | K::KP_Enter => self.action(if ctrl {
                "copy"
            } else if shift {
                "plain"
            } else {
                "paste"
            }),
            _ => return false,
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_types() {
        for (s, k) in [
            ("file:///tmp/check.md", Kind::File),
            ("https://example.org/test", Kind::Link),
            ("План недели", Kind::Text),
            ("[[ binary data 291 KiB png 1656x1324 ]]", Kind::Image),
            ("[[ binary data 222 B ]]", Kind::Binary),
        ] {
            assert_eq!(parse(&format!("4\t{s}")).unwrap().kind, k)
        }
        assert!(parse("no id").is_none());
        assert!(parse("hello\tbad").is_none());
    }
    #[test]
    fn russian_metrics() {
        assert_eq!(
            count("Тест\n№ 2"),
            tr!(
                "8 зн.   ·   3 сл.   ·   2 стр.",
                "8 chars   ·   3 words   ·   2 lines"
            )
        )
    }
}
