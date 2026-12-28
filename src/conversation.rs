use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

fn bottom(scroll: &g::ScrolledWindow) {
    let adj = scroll.vadjustment();
    after(50, move || adj.set_value(adj.upper()))
}
fn text(buf: &g::TextBuffer) -> String {
    buf.text(&buf.start_iter(), &buf.end_iter(), true)
        .to_string()
}
fn turn(user: bool, s: &str) -> g::Box {
    let block = col(5);
    block.add_css_class("turn");
    let heading = line(8);
    let author = label(
        if user { "Вы" } else { "Такт" },
        if user { "by-user" } else { "by-takt" },
    );
    author.set_hexpand(true);
    heading.append(&author);
    let copy = g::Button::from_icon_name("edit-copy-symbolic");
    copy.set_tooltip_text(Some("Скопировать текст"));
    copy.set_cursor_from_name(Some("pointer"));
    copy.add_css_class("copy");
    let value = s.to_owned();
    copy.connect_clicked(move |b| {
        if run("wl-copy", &[], Some(value.as_bytes())).is_some() {
            b.set_icon_name("object-select-symbolic");
            let w = b.downgrade();
            after(1200, move || {
                if let Some(b) = w.upgrade() {
                    b.set_icon_name("edit-copy-symbolic")
                }
            })
        }
    });
    heading.append(&copy);
    block.append(&heading);
    let body = wrap(s, "message", 57);
    body.set_selectable(true);
    body.set_hexpand(true);
    block.append(&body);
    block
}
fn greeting(view: &g::TextView) -> g::Box {
    let tip = col(6);
    tip.add_css_class("greeting");
    tip.append(&label("Чем помочь?", "welcome-title"));
    tip.append(&label("Начните с вопроса или выберите заготовку.", "muted"));
    let actions = col(1);
    actions.set_margin_top(12);
    for (title, symbol, template) in [
        (
            "Объяснить команду",
            "utilities-terminal-symbolic",
            "Объясни, что делает эта команда и какие у неё параметры.\n\n",
        ),
        (
            "Сократить текст",
            "format-justify-left-symbolic",
            "Сократи текст, сохранив основные мысли и факты.\n\n",
        ),
        (
            "Составить план",
            "view-list-symbolic",
            "Разбей задачу на шаги и предложи, с чего начать.\n\n",
        ),
    ] {
        let w = view.downgrade();
        let b = btn("", "starter", move || {
            if let Some(e) = w.upgrade() {
                let buffer = e.buffer();
                if buffer.char_count() != 0 {
                    return;
                }
                buffer.set_text(template);
                buffer.place_cursor(&buffer.end_iter());
                e.grab_focus();
                e.scroll_mark_onscreen(&buffer.get_insert());
            }
        });
        let row = line(12);
        row.append(&icon(symbol, 17));
        let l = label(title, "");
        l.set_hexpand(true);
        row.append(&l);
        row.append(&icon("go-next-symbolic", 13));
        b.set_child(Some(&row));
        actions.append(&b)
    }
    let weak = actions.downgrade();
    view.buffer().connect_changed(move |b| {
        if let Some(boxx) = weak.upgrade() {
            boxx.set_visible(b.char_count() == 0)
        }
    });
    tip.append(&actions);
    tip
}
impl Ui {
    pub fn cancel_request(&self) {
        if let Some(cancel) = self.request.take() {
            cancel.store(true, Ordering::Release)
        }
    }
    fn past_chats(self: &App) -> g::MenuButton {
        let history = g::MenuButton::builder()
            .icon_name("document-open-recent-symbolic")
            .tooltip_text("История бесед · Ctrl S")
            .has_frame(false)
            .build();
        let pop = g::Popover::new();
        pop.set_position(g::PositionType::Bottom);
        pop.set_halign(Align::End);
        let weak = self.clone();
        pop.connect_show(move |pop| {
            let ui = &weak;
            let body = col(8);
            body.set_size_request(294, -1);
            body.append(&label("История бесед", "title"));
            let saved = ai::history(&ui.config.borrow());
            let has_saved = !saved.is_empty();
            if !has_saved {
                let content = if ui.config.borrow().history {
                    "Здесь появятся сохранённые беседы с этой моделью."
                } else {
                    "Сохранение отключено. Включить его можно в настройках беседы."
                };
                body.append(&wrap(content, "muted", 31));
            } else {
                let find = entry("Поиск в беседах", "");
                find.update_property(&[g::accessible::Property::Label("Поиск в беседах")]);
                body.append(&find);
                let list = col(3);
                let mut items = Vec::new();
                for chat in saved {
                    let name = chat.title.split_whitespace().collect::<Vec<_>>().join(" ");
                    let terms = format!(
                        "{name} {}",
                        chat.messages
                            .iter()
                            .filter_map(|x| x["content"].as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                    .to_lowercase();
                    let a = ui.clone();
                    let p = pop.downgrade();
                    let b = btn("", "", move || {
                        if let Some(w) = p.upgrade() {
                            w.popdown()
                        }
                        a.cancel_request();
                        a.draft.borrow_mut().clear();
                        a.chat.replace(chat.clone());
                        a.show("chat")
                    });
                    let title = wrap(&name, "", 28);
                    title.set_hexpand(true);
                    b.set_child(Some(&title));
                    list.append(&b);
                    items.push((terms, b))
                }
                let no = label("Нет совпадений", "muted");
                no.set_visible(false);
                list.append(&no);
                find.connect_changed(move |e| {
                    let q = e.text().to_lowercase();
                    let mut matches = false;
                    for (term, b) in &items {
                        let show = term.contains(&q);
                        matches |= show;
                        b.set_visible(show)
                    }
                    no.set_visible(!matches)
                });
                let rows = list.downgrade();
                find.connect_activate(move |_| {
                    if let Some(list) = rows.upgrade() {
                        let mut node = list.first_child();
                        while let Some(row) = node {
                            if row.is_visible()
                                && let Some(b) = row.downcast_ref::<g::Button>()
                            {
                                b.emit_clicked();
                                break;
                            }
                            node = row.next_sibling();
                        }
                    }
                });
                let scroll = scroller(&list, 196);
                scroll.set_min_content_height(52);
                scroll.set_propagate_natural_height(true);
                body.append(&scroll);
                let entry = find.downgrade();
                after(32, move || {
                    if let Some(entry) = entry.upgrade()
                        && entry.is_mapped()
                    {
                        entry.grab_focus();
                    }
                });
            }
            let a = ui.clone();
            let p = pop.downgrade();
            let has = has_saved;
            body.append(&btn(
                if has {
                    "Управление историей"
                } else {
                    "Настройки беседы"
                },
                "gold",
                move || {
                    if let Some(w) = p.upgrade() {
                        w.popdown()
                    }
                    a.go(if has { "history" } else { "settings" })
                },
            ));
            pop.set_child(Some(&body));
        });
        history.set_popover(Some(&pop));
        self.history_panel.replace(Some(history.clone()));
        history
    }
    pub fn chat_panel(self: &App, p: &str) {
        let private = p == "private";
        let config = self.config.borrow().clone();
        let save_chat = p == "chat" && config.history;
        // A temporary conversation must never flow into a saved chat or translator.
        {
            let reset = {
                let prev = self.chat.borrow();
                prev.provider != ai::identity(&config) || prev.id.is_empty() != private
            };
            if reset {
                let mut chat = ai::Chat::new(&config);
                if private {
                    chat.id.clear()
                }
                self.chat.replace(chat);
                self.draft.borrow_mut().clear();
            }
        }
        let header = line(8);
        header.add_css_class("conversation-top");
        {
            header.append(&icon(&data("takt.svg").to_string_lossy(), 24));
            let heading = label(
                if private {
                    "Беседа без истории"
                } else {
                    "Беседа"
                },
                "desk-title",
            );
            heading.set_hexpand(true);
            header.append(&heading);
            if !private {
                header.append(&self.past_chats())
            }
            let new = self.action("", "new", "icon-button");
            new.set_icon_name("list-add-symbolic");
            new.set_tooltip_text(Some("Новая беседа · Ctrl N"));
            header.append(&new);
        }
        self.body.append(&header);
        self.body.append(&g::Separator::new(H));
        let messages = col(14);
        messages.add_css_class("messages");
        let scroll = scroller(&messages, 275);
        scroll.set_vexpand(true);
        let view = g::TextView::builder()
            .wrap_mode(g::WrapMode::WordChar)
            .accepts_tab(false)
            .build();
        let buffer = view.buffer();
        view.add_css_class("compose-text");
        view.update_property(&[g::accessible::Property::Label("Сообщение")]);
        let tip = greeting(&view);
        if self.chat.borrow().messages.is_empty() {
            messages.append(&tip)
        } else {
            for m in &self.chat.borrow().messages {
                messages.append(&turn(
                    m["role"] == "user",
                    m["content"].as_str().unwrap_or_default(),
                ))
            }
        }
        self.body.append(&scroll);
        let editor = col(6);
        editor.add_css_class("composer");
        let field = g::Overlay::new();
        let area = scroller(&view, 64);
        area.set_max_content_height(130);
        area.set_propagate_natural_height(true);
        field.set_child(Some(&area));
        let placeholder = label("Напишите сообщение…", "placeholder");
        placeholder.set_valign(Align::Start);
        placeholder.set_can_target(false);
        field.add_overlay(&placeholder);
        editor.append(&field);
        let controls = line(9);
        let provider = self.action("", "settings", "provider");
        let info = line(6);
        info.append(&icon(
            if config.remote {
                "network-server-symbolic"
            } else {
                "computer-symbolic"
            },
            15,
        ));
        let model = if config.remote {
            config.model.as_str()
        } else {
            "Qwen 2.5 · 1.5B"
        };
        let tag = label(
            &format!(
                "{}  ·  {model}",
                if config.remote {
                    "Внешний API"
                } else {
                    "Локально"
                }
            ),
            "",
        );
        tag.set_ellipsize(g::pango::EllipsizeMode::Middle);
        tag.set_max_width_chars(32);
        info.append(&tag);
        provider.set_tooltip_text(Some(&format!(
            "{} · Настройки модели",
            ai::identity(&config)
        )));
        provider.set_child(Some(&info));
        controls.append(&provider);
        let status = label(
            if private {
                ""
            } else if save_chat {
                "История включена"
            } else {
                "Без истории"
            },
            "save-mode",
        );
        status.set_hexpand(true);
        controls.append(&status);
        let action = "Отправить";
        let submit = g::Button::with_label(action);
        submit.set_tooltip_text(Some("Отправить · Enter"));
        submit.set_cursor_from_name(Some("pointer"));
        submit.add_css_class("primary");
        submit.set_sensitive(false);
        controls.append(&submit);
        editor.append(&controls);
        self.body.append(&editor);
        self.composer.replace(Some(view.clone()));
        let u = self.clone();
        let send = submit.downgrade();
        let hint = placeholder.downgrade();
        let id = self.ticket.get();
        buffer.connect_changed(move |buf| {
            let raw = text(buf);
            if let Some(h) = hint.upgrade() {
                h.set_visible(raw.is_empty())
            }
            if let Some(b) = send.upgrade() {
                b.set_sensitive(!raw.trim().is_empty() || u.request.borrow().is_some())
            }
            if u.ticket.get() == id && u.request.borrow().is_none() {
                u.draft.replace(raw);
            }
        });
        {
            let prev = self.draft.borrow().clone();
            buffer.set_text(&prev);
            buffer.place_cursor(&buffer.end_iter());
        }
        let send = submit.downgrade();
        let key = g::EventControllerKey::new();
        key.set_propagation_phase(g::PropagationPhase::Capture);
        key.connect_key_pressed(move |_, k, code, m| {
            if code == 60
                && m.contains(gdk::ModifierType::CONTROL_MASK)
                && let Some(b) = send.upgrade()
                && b.label().as_deref() == Some("Остановить")
            {
                b.emit_clicked();
                return glib::Propagation::Stop;
            }
            if matches!(k, gdk::Key::Return | gdk::Key::KP_Enter)
                && !m.contains(gdk::ModifierType::SHIFT_MASK)
            {
                if let Some(s) = send.upgrade()
                    && s.is_sensitive()
                    && s.label().as_deref() != Some("Остановить")
                {
                    s.emit_clicked()
                }
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        view.add_controller(key);
        view.grab_focus();
        bottom(&scroll);
        let u = self.clone();
        let pending: Rc<RefCell<Option<(g::Box, String)>>> = Default::default();
        submit.connect_clicked(move |s| {
            if u.request.borrow().is_some() {
                u.cancel_request();
                if let Some((row, raw)) = pending.take() {
                    messages.remove(&row);
                    buffer.set_text(&raw);
                    buffer.place_cursor(&buffer.end_iter());
                }
                if tip.parent().is_none() && u.chat.borrow().messages.is_empty() {
                    messages.append(&tip)
                }
                view.set_editable(true);
                s.set_label(action);
                s.set_tooltip_text(Some("Отправить · Enter"));
                view.grab_focus();
                u.say("Запрос остановлен");
                return;
            }
            let raw = text(&buffer);
            let q = raw.trim().to_string();
            if q.is_empty() {
                return;
            }
            let limit = if config.remote { 7000 } else { 2000 };
            if q.chars().count() > limit {
                u.say(&format!("Сократите сообщение до {limit} символов"));
                return;
            }
            let cancel = Arc::new(AtomicBool::new(false));
            u.request.replace(Some(cancel.clone()));
            u.say("");
            s.set_label("Остановить");
            s.set_tooltip_text(Some("Прервать запрос и вернуть текст · Ctrl + ."));
            view.set_editable(false);
            buffer.set_text("");
            if tip.parent().is_some() {
                clear(&messages)
            }
            let wait = col(12);
            wait.append(&turn(true, &q));
            let progress = line(8);
            let spinner = g::Spinner::new();
            spinner.start();
            progress.append(&spinner);
            progress.append(&label("Готовлю ответ…", "muted"));
            wait.append(&progress);
            messages.append(&wait);
            pending.replace(Some((wait.clone(), raw.clone())));
            bottom(&scroll);
            let c = config.clone();
            let chat = u.chat.borrow().clone();
            let mut answer = chat.clone();
            let prompt = q.clone();
            let x = u.clone();
            let submit = s.clone();
            let m = messages.clone();
            let v = scroll.clone();
            let input = view.clone();
            let job = cancel.clone();
            let welcome = tip.clone();
            let pending = pending.clone();
            background(
                move || ai::cancellable(&c, &chat, &prompt, None, &job),
                move |result| {
                    if x.ticket.get() != id || cancel.load(Ordering::Acquire) {
                        return;
                    }
                    x.request.take();
                    pending.take();
                    m.remove(&wait);
                    submit.set_label(action);
                    submit.set_tooltip_text(Some("Отправить · Enter"));
                    input.set_editable(true);
                    input.grab_focus();
                    match result {
                        Ok(r) => {
                            {
                                x.draft.borrow_mut().clear();
                            }
                            submit.set_sensitive(false);
                            m.append(&turn(true, &q));
                            m.append(&turn(false, &r));
                            {
                                answer.update(&q, &r);
                                if save_chat && answer.persist().is_err() {
                                    x.say("Не удалось сохранить беседу")
                                }
                                x.chat.replace(answer);
                            }
                            bottom(&v)
                        }
                        Err(err) => {
                            x.say(&err);
                            input.buffer().set_text(&raw);
                            if m.first_child().is_none() {
                                m.append(&welcome);
                            }
                        }
                    }
                },
            )
        });
    }
}
