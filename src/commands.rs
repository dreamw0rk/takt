//! Search routing. The desktop provider receives only a validated action ID.
//! Never interpolate search text into shell commands or send it to a service.
use super::*;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Deserialize)]
struct Catalogue {
    version: u8,
    commands: Vec<DesktopAction>,
}

#[derive(Deserialize)]
struct DesktopAction {
    id: String,
    ru: String,
    en: String,
    icon: String,
    #[serde(default)]
    keywords: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    colors: Vec<String>,
    #[serde(default)]
    remaining: u32,
}

fn valid_id(id: &str) -> bool {
    let Some((kind, name)) = id.split_once('/') else {
        return false;
    };
    matches!(
        kind,
        "settings" | "wall" | "theme" | "niri" | "updates" | "timer" | "popup"
    ) && !name.is_empty()
        && name.len() <= 96
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

fn icon_for(icon: &str) -> &'static str {
    match icon {
        "palette" => "takt-palette-symbolic",
        "image" | "camera" => "takt-image-symbolic",
        "calendar" => "takt-calendar-symbolic",
        "display" | "monitor" => "takt-display-symbolic",
        "keys" | "keyboard" => "takt-keys-symbolic",
        "windows" => "takt-windows-symbolic",
        "right" => "takt-right-symbolic",
        "left" => "takt-left-symbolic",
        "update" => "takt-update-symbolic",
        "sliders" => "takt-sliders-symbolic",
        "moon" => "takt-focus-symbolic",
        _ => "takt-settings-symbolic",
    }
}

fn parse(bytes: &[u8]) -> Vec<Item> {
    let Ok(list) = serde_json::from_slice::<Catalogue>(bytes) else {
        return vec![];
    };
    if list.version != 1 {
        return vec![];
    }
    let mut seen = HashSet::new();
    list.commands
        .into_iter()
        .take(256)
        .filter_map(|row| {
            if !valid_id(&row.id) || !seen.insert(row.id.clone()) {
                return None;
            }
            let name = if i18n::english() { &row.en } else { &row.ru };
            if name.trim().is_empty() || name.len() > 384 || name.chars().any(char::is_control) {
                return None;
            }
            let hint = if row.id.starts_with("theme/") {
                if row.active {
                    tr!("Текущая тема", "Active theme")
                } else {
                    tr!("Тема", "Theme")
                }
            } else if row.id.starts_with("timer/") {
                tr!("Уведомления", "Notifications")
            } else if row.id.starts_with("settings/") {
                tr!("Настройки Niri", "Niri Settings")
            } else if row.id.starts_with("wall/") {
                tr!("Околица", "Okolitsa")
            } else {
                tr!("Рабочий стол", "Desktop")
            };
            let mut item = Item::new(name, icon_for(&row.icon), &format!("desk:{}", row.id), hint)
                .tags(&format!("{} {} {}", row.ru, row.en, row.keywords));
            if row.id == "timer/stop" && row.remaining > 0 {
                item.hint = tr_format!("Осталось {} мин", "{} min left", row.remaining);
            }
            if row.id.starts_with("theme/") {
                item.colors = row
                    .colors
                    .iter()
                    .take(4)
                    .filter_map(|c| {
                        let hex = c.strip_prefix('#')?;
                        if hex.len() != 6 {
                            return None;
                        }
                        u32::from_str_radix(hex, 16).ok()
                    })
                    .collect();
            }
            Some(item)
        })
        .collect()
}

// Both builds execute the same embedded host adapter. Only a validated ID is
// sent on activation. The theme provider never receives the user's query.
const SESSION: &str = concat!(
    include_str!("session.py"),
    "\nraise SystemExit(main(sys.argv[1:], r'''",
    include_str!("focus_worker.py"),
    "'''))\n"
);

fn call(request: &str) -> Option<Vec<u8>> {
    if platform::limited() {
        return None;
    }
    let mut args = vec!["-I", "-B", "-c", SESSION];
    match request {
        "list" | "themes" => args.push(request),
        id if valid_id(id) => args.extend(["run", id, if i18n::english() { "en" } else { "ru" }]),
        _ => return None,
    }
    run("python3", &args, None)
}

