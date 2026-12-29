//! A separate, non-modal drop surface. The launcher stays usable while it is open.
use super::*;
mod transfer;
use transfer::{Payload, Shelf};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Prompt {
    Clear,
    Close,
}

struct Pocket {
    win: g::ApplicationWindow,
    panel: g::Box,
    body: g::Box,
    count: g::Label,
    empty: g::Box,
    list: g::ListBox,
    scroll: g::ScrolledWindow,
    batch: g::Button,
    clear: g::Button,
    fold: g::Button,
    status: g::Label,
    confirm: g::Box,
    question: g::Label,
    yes: g::Button,
    hint: g::Label,
    shelf: RefCell<Shelf>,
    prompt: Cell<Option<Prompt>>,
    own_drag: Cell<bool>,
    side: Cell<bool>,
    serial: Cell<u64>,
}

fn describe(button: &g::Button, text: &str) {
    button.set_tooltip_text(Some(text));
    button.update_property(&[g::accessible::Property::Label(text)]);
}
fn action(name: &str, text: &str) -> g::Button {
    let b = g::Button::new();
    b.set_child(Some(&icon(name, 17)));
    b.add_css_class("pocket-action");
    b.set_cursor_from_name(Some("pointer"));
    describe(&b, text);
    b
}
fn bind(b: &g::Button, shelf: &Rc<Pocket>, f: impl Fn(&Rc<Pocket>) + 'static) {
    let weak = Rc::downgrade(shelf);
    b.connect_clicked(move |_| {
        if let Some(ui) = weak.upgrade() {
            f(&ui)
        }
    });
}
fn short(text: &str, class: &str) -> g::Label {
    let l = label(text, class);
    l.set_single_line_mode(true);
    l.set_ellipsize(g::pango::EllipsizeMode::Middle);
    l.set_max_width_chars(26);
    l.set_hexpand(true);
    l
}

