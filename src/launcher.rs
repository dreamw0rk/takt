use super::*;
type Tool = (
    &'static str,
    (&'static str, &'static str),
    &'static str,
    &'static str,
);
const TOOLS: &[Tool] = &[
    (
        "apps",
        ("Приложения", "Applications"),
        "takt-apps-symbolic",
        "applications программы",
    ),
    (
        "windows",
        ("Открытые окна", "Open windows"),
        "takt-windows-symbolic",
        "switch window окна niri",
    ),
    (
        "calendar",
        ("Расписание", "Schedule"),
        "takt-calendar-symbolic",
        "my schedule события agenda календарь calendar встречи",
    ),
    (
        "chat",
        ("Беседа", "Chat"),
        "takt-chat-symbolic",
        "ии ai chatta чат ассистент помощник chat",
    ),
    (
        "notes",
        ("Черновик", "Scratchpad"),
        "takt-notes-symbolic",
        "scratchpad notes блокнот заметки текст запись",
    ),
    (
        "pocket",
        ("Карман", "Pocket"),
        "takt-pocket-symbolic",
        "полка временная файлы перетащить shelf drag drop",
    ),
    (
        "clipboard",
        ("Буфер", "Clipboard"),
        "takt-clipboard-symbolic",
        "clipbawd clipboard история буфер обмена копирование вставить",
    ),
    (
        "emoji",
        ("Символы", "Symbols"),
        "takt-smile-symbolic",
        "эмодзи смайлы знаки юникод emojja emoji стрелки symbols",
    ),
    (
        "translate",
        ("Переводчик", "Translator"),
        "takt-translate-symbolic",
        "lingva translator перевод языки словарь",
    ),
    (
        "more",
        ("Инструменты", "Tools"),
        "takt-tools-symbolic",
        "tools",
    ),
    (
        "links",
        ("Быстрые ссылки", "Quick links"),
        "takt-link-symbolic",
        "quicklinks",
    ),
    (
        "layout",
        ("Управление окнами", "Window management"),
        "takt-layout-symbolic",
        "windows layout",
    ),
    (
        "files",
        ("Файлы и папки", "Files and folders"),
        "takt-folder-symbolic",
        "files поиск",
    ),
    (
        "micro",
        ("Мини-приложения", "Mini apps"),
        "takt-terminal-symbolic",
        "micro-apps",
    ),
    (
        "private",
        ("Беседа без истории", "Private chat"),
        "takt-lock-symbolic",
        "chatta private",
    ),
    (
        "history",
        ("История бесед", "Chat history"),
        "takt-history-symbolic",
        "chat history",
    ),
    (
        "confetti",
        ("Салют", "Confetti"),
        "takt-salute-symbolic",
        "poppa confetti конфетти праздник фейерверк запустить",
    ),
    (
        "salute",
        ("Настроить салют", "Configure confetti"),
        "takt-palette-symbolic",
        "праздник анимация палитра движение",
    ),
    (
        "widgets",
        ("Сводка", "Overview"),
        "takt-widgets-symbolic",
        "виджеты часы календарь загрузка память рабочий стол widga widget",
    ),
    (
        "settings",
        ("Настройки Такта", "Takt settings"),
        "takt-settings-symbolic",
        "settings параметры",
    ),
    (
        "search",
        ("Поиск", "Search"),
        "takt-search-symbolic",
        "launcha калькулятор",
    ),
    (
        "home",
        ("Главное меню", "Main menu"),
        "takt-home-symbolic",
        "selecta",
    ),
];
fn tool_title(tool: &Tool) -> &'static str {
    let (ru, en) = tool.1;
    if i18n::english() { en } else { ru }
}
pub fn title(a: &str) -> &'static str {
    TOOLS.iter().find(|x| x.0 == a).map_or(
        match a {
            "link" | "edit-link" => tr!("Быстрая ссылка", "Quick link"),
            "micro-run" => tr!("Мини-приложение", "Mini app"),
            _ => tr!("Такт", "Takt"),
        },
        tool_title,
    )
}
pub fn available(a: &str) -> bool {
    !(platform::limited()
        && matches!(
            a,
            "apps" | "windows" | "layout" | "files" | "clipboard" | "micro"
        ))
}