fn desktop(source: &str) -> Vec<Item> {
    let themes = source == "themes";
    let mut items = call(source).map_or_else(Vec::new, |bytes| parse(&bytes));
    items.retain(|row| {
        themes == (row.action.starts_with("desk:theme/") || row.action.starts_with("desk:wall/"))
    });
    items
}

pub fn diagnostics() {
    for source in ["list", "themes"] {
        for item in desktop(source) {
            println!("{}", item.action);
        }
    }
}

pub fn focus_cli(args: &[String]) -> glib::ExitCode {
    let arg = match args {
        [] => "status",
        [arg] => arg.as_str(),
        _ => return 2.into(),
    };
    if !matches!(arg, "stop" | "status")
        && !(arg.len() <= 3
            && arg.bytes().all(|b| b.is_ascii_digit())
            && arg.parse::<u16>().is_ok_and(|v| (1..=180).contains(&v)))
    {
        eprintln!(
            "{}",
            tr!(
                "Укажите 1–180 минут, status или stop",
                "Use 1–180 minutes, status or stop"
            )
        );
        return 2.into();
    }
    if let Some(result) = call(&format!("timer/{arg}")) {
        print!("{}", String::from_utf8_lossy(&result));
        0.into()
    } else {
        eprintln!(
            "{}",
            tr!(
                "Фокус недоступен. Проверьте Niti, службу пользователя и текущий таймер.",
                "Focus unavailable. Check Niti, your user session and any active timer."
            )
        );
        1.into()
    }
}

pub fn builtin() -> Vec<Item> {
    vec![
        Item::new(
            tr!("Расписание на завтра", "Tomorrow’s schedule"),
            "takt-calendar-symbolic",
            "date:tomorrow",
            tr!("Завтра", "Tomorrow"),
        )
        .tags("завтра план встречи tomorrow agenda schedule"),
        Item::new(
            tr!("Расписание на сегодня", "Today’s schedule"),
            "takt-calendar-symbolic",
            "date:today",
            tr!("Сегодня", "Today"),
        )
        .tags("сегодня план встречи today agenda schedule"),
        Item::new(
            tr!("Перевести выделение", "Translate selection"),
            "takt-translate-symbolic",
            "selection:translate",
            tr!("Выделение", "Selection"),
        )
        .tags("перевод выделенный текст translate selection"),
        Item::new(
            tr!("Объяснить выделение", "Explain selection"),
            "takt-chat-symbolic",
            "selection:chat",
            tr!("Выделение", "Selection"),
        )
        .tags("объяснить выделенный текст explain selection chat"),
    ]
}

pub fn is_command(item: &Item) -> bool {
    let a = &item.action;
    a.starts_with("desk:")
        || a.starts_with("date:")
        || a.starts_with("selection:")
        || (launcher::allowed(a) && !matches!(a.as_str(), "apps" | "windows" | "files" | "micro"))
}

pub fn swatches(colors: &[u32]) -> g::DrawingArea {
    let area = g::DrawingArea::builder()
        .content_width(14 * colors.len() as i32)
        .content_height(16)
        .valign(Align::Center)
        .build();
    let colors = colors.to_owned();
    area.set_draw_func(move |_, cr, _, h| {
        for (i, rgb) in colors.iter().enumerate() {
            cr.arc(
                7.0 + i as f64 * 14.0,
                h as f64 / 2.0,
                4.7,
                0.0,
                std::f64::consts::TAU,
            );
            cr.set_source_rgb(
                (rgb >> 16) as f64 / 255.0,
                ((rgb >> 8) & 255) as f64 / 255.0,
                (rgb & 255) as f64 / 255.0,
            );
            let _ = cr.fill_preserve();
            cr.set_source_rgba(0.5, 0.5, 0.5, 0.48);
            cr.set_line_width(0.8);
            let _ = cr.stroke();
        }
    });
    area
}

pub fn priority(item: &Item) -> u8 {
    match item.action.as_str() {
        "date:tomorrow" => 0,
        "selection:translate" => 1,
        "selection:chat" => 2,
        value if value.starts_with("desk:timer/") => 3,
        "desk:settings/wallpapers" => 4,
        "desk:updates/show" => 5,
        _ => 6,
    }
}

