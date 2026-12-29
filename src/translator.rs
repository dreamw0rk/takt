//! Explicit translation requests. Changing text or a language invalidates the
//! in-flight response. No input, dictionary lookup or result enters chat history.
use super::*;
use std::{
    rc::Weak,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

// Stable indexes: the first nine match the settings stored before 0.5.
fn languages() -> [(&'static str, &'static str); 12] {
    [
        (tr!("Английский", "English"), "English"),
        (tr!("Русский", "Russian"), "Russian"),
        (tr!("Немецкий", "German"), "German"),
        (tr!("Французский", "French"), "French"),
        (tr!("Испанский", "Spanish"), "Spanish"),
        (tr!("Итальянский", "Italian"), "Italian"),
        (tr!("Китайский", "Chinese"), "Simplified Chinese"),
        (tr!("Японский", "Japanese"), "Japanese"),
        (tr!("Украинский", "Ukrainian"), "Ukrainian"),
        (tr!("Польский", "Polish"), "Polish"),
        (tr!("Португальский", "Portuguese"), "Portuguese"),
        (tr!("Турецкий", "Turkish"), "Turkish"),
    ]
}
fn guess(text: &str) -> Option<usize> {
    if text.contains(['ї', 'є', 'і', 'ґ', 'Ї', 'Є', 'І', 'Ґ']) {
        Some(8)
    } else if text
        .chars()
        .any(|c| ('А'..='я').contains(&c) || matches!(c, 'Ё' | 'ё'))
    {
        Some(1)
    } else if text.chars().any(|c| ('\u{3040}'..='\u{30ff}').contains(&c)) {
        Some(7)
    } else if text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
        Some(6)
    } else if text.contains(['ą', 'ę', 'ł', 'ń', 'ś', 'ż', 'ź', 'Ł']) {
        Some(9)
    } else if text.contains(['ß', 'ü', 'ö', 'ä']) {
        Some(2)
    } else if text.chars().any(|c| c.is_ascii_alphabetic()) {
        Some(0)
    } else {
        None
    }
}
fn choose_targets(primary: usize, extras: &[usize], exclude: Option<usize>) -> Vec<usize> {
    let mut ids = vec![];
    for &i in std::iter::once(&primary).chain(extras.iter()) {
        if i < languages().len() && Some(i) != exclude && !ids.contains(&i) {
            ids.push(i)
        }
        if ids.len() == 3 {
            break;
        }
    }
    if ids.is_empty() {
        ids.push(if exclude == Some(0) { 1 } else { 0 })
    }
    ids
}
fn norm(s: &str) -> String {
    s.trim().to_lowercase().replace('ё', "е")
}