impl Pocket {
    fn new(app: &g::Application) -> Rc<Self> {
        let win = g::ApplicationWindow::builder()
            .application(app)
            .title(tr!("Карман · Такт", "Pocket · Takt"))
            .resizable(false)
            .decorated(false)
            .build();
        let layer = gtk4_layer_shell::is_supported();
        if layer {
            win.init_layer_shell();
            win.set_namespace(Some("takt-pocket"));
            win.set_layer(Layer::Overlay);
            win.set_keyboard_mode(KeyboardMode::OnDemand);
            win.set_exclusive_zone(-1);
            win.set_anchor(Edge::Right, true);
            win.set_anchor(Edge::Top, true);
            LayerShell::set_margin(&win, Edge::Top, 48);
            for edge in [Edge::Left, Edge::Right] {
                LayerShell::set_margin(&win, edge, 18)
            }
        } else {
            win.add_css_class("windowed")
        }
        win.add_css_class("takt");
        let panel = col(0);
        panel.add_css_class("pocket");
        panel.set_size_request(388, -1);
        win.set_child(Some(&panel));
        let head = line(4);
        head.add_css_class("pocket-head");
        let brand = line(10);
        brand.append(&icons::tile("takt-pocket-symbolic", 22));
        brand.append(&label(tr!("Карман", "Pocket"), "pocket-title"));
        let count = label("", "pocket-count");
        brand.append(&count);
        brand.set_hexpand(true);
        if layer {
            head.append(&brand)
        } else {
            let handle = g::WindowHandle::new();
            handle.set_child(Some(&brand));
            handle.set_hexpand(true);
            head.append(&handle);
        }
        let choose = action(
            "takt-folder-symbolic",
            tr!("Выбрать файлы · Ctrl O", "Choose files · Ctrl O"),
        );
        let paste = action(
            "takt-clipboard-symbolic",
            tr!("Добавить из буфера · Ctrl V", "Add from clipboard · Ctrl V"),
        );
        let switch = action(
            "takt-switch-symbolic",
            tr!("Сменить сторону · Ctrl L", "Switch sides · Ctrl L"),
        );
        switch.set_visible(layer);
        let fold = action("takt-up-symbolic", tr!("Свернуть · Esc", "Collapse · Esc"));
        let close = action("takt-close-symbolic", tr!("Закрыть Карман", "Close Pocket"));
        for b in [&choose, &paste, &switch, &fold, &close] {
            head.append(b)
        }
        panel.append(&head);

        let body = col(0);
        let empty = col(7);
        empty.add_css_class("pocket-empty");
        let mark = icon("takt-pocket-symbolic", 38);
        mark.add_css_class("gold");
        empty.append(&mark);
        for (title, class) in [
            (
                tr!("Перетащите сюда файлы или текст", "Drop files or text here"),
                "pocket-title",
            ),
            (
                tr!(
                    "Или вставьте из буфера через Ctrl + V",
                    "Or paste from the clipboard with Ctrl + V"
                ),
                "muted",
            ),
        ] {
            let title = label(title, class);
            title.set_xalign(0.5);
            empty.append(&title);
        }
        body.append(&empty);
        let list = g::ListBox::new();
        list.set_selection_mode(g::SelectionMode::Multiple);
        list.set_activate_on_single_click(false);
        list.add_css_class("pocket-list");
        let scroll = g::ScrolledWindow::builder()
            .hscrollbar_policy(g::PolicyType::Never)
            .vscrollbar_policy(g::PolicyType::Automatic)
            .propagate_natural_height(true)
            .max_content_height(316)
            .child(&list)
            .build();
        body.append(&scroll);
        let status = label("", "pocket-status");
        status.set_visible(false);
        status.set_wrap(true);
        status.set_max_width_chars(41);
        status.set_selectable(true);
        body.append(&status);
        let controls = line(6);
        controls.add_css_class("pocket-bottom");
        let batch = g::Button::new();
        batch.add_css_class("pocket-batch");
        batch.set_cursor_from_name(Some("grab"));
        batch.set_hexpand(true);
        describe(
            &batch,
            tr!(
                "Перетащите набор или нажмите, чтобы скопировать",
                "Drag the group or click to copy"
            ),
        );
        let clear = action(
            "takt-trash-symbolic",
            tr!(
                "Очистить Карман · Ctrl Delete",
                "Clear Pocket · Ctrl Delete"
            ),
        );
        controls.append(&batch);
        controls.append(&clear);
        let hint = label("", "pocket-hint");
        hint.set_xalign(0.5);
        body.append(&controls);
        body.append(&hint);
        panel.append(&body);
        let confirm = col(10);
        confirm.add_css_class("pocket-confirm");
        let question = wrap("", "pocket-title", 36);
        confirm.append(&question);
        confirm.append(&wrap(
            tr!(
                "Исходные файлы останутся на месте.",
                "Original files will stay where they are."
            ),
            "muted",
            41,
        ));
        let buttons = line(8);
        buttons.set_halign(Align::End);
        let no = g::Button::with_label(tr!("Отмена", "Cancel"));
        let yes = g::Button::new();
        yes.add_css_class("pocket-confirm-action");
        buttons.append(&no);
        buttons.append(&yes);
        confirm.append(&buttons);
        confirm.set_visible(false);
        panel.append(&confirm);
        let ui = Rc::new(Self {
            win,
            panel,
            body,
            count,
            empty,
            list,
            scroll,
            batch,
            clear,
            fold,
            status,
            confirm,
            question,
            yes,
            hint,
            shelf: Default::default(),
            prompt: Cell::new(None),
            own_drag: Cell::new(false),
            side: Cell::new(false),
            serial: Cell::new(0),
        });
        bind(&choose, &ui, Self::choose);
        bind(&paste, &ui, Self::paste);
        bind(&switch, &ui, |u| u.switch());
        bind(&ui.fold, &ui, |u| u.expand(!u.body.is_visible()));
        bind(&close, &ui, |u| u.win.close());
        bind(&ui.clear, &ui, |u| u.ask(Some(Prompt::Clear)));
        bind(&ui.batch, &ui, |u| u.copy(None));
        bind(&no, &ui, |u| u.ask(None));
        bind(&ui.yes, &ui, |u| {
            let quit = u.prompt.get() == Some(Prompt::Close);
            u.list.unselect_all();
            if quit {
                u.win.destroy()
            } else {
                u.remove(&u.targets(None));
                u.ask(None);
            }
        });
        let weak = Rc::downgrade(&ui);
        ui.win.connect_close_request(move |_| {
            if let Some(u) = weak.upgrade()
                && !u.shelf.borrow().entries.is_empty()
            {
                u.ask(Some(Prompt::Close));
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        let weak = Rc::downgrade(&ui);
        ui.list.connect_selected_rows_changed(move |_| {
            if let Some(u) = weak.upgrade() {
                u.refresh()
            }
        });
        ui.drag(&ui.batch, None);
        ui.drop_target();
        ui.keyboard();
        ui.refresh();
        ui
    }

    fn switch(&self) {
        if !self.win.has_css_class("windowed") {
            let left = !self.side.get();
            self.side.set(left);
            self.win.set_anchor(Edge::Left, left);
            self.win.set_anchor(Edge::Right, !left);
        }
    }

    fn ask(&self, prompt: Option<Prompt>) {
        self.prompt.set(prompt);
        self.body.set_visible(prompt.is_none());
        self.confirm.set_visible(prompt.is_some());
        self.panel
            .first_child()
            .unwrap()
            .set_sensitive(prompt.is_none());
        if let Some(p) = prompt {
            let closing = p == Prompt::Close;
            self.question.set_text(if closing {
                tr!(
                    "Закрыть Карман и убрать всё?",
                    "Close Pocket and discard all items?"
                )
            } else {
                tr!(
                    "Убрать все объекты из Кармана?",
                    "Clear all items from Pocket?"
                )
            });
            self.yes.set_label(if closing {
                tr!("Закрыть", "Close")
            } else {
                tr!("Очистить", "Clear")
            });
            self.yes.prev_sibling().unwrap().grab_focus();
        } else {
            self.expand(true);
            self.fold.grab_focus();
        }
    }

    fn expand(&self, open: bool) {
        self.body.set_visible(open);
        self.fold.set_child(Some(&icon(
            if open {
                "takt-up-symbolic"
            } else {
                "takt-down-symbolic"
            },
            17,
        )));
        describe(
            &self.fold,
            if open {
                tr!("Свернуть · Esc", "Collapse · Esc")
            } else {
                tr!("Развернуть", "Expand")
            },
        );
    }

    fn tell(self: &Rc<Self>, message: &str) {
        self.status.set_text(message);
        self.status.set_visible(true);
        let serial = self.serial.get().wrapping_add(1);
        self.serial.set(serial);
        let weak = Rc::downgrade(self);
        after(3200, move || {
            if let Some(u) = weak.upgrade()
                && u.serial.get() == serial
            {
                u.status.set_visible(false)
            }
        });
    }

    fn selected(&self) -> Vec<u64> {
        let s = self.shelf.borrow();
        let mut ids: Vec<u64> = self
            .list
            .selected_rows()
            .into_iter()
            .filter_map(|r| s.entries.get(r.index() as usize).map(|(id, _)| *id))
            .collect();
        ids.sort_unstable();
        ids
    }

    fn targets(&self, one: Option<u64>) -> Vec<u64> {
        let selected = self.selected();
        if let Some(id) = one
            && !selected.contains(&id)
        {
            return vec![id];
        }
        if !selected.is_empty() {
            return selected;
        }
        self.shelf
            .borrow()
            .entries
            .iter()
            .map(|(id, _)| *id)
            .collect()
    }

    fn refresh(&self) {
        let n = self.shelf.borrow().entries.len();
        let selected = self.selected().len();
        self.count.set_text(&format!("{n:02}"));
        self.scroll.set_visible(n != 0);
        self.empty.set_visible(n == 0);
        self.batch.parent().unwrap().set_visible(n != 0);
        self.hint.set_visible(n != 0);
        self.batch.set_label(&if selected > 0 {
            tr_format!(
                "Перетащить выбранное · {selected}",
                "Drag selection · {selected}"
            )
        } else {
            tr_format!("Перетащить всё · {n}", "Drag all · {n}")
        });
        self.hint.set_text(tr!(
            "Ctrl V  Вставить   Ctrl C  Копировать   Del  Убрать",
            "Ctrl V  Paste   Ctrl C  Copy   Del  Remove"
        ));
    }

    fn add(self: &Rc<Self>, payloads: Vec<Payload>) -> bool {
        if self.prompt.get().is_some() {
            return false;
        }
        self.expand(true);
        let result = self.shelf.borrow_mut().add(payloads);
        match result {
            Err(msg) => {
                self.tell(msg);
                false
            }
            Ok(0) => {
                self.tell(tr!("Уже в Кармане", "Already in Pocket"));
                true
            }
            Ok(added) => {
                self.status.set_visible(false);
                self.list.unselect_all();
                let new_items = {
                    let shelf = self.shelf.borrow();
                    shelf.entries[shelf.entries.len() - added..].to_vec()
                };
                for (id, v) in new_items {
                    self.list.append(&self.row(id, &v))
                }
                self.refresh();
                let scroll = self.scroll.clone();
                after(45, move || {
                    let a = scroll.vadjustment();
                    a.set_value(a.upper() - a.page_size());
                });
                true
            }
        }
    }

    fn remove(&self, ids: &[u64]) {
        let positions: Vec<_> = self
            .shelf
            .borrow()
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, (id, _))| ids.contains(id).then_some(i))
            .collect();
        self.list.unselect_all();
        for &i in positions.iter().rev() {
            if let Some(r) = self.list.row_at_index(i as i32) {
                self.list.remove(&r);
            }
        }
        self.shelf.borrow_mut().remove(ids);
        self.status.set_visible(false);
        self.refresh();
        let n = self.shelf.borrow().entries.len();
        if let Some(&i) = positions.first()
            && n > 0
            && let Some(row) = self.list.row_at_index(i.min(n - 1) as i32)
        {
            self.list.select_row(Some(&row));
            row.grab_focus();
        }
    }

    fn row(self: &Rc<Self>, id: u64, value: &Payload) -> g::ListBoxRow {
        let row = g::ListBoxRow::builder()
            .activatable(false)
            .selectable(true)
            .build();
        let line = line(8);
        let card = super::line(11);
        card.set_hexpand(true);
        card.set_cursor_from_name(Some("grab"));
        card.append(&preview(value));
        let captions = col(2);
        captions.set_hexpand(true);
        let name = value.preview();
        let detail = value.detail();
        if let Payload::File(file) = value {
            card.set_tooltip_text(Some(&file.parse_name()));
        }
        let title = short(&name, "pocket-name");
        if !matches!(value, Payload::File(_)) {
            title.set_ellipsize(g::pango::EllipsizeMode::End);
        }
        captions.append(&title);
        captions.append(&short(&detail, "pocket-detail"));
        row.update_property(&[g::accessible::Property::Label(&format!("{name}, {detail}"))]);
        card.append(&captions);
        line.append(&card);
        self.drag(&card, Some(id));
        let copy = action("takt-copy-symbolic", tr!("Скопировать", "Copy"));
        let remove = action(
            "takt-close-symbolic",
            tr!("Убрать из Кармана", "Remove from Pocket"),
        );
        bind(&copy, self, move |u| u.copy(Some(id)));
        bind(&remove, self, move |u| u.remove(&[id]));
        line.append(&copy);
        line.append(&remove);
        row.set_child(Some(&line));
        row
    }

    fn drag(self: &Rc<Self>, widget: &impl IsA<g::Widget>, one: Option<u64>) {
        let source = g::DragSource::new();
        source.set_actions(gdk::DragAction::COPY);
        let weak = Rc::downgrade(self);
        source.connect_prepare(move |_, _, _| {
            let ui = weak.upgrade()?;
            let ids = ui.targets(one);
            let result = ui.shelf.borrow_mut().provider(&ids, true);
            match result {
                Ok(provider) => Some(provider),
                Err(e) => {
                    ui.tell(e);
                    None
                }
            }
        });
        let weak = Rc::downgrade(self);
        source.connect_drag_begin(move |_, drag| {
            if let Some(u) = weak.upgrade() {
                u.own_drag.set(true);
                let view = g::DragIcon::for_drag(drag);
                let content = line(8);
                content.add_css_class("pocket-drag");
                content.append(&icon("takt-pocket-symbolic", 18));
                content.append(&label(
                    &tr_format!("Карман · {}", "Pocket · {}", u.targets(one).len()),
                    "",
                ));
                view.set_child(Some(&content));
            }
        });
        let weak = Rc::downgrade(self);
        source.connect_drag_end(move |_, _, _| {
            if let Some(u) = weak.upgrade() {
                u.own_drag.set(false)
            }
        });
        widget.add_controller(source);
    }

    fn drop_target(self: &Rc<Self>) {
        let drop = g::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        drop.set_types(&transfer::types());
        let weak = Rc::downgrade(self);
        drop.connect_enter(move |_, _, _| {
            let Some(u) = weak.upgrade() else {
                return gdk::DragAction::empty();
            };
            if u.own_drag.get() || u.prompt.get().is_some() {
                return gdk::DragAction::empty();
            }
            u.panel.add_css_class("receiving");
            gdk::DragAction::COPY
        });
        let weak = Rc::downgrade(self);
        drop.connect_leave(move |_| {
            if let Some(u) = weak.upgrade() {
                u.panel.remove_css_class("receiving")
            }
        });
        let weak = Rc::downgrade(self);
        drop.connect_drop(move |_, value, _, _| {
            let Some(u) = weak.upgrade() else {
                return false;
            };
            u.panel.remove_css_class("receiving");
            if u.own_drag.get() {
                return false;
            }
            u.add(transfer::decode(value))
        });
        self.panel.add_controller(drop);
    }

    fn copy(self: &Rc<Self>, one: Option<u64>) {
        let ids = one.map(|id| vec![id]).unwrap_or_else(|| self.targets(None));
        if ids.is_empty() {
            return;
        }
        let result = self.shelf.borrow_mut().provider(&ids, false);
        match result {
            Ok(p) if self.panel.clipboard().set_content(Some(&p)).is_ok() => {
                self.tell(tr!("Скопировано", "Copied"))
            }
            Ok(_) => self.tell(tr!("Не удалось скопировать", "Could not copy")),
            Err(msg) => self.tell(msg),
        }
    }

    fn choose(self: &Rc<Self>) {
        let dialog = g::FileDialog::builder()
            .title(tr!("Добавить в Карман", "Add to Pocket"))
            .accept_label(tr!("Добавить", "Add"))
            .modal(true)
            .build();
        let weak = Rc::downgrade(self);
        // The overlay would otherwise cover the chooser's top-right Open
        // button, which is also where Pocket is docked on Wayland.
        let overlay = !self.win.has_css_class("windowed");
        if overlay {
            self.win.set_visible(false);
        }
        dialog.open_multiple(Some(&self.win), gio::Cancellable::NONE, move |result| {
            let Some(ui) = weak.upgrade() else { return };
            if overlay {
                ui.win.present();
            }
            match result {
                Ok(files) => {
                    let batch = (0..files.n_items())
                        .filter_map(|i| files.item(i)?.downcast::<gio::File>().ok())
                        .map(Payload::file)
                        .collect();
                    ui.add(batch);
                }
                Err(e)
                    if e.matches(g::DialogError::Dismissed)
                        || e.matches(g::DialogError::Cancelled) => {}
                Err(_) => {
                    ui.expand(true);
                    ui.tell(tr!("Не удалось выбрать файлы", "Could not choose files"))
                }
            }
        });
    }

    fn paste(self: &Rc<Self>) {
        let clipboard = self.panel.clipboard();
        let formats = clipboard.formats();
        let Some(kind) = transfer::types()
            .into_iter()
            .find(|t| formats.contains_type(*t))
        else {
            self.expand(true);
            self.tell(tr!(
                "В буфере нет подходящих данных",
                "Nothing to paste from the clipboard"
            ));
            return;
        };
        let weak = Rc::downgrade(self);
        clipboard.read_value_async(
            kind,
            glib::Priority::DEFAULT,
            gio::Cancellable::NONE,
            move |res| {
                if let Some(u) = weak.upgrade() {
                    match res {
                        Ok(v) => {
                            u.add(transfer::decode(&v));
                        }
                        Err(_) => {
                            u.expand(true);
                            u.tell(tr!(
                                "Не удалось прочитать буфер",
                                "Could not read the clipboard"
                            ))
                        }
                    }
                }
            },
        );
    }

    fn keyboard(self: &Rc<Self>) {
        let keys = g::EventControllerKey::new();
        keys.set_propagation_phase(g::PropagationPhase::Capture);
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, k, code, mods| {
            use gdk::{Key as K, ModifierType as M};
            let Some(u) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let ctrl = mods.contains(M::CONTROL_MASK);
            let key = k
                .to_unicode()
                .filter(|x| x.is_ascii_alphabetic())
                .map(|x| x.to_ascii_lowercase().to_string())
                .unwrap_or_else(|| super::key(code));
            if u.prompt.get().is_some() {
                if k == K::Escape {
                    u.ask(None);
                    return glib::Propagation::Stop;
                }
                return glib::Propagation::Proceed;
            }
            match k {
                K::Escape if !u.selected().is_empty() => u.list.unselect_all(),
                K::Escape if u.body.is_visible() && !u.shelf.borrow().entries.is_empty() => {
                    u.expand(false)
                }
                K::Escape => u.win.close(),
                K::Delete if ctrl && !u.shelf.borrow().entries.is_empty() => {
                    u.ask(Some(Prompt::Clear))
                }
                K::Delete if !ctrl => u.remove(&u.selected()),
                _ if ctrl => match key.as_str() {
                    "o" => u.choose(),
                    "v" => u.paste(),
                    "c" => u.copy(None),
                    "a" => {
                        u.expand(true);
                        u.list.select_all();
                    }
                    "m" => u.expand(!u.body.is_visible()),
                    "l" => u.switch(),
                    "w" => u.win.close(),
                    _ => return glib::Propagation::Proceed,
                },
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        self.win.add_controller(keys);
    }
}

fn preview(value: &Payload) -> g::Widget {
    let kind = match value {
        Payload::File(f) if f.path().is_some_and(|p| p.is_dir()) => "takt-folder-symbolic",
        Payload::File(_) => "takt-file-symbolic",
        Payload::Link(_) => "takt-link-symbolic",
        Payload::Text(_) => "takt-text-symbolic",
        Payload::Image(_) => "takt-image-symbolic",
    };
    let tile = icons::tile(kind, 30);
    let paint = g::Picture::new();
    // A dropped texture can be thousands of pixels wide. Only the icon slot
    // participates in the row's size request, never the texture's natural size.
    paint.set_content_fit(g::ContentFit::Contain);
    paint.set_can_shrink(true);
    let holder = g::Overlay::new();
    holder.set_valign(Align::Center);
    holder.set_size_request(36, 36);
    tile.set_halign(Align::Center);
    holder.set_child(Some(&tile));
    holder.add_overlay(&paint);
    holder.set_measure_overlay(&paint, false);
    holder.set_clip_overlay(&paint, true);
    paint.set_visible(false);
    match value {
        Payload::Image(t) => {
            tile.set_opacity(0.);
            paint.set_paintable(Some(t));
            paint.set_visible(true)
        }
        Payload::File(f)
            if f.path().is_some_and(|path| {
                path.is_file()
                    && matches!(
                        path.extension()
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .to_ascii_lowercase()
                            .as_str(),
                        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp"
                    )
                    && path.metadata().is_ok_and(|s| s.len() <= 24 * 1024 * 1024)
            }) =>
        {
            let f = f.clone();
            let slot = paint.downgrade();
            glib::MainContext::default().spawn_local(async move {
                let Ok(stream) = f.read_future(glib::Priority::DEFAULT).await else {
                    return;
                };
                if let Ok(pixbuf) =
                    g::gdk_pixbuf::Pixbuf::from_stream_at_scale_future(&stream, 80, 80, true).await
                    && let Some(slot) = slot.upgrade()
                {
                    slot.set_paintable(Some(&gdk::Texture::for_pixbuf(&pixbuf)));
                    tile.set_opacity(0.);
                    slot.set_visible(true);
                }
            });
        }
        _ => {}
    }
    holder.upcast()
}

pub fn run() -> glib::ExitCode {
    let app = g::Application::new(
        Some(&format!("{}.Pocket", platform::id())),
        gio::ApplicationFlags::HANDLES_COMMAND_LINE,
    );
    let state: Rc<RefCell<Option<Rc<Pocket>>>> = Default::default();
    let active = state.clone();
    app.connect_command_line(move |app, line| {
        if active.borrow().is_none() {
            icons::install();
            stylesheet();
            active.replace(Some(Pocket::new(app)));
        }
        let ui = active.borrow().as_ref().unwrap().clone();
        if ui.prompt.get().is_none() {
            ui.expand(true);
            let args = line.arguments();
            if args.len() > 2 {
                let data = args[2..]
                    .iter()
                    .map(|arg| Payload::file(line.create_file_for_arg(arg)))
                    .collect();
                if !ui.add(data) {
                    ui.win.present();
                    return 1.into();
                }
            }
        }
        ui.win.present();
        0.into()
    });
    app.connect_shutdown(move |_| {
        state.take();
    });
    app.run()
}