pub fn refine(rows: &mut Vec<Item>, query: &str, alt: &str) {
    if query.is_empty() {
        rows.sort_by_key(priority);
        return;
    }
    for q in [query, alt] {
        match q.split_whitespace().next().unwrap_or("") {
            "фон" | "обои" | "wallpaper" | "wallpapers" | "background" => {
                rows.retain(|r| {
                    r.action == "desk:settings/wallpapers" || r.action.starts_with("desk:wall/")
                });
                rows.sort_by_key(|r| r.action != "desk:settings/wallpapers");
                break;
            }
            "тема" | "темы" | "theme" | "themes" => {
                rows.retain(|r| r.action.starts_with("desk:theme/"));
                rows.sort_by_key(|r| r.hint != tr!("Текущая тема", "Active theme"));
                break;
            }
            "перевод" | "translate" | "translation" => {
                rows.sort_by_key(|r| r.action != "selection:translate");
                break;
            }
            _ => {}
        }
    }
}

/// A qualified focus command must never fall through to another action or to file search.
pub fn duration(base: &[Item], text: &str) -> Option<Vec<Item>> {
    let mut tokens = text.split_whitespace();
    let first = tokens.next()?;
    if !matches!(first, "focus" | "фокус") {
        return None;
    }
    let Some(raw) = tokens.next() else {
        return Some(
            base.iter()
                .filter(|x| x.action.starts_with("desk:timer/"))
                .cloned()
                .collect(),
        );
    };
    if matches!(raw, "stop" | "стоп" | "off") && tokens.next().is_none() {
        return Some(
            base.iter()
                .filter(|x| x.action == "desk:timer/stop")
                .cloned()
                .collect(),
        );
    }
    if !base.iter().any(|x| x.action == "desk:timer/25")
        || tokens.next().is_some()
        || !raw.bytes().all(|b| b.is_ascii_digit())
        || raw.len() > 3
    {
        return Some(vec![]);
    }
    let Some(n) = raw.parse::<u16>().ok().filter(|v| (1..=180).contains(v)) else {
        return Some(vec![]);
    };
    Some(vec![Item::new(
        &tr_format!("Фокус на {n} мин", "Focus for {n} min"),
        "takt-focus-symbolic",
        &format!("desk:timer/{n}"),
        tr!("Уведомления", "Notifications"),
    )])
}

impl Ui {
    pub fn command_prompt(self: &App, query: &str) {
        self.go("search");
        if let Some(entry) = self.input.borrow().as_ref() {
            entry.set_text(&format!("> {query}"));
            entry.set_position(-1);
        }
    }
    pub fn load_desktop(self: &App, entry: &g::Entry) {
        for source in ["list", "themes"] {
            let u = self.clone();
            let input = entry.downgrade();
            background(
                move || desktop(source),
                move |items| {
                    if items.is_empty() {
                        return;
                    }
                    let Some(e) = input.upgrade() else { return };
                    if u.input.borrow().as_ref() != Some(&e) || u.here() != "search" {
                        return;
                    }
                    let cursor = u.cursor.get();
                    let selected = u.rows.borrow().get(cursor).map(|r| r.action.clone());
                    u.base.borrow_mut().extend(items);
                    u.filter(e.text().as_str());
                    if cursor > 0
                        && let Some(action) = selected
                    {
                        let idx = u.rows.borrow().iter().position(|r| r.action == action);
                        if let Some(i) = idx {
                            u.select(i)
                        }
                    }
                },
            );
        }
    }

    pub fn desktop_action(self: &App, id: &str) {
        if !valid_id(id) || !self.win.is_sensitive() {
            return;
        }
        let action = id.to_owned();
        self.win.set_sensitive(false);
        // Hide the overlay before capturing a screenshot or focusing another window.
        self.win.set_visible(false);
        let u = self.clone();
        background(
            move || call(&action).is_some(),
            move |ok| {
                if ok {
                    u.close()
                } else {
                    u.win.set_sensitive(true);
                    u.win.present();
                    u.say(tr!(
                        "Команда недоступна. Проверьте сеанс Niti.",
                        "Command unavailable. Check your Niti session."
                    ));
                }
            },
        );
    }