pub fn allowed(a: &str) -> bool {
    TOOLS.iter().any(|t| t.0 == a)
}
pub fn action_icon(action: &str) -> &'static str {
    if action == "commands" {
        "takt-terminal-symbolic"
    } else if action == "new" {
        "takt-plus-symbolic"
    } else {
        TOOLS
            .iter()
            .find(|t| t.0 == action)
            .expect("known menu action")
            .2
    }
}

fn tool(a: &str) -> Item {
    let t = TOOLS.iter().find(|x| x.0 == a).unwrap();
    Item::new(tool_title(t), t.2, a, "›").tags(&format!("{} {} {}", (t.1).0, (t.1).1, t.3))
}
fn action_items(c: &Config) -> Vec<Item> {
    c.links
        .iter()
        .enumerate()
        .map(|(i, x)| {
            Item::new(
                &x.name,
                "takt-link-symbolic",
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
                "takt-windows-symbolic",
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
        tr!("Приложение", "Application")
    } else if x.action.starts_with("win:") {
        tr!("Окно", "Window")
    } else if x.action.starts_with("url:file:") {
        if x.icon == "takt-folder-symbolic" {
            tr!("Папка", "Folder")
        } else {
            tr!("Файл", "File")
        }
    } else if x.action.starts_with("link:") {
        tr!("Ссылка", "Link")
    } else if x.action.starts_with("micro:") {
        tr!("Мини-приложение", "Mini app")
    } else if x.action.starts_with("copy:") {
        tr!("Результат", "Result")
    } else {
        tr!("Команда", "Command")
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
            ("app:kitty", tr!("Приложение", "Application")),
            ("calendar", tr!("Команда", "Command")),
            ("win:35", tr!("Окно", "Window")),
            ("copy:5", tr!("Результат", "Result")),
            ("url:file:///abc", tr!("Файл", "File")),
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
            let catalog = apps();
            for (i, x) in catalog.iter().filter(|x| x.hint == "★").take(5).enumerate() {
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
                    catalog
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
                ("K", "pocket"),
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
                if available(a) {
                    rows.push(tool(a).key(k))
                }
            }
        } else {
            for (k, n, a, symbol) in [
                (
                    "1",
                    tr!("Треть экрана", "One third"),
                    "set-column-width 33%",
                    "takt-third-symbolic",
                ),
                (
                    "2",
                    tr!("Половина", "Half"),
                    "set-column-width 50%",
                    "takt-half-symbolic",
                ),
                (
                    "3",
                    tr!("Две трети", "Two thirds"),
                    "set-column-width 67%",
                    "takt-two-thirds-symbolic",
                ),
                (
                    "F",
                    tr!("Развернуть", "Maximize"),
                    "maximize-column",
                    "takt-expand-symbolic",
                ),
                (
                    "C",
                    tr!("По центру", "Center"),
                    "center-window",
                    "takt-center-symbolic",
                ),
                (
                    "N",
                    tr!("На другой монитор", "Move to another display"),
                    "move-window-to-monitor-next",
                    "takt-send-window-symbolic",
                ),
                (
                    "S",
                    tr!("Запомнить раскладку", "Save layout"),
                    "save",
                    "takt-save-symbolic",
                ),
                (
                    "R",
                    tr!("Вернуть раскладку", "Restore layout"),
                    "restore",
                    "takt-restore-symbolic",
                ),
            ] {
                rows.push(Item::new(n, symbol, &format!("niri:{a}"), "").key(k))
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
        if !natural || self.win.has_css_class("windowed") {
            let min = if natural && matches!(self.here().as_str(), "home" | "more" | "layout") {
                let (_, content, _, _) = self.results.measure(V, 346);
                content.clamp(40, height)
            } else {
                height
            };
            self.scroll.set_min_content_height(min)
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
            if x.action.starts_with("app:") {
                l.append(&icon(&x.icon, size));
            } else {
                l.append(&icons::tile(&x.icon, size));
            }
            let title = wrap(&x.name, "caption", if group { 24 } else { 35 });
            title.set_hexpand(true);
            l.append(&title);
            if group {
                if matches!(x.action.as_str(), "more" | "layout") {
                    let arrow = icon("takt-right-symbolic", 13);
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
                    emphasize(
                        &title,
                        &x.name,
                        q.trim_start().trim_start_matches('>').trim(),
                    )
                }
                if x.hint == "★" && !q.is_empty() {
                    let star = icon("takt-star-symbolic", 14);
                    star.add_css_class("mark");
                    star.set_tooltip_text(Some(tr!("В избранном", "In favorites")));
                    l.append(&star)
                }
                if !x.colors.is_empty() {
                    l.append(&commands::swatches(&x.colors));
                }
                if !q.is_empty() || page == "files" {
                    let hint = if (x.action.starts_with("url:file:") && x.hint.len() > 2)
                        || x.action.starts_with("desk:")
                        || x.action.starts_with("selection:")
                    {
                        &x.hint
                    } else {
                        kind(x)
                    };
                    let tag = label(hint, "result-type");
                    tag.set_max_width_chars(18);
                    tag.set_ellipsize(g::pango::EllipsizeMode::Middle);
                    l.append(&tag)
                }
                let enter = icon("takt-right-symbolic", 16);
                enter.add_css_class("enter");
                l.append(&enter);
            } else {
                let t = label(&x.hint, "hint");
                t.set_ellipsize(g::pango::EllipsizeMode::Middle);
                t.set_max_width_chars(14);
                l.append(&t);
            }
            let text = if group {
                tr_format!("{} · клавиша {}", "{} · key {}", x.name, x.key)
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
                let command_mode = self
                    .input
                    .borrow()
                    .as_ref()
                    .is_some_and(|e| e.text().trim_start().starts_with('>'));
                chrome::key_hints(
                    &self.footer,
                    if item.action == "desk:timer/stop" {
                        tr!(
                            "Enter  Завершить     Esc  Назад",
                            "Enter  End focus     Esc  Back"
                        )
                    } else if item.action.starts_with("desk:timer/") {
                        tr!(
                            "Enter  Начать     1–180  Минут",
                            "Enter  Start     1–180  Minutes"
                        )
                    } else if item.action.starts_with("desk:theme/") {
                        tr!(
                            "Enter  Применить тему     Esc  Назад",
                            "Enter  Apply theme     Esc  Back"
                        )
                    } else if item.action.starts_with("selection:") {
                        tr!(
                            "Enter  Вставить выделение без отправки",
                            "Enter  Insert selection without sending"
                        )
                    } else if item.action.starts_with("desk:") {
                        tr!(
                            "Enter  Выполнить     Esc  Назад",
                            "Enter  Run     Esc  Back"
                        )
                    } else if command_mode {
                        tr!("Enter  Открыть     Esc  Назад", "Enter  Open     Esc  Back")
                    } else if item.action.starts_with("copy:") {
                        tr!(
                            "Enter  Скопировать     Esc  Закрыть",
                            "Enter  Copy     Esc  Close"
                        )
                    } else if item.hint == "★" {
                        tr!(
                            "Enter  Открыть     Ctrl D  Открепить     Esc  Закрыть",
                            "Enter  Open     Ctrl D  Unpin     Esc  Close"
                        )
                    } else if item.action.starts_with("app:") {
                        tr!(
                            "Enter  Открыть     Ctrl D  Закрепить     Esc  Закрыть",
                            "Enter  Open     Ctrl D  Pin     Esc  Close"
                        )
                    } else if item.action.starts_with("win:") {
                        tr!(
                            "Enter  Перейти к окну     Esc  Закрыть",
                            "Enter  Switch to window     Esc  Close"
                        )
                    } else {
                        tr!(
                            "Enter  Открыть     Esc  Закрыть",
                            "Enter  Open     Esc  Close"
                        )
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
                        .filter(|x| available(x.0))
                        .map(|x| tool(x.0)),
                );
                base.extend(commands::builtin());
                base.extend(action_items(&config));
                base.extend(tools::micros());
                base.extend(wins());
            }
            "apps" => base = apps(),
            "windows" => base = wins(),
            "links" => {
                base = action_items(&config);
                base.push(Item::new(
                    tr!("Добавить ссылку", "Add link"),
                    "takt-plus-symbolic",
                    "link",
                    "+",
                ));
                self.footer.set_text(tr!(
                    "Ctrl ⇧ ⌫  Удалить     Ctrl E  Изменить",
                    "Ctrl ⇧ ⌫  Delete     Ctrl E  Edit"
                ))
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
                            "takt-history-symbolic",
                            &format!("chat:{}", x.id),
                            "",
                        )
                        .tags(&words),
                    );
                }
                self.footer.set_text(tr!(
                    "Ctrl ⇧ ⌫  Удалить     Ctrl E  Переименовать",
                    "Ctrl ⇧ ⌫  Delete     Ctrl E  Rename"
                ))
            }
            "micro" => base = tools::micros(),
            _ => {}
        }
        let e = entry(
            match p {
                "apps" => tr!("Название приложения", "Application name"),
                "files" => tr!("Имя файла или папки", "File or folder name"),
                "windows" => tr!("Название окна", "Window title"),
                "search" => tr!(
                    "Поиск приложений и файлов · > команды",
                    "Search apps and files · > commands"
                ),
                _ => tr!("Поиск", "Search"),
            },
            "",
        );
        e.add_css_class("search");
        e.update_property(&[g::accessible::Property::Label(tr!("Поиск", "Search"))]);
        let search = line(10);
        search.add_css_class("searchline");
        if matches!(p, "apps" | "search" | "files") {
            search.append(&icon("takt-search-symbolic", 20));

            e.connect_icon_release(|e, pos| {
                if pos == g::EntryIconPosition::Secondary {
                    e.set_text("");
                    e.grab_focus();
                }
            });
            e.connect_changed(|e| {
                e.set_icon_from_icon_name(
                    g::EntryIconPosition::Secondary,
                    (!e.text().is_empty()).then_some("takt-close-symbolic"),
                );
                e.set_icon_tooltip_text(
                    g::EntryIconPosition::Secondary,
                    Some(tr!("Очистить запрос", "Clear search")),
                );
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
        self.filter("");
        if p == "search" {
            self.load_desktop(&e);
        }
    }
    pub(crate) fn filter(self: &App, q: &str) {
        let ticket = self.next();
        let q = q.trim().to_lowercase().replace('ё', "е");
        let p = self.here();
        let commands_only = p == "search" && q.starts_with('>');
        let q = if commands_only {
            q[1..].trim().to_owned()
        } else {
            q
        };
        let alt = swap(&q);
        let cfg = self.config.borrow();
        let mut rows = vec![];
        if p == "search"
            && !commands_only
            && let Some(s) = calc(&q)
        {
            rows.push(Item::new(
                &s,
                "takt-calculator-symbolic",
                &format!("copy:{s}"),
                tr!("Скопировать", "Copy"),
            ))
        }
        let original = self.base.borrow();
        let subset: Vec<Item>;
        let base = if commands_only {
            subset = original
                .iter()
                .filter(|x| commands::is_command(x))
                .cloned()
                .collect();
            &subset
        } else {
            &*original
        };
        let duration = if p == "search" {
            commands::duration(base, &q).or_else(|| commands::duration(base, &alt))
        } else {
            None
        };
        let is_timer = duration.is_some();
        if let Some(timer) = duration {
            rows = timer;
        } else if q.is_empty() {
            rows.extend(base.iter().cloned())
        } else {
            rows.extend(matches_for(
                base,
                &q,
                &alt,
                &cfg,
                matches!(p.as_str(), "search" | "apps"),
            ));
        }
        if commands_only && !is_timer {
            commands::refine(&mut rows, &q, &alt);
        }
        let pending =
            p == "files" || p == "search" && !commands_only && !is_timer && q.chars().count() >= 2;
        self.render(
            &rows,
            if commands_only
                && matches!(
                    q.split_whitespace().next(),
                    Some("тема" | "темы" | "theme" | "themes")
                )
                && !base.iter().any(|x| x.action.starts_with("desk:theme/"))
            {
                tr!(
                    "Нет тем Околицы · проверьте галерею",
                    "No Okolitsa themes · check the gallery"
                )
            } else if is_timer && platform::limited() {
                platform::limited_hint()
            } else if is_timer && base.iter().any(|x| x.action == "desk:timer/stop") {
                tr!(
                    "Фокус уже включён · > фокус стоп",
                    "Focus is active · > focus stop"
                )
            } else if is_timer && !base.iter().any(|x| x.action == "desk:timer/25") {
                tr!(
                    "Фокус недоступен · нужны Niti и systemd",
                    "Focus requires Niti and systemd"
                )
            } else if is_timer
                && [&q, &alt].iter().any(|text| {
                    matches!(
                        text.split_whitespace().nth(1),
                        Some("stop" | "стоп" | "off")
                    )
                })
            {
                tr!("Фокус уже выключен", "Focus is already off")
            } else if is_timer {
                tr!(
                    "Укажите от 1 до 180 минут",
                    "Enter a duration from 1 to 180 minutes"
                )
            } else if pending {
                tr!("Ищу файлы…", "Searching files…")
            } else if p == "history" {
                tr!("История этой модели пуста", "No history for this model")
            } else {
                tr!("Ничего не найдено", "Nothing found")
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
                                    tr!("Файлы не найдены", "No files found")
                                } else {
                                    tr!("Ничего не найдено", "Nothing found")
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
        let floating = self.win.has_css_class("windowed");
        let viewport = if finding && floating {
            if rows.is_empty() {
                126
            } else {
                (rows.len() as i32 * 42).clamp(44, 446)
            }
        } else if finding {
            446
        } else {
            height
        };
        self.viewport(viewport, finding);
        if rows.is_empty() {
            if finding {
                let area = col(5);
                area.add_css_class("no-results");
                area.append(&label(empty, "caption"));
                if !empty.ends_with('…') {
                    area.append(&label(
                        tr!(
                            "Проверьте раскладку или сократите запрос",
                            "Check your keyboard layout or shorten the query"
                        ),
                        "muted",
                    ))
                }
                let command_mode = self
                    .input
                    .borrow()
                    .as_ref()
                    .is_some_and(|e| e.text().trim_start().starts_with('>'));
                chrome::key_hints(
                    &self.footer,
                    if command_mode {
                        tr!("Esc  Назад", "Esc  Back")
                    } else {
                        tr!("Esc  Закрыть", "Esc  Close")
                    },
                );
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
                    let part = match x.action.split(':').next().unwrap_or_default() {
                        "app" if x.hint == "★" => tr!("Избранное", "Favorites"),
                        "app" => tr!("Приложения", "Applications"),
                        "desk" => tr!("Рабочий стол", "Desktop"),
                        "win" => tr!("Окна", "Windows"),
                        "link" => tr!("Ссылки", "Links"),
                        "micro" => tr!("Мини-приложения", "Mini apps"),
                        "url" => tr!("Файлы и папки", "Files and folders"),
                        _ => tr!("Команды", "Commands"),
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
        self.select(0);
        if finding && floating {
            let width = self.panel.width_request();
            let (_, natural, _, _) = self.panel.measure(V, width);
            self.win.set_default_size(width, natural);
        }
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
                self.say(tr!(
                    "Не удалось изменить избранное",
                    "Could not update favorites"
                ));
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
        c.append(&label(
            tr!("Удалить выбранную запись?", "Delete the selected item?"),
            "",
        ));
        let weak = confirm.downgrade();
        c.append(&btn(
            tr!("Удалить", "Delete"),
            "primary",
            move || {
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
            },
        ));
        confirm.set_child(Some(&c));
        confirm.set_parent(&self.head);
        confirm.connect_closed(|w| w.unparent());
        confirm.popup()
    }
}
impl Ui {
    pub fn act(self: &App, a: &str) {
        if a == "commands" {
            self.command_prompt("");
            return;
        }
        if let Some(id) = a.strip_prefix("desk:") {
            self.desktop_action(id);
            return;
        }
        if let Some(target) = a.strip_prefix("selection:") {
            self.selection_action(target);
            return;
        }
        if matches!(a, "date:today" | "date:tomorrow") {
            let today = Local::now().date_naive();
            self.date.set(if a == "date:tomorrow" {
                today.succ_opt().unwrap_or(today)
            } else {
                today
            });
            self.go("calendar");
            return;
        }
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
            "pocket" => std::env::current_exe()
                .is_ok_and(|path| Command::new(path).arg("pocket").spawn().is_ok()),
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
                    if platform::sandbox() {
                        platform::launch(id)
                    } else {
                        gio_unix::DesktopAppInfo::new(&format!("{id}.desktop"))
                            .is_some_and(|d| d.launch(&[], None::<&gdk::AppLaunchContext>).is_ok())
                    }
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
            self.say(tr!(
                "Не удалось выполнить действие",
                "Could not complete the action"
            ))
        }
    }
}
