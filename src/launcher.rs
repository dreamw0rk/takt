use super::*;
const TOOLS: &[(&str, &str, &str, &str)] = &[
    (
        "apps",
        "Приложения",
        "view-app-grid",
        "applications программы",
    ),
    (
        "windows",
        "Открытые окна",
        "focus-windows",
        "switch window окна niri",
    ),
    (
        "calendar",
        "Расписание",
        "x-office-calendar",
        "my schedule события agenda календарь calendar встречи",
    ),
    (
        "chat",
        "Беседа",
        "dialog-information",
        "ии ai chatta чат ассистент помощник chat",
    ),
    (
        "notes",
        "Черновик",
        "accessories-text-editor",
        "scratchpad notes блокнот заметки текст запись",
    ),
    (
        "clipboard",
        "Буфер",
        "edit-paste",
        "clipbawd clipboard история буфер обмена копирование вставить",
    ),
    (
        "emoji",
        "Символы",
        "face-smile",
        "эмодзи смайлы знаки юникод emojja emoji стрелки symbols",
    ),
    (
        "translate",
        "Переводчик",
        "preferences-desktop-locale",
        "lingva translator перевод языки словарь",
    ),
    ("more", "Инструменты", "applications-utilities", "tools"),
    ("links", "Быстрые ссылки", "web-browser", "quicklinks"),
    ("layout", "Управление окнами", "view-grid", "windows layout"),
    ("files", "Файлы и папки", "folder", "files поиск"),
    (
        "micro",
        "Мини-приложения",
        "utilities-terminal",
        "micro-apps",
    ),
    (
        "private",
        "Беседа без истории",
        "changes-prevent",
        "chatta private",
    ),
    (
        "history",
        "История бесед",
        "document-open-recent",
        "chat history",
    ),
    (
        "confetti",
        "Салют",
        "starred",
        "poppa confetti конфетти праздник фейерверк запустить",
    ),
    (
        "salute",
        "Настроить салют",
        "preferences-color",
        "праздник анимация палитра движение",
    ),
    (
        "widgets",
        "Сводка",
        "preferences-desktop-display",
        "виджеты часы календарь загрузка память рабочий стол widga widget",
    ),
    (
        "settings",
        "Настройки Такта",
        "preferences-system",
        "settings параметры",
    ),
    ("search", "Поиск", "system-search", "launcha калькулятор"),
    ("home", "Главное меню", "go-home", "selecta"),
];
pub fn title(a: &str) -> &'static str {
    TOOLS.iter().find(|x| x.0 == a).map_or(
        match a {
            "link" | "edit-link" => "Быстрая ссылка",
            "micro-run" => "Мини-приложение",
            _ => "Такт",
        },
        |x| x.1,
    )
}
pub fn allowed(a: &str) -> bool {
    TOOLS.iter().any(|t| t.0 == a)
}
fn tool(a: &str) -> Item {
    let t = TOOLS.iter().find(|x| x.0 == a).unwrap();
    Item::new(t.1, &format!("{}-symbolic", t.2), a, "›").tags(t.3)
}
fn action_items(c: &Config) -> Vec<Item> {
    c.links
        .iter()
        .enumerate()
        .map(|(i, x)| {
            Item::new(
                &x.name,
                "web-browser-symbolic",
                &format!("link:{i}"),
                &x.alias,
            )
            .tags(&x.alias)
        })
        .collect()
}
fn wins() -> Vec<Item> {
    windows()
        .iter()
        .map(|w| {
            let app = w["app_id"].as_str().unwrap_or("Niri");
            Item::new(
                w["title"].as_str().unwrap_or(app),
                "focus-windows-symbolic",
                &format!("win:{}", w["id"]),
                app.rsplit('.').next().unwrap_or(app),
            )
            .tags(app)
        })
        .collect()
}
fn section(v: &g::Box, name: &str) {
    let text = label(name, "section");
    v.append(&text);
}

