//! Panel dimensions use logical Wayland pixels.
use super::*;
pub fn page(p: &str) -> (&'static str, i32) {
    match p {
        "home" => ("Такт", 376),
        "more" => ("Инструменты", 376),
        "layout" => ("Управление окнами", 376),
        "windows" => ("SWITCH WINDOW", 480),
        "chat" => ("Беседа", 610),
        "private" => ("Беседа без истории", 610),
        "history" => ("История бесед", 560),
        "clipboard" => ("Буфер", 812),
        "emoji" => ("Символы", 750),
        "translate" => ("Переводчик", 796),
        "calendar" => ("Расписание", 708),
        "notes" => ("Черновик", 678),
        "settings" => ("SETTINGS", 1040),
        "micro" => ("MICRO-APPS", 520),
        "links" | "link" | "edit-link" => ("QUICKLINKS", 520),
        _ if p.starts_with("micro:") => ("MICRO-APPS", 520),
        _ => ("Поиск", 496),
    }
}
pub fn is_launcher(p: &str) -> bool {
    matches!(p, "home" | "more" | "layout" | "search" | "apps" | "files")
}

// Key bindings are physical. The legend should reflect the user's current
// layout, even when it changes while the leader window has keyboard focus.
fn legends(display: &gdk::Display, latin: &str) -> Vec<(i32, String)> {
    let Some(code) = (10..62).find(|i| key(*i).eq_ignore_ascii_case(latin)) else {
        return vec![];
    };
    display
        .map_keycode(code)
        .unwrap_or_default()
        .into_iter()
        .filter(|(slot, _)| slot.level() == 0)
        .filter_map(|(slot, value)| {
            value
                .to_unicode()
                .map(|c| (slot.group(), c.to_uppercase().to_string()))
        })
        .collect()
}
pub fn cap(key: &str) -> g::Label {
    let letter = label(key, "shortcut");
    letter.set_xalign(0.5);
    letter.set_valign(Align::Center);
    let Some(display) = gdk::Display::default() else {
        return letter;
    };
    let keys = legends(&display, key);
    let joined = keys
        .iter()
        .map(|(_, name)| name.as_str())
        .collect::<Vec<_>>()
        .join(" / ");
    if !joined.is_empty() {
        letter.set_tooltip_text(Some(&format!("Одна клавиша · {joined}")))
    }
    // The property is present since GTK 4.18. Keep 4.16 working with Latin labels.
    if let Some(device) = display.default_seat().and_then(|s| s.keyboard())
        && device.find_property("active-layout-index").is_some()
    {
        let fallback = key.to_owned();
        device
            .bind_property("active-layout-index", &letter, "label")
            .transform_to(move |_, group: i32| {
                Some(
                    keys.iter()
                        .find(|(id, _)| *id == group)
                        .map(|(_, text)| text)
                        .unwrap_or(&fallback)
                        .clone(),
                )
            })
            .sync_create()
            .build();
    }
    letter
}
pub fn header_action(ui: &App, p: &str) {
    let button = &ui.back;
    let nested = matches!(p, "more" | "layout");
    button.set_visible(nested || p == "home");
    if !nested && p != "home" {
        return;
    }
    let content = line(6);
    let (name, image, key) = if nested {
        ("Назад", "go-previous-symbolic", "⌫")
    } else {
        ("Поиск", "system-search-symbolic", "/")
    };
    content.append(&icon(image, 15));
    content.append(&label(name, "jump-name"));
    if !nested {
        let shortcut = cap(key);
        shortcut.remove_css_class("shortcut");
        shortcut.add_css_class("jump-key");
        content.append(&shortcut);
    }
    button.set_child(Some(&content));
    button.set_tooltip_text(Some(if nested {
        "На уровень выше · Backspace"
    } else {
        "Открыть поиск · /"
    }));
    button.set_cursor_from_name(Some("pointer"));
}
pub fn key_hints(footer: &g::Label, entries: &str) {
    let hints = entries
        .split("     ")
        .map(|item| {
            let (key, desc) = item.split_once("  ").unwrap_or((item, ""));
            format!(
                "<span font_family='IBM Plex Mono' weight='medium' size='94%'>{}</span>  {}",
                glib::markup_escape_text(key),
                glib::markup_escape_text(desc)
            )
        })
        .collect::<Vec<_>>();
    footer.set_markup(&hints.join("     "));
}
pub fn footer(p: &str) -> &'static str {
    match p {
        "home" | "more" | "layout" => "↑↓  Выбор     Enter  Открыть     Esc  Закрыть",
        "search" | "apps" => "Enter  Открыть     Esc  Закрыть",
        "calendar" => "← →  Дата     T  Сегодня     H  Скрыть названия",
        "chat" | "private" => {
            "Enter  Отправить     Shift Enter  Новая строка     Ctrl N  Новая беседа"
        }
        "translate" => {
            "Enter  Перевести     Ctrl Enter  Копировать     Ctrl Shift Enter  Вставить     Ctrl L  Языки"
        }
        "notes" => "Ctrl F  Найти     Ctrl ±  Размер     Esc  Закрыть",
        "settings" => "Ctrl , настройки    esc закрыть",
        "clipboard" => {
            "Enter  Вставить     Ctrl Enter  Копировать     Ctrl Shift Backspace  Удалить"
        }
        "emoji" => {
            "Enter  Вставить     Ctrl Enter  Копировать     Ctrl ← →  Разделы     Ctrl T  Оттенок"
        }
        _ => "↑↓ выбор    ↵ открыть    esc закрыть",
    }
}