#[derive(Default)]
struct Lexicon([std::collections::HashMap<String, Vec<String>>; 2]);
impl Lexicon {
    fn load(dir: &std::path::Path) -> Self {
        let mut dict = Self::default();
        for (i, pair) in ["en-ru", "ru-en"].iter().enumerate() {
            let Ok(raw) = fs::read_to_string(dir.join(format!("{pair}.dict"))) else {
                continue;
            };
            for part in raw.split("\n\n") {
                let mut lines = part.trim().lines();
                let Some(key) = lines.next() else { continue };
                if key.starts_with("00-") || key.len() > 128 {
                    continue;
                }
                let values: Vec<_> = lines
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && s.len() < 180)
                    .take(8)
                    .map(String::from)
                    .collect();
                if !values.is_empty() {
                    dict.0[i].entry(norm(key)).or_default().extend(values)
                }
            }
        }
        dict
    }
    fn find(&self, s: &str) -> Option<&[String]> {
        let i = guess(s)?;
        let word = norm(s);
        self.0.get(i)?.get(&word).map(Vec::as_slice)
    }
    fn english_gloss(&self, word: &str, candidate: &str) -> Option<String> {
        if guess(word) != Some(1) || word.split_whitespace().count() != 1 {
            return None;
        }
        let term = candidate.trim().trim_end_matches(['.', '!']).to_lowercase();
        if !term.chars().all(|x| x.is_ascii_alphabetic() || x == '-') {
            return None;
        }
        self.find(word)?
            .iter()
            .find(|s| s.to_lowercase() == term)
            .cloned()
    }
    fn suggestion(&self, text: &str) -> Option<String> {
        let word = norm(text);
        if word.chars().count() < 3
            || word.chars().count() > 48
            || !word.chars().all(char::is_alphabetic)
            || self.find(&word).is_some()
        {
            return None;
        }
        let new = swap(&word);
        if new == word {
            return None;
        }
        self.find(&new).map(|_| new)
    }
}
static DICT: std::sync::OnceLock<Lexicon> = std::sync::OnceLock::new();
fn text(b: &g::TextBuffer) -> String {
    b.text(&b.start_iter(), &b.end_iter(), true).to_string()
}
fn lang_button(name: &str, help: &str) -> g::Button {
    let b = g::Button::from_icon_name(name);
    b.add_css_class("icon-button");
    b.set_tooltip_text(Some(help));
    b.set_cursor_from_name(Some("pointer"));
    b.update_property(&[g::accessible::Property::Label(help)]);
    b
}
struct Translation {
    lang: usize,
    result: Result<String, String>,
}
pub struct Panel {
    ui: Weak<Ui>,
    editor: g::TextView,
    source: g::DropDown,
    primary: g::DropDown,
    targets: RefCell<Vec<usize>>,
    additional: g::MenuButton,
    outputs: g::Box,
    results: g::ScrolledWindow,
    dict: g::Box,
    matches: RefCell<Vec<Translation>>,
    selected: Cell<usize>,
    translate: g::Button,
    length: g::Label,
    copy: g::Button,
    paste: g::Button,