fn kind(x: &Item) -> &'static str {
    if x.action.starts_with("app:") {
        "Приложение"
    } else if x.action.starts_with("win:") {
        "Окно"
    } else if x.action.starts_with("url:file:") {
        if x.icon == "folder-symbolic" {
            "Папка"
        } else {
            "Файл"
        }
    } else if x.action.starts_with("link:") {
        "Ссылка"
    } else if x.action.starts_with("micro:") {
        "Мини-приложение"
    } else if x.action.starts_with("copy:") {
        "Результат"
    } else {
        "Команда"
    }
}

fn matches_for(base: &[Item], q: &str, alt: &str, cfg: &Config, prefer_literal: bool) -> Vec<Item> {
    let mut scored: Vec<_> = base
        .iter()
        .filter_map(|x| {
            rank(x, q, alt).map(|score| {
                (
                    score,
                    std::cmp::Reverse(*cfg.uses.get(&x.action).unwrap_or(&0)),
                    x,
                )
            })
        })
        .collect();
    // Scores 0..=7 are literal matches (name, substring, words or alias).
    // Only use scattered letters and typos when no literal candidate exists.
    if prefer_literal && scored.iter().any(|row| row.0 < 8) {
        scored.retain(|row| row.0 < 8)
    }
    scored.sort_by_key(|row| (row.0, row.1));
    scored.into_iter().map(|(_, _, x)| x.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn literal_first_and_fuzzy_fallback() {
        let data = vec![
            tool("calendar"),
            Item::new("Калена", "", "", ""),
            Item::new("Кабельный", "", "", ""),
            Item::new("Галерея", "", "", ""),
        ];
        let find = |q: &str| matches_for(&data, q, &swap(q), &Config::default(), true);
        assert_eq!(find("кален").len(), 2);
        assert_eq!(find("rfkty").len(), 2);
        assert_eq!(find("глря")[0].name, "Галерея");
        assert_eq!(find("галеряя")[0].name, "Галерея");
        assert_eq!(find("ufkthtz")[0].name, "Галерея");
        assert!(find("zzzznotfound").is_empty());
    }
    #[test]
    fn search_types() {
        for (action, expected) in [
            ("app:kitty", "Приложение"),
            ("calendar", "Команда"),
            ("win:35", "Окно"),
            ("copy:5", "Результат"),
            ("url:file:///abc", "Файл"),
        ] {
            assert_eq!(kind(&Item::new("", "", action, "")), expected)
        }
    }
}

fn emphasize(title: &g::Label, text: &str, query: &str) {
    let query = query.trim().to_lowercase().replace('ё', "е");
    if query.is_empty() {
        return;
    }
    let normalized = text.to_lowercase().replace('ё', "е");
    for needle in [&query, &swap(&query)] {
        let Some((before, _)) = normalized.split_once(needle) else {
            continue;
        };
        let from = before.chars().count();
        let to = from + needle.chars().count();
        let Some((a, _)) = text.char_indices().nth(from) else {
            return;
        };
        let b = text.char_indices().nth(to).map_or(text.len(), |v| v.0);
        // Markup must never interpret a filename or a window title as XML.
        title.set_markup(&format!(
            "{}<span weight='medium'>{}</span>{}",
            glib::markup_escape_text(&text[..a]),
            glib::markup_escape_text(&text[a..b]),
            glib::markup_escape_text(&text[b..])
        ));
        break;
    }
}

impl Ui {
    pub fn groups(self: &App, p: &str) {
        let mut rows = vec![];
        let c = self.config.borrow();
        if p == "home" {
            for (i, x) in apps().iter().filter(|x| x.hint == "★").take(5).enumerate() {
                rows.push(x.clone().key(&["T", "F", "S", "P", "G"][i]))
            }
            for (key, a) in [("C", "calendar"), ("I", "chat"), ("M", "more")] {
                rows.push(tool(a).key(key))
            }
            for (k, a) in &c.bindings {
                if k.len() != 1 || !k.chars().all(|x| x.is_ascii_alphanumeric()) {
                    continue;
                }
                let x = if allowed(a) {
                    Some(tool(a))
                } else {
                    self.apps
                        .iter()
                        .chain(action_items(&c).iter())
                        .chain(tools::micros().iter())
                        .find(|x| &x.action == a)
                        .cloned()
                };
                if let Some(x) = x {
                    if let Some(y) = rows.iter_mut().find(|x| x.key.eq_ignore_ascii_case(k)) {
                        *y = x.key(k)
                    } else {
                        rows.push(x.key(k))
                    }
                }
            }
        } else if p == "more" {
            for (k, a) in [
                ("A", "apps"),
                ("O", "windows"),
                ("N", "notes"),
                ("V", "clipboard"),
                ("E", "emoji"),
                ("L", "translate"),
                ("Q", "links"),
                ("W", "layout"),
                ("F", "files"),
                ("X", "micro"),
                ("P", "private"),
                ("H", "history"),
                ("B", "confetti"),
                ("R", "salute"),
                ("D", "widgets"),
                ("S", "settings"),
            ] {
                rows.push(tool(a).key(k))
            }
        } else {
            for (k, n, a) in [
                ("1", "Треть экрана", "set-column-width 33%"),
                ("2", "Половина", "set-column-width 50%"),
                ("3", "Две трети", "set-column-width 67%"),
                ("F", "Развернуть", "maximize-column"),
                ("C", "По центру", "center-window"),
                ("N", "На другой монитор", "move-window-to-monitor-next"),
                ("S", "Запомнить раскладку", "save"),
                ("R", "Вернуть раскладку", "restore"),
            ] {
                rows.push(Item::new(n, "view-grid-symbolic", &format!("niri:{a}"), "").key(k))
            }
        }
        let v = col(1);
        if p == "more" {
            v.add_css_class("tools-list");
        }
        let divider = if p == "home" {
            rows.iter().take_while(|x| x.hint == "★").count()
        } else {
            0
        };
        for (index, x) in rows.iter().enumerate() {
            if divider > 0 && index == divider {
                let rule = g::Separator::new(H);
                rule.add_css_class("group-rule");
                v.append(&rule)
            }
            v.append(&self.row(x, true));
        }
        self.results.append(&v);
        self.viewport(594, true);
        self.body.append(&self.scroll);
        self.rows.replace(rows);
    }
    fn viewport(&self, height: i32, natural: bool) {
        self.scroll.set_min_content_height(-1);
        self.scroll.set_max_content_height(height);
        self.scroll.set_propagate_natural_height(natural);
        if !natural {
            self.scroll.set_min_content_height(height)
        }
        self.scroll.vadjustment().set_value(0.);
    }
    fn row(self: &App, x: &Item, group: bool) -> g::Button {
        let b = self.action("", &x.action, if group { "keyrow" } else { "choice" });
        b.set_focusable(false);
        {
            let l = line(12);
            let page = self.here();
            let finding = matches!(page.as_str(), "search" | "apps" | "files");
            let size = if group { 20 } else { 22 };
            if let Some(i) = glyph(&x.action, size) {
                if !group {
                    i.add_css_class("mark");
                }
                l.append(&i)
            } else {
                l.append(&icon(&x.icon, size))
            }
            let title = wrap(&x.name, "caption", if group { 24 } else { 35 });
            title.set_hexpand(true);
            l.append(&title);
            if group {
                if matches!(x.action.as_str(), "more" | "layout") {
                    let arrow = icon("go-next-symbolic", 13);
                    arrow.add_css_class("muted");
                    l.append(&arrow)
                }
                l.append(&chrome::cap(&x.key));
                b.set_tooltip_text(Some(&format!("{} · {}", x.name, x.key)))
            } else if finding {
                let q = self
                    .input
                    .borrow()
                    .as_ref()
                    .map(|e| e.text())
                    .unwrap_or_default();
                if !q.is_empty() {
                    emphasize(&title, &x.name, &q)
                }
                if x.hint == "★" && !q.is_empty() {
                    let star = icon("starred-symbolic", 14);
                    star.add_css_class("mark");
                    star.set_tooltip_text(Some("В избранном"));
                    l.append(&star)
                }
                if !q.is_empty() || page == "files" {
                    let hint = if x.action.starts_with("url:file:") && x.hint.len() > 2 {
                        &x.hint
                    } else {
                        kind(x)
                    };
                    let tag = label(hint, "result-type");
                    tag.set_max_width_chars(18);
                    tag.set_ellipsize(g::pango::EllipsizeMode::Middle);
                    l.append(&tag)
                }
                let enter = icon("go-next-symbolic", 16);
                enter.add_css_class("enter");
                l.append(&enter);
            } else {
                let t = label(&x.hint, "hint");
                t.set_ellipsize(g::pango::EllipsizeMode::Middle);
                t.set_max_width_chars(14);
                l.append(&t);
            }
            let text = if group {
                format!("{} · клавиша {}", x.name, x.key)
            } else {
                format!("{}, {}", x.name, kind(x))
            };
            if finding || group {
                b.update_property(&[g::accessible::Property::Label(&text)]);
            }
            b.set_child(Some(&l));
        }
        self.buttons.borrow_mut().push(b.clone());
        b
    }
    pub fn select(&self, i: usize) {
        let buttons = self.buttons.borrow();
        if buttons.is_empty() {
            return;
        }
        let i = i.min(buttons.len() - 1);
        for (j, b) in buttons.iter().enumerate() {
            b.update_state(&[g::accessible::State::Selected(Some(j == i))]);
            b.remove_css_class("chosen");
            b.remove_css_class("active");
            if j == i {
                b.add_css_class(if b.has_css_class("keyrow") {
                    "active"
                } else {
                    "chosen"
                })
            }
        }
        self.cursor.set(i);
        if matches!(self.here().as_str(), "search" | "apps" | "files") {
            if let Some(item) = self.rows.borrow().get(i) {
                chrome::key_hints(
                    &self.footer,
                    if item.action.starts_with("copy:") {
                        "Enter  Скопировать     Esc  Закрыть"
                    } else if item.hint == "★" {
                        "Enter  Открыть     Ctrl D  Открепить     Esc  Закрыть"
                    } else if item.action.starts_with("app:") {
                        "Enter  Открыть     Ctrl D  Закрепить     Esc  Закрыть"
                    } else if item.action.starts_with("win:") {
                        "Enter  Перейти к окну     Esc  Закрыть"
                    } else {
                        "Enter  Открыть     Esc  Закрыть"
                    },
                );
            }
        }
        if self.scroll.parent().is_some() {
            let adj = self.scroll.vadjustment();
            if let Some(r) = buttons[i].compute_bounds(&self.results) {
                adj.clamp_page(r.y() as f64, (r.y() + r.height()) as f64)
            }
        }
    }
    pub fn search(self: &App, p: &str) {
        let config = self.config.borrow();
        let mut base = vec![];
        match p {
            "search" => {
                base.extend(apps());
                base.extend(
                    TOOLS
                        .iter()
                        .take_while(|x| x.0 != "search")
                        .map(|x| tool(x.0)),
                );
                base.extend(action_items(&config));
                base.extend(tools::micros());
                base.extend(wins());
            }
            "apps" => base = apps(),
            "windows" => base = wins(),
            "links" => {
                base = action_items(&config);
                base.push(Item::new(
                    "Добавить ссылку",
                    "list-add-symbolic",
                    "link",
                    "+",
                ));
                self.footer
                    .set_text("Ctrl ⇧ ⌫  Удалить     Ctrl E  Изменить")
            }
            "history" => {
                for x in ai::history(&config) {
                    let words = x
                        .messages
                        .iter()
                        .filter_map(|x| x["content"].as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    base.push(
                        Item::new(
                            &x.title,
                            "document-open-recent-symbolic",
                            &format!("chat:{}", x.id),
                            "",
                        )
                        .tags(&words),
                    );
                }
                self.footer
                    .set_text("Ctrl ⇧ ⌫  Удалить     Ctrl E  Переименовать")
            }
            "micro" => base = tools::micros(),
            _ => {}
        }
        let e = entry(
            match p {
                "apps" => "Название приложения",
                "files" => "Имя файла или папки",
                "windows" => "Название окна",
                "search" => "Поиск приложений, команд и файлов",
                _ => "Поиск",
            },
            "",
        );
        e.add_css_class("search");
        e.update_property(&[g::accessible::Property::Label("Поиск")]);
        let search = line(10);
        search.add_css_class("searchline");
        if matches!(p, "apps" | "search" | "files") {
            search.append(&icon("system-search-symbolic", 20));

            e.connect_icon_release(|e, pos| {
                if pos == g::EntryIconPosition::Secondary {
                    e.set_text("");
                    e.grab_focus();
                }
            });
            e.connect_changed(|e| {
                e.set_icon_from_icon_name(
                    g::EntryIconPosition::Secondary,
                    (!e.text().is_empty()).then_some("edit-clear-symbolic"),
                );
                e.set_icon_tooltip_text(g::EntryIconPosition::Secondary, Some("Очистить запрос"));
            });
        }
        search.append(&e);
        self.body.append(&search);
        self.body.append(&self.scroll);
        self.base.replace(base);
        self.input.replace(Some(e.clone()));
        let u = self.clone();
        e.connect_changed(move |e| u.filter(e.text().as_str()));
        e.grab_focus();
        self.filter("")
    }
    fn filter(self: &App, q: &str) {
        let ticket = self.next();
        let q = q.trim().to_lowercase().replace('ё', "е");
        let alt = swap(&q);
        let p = self.here();
        let cfg = self.config.borrow();
        let mut rows = vec![];
        if p == "search"
            && let Some(s) = calc(&q)
        {
            rows.push(Item::new(
                &s,
                "accessories-calculator-symbolic",
                &format!("copy:{s}"),
                "Скопировать",
            ))
        }
        let base = self.base.borrow();
        if q.is_empty() {
            rows.extend(base.iter().cloned())
        } else {
            rows.extend(matches_for(
                &base,
                &q,
                &alt,
                &cfg,
                matches!(p.as_str(), "search" | "apps"),
            ))
        }
        let pending = p == "files" || p == "search" && q.chars().count() >= 2;
        self.render(
            &rows,
            if pending {
                "Ищу файлы…"
            } else if p == "history" {
                "История этой модели пуста"
            } else {
                "Ничего не найдено"
            },
        );
        if pending {
            let u = self.clone();
            after(140, move || {
                if u.ticket.get() != ticket {
                    return;
                }
                background(
                    move || files(&q),
                    move |items| {
                        if u.ticket.get() == ticket && (!items.is_empty() || rows.is_empty()) {
                            rows.extend(items);
                            let i = u.cursor.get();
                            u.render(
                                &rows,
                                if u.here() == "files" {
                                    "Файлы не найдены"
                                } else {
                                    "Ничего не найдено"
                                },
                            );
                            u.select(i)
                        }
                    },
                )
            })
        }
    }
    fn render(self: &App, rows: &[Item], empty: &str) {
        self.buttons.borrow_mut().clear();
        clear(&self.results);
        self.scroll.vadjustment().set_value(0.);
        let height = (rows.len() as i32 * 40).clamp(40, 400);
        let page = self.here();
        let finding = matches!(page.as_str(), "search" | "apps" | "files");
        self.viewport(if finding { 446 } else { height }, finding);
        if rows.is_empty() {
            if finding {
                let area = col(5);
                area.add_css_class("no-results");
                area.append(&label(empty, "caption"));
                if !empty.ends_with('…') {
                    area.append(&label("Проверьте раскладку или сократите запрос", "muted"))
                }
                chrome::key_hints(&self.footer, "Esc  Закрыть");
                self.results.append(&area)
            } else {
                self.results.append(&label(empty, "muted"))
            }
        }
        {
            let browse = finding
                && self
                    .input
                    .borrow()
                    .as_ref()
                    .is_some_and(|e| e.text().trim().is_empty());
            let mut last = "";
            for x in rows.iter().take(250) {
                if browse {
                    let part = match kind(x) {
                        "Приложение" if x.hint == "★" => "Избранное",
                        "Приложение" => "Приложения",
                        "Команда" => "Команды",
                        "Окно" => "Окна",
                        "Ссылка" => "Ссылки",
                        "Мини-приложение" => "Мини-приложения",
                        _ => "Файлы и папки",
                    };
                    if part != last {
                        section(&self.results, part);
                        last = part
                    }
                }
                self.results.append(&self.row(x, false))
            }
        }
        self.rows.replace(
            rows.iter()
                .take(self.buttons.borrow().len())
                .cloned()
                .collect(),
        );
        self.select(0)
    }
    pub fn pin(self: &App) {
        let Some(x) = self.rows.borrow().get(self.cursor.get()).cloned() else {
            return;
        };
        if let Some(id) = x.action.strip_prefix("app:") {
            let op = if pins().contains(&id.to_owned()) {
                "unpin"
            } else {
                "pin"
            };
            if out("niti-appgrid", &[op, id]) != "OK" {
                self.say("Не удалось изменить избранное");
                return;
            }
            let pins = pins();
            for x in self.base.borrow_mut().iter_mut() {
                if let Some(id) = x.action.strip_prefix("app:") {
                    x.hint = if pins.contains(&id.to_string()) {
                        "★"
                    } else {
                        ""
                    }
                    .into()
                }
            }
            self.base.borrow_mut().sort_by_key(|item| {
                if let Some(id) = item.action.strip_prefix("app:") {
                    pins.iter().position(|v| v == id).unwrap_or(pins.len())
                } else {
                    pins.len() + 1
                }
            });
            let q = self.input.borrow().as_ref().unwrap().text();
            self.filter(&q);
            let idx = self
                .rows
                .borrow()
                .iter()
                .position(|v| v.action == x.action)
                .unwrap_or(0);
            self.select(idx);
            // The new section positions are only available after GTK layout.
            let weak = Rc::downgrade(self);
            let ticket = self.ticket.get();
            after(34, move || {
                if let Some(ui) = weak.upgrade()
                    && ui.ticket.get() == ticket
                {
                    ui.select(ui.cursor.get())
                }
            });
        }
    }
    pub fn delete_selected(self: &App) {
        let Some(x) = self.rows.borrow().get(self.cursor.get()).cloned() else {
            return;
        };
        let p = self.here();
        let u = self.clone();
        if !matches!(p.as_str(), "links" | "history") {
            return;
        }
        let confirm = g::Popover::new();
        let c = col(8);
        c.append(&label("Удалить выбранную запись?", ""));
        let weak = confirm.downgrade();
        c.append(&btn("Удалить", "primary", move || {
            if let Some(t) = weak.upgrade() {
                t.popdown()
            }
            if let Some(id) = x.action.strip_prefix("chat:") {
                let _ = fs::remove_file(data("chats").join(format!("{id}.json")));
            } else if let Some(n) = x
                .action
                .strip_prefix("link:")
                .and_then(|s| s.parse::<usize>().ok())
            {
                u.update(|c| {
                    c.links.remove(n);
                });
            }
            u.show(&p)
        }));
        confirm.set_child(Some(&c));
        confirm.set_parent(&self.head);
        confirm.connect_closed(|w| w.unparent());
        confirm.popup()
    }
}
impl Ui {
    pub fn act(self: &App, a: &str) {
        let ok = match a {
            "new" => {
                self.chat.replace(ai::Chat::new(&self.config.borrow()));
                self.draft.borrow_mut().clear();
                self.go(if self.here() == "private" {
                    "private"
                } else {
                    "chat"
                });
                return;
            }
            "confetti" => Command::new(std::env::current_exe().unwrap())
                .arg("confetti")
                .spawn()
                .is_ok(),
            _ if a.starts_with("app:") => {
                let id = &a[4..];
                let already = windows().into_iter().find(|w| w["app_id"] == id);
                let ok = if let Some(w) = already {
                    run(
                        "niri",
                        &[
                            "msg",
                            "action",
                            "focus-window",
                            "--id",
                            &w["id"].to_string(),
                        ],
                        None,
                    )
                    .is_some()
                } else {
                    gio_unix::DesktopAppInfo::new(&format!("{id}.desktop"))
                        .is_some_and(|d| d.launch(&[], None::<&gdk::AppLaunchContext>).is_ok())
                };
                if ok {
                    self.update(|c| {
                        *c.uses.entry(a.into()).or_default() += 1;
                    });
                }
                ok
            }
            _ if a.starts_with("win:") => run(
                "niri",
                &["msg", "action", "focus-window", "--id", &a[4..]],
                None,
            )
            .is_some(),
            _ if a.starts_with("niri:") => tools::layout(&a[5..]),
            _ if a.starts_with("url:") => {
                gio::AppInfo::launch_default_for_uri(&a[4..], None::<&gdk::AppLaunchContext>)
                    .is_ok()
            }
            _ if a.starts_with("copy:") => {
                let s = &a[5..];
                run("wl-copy", &[], Some(s.as_bytes())).is_some()
            }
            _ if a.starts_with("link:") => {
                let c = self.config.borrow();
                a[5..]
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| c.links.get(i))
                    .and_then(|x| open_url(&x.url))
                    .is_some_and(|url| {
                        gio::AppInfo::launch_default_for_uri(&url, None::<&gdk::AppLaunchContext>)
                            .is_ok()
                    })
            }
            _ if a.starts_with("chat:") => {
                let chat = ai::history(&self.config.borrow())
                    .into_iter()
                    .find(|x| x.id == a[5..]);
                if let Some(chat) = chat {
                    self.draft.borrow_mut().clear();
                    self.chat.replace(chat);
                    self.go("chat");
                    return;
                }
                false
            }
            _ if a.starts_with("micro:") => {
                self.go(a);
                return;
            }
            _ => {
                if allowed(a) || a == "link" {
                    self.go(a);
                    return;
                }
                false
            }
        };
        if ok {
            self.close();
        } else {
            self.say("Не удалось выполнить действие")
        }
    }
}
fn glyph(action: &str, size: i32) -> Option<g::DrawingArea> {
    let path = match action {
        "apps" => "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z",
        "windows" => "M9 8V4h12v12h-4M3 9h13v11H3zM3 12h13",
        "calendar" => {
            "M5 5h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V7q0-2 2-2M7 3v4m10-4v4M3 10h18M7 14h2m3 0h2m-7 3h2"
        }
        "chat" | "private" => {
            "M17 4H6a3 3 0 0 0-3 3v9a3 3 0 0 0 3 3h1v3l5-3h6a3 3 0 0 0 3-3V9M8 10h3m-3 4h7M17 1q0 5 5 5-5 0-5 5 0-5-5-5 5 0 5-5Z"
        }
        "notes" => "M5 3h14v18H5zM3 8h4m-4 4h4m-4 4h4M11 8h5m-5 4h5m-5 4h3",
        "clipboard" => {
            "M9 5H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-3M9 3h6v4H9zM8 12h8m-8 4h5"
        }
        "emoji" => "M21.5 12a9.5 9.5 0 1 1-19 0 9.5 9.5 0 1 1 19 0M8 14q4 5 8 0M9 9v1m6-1v1",
        "translate" => "M2 6h12m-6-3v3m4 0Q11 14 3 17M5 9q2 4 6 6m1 6 5-12 5 12m-8-4h6",
        "more" => {
            "M4 4h6v6H4zM14 7a3 3 0 1 1 6 0 3 3 0 1 1-6 0M4 17a3 3 0 1 1 6 0 3 3 0 1 1-6 0m10 0h6m-3-3v6"
        }
        "layout" => "M3 4h18v16H3zM12 4v16m0-8h9",
        "confetti" => "M4 20l4-13 9 9zM14 7l1-4m2 7 4-2M7 12l5 5M20 3h1m0 11h1",
        "links" => {
            "M8 14L6 16a3 3 0 0 0 4 4l5-5a3 3 0 0 0 0-4M16 10l2-2a3 3 0 0 0-4-4l-5 5a3 3 0 0 0 0 4"
        }
        _ => return None,
    };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24"><path d="{path}" fill="none" stroke="white" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
    );
    let loader = g::gdk_pixbuf::PixbufLoader::with_type("svg").ok()?;
    loader.write(svg.as_bytes()).ok()?;
    loader.close().ok()?;
    let buf = loader.pixbuf()?;
    let v = g::DrawingArea::new();
    v.set_valign(Align::Center);
    v.set_content_width(size);
    v.set_content_height(size);
    v.add_css_class("muted");
    v.set_draw_func(move |v, cr, _, _| {
        let c = v.color();
        cr.scale(size as f64 / 48., size as f64 / 48.);
        cr.set_source_pixbuf(&buf, 0., 0.);
        let mask = cr.source();
        cr.set_source_rgba(c.red() as f64, c.green() as f64, c.blue() as f64, 1.);
        let _ = cr.mask(&mask);
    });
    Some(v)
}
