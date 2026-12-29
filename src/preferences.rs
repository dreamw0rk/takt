use super::*;
// Keep searchable aliases independent of the active UI language.
fn terms(page: &str) -> &'static str {
    match page {
        "general" => {
            "general language interface locale theme colors shortcuts flatpak основные язык интерфейс тема цвета оформление клавиши"
        }
        "home" => "key bindings hotkeys favorites назначения сочетания клавиши избранное",
        "links" => "quick links bookmarks urls быстрые ссылки закладки",
        "windows" => "windows layouts niri окна раскладки",
        "calendar" => "calendar schedule events privacy календарь расписание события",
        "clipboard" => "clipboard cliphist history буфер обмена история",
        "emoji" => "symbols emoji emojja skin tone recent смайлы символы эмодзи оттенок недавние",
        "chat" => {
            "chat translation translator ai model api key lingva chatta history беседа переводчик модель ии ключ история"
        }
        "notes" => "scratchpad notes text черновик заметки текст",
        "micro" => "mini apps micro tools yaml мини приложения инструменты",
        "salute" => "poppa confetti fireworks particles салют конфетти частицы фейерверк",
        "widgets" => "overview widget widga clock memory cpu сводка часы виджеты память нагрузка",
        _ => "",
    }
}

fn matches(terms: &str, query: &str) -> bool {
    query
        .split_whitespace()
        .all(|word| terms.contains(word) || terms.contains(&swap(word)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn find_preferences_in_either_layout() {
        assert!(matches(terms("general"), "язык interface"));
        assert!(matches(terms("general"), "дфтпгфпу"));
        assert!(matches(terms("clipboard"), "буфер history"));
        assert!(matches(terms("chat"), "api ключ"));
        assert!(!matches(terms("calendar"), "language"));
        assert!(matches(terms("links"), "  "));
    }
}

pub fn sidebar(
    nav: &g::Box,
    stack: &g::Stack,
    query: &g::Entry,
    pages: &[(&str, &str, &str, &g::Box)],
    initial: &str,
) {
    let mut first: Option<g::ToggleButton> = None;
    let mut buttons = vec![];
    for (name, icon_name, caption, view) in pages {
        let b = g::ToggleButton::new();
        let line = line(10);
        line.append(&icons::tile(icon_name, 20));
        line.append(&label(caption, ""));
        b.set_child(Some(&line));
        nav.append(&b);
        if let Some(ref root) = first {
            b.set_group(Some(root))
        } else {
            first = Some(b.clone())
        }
        let s = stack.clone();
        let key = name.to_string();
        view.add_css_class("form");
        let heading = label(caption, "title");
        heading.set_margin_bottom(15);
        view.prepend(&heading);
        let pane = scroller(*view, 522);
        pane.set_vexpand(true);
        stack.add_named(&pane, Some(name));
        b.connect_toggled(move |button| {
            if button.is_active() {
                s.set_visible_child_name(&key)
            }
        });
        buttons.push((
            format!("{caption} {name} {}", terms(name)).to_lowercase(),
            b.clone(),
            name.to_string(),
        ));
        if *name == initial {
            b.set_active(true)
        }
    }
    if !buttons.iter().any(|(_, b, _)| b.is_active()) {
        first.unwrap().set_active(true)
    }
    let empty = col(10);
    empty.set_halign(Align::Center);
    empty.set_valign(Align::Center);
    let mark = icons::tile("takt-search-symbolic", 28);
    mark.set_halign(Align::Center);
    empty.append(&mark);
    let heading = label(tr!("Настройки не найдены", "No matching settings"), "title");
    heading.set_xalign(0.5);
    empty.append(&heading);
    let hint = label(
        tr!(
            "Сократите запрос или нажмите Esc",
            "Try a shorter search or press Esc"
        ),
        "muted",
    );
    hint.set_xalign(0.5);
    empty.append(&hint);
    stack.add_named(&empty, Some("no-results"));

    query.set_icon_from_icon_name(g::EntryIconPosition::Primary, Some("takt-search-symbolic"));
    query.set_icon_activatable(g::EntryIconPosition::Primary, false);
    query.set_tooltip_text(Some(tr!(
        "Поиск настроек · Ctrl F",
        "Search settings · Ctrl F"
    )));
    query.connect_icon_press(|e, pos| {
        if pos == g::EntryIconPosition::Secondary {
            e.set_text("");
            e.grab_focus();
        }
    });
    let keys = g::EventControllerKey::new();
    keys.set_propagation_phase(g::PropagationPhase::Capture);
    let options = buttons.clone();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        if !matches!(key, gdk::Key::Up | gdk::Key::Down)
            || modifiers.contains(gdk::ModifierType::CONTROL_MASK)
        {
            return glib::Propagation::Proceed;
        }
        let visible: Vec<_> = options.iter().filter(|(_, b, _)| b.is_visible()).collect();
        if !visible.is_empty() {
            let n = visible.len();
            let i = visible
                .iter()
                .position(|(_, b, _)| b.is_active())
                .unwrap_or_default();
            let step = if key == gdk::Key::Down { 1 } else { n - 1 };
            visible[(i + step) % n].1.set_active(true);
        }
        glib::Propagation::Stop
    });
    query.add_controller(keys);
    let content = stack.clone();
    query.connect_activate(move |_| {
        if let Some(page) = content.visible_child() {
            page.child_focus(g::DirectionType::TabForward);
        }
    });
    let content = stack.clone();
    query.connect_changed(move |entry| {
        let q = entry.text().to_lowercase().replace('ё', "е");
        let q = q.trim();
        entry.set_icon_from_icon_name(
            g::EntryIconPosition::Secondary,
            (!q.is_empty()).then_some("takt-close-symbolic"),
        );
        entry.set_icon_tooltip_text(
            g::EntryIconPosition::Secondary,
            Some(tr!("Очистить поиск · Esc", "Clear search · Esc")),
        );
        for (section, button, _) in &buttons {
            button.set_visible(matches(section, q));
        }
        let selected = buttons
            .iter()
            .find(|(_, b, _)| b.is_active() && b.is_visible())
            .or_else(|| buttons.iter().find(|(_, b, _)| b.is_visible()));
        if let Some((_, button, page)) = selected {
            if !button.is_active() {
                button.set_active(true);
            } else if content.visible_child_name().as_deref() == Some("no-results") {
                // Restore the same page even if no toggle event was necessary.
                content.set_visible_child_name(page);
            }
        } else {
            content.set_visible_child_name("no-results");
        }
    });
}

