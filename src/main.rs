#[macro_use]
mod i18n;
mod ai;
mod calendar;
mod chrome;
mod clipboard;
mod commands;
mod conversation;
mod data;
mod fonts;
mod icons;
mod launcher;
mod panels;
mod platform;
mod pocket;
mod preferences;
mod salute;
mod scratch;
mod summary;
mod symbols;
mod theme;
mod tools;
mod translator;
use chrono::{Datelike, Days, Local, Months, NaiveDate};
use data::*;
use gtk::{
    self as g, Align,
    Orientation::{Horizontal as H, Vertical as V},
    gdk, gio, glib,
    prelude::*,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::{
    cell::{Cell, RefCell},
    fs,
    process::Command,
    rc::Rc,
    time::Duration,
};
const APP_ID: &str = "org.okolitsa.Takt";
type App = Rc<Ui>;
struct Ui {
    win: g::ApplicationWindow,
    panel: g::Box,
    body: g::Box,
    head: g::Label,
    status: g::Label,
    footer: g::Label,
    back: g::Button,
    menu: g::MenuButton,
    settings_search: glib::WeakRef<g::Entry>,
    settings_save: glib::WeakRef<g::Button>,
    config: RefCell<Config>,
    page: RefCell<String>,
    stack: RefCell<Vec<String>>,
    ticket: Cell<usize>,
    rows: RefCell<Vec<Item>>,
    buttons: RefCell<Vec<g::Button>>,
    cursor: Cell<usize>,
    symbols: RefCell<Option<Rc<symbols::Panel>>>,
    translator: RefCell<Option<Rc<translator::Panel>>>,
    input: RefCell<Option<g::Entry>>,
    results: g::Box,
    scroll: g::ScrolledWindow,
    base: RefCell<Vec<Item>>,
    date: Cell<NaiveDate>,
    chat: RefCell<ai::Chat>,
    request: RefCell<Option<std::sync::Arc<std::sync::atomic::AtomicBool>>>,
    draft: RefCell<String>,
    translate_draft: RefCell<String>,
    composer: RefCell<Option<g::TextView>>,
    history_panel: RefCell<Option<g::MenuButton>>,
    day_count: Cell<u32>,
    clips: RefCell<Option<Rc<clipboard::Panel>>>,
    scratch: RefCell<Option<Rc<scratch::Pad>>>,
}
fn line(space: i32) -> g::Box {
    g::Box::new(H, space)
}
fn col(space: i32) -> g::Box {
    g::Box::new(V, space)
}
fn label(s: &str, class: &str) -> g::Label {
    let l = g::Label::new(Some(s));
    if !class.is_empty() {
        l.add_css_class(class)
    }
    l.set_xalign(0.);
    l
}
fn wrap(s: &str, class: &str, width: i32) -> g::Label {
    let l = label(s, class);
    l.set_wrap(true);
    l.set_wrap_mode(g::pango::WrapMode::WordChar);
    l.set_max_width_chars(width);
    l
}
fn btn(s: &str, class: &str, f: impl Fn() + 'static) -> g::Button {
    let b = g::Button::with_label(s);
    if !class.is_empty() {
        b.add_css_class(class)
    }
    b.set_cursor_from_name(Some("pointer"));
    b.connect_clicked(move |_| f());
    b
}
fn clear(b: &g::Box) {
    while let Some(x) = b.first_child() {
        b.remove(&x)
    }
}
fn app_icon() -> g::Image {
    // Keep the name on GtkImage so GTK can re-resolve it on theme changes.
    let theme = g::IconTheme::for_display(&gdk::Display::default().unwrap());
    if theme.has_icon(APP_ID) {
        let image = g::Image::from_icon_name(APP_ID);
        image.set_pixel_size(24);
        return image;
    }
    // A portable bundle may be running before its hicolor fallback is installed.
    let local = std::env::current_exe()
        .ok()
        .map(|p| p.with_file_name("takt.svg"));
    let file = local
        .filter(|p| p.is_file())
        .unwrap_or_else(|| crate::platform::asset("takt.svg"));
    icon(&file.to_string_lossy(), 24)
}
fn icon(s: &str, size: i32) -> g::Image {
    let img = if let Ok(i) = gio::Icon::for_string(s) {
        g::Image::from_gicon(&i)
    } else {
        g::Image::from_icon_name(s)
    };
    img.set_pixel_size(size);
    img
}
fn scroller(w: &impl IsA<g::Widget>, height: i32) -> g::ScrolledWindow {
    g::ScrolledWindow::builder()
        .hscrollbar_policy(g::PolicyType::Never)
        .min_content_height(height)
        .max_content_height(height)
        .child(w)
        .build()
}
fn entry(p: &str, val: &str) -> g::Entry {
    g::Entry::builder()
        .placeholder_text(p)
        .text(val)
        .hexpand(true)
        .build()
}
fn after(ms: u64, f: impl FnOnce() + 'static) {
    glib::timeout_add_local_once(Duration::from_millis(ms), f);
}
fn background<T: Send + 'static>(
    job: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(job());
    });
    let mut done = Some(done);
    glib::timeout_add_local(Duration::from_millis(30), move || match rx.try_recv() {
        Ok(v) => {
            done.take().unwrap()(v);
            glib::ControlFlow::Break
        }
        Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        _ => glib::ControlFlow::Break,
    });
}
fn key(code: u32) -> String {
    [
        (24, "qwertyuiop[]"),
        (38, "asdfghjkl;'"),
        (52, "zxcvbnm,./"),
        (10, "1234567890-="),
    ]
    .into_iter()
    .find_map(|(a, s)| code.checked_sub(a).and_then(|i| s.chars().nth(i as usize)))
    .map(|c| c.to_string())
    .unwrap_or_default()
}
impl Ui {
    fn start(app: &g::Application) -> App {
        let win = g::ApplicationWindow::builder()
            .application(app)
            .title(tr!("Такт", "Takt"))
            .decorated(false)
            .build();
        if gtk4_layer_shell::is_supported() {
            win.init_layer_shell();
            win.set_layer(Layer::Overlay);
            win.set_namespace(Some("takt"));
            win.set_keyboard_mode(KeyboardMode::Exclusive);
            win.set_exclusive_zone(-1);
            for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
                win.set_anchor(edge, true)
            }
        } else {
            // Niri can withhold layer shell from security-context clients.
            // Use an ordinary, content-sized window and keep keyboard focus local.
            win.set_resizable(false);
            win.add_css_class("windowed");
        }
        win.add_css_class("takt");
        let panel = col(0);
        panel.add_css_class("panel");
        panel.set_halign(Align::Center);
        panel.set_valign(Align::Center);
        let head = label(tr!("Т А К Т", "T A K T"), "brand");
        head.set_hexpand(true);
        let header = line(8);
        header.add_css_class("head");
        let logo = app_icon();
        header.append(&logo);
        header.append(&head);
        let back = g::Button::new();
        back.add_css_class("hint");
        header.append(&back);
        panel.append(&header);
        let body = col(0);
        panel.append(&body);
        let status = wrap("", "notice", 72);
        status.set_visible(false);
        panel.append(&status);
        let bottom = line(12);
        bottom.add_css_class("footer");
        let footer = wrap("", "hint", 60);
        footer.set_hexpand(true);
        bottom.append(&footer);
        let menu = g::MenuButton::builder()
            .icon_name("takt-settings-symbolic")
            .has_frame(false)
            .build();
        menu.add_css_class("flat");
        menu.add_css_class("gold");
        bottom.append(&menu);
        panel.append(&bottom);
        win.set_child(Some(&panel));
        let results = col(0);
        let scroll = scroller(&results, 384);
        let mut cfg: Config = read(&cfg("config.json"));
        if platform::sandbox() {
            cfg.clipboard = platform::service_active("clipboard");
            cfg.widget = platform::service_active("widget");
        }
        let chat = ai::Chat::new(&cfg);
        let u = Rc::new(Self {
            win,
            panel,
            head,
            body,
            back,
            status,
            menu,
            settings_search: Default::default(),
            settings_save: Default::default(),
            footer,
            scroll,
            results,
            config: cfg.into(),
            page: Default::default(),
            ticket: Cell::new(0),
            stack: Default::default(),
            rows: Default::default(),
            buttons: Default::default(),
            cursor: 0.into(),
            symbols: Default::default(),
            translator: Default::default(),
            input: Default::default(),
            base: Default::default(),
            date: Local::now().date_naive().into(),
            chat: chat.into(),
            request: Default::default(),
            draft: Default::default(),
            translate_draft: Default::default(),
            composer: Default::default(),
            history_panel: Default::default(),
            day_count: 1.into(),
            clips: Default::default(),
            scratch: Default::default(),
        });
        u.refresh_language();
        let x = u.clone();
        u.back.connect_clicked(move |_| {
            if x.here() == "home" {
                x.go("search")
            } else {
                x.back()
            }
        });
        let click = g::GestureClick::new();
        let x = u.clone();
        click.connect_pressed(move |_, _, a, b| {
            if x.panel
                .compute_bounds(&x.win)
                .is_some_and(|r| !r.contains_point(&g::graphene::Point::new(a as f32, b as f32)))
            {
                x.close()
            }
        });
        u.win.add_controller(click);
        let kc = g::EventControllerKey::new();
        kc.set_propagation_phase(g::PropagationPhase::Capture);
        let x = u.clone();
        kc.connect_key_pressed(move |_, k, c, m| x.keypress(k, c, m).into());
        u.win.add_controller(kc);
        u
    }
    fn refresh_language(self: &App) {
        let u = self;
        u.win.set_title(Some(tr!("Такт", "Takt")));
        u.menu
            .set_tooltip_text(Some(tr!("Действия · Ctrl K", "Actions · Ctrl K")));
        let pop = g::Popover::new();
        let boxx = col(2);
        for (s, a) in [
            (tr!("Поиск", "Search"), "search"),
            (tr!("Команды", "Commands"), "commands"),
            (tr!("Расписание", "Schedule"), "calendar"),
            (tr!("Беседа", "Chat"), "chat"),
            (tr!("Новая беседа", "New chat"), "new"),
            (tr!("Беседа без истории", "Private chat"), "private"),
            (tr!("Символы", "Symbols"), "emoji"),
            (tr!("Переводчик", "Translator"), "translate"),
            (tr!("Буфер", "Clipboard"), "clipboard"),
            (tr!("Карман", "Pocket"), "pocket"),
            (tr!("Черновик", "Scratchpad"), "notes"),
            (tr!("Инструменты", "Tools"), "more"),
            (tr!("Настройки", "Settings"), "settings"),
        ] {
            if !launcher::available(a) {
                continue;
            }
            let x = u.clone();
            let p = pop.downgrade();
            let action = btn("", "menu-action", move || {
                if let Some(p) = p.upgrade() {
                    p.popdown()
                }
                x.act(a)
            });
            let row = line(10);
            row.append(&icons::tile(launcher::action_icon(a), 20));
            let title = label(s, "");
            title.set_hexpand(true);
            row.append(&title);
            if a == "commands" {
                row.append(&label(">", "hint"));
            } else if a == "settings" {
                row.append(&label("Ctrl ,", "hint"));
            }
            action.set_child(Some(&row));
            action.update_property(&[g::accessible::Property::Label(s)]);
            boxx.append(&action);
        }
        // On Wayland the popover may receive the shortcut on its own surface.
        let shortcuts = g::EventControllerKey::new();
        shortcuts.set_propagation_phase(g::PropagationPhase::Capture);
        let open = pop.downgrade();
        shortcuts.connect_key_pressed(move |_, k, code, mods| {
            if mods.contains(gdk::ModifierType::CONTROL_MASK)
                && (matches!(k, gdk::Key::k | gdk::Key::K) || key(code) == "k")
                && let Some(pop) = open.upgrade()
            {
                pop.popdown();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        pop.add_controller(shortcuts);
        pop.set_child(Some(&boxx));
        u.menu.set_popover(Some(&pop));
    }
    fn here(&self) -> String {
        self.page.borrow().clone()
    }
    fn say(&self, t: &str) {
        self.status.set_text(t);
        self.status.set_visible(!t.is_empty())
    }
    fn update(&self, f: impl FnOnce(&mut Config)) -> bool {
        let mut c = self.config.borrow().clone();
        f(&mut c);
        if c.store().is_err() {
            self.say(tr!(
                "Не удалось сохранить настройки",
                "Could not save settings"
            ));
            return false;
        }
        self.config.replace(c);
        true
    }
    fn close(&self) {
        if let Some(pad) = self.scratch.borrow().as_ref()
            && !pad.finish()
        {
            return;
        }
        self.cancel_request();
        self.win.close()
    }
    fn action(self: &App, n: &str, a: &str, class: &str) -> g::Button {
        let u = self.clone();
        let a = a.to_string();
        btn(n, class, move || u.act(&a))
    }
    fn back(self: &App) {
        let prev = self.stack.borrow_mut().pop();
        if let Some(p) = prev {
            self.show(&p)
        } else {
            self.close()
        }
    }
    fn go(self: &App, p: &str) {
        let old = self.here();
        if !old.is_empty() && p != old {
            self.stack.borrow_mut().push(old)
        }
        self.show(p)
    }
    fn next(&self) -> usize {
        let n = self.ticket.get() + 1;
        self.ticket.set(n);
        n
    }
    fn show(self: &App, p: &str) {
        if let Some(pad) = self.scratch.borrow().as_ref()
            && !pad.finish()
        {
            return;
        }
        self.scratch.take();
        self.clips.take();
        self.cancel_request();
        self.composer.take();
        self.history_panel.take();
        self.next();
        let p = if !launcher::available(p) {
            "settings"
        } else {
            p
        };
        let requested = p;
        let p = if matches!(p, "salute" | "widgets") {
            "settings"
        } else {
            p
        };
        self.page.replace(p.to_owned());
        self.rows.borrow_mut().clear();
        self.buttons.borrow_mut().clear();
        self.input.take();
        self.symbols.take();
        self.translator.take();
        self.cursor.set(0);
        clear(&self.body);
        clear(&self.results);
        self.say("");
        let (title, mut width) = chrome::page(p);
        if p == "clipboard" && !self.config.borrow().clipboard {
            width = 494;
        }
        let upper = matches!(p, "search" | "apps" | "files" | "windows");
        self.panel
            .set_valign(if upper { Align::Start } else { Align::Center });
        // Layer surfaces cover the output. A floating Flatpak window is already
        // positioned by the compositor and does not need a second top inset.
        self.panel
            .set_margin_top(if upper && !self.win.has_css_class("windowed") {
                (self.win.height().max(720) as f64 * 0.16) as i32
            } else {
                0
            });
        self.panel.set_size_request(
            width,
            match p {
                "calendar" => 534,
                "clipboard" if self.config.borrow().clipboard => 544,
                "notes" => 508,
                "chat" | "private" => 552,
                "settings" => 720,
                "emoji" => 556,
                "translate" => 435,
                _ => -1,
            },
        );
        let workspace = matches!(
            p,
            "calendar"
                | "chat"
                | "private"
                | "history"
                | "clipboard"
                | "notes"
                | "emoji"
                | "translate"
        );
        if workspace {
            self.panel.add_css_class("desk")
        } else {
            self.panel.remove_css_class("desk")
        }
        if chrome::is_launcher(p) || workspace {
            self.panel.add_css_class("launcher");
            self.head.set_text(title);
        } else {
            self.panel.remove_css_class("launcher");
            self.head
                .set_text(&tr_format!("ТАКТ  ·  {title}", "TAKT  ·  {title}"));
        }
        if upper {
            self.panel.add_css_class("finding")
        } else {
            self.panel.remove_css_class("finding")
        }
        if chrome::is_launcher(p) || workspace {
            chrome::key_hints(&self.footer, chrome::footer(p))
        } else {
            self.footer.set_text(chrome::footer(p))
        }
        let bare = matches!(
            p,
            "calendar"
                | "emoji"
                | "translate"
                | "chat"
                | "private"
                | "notes"
                | "clipboard"
                | "settings"
                | "search"
                | "apps"
                | "files"
        );
        self.head.parent().unwrap().set_visible(!bare);
        self.footer.parent().unwrap().set_visible(p != "settings");
        chrome::header_action(self, p);
        self.body.set_vexpand(true);
        self.body.set_spacing(
            if matches!(
                p,
                "home" | "more" | "layout" | "search" | "apps" | "windows" | "files"
            ) {
                0
            } else {
                8
            },
        );
        let inset = if matches!(
            p,
            "home" | "more" | "layout" | "search" | "apps" | "windows" | "files"
        ) {
            0
        } else {
            8
        };
        self.body.set_margin_start(inset);
        self.body.set_margin_end(inset);
        match p {
            "home" | "more" | "layout" => self.groups(p),
            "calendar" => self.calendar(),
            "settings" => self.settings(requested),
            "chat" | "private" => self.chat_panel(p),
            "emoji" => self.symbol_panel(),
            "translate" => self.translation_panel(),
            "notes" => self.notes(),
            "clipboard" => self.clipboard_panel(),
            "link" => self.link(None),
            "edit-link" => {}
            _ if p.starts_with("micro:") => self.micro_panel(),
            _ => self.search(p),
        }
        if platform::limited() && p == "home" {
            self.footer.set_text(tr!(
                "Flatpak · Ограниченный режим   Ctrl + ,",
                "Flatpak · Limited mode   Ctrl + ,"
            ));
        }
        if !chrome::is_launcher(p) && !workspace {
            self.footer
                .set_text(if p == "calendar" && self.config.borrow().hide {
                    tr!(
                        "Названия скрыты    H показать    esc закрыть",
                        "Titles hidden    H show    esc close"
                    )
                } else {
                    chrome::footer(p)
                });
        }
        if self.win.has_css_class("windowed") {
            // On a normal toplevel the scroll area's minimum height is just
            // one row. Request the natural height of the page instead.
            let (_, natural, _, _) = self.panel.measure(V, width);
            self.win.set_default_size(width, natural);
        }
    }
    fn keypress(self: &App, k: gdk::Key, code: u32, m: gdk::ModifierType) -> bool {
        use gdk::{Key as K, ModifierType as M};
        let ctrl = m.contains(M::CONTROL_MASK);
        let shift = m.contains(M::SHIFT_MASK);
        let ch = if ctrl
            && let Some(symbol) = k
                .to_unicode()
                .filter(|v| v.is_ascii_alphanumeric() || matches!(v, '=' | '-' | ','))
        {
            symbol.to_ascii_lowercase().to_string()
        } else {
            key(code)
        };
        let p = self.here();
        if k == K::Escape
            && let Some(h) = self.history_panel.borrow().as_ref()
            && h.is_active()
        {
            h.popdown();
            return true;
        }
        if k == K::Escape && self.menu.is_active() {
            self.menu.popdown();
            return true;
        }
        if !self.menu.is_active() {
            let symbols = self.symbols.borrow().clone();
            if let Some(panel) = symbols
                && panel.keypress(k, &ch, ctrl, shift, m.contains(M::ALT_MASK))
            {
                return true;
            }
            let translator = self.translator.borrow().clone();
            if let Some(panel) = translator
                && panel.keypress(k, &ch, ctrl, shift)
            {
                return true;
            }
            let clips = self.clips.borrow().clone();
            if let Some(panel) = clips
                && panel.keypress(k, &ch, ctrl, shift)
            {
                return true;
            }
            let pad = self.scratch.borrow().clone();
            if let Some(pad) = pad
                && pad.keypress(k, &ch, ctrl, shift)
            {
                return true;
            }
        }
        if p == "settings" && !self.menu.is_active() {
            if let Some(search) = self.settings_search.upgrade() {
                if ctrl && !shift && matches!(ch.as_str(), "f" | ",") {
                    search.grab_focus();
                    search.select_region(0, -1);
                    return true;
                }
                if k == K::Escape && !search.text().is_empty() {
                    search.set_text("");
                    search.grab_focus();
                    return true;
                }
            }
            if ctrl
                && !shift
                && ch == "s"
                && let Some(save) = self.settings_save.upgrade()
            {
                if save.is_sensitive() {
                    save.emit_clicked();
                }
                return true;
            }
        }
        if p == "search"
            && k == K::Escape
            && !self.menu.is_active()
            && let Some(e) = self.input.borrow().as_ref()
            && e.text().trim_start().starts_with('>')
        {
            e.set_text("");
            return true;
        }
        if k == K::Escape || ctrl && ch == "w" {
            self.close();
            return true;
        }
        if ctrl {
            match ch.as_str() {
                "," => {
                    self.go("settings");
                    return true;
                }
                "k" => {
                    if self.menu.is_active() {
                        self.menu.popdown()
                    } else {
                        self.menu.popup()
                    }
                    return true;
                }
                "s" if p == "chat" => {
                    if let Some(h) = self.history_panel.borrow().as_ref() {
                        if h.is_active() {
                            h.popdown()
                        } else {
                            h.popup()
                        }
                    }
                    return true;
                }
                "n" if matches!(p.as_str(), "chat" | "private") => {
                    self.act("new");
                    return true;
                }
                "d" if ["apps", "search"].contains(&p.as_str()) => {
                    self.pin();
                    return true;
                }
                _ => {}
            }
        }
        if ctrl && ch == "e" && matches!(p.as_str(), "links" | "history") {
            self.edit();
            return true;
        }
        if p == "calendar" {
            return self.cal_key(k, &ch, ctrl);
        }
        if p.starts_with("micro:")
            || [
                "chat",
                "translate",
                "emoji",
                "private",
                "notes",
                "clipboard",
                "settings",
                "link",
                "micro-run",
                "edit-link",
            ]
            .contains(&p.as_str())
        {
            return false;
        }
        let group = matches!(p.as_str(), "home" | "more" | "layout");
        let idx = self.cursor.get();
        let n = self.rows.borrow().len();

        if group && ctrl && k == K::BackSpace {
            self.stack.borrow_mut().clear();
            self.show("home");
            return true;
        }
        // Virtual keyboards can use unmapped hardware codes. Physical keys
        // always take precedence so RU/EN bindings keep their positions.
        let ch = if group && ch.is_empty() && !ctrl {
            k.to_unicode()
                .filter(|v| v.is_ascii_alphanumeric() || *v == '/')
                .map(|v| v.to_ascii_lowercase().to_string())
                .unwrap_or_default()
        } else {
            ch
        };
        if group && !ctrl && (k == K::greater || (shift && code == 60)) {
            self.command_prompt("");
            return true;
        }
        if group && !ctrl && !ch.is_empty() {
            if ch == "/" {
                self.go("search");
                return true;
            }
            let choice = self
                .rows
                .borrow()
                .iter()
                .find(|x| x.key.eq_ignore_ascii_case(&ch))
                .cloned();
            if let Some(x) = choice {
                self.act(&x.action)
            } else {
                self.win.error_bell()
            }
            return true;
        }
        if !ctrl
            && k == K::BackSpace
            && (group
                || self
                    .input
                    .borrow()
                    .as_ref()
                    .is_some_and(|e| e.text().is_empty()))
        {
            self.back();
            return true;
        }
        if n == 0 {
            return false;
        }
        if ctrl && shift && k == K::BackSpace {
            self.delete_selected();
            return true;
        }
        let step = 1;
        if k == K::Down
            && group
            && !self
                .buttons
                .borrow()
                .iter()
                .any(|b| b.has_css_class("active"))
        {
            self.select(0)
        } else if k == K::Down {
            if ctrl && p == "search" {
                let file = self
                    .rows
                    .borrow()
                    .iter()
                    .position(|x| x.action.starts_with("url:file:"));
                if let Some(i) = file {
                    self.select(i)
                }
            } else {
                self.select((idx + step) % n)
            }
        } else if k == K::Up {
            self.select((idx + n - step.min(n)) % n)
        } else if group && k == K::Left {
            self.back()
        } else if group && k == K::Right {
            let a = self.rows.borrow()[idx].action.clone();
            self.act(&a)
        } else if k == K::Return || k == K::KP_Enter {
            let x = self.rows.borrow()[idx].clone();
            self.act(&x.action)
        } else {
            return false;
        }
        true
    }
}
fn stylesheet() {
    theme::install()
}
fn main() -> glib::ExitCode {
    i18n::apply(read::<Config>(&cfg("config.json")).ui_language);
    let args: Vec<_> = std::env::args().collect();
    let p = args.get(1).map_or("home", String::as_str);
    if p == "focus" {
        return commands::focus_cli(&args[2..]);
    }
    if p == "check-actions" {
        commands::diagnostics();
        return 0.into();
    }
    if p == "--version" {
        println!("{} {}", tr!("Такт", "Takt"), env!("CARGO_PKG_VERSION"));
        return 0.into();
    }
    if p == "check-mode" {
        println!(
            "{}",
            if !platform::sandbox() {
                "native"
            } else if platform::host() {
                "integrated"
            } else {
                "limited"
            }
        );
        return 0.into();
    }
    if p == "check-desktop" {
        let mode = if platform::limited() {
            "limited"
        } else if platform::sandbox() {
            "integrated"
        } else {
            "native"
        };
        println!(
            "{} apps={} windows={} pins={}",
            mode,
            apps().len(),
            windows().len(),
            pins().len()
        );
        return 0.into();
    }
    if p == "check-theme" {
        return if theme::check() { 0.into() } else { 1.into() };
    }
    if p == "check-ai" {
        let c = if args.get(2).map(String::as_str) == Some("mock") {
            Config {
                remote: true,
                base: "http://127.0.0.1:17868/v1".into(),
                model: "mock".into(),
                ..Default::default()
            }
        } else {
            Config::default()
        };
        let result = ai::ask(
            &c,
            &ai::Chat::new(&c),
            tr!(
                "Сколько минут в двух часах? Ответь только числом.",
                "How many minutes are in two hours? Reply with a number only."
            ),
            None,
        );
        platform::stop_model();
        return match result {
            Ok(s) => {
                println!("{s}");
                0.into()
            }
            Err(e) => {
                eprintln!("{e}");
                1.into()
            }
        };
    }
    if p == "check-icons" {
        return if icons::check() { 0.into() } else { 1.into() };
    }
    fonts::register();
    match p {
        "pocket" => return pocket::run(),
        "widget" => return summary::run(),
        "confetti" => return salute::run(),
        _ => {}
    }
    if p == "check-fonts" {
        return if fonts::check() { 0.into() } else { 1.into() };
    }
    let app = g::Application::new(
        Some(platform::id()),
        gio::ApplicationFlags::HANDLES_COMMAND_LINE,
    );
    let ui: Rc<RefCell<Option<App>>> = Default::default();
    app.connect_command_line(move |app, line| {
        let args = line.arguments();
        let p = args.get(1).and_then(|x| x.to_str()).unwrap_or("home");
        if p == "close" {
            if let Some(u) = ui.borrow().as_ref() {
                u.close()
            }
            return 0.into();
        }
        let command = p == "commands";
        let argument = args.get(2).and_then(|v| v.to_str()).unwrap_or("");
        if !command && !launcher::allowed(p) {
            return 2.into();
        }
        if let Some(u) = ui.borrow().as_ref() {
            if command {
                u.command_prompt(argument);
            } else if p == "home" {
                if u.here() == "home" {
                    u.go("search")
                } else {
                    u.close()
                }
            } else {
                u.go(p)
            }
            return 0.into();
        }
        icons::install();
        stylesheet();
        let u = Ui::start(app);
        if command {
            u.command_prompt(argument);
        } else {
            u.show(p);
        }
        u.win.present();
        if command {
            ui.replace(Some(u));
            return 0.into();
        }
        if let (Some(v), Some(e)) = (
            args.get(2).and_then(|x| x.to_str()),
            u.composer.borrow().as_ref(),
        ) {
            e.buffer().set_text(v);
        }
        if let (Some(v), Some(e)) = (
            args.get(2).and_then(|x| x.to_str()),
            u.input.borrow().as_ref(),
        ) {
            e.set_text(v);
            e.set_position(-1)
        }
        ui.replace(Some(u));
        0.into()
    });
    let result = app.run();
    platform::stop_model();
    result
}