    pub fn selection_action(self: &App, target: &str) {
        let translate = target == "translate";
        if !translate && target != "chat" {
            return;
        }
        let has_draft = if translate {
            !self.translate_draft.borrow().is_empty()
        } else {
            !self.draft.borrow().is_empty()
        };
        if has_draft {
            self.say(tr!(
                "Сначала завершите работу с открытым текстом.",
                "Finish editing your existing draft first."
            ));
            return;
        }
        let ticket = self.ticket.get();
        let u = self.clone();
        WidgetExt::display(&self.win)
            .primary_clipboard()
            .read_text_async(None::<&gio::Cancellable>, move |result| {
                if ticket != u.ticket.get() || !u.win.is_visible() {
                    return;
                }
                let text = result.ok().flatten().unwrap_or_default();
                if text.trim().is_empty() {
                    u.go(if translate { "translate" } else { "chat" });
                    u.say(tr!(
                        "Выделение недоступно. Вставьте текст через Ctrl + V.",
                        "No selection available. Paste text with Ctrl + V."
                    ));
                    return;
                }
                let value = if translate {
                    text.to_string()
                } else {
                    tr_format!(
                        "Объясни этот текст:\n\n{text}",
                        "Explain this text:\n\n{text}"
                    )
                };
                u.go(if translate { "translate" } else { "chat" });
                if let Some(editor) = u.composer.borrow().as_ref() {
                    editor.buffer().set_text(&value);
                    editor.buffer().place_cursor(&editor.buffer().end_iter());
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_provider_v1_and_known_ids() {
        assert!(valid_id("theme/omarchy-nord"));
        for id in [
            "settings/../../x",
            "shell/run",
            "wall/",
            "theme/a b",
            "theme/nord;exit",
        ] {
            assert!(!valid_id(id));
        }
        let json=br#"{"version":1,"commands":[{"id":"theme/nord","ru":"Nord","en":"Nord","icon":"palette"},{"id":"theme/nord","ru":"Nord","en":"Nord","icon":"palette"}]}"#;
        assert_eq!(parse(json).len(), 1);
        assert!(parse(br#"{"version":2,"commands":[]}"#).is_empty());
        assert!(parse(b"oops").is_empty());
    }
    #[test]
    fn timer_arguments_are_bounded() {
        let base = [Item::new("Focus", "", "desk:timer/25", "")];
        assert_eq!(duration(&base, "фокус").unwrap()[0].action, "desk:timer/25");
        let running = [Item::new("End focus", "", "desk:timer/stop", "")];
        for q in ["focus", "фокус стоп", "focus stop"] {
            assert_eq!(duration(&running, q).unwrap()[0].action, "desk:timer/stop");
        }
        assert!(duration(&running, "focus 30").unwrap().is_empty());
        assert!(duration(&[], "focus").unwrap().is_empty());
        for q in ["focus 1", "фокус 45", "focus 180"] {
            assert_eq!(duration(&base, q).unwrap().len(), 1)
        }
        for q in [
            "focus 0",
            "фокус 181",
            "focus -3",
            "focus 35 extra",
            "focus 1;ls",
        ] {
            assert!(duration(&base, q).unwrap().is_empty())
        }
        assert!(duration(&[], "focus 10").unwrap().is_empty());
        assert!(duration(&base, "theme nord").is_none());
    }
    #[test]
    fn exact_action_scope() {
        let mut rows = vec![
            Item::new("Audio", "", "desk:settings/audio", ""),
            Item::new("Wall", "", "desk:settings/wallpapers", ""),
        ];
        refine(&mut rows, "фон", "ajy");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].action, "desk:settings/wallpapers");
    }
    #[test]
    fn command_mode_omits_files_and_apps() {
        for a in [
            "app:kitty",
            "win:3",
            "url:file:/home/test",
            "link:2",
            "micro:demo",
            "files",
            "apps",
            "windows",
        ] {
            assert!(!is_command(&Item::new("", "", a, "")));
        }
        assert!(builtin().iter().all(is_command));
    }
}