pub fn bindings(
    apps: &[Item],
    c: &Config,
    view: &g::Box,
) -> Vec<(g::Entry, g::DropDown, Vec<String>)> {
    let mut choices = vec![(tr!("Автоматически", "Automatic").to_owned(), String::new())];
    choices.extend(apps.iter().map(|x| (x.name.clone(), x.action.clone())));
    for a in [
        "calendar",
        "chat",
        "more",
        "search",
        "windows",
        "layout",
        "apps",
        "emoji",
        "notes",
        "files",
        "links",
        "translate",
        "clipboard",
        "pocket",
        "private",
        "history",
        "settings",
        "confetti",
        "salute",
        "widgets",
        "micro",
    ] {
        choices.push((launcher::title(a).into(), a.to_string()))
    }
    choices.extend(tools::micros().into_iter().map(|x| (x.name, x.action)));
    let names: Vec<_> = choices.iter().map(|x| x.0.as_str()).collect();
    let mut initial: Vec<(String, String)> = apps
        .iter()
        .filter(|x| x.hint == "★")
        .zip(["T", "F", "S", "P", "G"])
        .map(|(x, k)| (k.into(), x.action.clone()))
        .collect();
    for (k, a) in [("C", "calendar"), ("I", "chat"), ("M", "more")] {
        initial.push((k.into(), a.into()))
    }
    for (key, a) in &c.bindings {
        if let Some(pair) = initial.iter_mut().find(|pair| &pair.0 == key) {
            pair.1 = a.clone()
        } else {
            initial.push((key.clone(), a.clone()))
        }
    }
    let mut rows = vec![];
    let header = line(14);
    for (text, w) in [
        (tr!("Клавиша", "Key"), 80),
        (tr!("Название", "Name"), 266),
        (tr!("Действие", "Action"), 120),
    ] {
        let l = label(text, "muted");
        l.set_size_request(w, -1);
        header.append(&l)
    }
    view.append(&header);
    let default = initial.len();
    for i in 0..(default + 2) {
        let (key, a) = initial.get(i).cloned().unwrap_or_default();
        let line = line(14);
        let field = entry("+", &key);
        field.set_max_length(1);
        if !key.is_empty() {
            field.add_css_class("keyfield");
        }
        gtk::prelude::EntryExt::set_alignment(&field, 0.5);
        field.set_hexpand(false);
        field.set_width_chars(3);
        field.set_max_width_chars(3);
        field.set_size_request(80, -1);
        let select = g::DropDown::from_strings(&names);
        select.set_enable_search(true);
        select.set_size_request(266, -1);
        let idx = choices.iter().position(|(_, v)| v == &a).unwrap_or(0);
        select.set_selected(idx as u32);
        let action = label(&a, "hint");
        action.set_hexpand(true);
        let values: Vec<_> = choices.iter().map(|x| x.1.clone()).collect();
        let ids = values.clone();
        let l = action.clone();
        select.connect_selected_notify(move |s| {
            if let Some(v) = ids.get(s.selected() as usize) {
                l.set_text(v)
            }
        });
        line.append(&field);
        line.append(&select);
        line.append(&action);
        view.append(&line);
        rows.push((field, select, values))
    }
    view.append(&wrap(tr!("В свободной строке выберите клавишу и действие. Автоматические назначения следуют за избранным Niti.", "Choose a key and an action in an empty row. Automatic bindings follow your Niti favorites."),"muted",75));
    rows
}