    hint: g::Button,
    mutating: Cell<bool>,
    pending: Cell<bool>,
    show_dict: Cell<bool>,
}
impl Ui {
    pub fn translation_panel(self: &App) {
        let cfg = self.config.borrow().clone();
        let head = line(8);
        head.add_css_class("schedule-top");
        head.append(&app_icon());
        let heading = label(tr!("Переводчик", "Translator"), "desk-title");
        heading.set_hexpand(true);
        head.append(&heading);
        let model = self.action("", "settings", "provider");
        let info = line(7);
        info.append(&icon(
            if cfg.remote {
                "takt-server-symbolic"
            } else {
                "takt-display-symbolic"
            },
            15,
        ));
        let caption = if cfg.remote {
            tr_format!("Внешний API  ·  {}", "External API  ·  {}", cfg.model)
        } else {
            tr!("Локально  ·  Qwen 2.5 1.5B", "Local  ·  Qwen 2.5 1.5B").into()
        };
        let provider = label(&caption, "");
        provider.set_max_width_chars(36);
        provider.set_ellipsize(g::pango::EllipsizeMode::End);
        info.append(&provider);
        model.set_child(Some(&info));
        model.set_tooltip_text(Some(tr!(
            "Настройки модели · Ctrl ,",
            "Model settings · Ctrl ,"
        )));
        head.append(&model);
        let book = lang_button(
            "takt-book-symbolic",
            tr!("Словарь · Ctrl D", "Dictionary · Ctrl D"),
        );
        head.append(&book);
        self.body.append(&head);
        self.body.append(&g::Separator::new(H));
        let nav = line(8);
        let names: Vec<_> = languages().iter().map(|p| p.0).collect();
        let mut options = vec![tr!("Определить язык", "Detect language")];
        options.extend(&names);
        let source = g::DropDown::from_strings(&options);
        let primary = g::DropDown::from_strings(&names);
        let targets = choose_targets(
            cfg.language.parse().unwrap_or(0),
            &cfg.extra_languages,
            None,
        );
        primary.set_selected(targets[0] as u32);
        for (b, title) in [
            (&source, tr!("Исходный язык", "Source language")),
            (&primary, tr!("Язык перевода", "Target language")),
        ] {
            b.add_css_class("lang-choice");
            b.update_property(&[g::accessible::Property::Label(title)]);
            b.set_tooltip_text(Some(title))
        }
        let reverse = lang_button(
            "takt-switch-symbolic",
            tr!(
                "Поменять языки и текст местами · Ctrl R",
                "Swap languages and text · Ctrl R"
            ),
        );
        let additional = g::MenuButton::builder()
            .label(tr!("Ещё языки", "More languages"))
            .has_frame(false)
            .tooltip_text(tr!(
                "Сравнить до трёх переводов · Ctrl L",
                "Compare up to three translations · Ctrl L"
            ))
            .build();
        additional.add_css_class("extra-languages");
        let spacer = line(0);
        spacer.set_hexpand(true);
        let wipe = lang_button("takt-close-symbolic", tr!("Очистить поле", "Clear field"));
        nav.append(&source);
        nav.append(&reverse);
        nav.append(&primary);
        nav.append(&additional);
        nav.append(&spacer);
        nav.append(&wipe);
        self.body.append(&nav);
        let grid = g::Grid::builder()
            .column_homogeneous(true)
            .column_spacing(16)
            .vexpand(true)
            .build();
        let left = col(8);
        let right = col(9);
        right.add_css_class("tr-right");
        let view = g::TextView::builder()
            .wrap_mode(g::WrapMode::WordChar)
            .accepts_tab(false)
            .build();
        view.update_property(&[g::accessible::Property::Label(tr!(
            "Исходный текст",
            "Source text"
        ))]);
        view.add_css_class("translate-editor");
        let overlay = g::Overlay::new();
        let field = scroller(&view, 167);
        field.set_vexpand(true);
        overlay.set_child(Some(&field));
        overlay.set_vexpand(true);
        overlay.add_css_class("tr-field");
        let placeholder = wrap(
            tr!("Введите слово или фразу…", "Enter a word or phrase…"),
            "input-tip",
            36,
        );
        placeholder.set_valign(Align::Start);
        placeholder.set_can_target(false);
        overlay.add_overlay(&placeholder);
        left.append(&overlay);
        let hint = g::Button::new();
        hint.add_css_class("fix-layout");
        hint.set_visible(false);
        hint.set_halign(Align::Start);
        left.append(&hint);
        let bottom = line(8);
        let length = label("", "tr-length");
        length.set_hexpand(true);
        let translate = g::Button::with_label(tr!("Перевести", "Translate"));
        translate.add_css_class("primary");
        translate.set_cursor_from_name(Some("pointer"));
        bottom.append(&length);
        bottom.append(&translate);
        left.append(&bottom);
        let outputs = col(7);
        let results = scroller(&outputs, 167);
        results.set_vexpand(true);
        right.append(&results);
        let buttons = line(5);
        let copy = g::Button::with_label(tr!("Копировать", "Copy"));
        let paste = g::Button::with_label(tr!("Вставить", "Paste"));
        let gap = line(0);
        gap.set_hexpand(true);
        buttons.append(&gap);
        for b in [&copy, &paste] {
            b.add_css_class("text-action");
            b.set_cursor_from_name(Some("pointer"));
            buttons.append(b)
        }
        right.append(&buttons);
        grid.attach(&left, 0, 0, 1, 1);
        grid.attach(&right, 1, 0, 1, 1);
        self.body.append(&grid);
        let dict = col(6);
        dict.add_css_class("dictionary");
        self.body.append(&dict);
        if cfg.remote {
            self.body.append(&wrap(
                &tr_format!(
                    "При переводе текст будет отправлен на {}",
                    "The text will be sent to {} for translation",
                    cfg.base
                ),
                "muted",
                78,
            ))
        }
        let p = Rc::new(Panel {
            ui: Rc::downgrade(self),
            editor: view.clone(),
            source: source.clone(),
            primary: primary.clone(),
            targets: targets.into(),
            additional: additional.clone(),
            outputs,
            results,
            dict,
            matches: Default::default(),
            selected: 0.into(),
            translate: translate.clone(),
            length,
            copy: copy.clone(),
            paste: paste.clone(),

            hint: hint.clone(),
            mutating: false.into(),
            pending: false.into(),
            show_dict: true.into(),
        });
        let weak = Rc::downgrade(&p);
        for (b, cmd) in [
            (reverse, "swap"),
            (wipe, "clear"),
            (book, "dict"),
            (copy, "copy"),
            (paste, "paste"),
            (translate, "send"),
            (hint, "correct"),
        ] {
            let w = weak.clone();
            b.connect_clicked(move |_| {
                if let Some(p) = w.upgrade() {
                    p.action(cmd)
                }
            });
        }
        let w = weak.clone();
        primary.connect_selected_notify(move |b| {
            if let Some(p) = w.upgrade()
                && !p.mutating.get()
            {
                let next = choose_targets(b.selected() as usize, &p.targets.borrow()[1..], None);
                p.targets.replace(next);
                if p.source.selected() == b.selected() + 1 {
                    p.source.set_selected(0)
                }
                p.changed();
                p.editor.grab_focus();
            }
        });
        let w = weak.clone();
        source.connect_selected_notify(move |_| {
            if let Some(p) = w.upgrade()
                && !p.mutating.get()
            {
                p.changed();
                p.editor.grab_focus();
            }
        });
        let w = weak.clone();
        view.buffer().connect_changed(move |b| {
            placeholder.set_visible(b.char_count() == 0);
            if let Some(p) = w.upgrade()
                && !p.mutating.get()
            {
                p.changed()
            }
        });
        let w = weak.clone();
        let enter = g::EventControllerKey::new();
        enter.set_propagation_phase(g::PropagationPhase::Capture);
        enter.connect_key_pressed(move |_, k, _, m| {
            if matches!(k, gdk::Key::Return | gdk::Key::KP_Enter)
                && !m.intersects(gdk::ModifierType::SHIFT_MASK | gdk::ModifierType::CONTROL_MASK)
            {
                if let Some(p) = w.upgrade()
                    && !p.pending.get()
                {
                    p.action("send")
                }
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        view.add_controller(enter);
        let pop = g::Popover::new();
        let w = weak.clone();
        pop.connect_show(move |pop| {
            if let Some(p) = w.upgrade() {
                p.languages_menu(pop)
            }
        });
        let editor = view.downgrade();
        pop.connect_closed(move |_| {
            let editor = editor.clone();
            after(35, move || {
                if let Some(view) = editor.upgrade()
                    && view.is_mapped()
                {
                    view.grab_focus();
                }
            });
        });
        additional.set_popover(Some(&pop));
        self.composer.replace(Some(view.clone()));
        self.translator.replace(Some(p.clone()));
        let draft = self.translate_draft.borrow().clone();
        if !draft.is_empty() {
            view.buffer().set_text(&draft);
            view.buffer().place_cursor(&view.buffer().end_iter());
        }
        p.changed();
        view.grab_focus();
        if DICT.get().is_none() {
            background(
                || {
                    DICT.get_or_init(|| Lexicon::load(&crate::platform::asset("lexicon")));
                },
                move |_| {
                    if let Some(p) = weak.upgrade() {
                        p.lookup()
                    }
                },
            )
        }
    }
}
impl Panel {
    fn languages_menu(self: &Rc<Self>, pop: &g::Popover) {
        let column = col(5);
        column.append(&label(
            tr!("Дополнительные языки", "Additional languages"),
            "title",
        ));
        column.append(&label(
            tr!("Выберите ещё до двух", "Choose up to two more"),
            "muted",
        ));
        let list = col(6);
        for (i, (name, _)) in languages().iter().enumerate() {
            if i == self.primary.selected() as usize || self.source.selected() as usize == i + 1 {
                continue;
            }
            let b = g::CheckButton::with_label(name);
            let current = self.targets.borrow();
            b.set_active(current.contains(&i));
            b.set_sensitive(b.is_active() || current.len() < 3);
            drop(current);
            let weak = Rc::downgrade(self);
            let controls = list.downgrade();
            b.connect_toggled(move |b| {
                if let Some(p) = weak.upgrade() {
                    {
                        let mut ids = p.targets.borrow_mut();
                        if b.is_active() && ids.len() < 3 {
                            ids.push(i)
                        } else {
                            ids.retain(|k| *k != i)
                        }
                    }
                    p.changed();
                    if let Some(controls) = controls.upgrade() {
                        let mut child = controls.first_child();
                        while let Some(widget) = child {
                            if let Some(check) = widget.downcast_ref::<g::CheckButton>() {
                                check.set_sensitive(
                                    check.is_active() || p.targets.borrow().len() < 3,
                                );
                            }
                            child = widget.next_sibling();
                        }
                    }
                }
            });
            list.append(&b)
        }
        if let Some(child) = list.first_child() {
            let w = child.downgrade();
            after(40, move || {
                if let Some(b) = w.upgrade()
                    && b.is_mapped()
                {
                    b.grab_focus();
                }
            });
        }
        column.append(&scroller(&list, 234));
        let close = pop.downgrade();
        column.append(&btn(tr!("Готово", "Done"), "primary", move || {
            if let Some(w) = close.upgrade() {
                w.popdown()
            }
        }));
        pop.set_child(Some(&column))
    }
    fn source_idx(&self) -> Option<usize> {
        (self.source.selected() as usize).checked_sub(1)
    }
    fn changed(self: &Rc<Self>) {
        let Some(ui) = self.ui.upgrade() else { return };
        ui.cancel_request();
        self.pending.set(false);
        self.translate.set_label(tr!("Перевести", "Translate"));
        ui.say("");
        self.matches.borrow_mut().clear();
        self.selected.set(0);
        let value = text(&self.editor.buffer());
        ui.translate_draft.replace(value.clone());
        let n = value.chars().count();
        let lim = if ui.config.borrow().remote {
            7000
        } else {
            2000
        };
        let source = self.source_idx();
        let ids = choose_targets(
            self.primary.selected() as usize,
            &self.targets.borrow()[1..],
            source,
        );
        self.mutating.set(true);
        self.primary.set_selected(ids[0] as u32);
        self.mutating.set(false);
        self.targets.replace(ids.clone());
        self.results.set_max_content_height(252);
        self.results
            .set_min_content_height(if ids.len() > 2 { 248 } else { 167 });
        self.additional.set_label(
            if ids.len() == 1 {
                tr!("Ещё языки", "More languages").to_string()
            } else {
                tr_format!("Ещё языки ({})", "More languages ({})", ids.len() - 1)
            }
            .as_str(),
        );
        self.length.set_text(&format!("{n} / {lim}"));
        self.translate
            .set_sensitive(!value.trim().is_empty() && n <= lim);
        if n > lim {
            ui.say(&tr_format!(
                "Сократите исходный текст до {lim} знаков.",
                "Shorten the source text to {lim} characters."
            ))
        }
        self.lookup();
        self.render()
    }
    fn lookup(&self) {
        let raw = text(&self.editor.buffer());
        let q = raw.trim();
        clear(&self.dict);
        self.dict.set_visible(false);
        self.hint.set_visible(false);
        let Some(lex) = DICT.get() else { return };
        if q.is_empty() || q.chars().count() > 90 {
            return;
        }
        if let Some(word) = lex.suggestion(q) {
            self.hint.set_label(&tr_format!(
                "Другая раскладка  ·  {word}",
                "Different keyboard layout  ·  {word}"
            ));
            self.hint.set_visible(true)
        }
        if !self.show_dict.get() {
            return;
        }
        if let Some(values) = lex.find(q) {
            self.dict.set_visible(true);
            let row = line(10);
            row.append(&label(tr!("Словарь", "Dictionary"), "dict-title"));
            row.append(&label(
                if guess(q) == Some(0) {
                    "EN → RU"
                } else {
                    "RU → EN"
                },
                "dict-code",
            ));
            let l = label("Slovnyk", "muted");
            l.set_hexpand(true);
            l.set_xalign(1.);
            row.append(&l);
            self.dict.append(&row);
            let terms = wrap(
                &values
                    .iter()
                    .take(6)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("  ·  "),
                "dict-terms",
                80,
            );
            terms.set_selectable(true);
            self.dict.append(&terms)
        }
    }
    fn render(self: &Rc<Self>) {
        clear(&self.outputs);
        let selected = self.selected.get();
        let items = self.matches.borrow();
        let ids = self.targets.borrow();
        let has = items.get(selected).is_some_and(|x| x.result.is_ok());
        self.copy.set_sensitive(has);
        self.paste.set_sensitive(has);
        for (i, lang) in ids.iter().enumerate() {
            let body = col(6);
            body.add_css_class("tr-answer");
            if ids.len() > 1 && i == selected && !items.is_empty() {
                body.add_css_class("current")
            }
            let head = line(6);
            let title = label(languages()[*lang].0, "tr-language");
            title.set_hexpand(true);
            head.append(&title);
            if let Some(entry) = items.iter().find(|x| x.lang == *lang) {
                let value = match &entry.result {
                    Ok(s) => wrap(s, "tr-value", 34),
                    Err(msg) => wrap(msg, "muted", 34),
                };
                value.set_selectable(true);
                body.append(&head);
                body.append(&value);
                let gesture = g::GestureClick::new();
                gesture.set_propagation_phase(g::PropagationPhase::Capture);
                let weak = Rc::downgrade(self);
                gesture.connect_pressed(move |_, _, _, _| {
                    if let Some(p) = weak.upgrade() {
                        p.choose(i)
                    }
                });
                body.add_controller(gesture);
            } else {
                if self.pending.get() {
                    let spin = g::Spinner::new();
                    spin.start();
                    head.append(&spin)
                }
                body.append(&head);
                body.append(&label(
                    if self.pending.get() {
                        tr!("Перевожу…", "Translating…")
                    } else {
                        tr!(
                            "Здесь появится перевод",
                            "Your translation will appear here"
                        )
                    },
                    "muted",
                ))
            }
            self.outputs.append(&body);
        }
    }
    fn choose(&self, i: usize) {
        let rows = self.matches.borrow();
        if i >= rows.len() {
            return;
        }
        self.selected.set(i);
        let mut index = 0;
        let mut child = self.outputs.first_child();
        while let Some(b) = child {
            if index == i && self.targets.borrow().len() > 1 {
                b.add_css_class("current");
                if let Some(sc) = self
                    .outputs
                    .ancestor(g::ScrolledWindow::static_type())
                    .and_downcast::<g::ScrolledWindow>()
                    && let Some(r) = b.compute_bounds(&self.outputs)
                {
                    sc.vadjustment()
                        .clamp_page(r.y() as f64, (r.y() + r.height()) as f64)
                }
            } else {
                b.remove_css_class("current")
            }
            child = b.next_sibling();
            index += 1
        }
        self.copy.set_sensitive(rows[i].result.is_ok());
        self.paste.set_sensitive(rows[i].result.is_ok());
    }
    fn send(self: &Rc<Self>) {
        let Some(ui) = self.ui.upgrade() else { return };
        if self.pending.get() {
            self.changed();
            ui.say(tr!("Перевод остановлен", "Translation stopped"));
            return;
        }
        let q = text(&self.editor.buffer());
        let q = q.trim().to_string();
        if q.is_empty() || !self.translate.is_sensitive() {
            return;
        }
        let source = self.source_idx();
        let base = self.targets.borrow().clone();
        // If auto-detection would translate back to the same language, use the other
        // member of the common Russian / English pair instead.
        let target = if source.is_none()
            && base.len() == 1
            && matches!(guess(&q), Some(0 | 1))
            && guess(&q) == Some(base[0])
        {
            1 - base[0]
        } else {
            base[0]
        };
        let ids = choose_targets(target, &base[1..], source);
        self.mutating.set(true);
        self.primary.set_selected(target as u32);
        self.mutating.set(false);
        self.targets.replace(ids.clone());
        ui.update(|c| {
            c.language = target.to_string();
            c.extra_languages = ids[1..].to_vec()
        });
        self.matches.borrow_mut().clear();
        self.selected.set(0);
        self.pending.set(true);
        self.translate.set_label(tr!("Остановить", "Stop"));
        self.render();
        self.editor.grab_focus();
        self.request_one(ids, 0, source, q)
    }
    fn request_one(
        self: &Rc<Self>,
        ids: Vec<usize>,
        index: usize,
        source: Option<usize>,
        q: String,
    ) {
        let Some(ui) = self.ui.upgrade() else { return };
        if index >= ids.len() {
            ui.request.take();
            self.pending.set(false);
            self.translate.set_label(tr!("Перевести", "Translate"));
            return;
        }
        let lang = ids[index];
        let gloss = if lang > 1 && source.unwrap_or(1) == 1 && !ui.config.borrow().remote {
            self.matches
                .borrow()
                .iter()
                .find(|row| row.lang == 0)
                .and_then(|row| row.result.as_ref().ok())
                .and_then(|value| DICT.get()?.english_gloss(&q, value))
        } else {
            None
        };
        let name = match source {
            Some(i) if gloss.is_none() => {
                format!("{} from {}", languages()[lang].1, languages()[i].1)
            }
            _ => languages()[lang].1.to_string(),
        };
        let stop = Arc::new(AtomicBool::new(false));
        let job = stop.clone();
        ui.request.replace(Some(stop.clone()));
        let weak = Rc::downgrade(self);
        let text = q.clone();
        let cfg = ui.config.borrow().clone();
        background(
            move || {
                ai::cancellable(
                    &cfg,
                    &ai::Chat::new(&cfg),
                    &text,
                    Some(ai::Translation {
                        target: &name,
                        english: gloss.as_deref(),
                    }),
                    &job,
                )
            },
            move |answer| {
                if stop.load(Ordering::Acquire) {
                    return;
                }
                let Some(p) = weak.upgrade() else { return };
                p.matches.borrow_mut().push(Translation {
                    lang,
                    result: answer,
                });
                p.render();
                p.request_one(ids, index + 1, source, q)
            },
        )
    }
    fn action(self: &Rc<Self>, cmd: &str) {
        let Some(ui) = self.ui.upgrade() else { return };
        match cmd {
            "send" => self.send(),
            "clear" => {
                self.editor.buffer().set_text("");
                self.editor.grab_focus();
            }
            "dict" => {
                self.show_dict.set(!self.show_dict.get());
                self.lookup()
            }
            "correct" => {
                if let Some(value) = DICT
                    .get()
                    .and_then(|lex| lex.suggestion(text(&self.editor.buffer()).trim()))
                {
                    self.editor.buffer().set_text(&value);
                    self.editor.grab_focus();
                }
            }
            "swap" => {
                let prev = text(&self.editor.buffer());
                let origin = self.source_idx().or_else(|| guess(&prev));
                let row = self
                    .matches
                    .borrow()
                    .get(self.selected.get())
                    .and_then(|x| x.result.as_ref().ok().map(|t| (x.lang, t.clone())));
                let (chosen, translated) =
                    row.unwrap_or((self.primary.selected() as usize, String::new()));
                let dest =
                    origin
                        .filter(|i| *i != chosen)
                        .unwrap_or(if chosen == 0 { 1 } else { 0 });
                self.mutating.set(true);
                self.source.set_selected(chosen as u32 + 1);
                self.primary.set_selected(dest as u32);
                if !translated.is_empty() {
                    self.editor.buffer().set_text(&translated)
                }
                self.mutating.set(false);
                self.changed();
                self.editor.grab_focus();
            }
            "copy" | "paste" => {
                if let Some(value) = self
                    .matches
                    .borrow()
                    .get(self.selected.get())
                    .and_then(|x| x.result.as_ref().ok().cloned())
                {
                    if cmd == "paste" {
                        symbols::transfer(&value, &ui, true, false);
                    } else if run(
                        "timeout",
                        &["4", "wl-copy", "--type", "text/plain;charset=utf-8"],
                        Some(value.as_bytes()),
                    )
                    .is_some()
                    {
                        self.copy.set_label(tr!("Скопировано", "Copied"));
                        let w = self.copy.downgrade();
                        after(1200, move || {
                            if let Some(b) = w.upgrade() {
                                b.set_label(tr!("Копировать", "Copy"))
                            }
                        })
                    } else {
                        ui.say(tr!(
                            "Не удалось скопировать перевод",
                            "Could not copy the translation"
                        ))
                    }
                }
            }
            _ => {}
        }
    }
    pub fn keypress(self: &Rc<Self>, k: gdk::Key, ch: &str, ctrl: bool, shift: bool) -> bool {
        use gdk::Key as K;
        if ctrl && ch == "l" {
            if self.additional.is_active() {
                self.additional.popdown()
            } else {
                self.additional.popup()
            }
            return true;
        }
        if self.additional.is_active() {
            if k == K::Escape {
                self.additional.popdown();
                return true;
            }
            return false;
        }
        if ctrl && matches!(k, K::Return | K::KP_Enter) {
            self.action(if shift { "paste" } else { "copy" });
            return true;
        }
        if ctrl && ch == "r" {
            self.action("swap");
            return true;
        }
        if ctrl && ch == "d" {
            self.action("dict");
            return true;
        }
        if ctrl && ch == "." && self.pending.get() {
            self.action("send");
            return true;
        }
        if k == K::Tab && !shift && self.hint.is_visible() {
            self.action("correct");
            return true;
        }
        if ctrl && matches!(k, K::Up | K::Down) {
            let n = self.matches.borrow().len();
            if n > 0 {
                let i = self.selected.get();
                self.choose(if k == K::Up {
                    (i + n - 1) % n
                } else {
                    (i + 1) % n
                })
            }
            return true;
        }
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify_gloss() {
        let mut d = Lexicon::default();
        d.0[1].insert("дом".into(), vec!["house".into()]);
        assert_eq!(d.english_gloss("дом", "House."), Some("house".into()));
        assert!(d.english_gloss("дом", "wrong").is_none());
        assert!(d.english_gloss("дом", "house\ncomment").is_none());
    }
    #[test]
    fn targets() {
        assert_eq!(choose_targets(0, &[2, 0, 5, 3], None), vec![0, 2, 5]);
        assert_eq!(choose_targets(9, &[0, 2, 9], Some(0)), vec![9, 2]);
        assert_eq!(choose_targets(1, &[], Some(1)), vec![0]);
    }
    #[test]
    fn layout() {
        let mut l = Lexicon::default();
        l.0[1].insert("привет".into(), vec!["hello".into()]);
        assert_eq!(l.suggestion("ghbdtn").as_deref(), Some("привет"));
        assert!(l.suggestion("привет").is_none());
    }
}
