use super::*;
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
        let terms = match *name {
            "widgets" => "widga часы виджеты память нагрузка",
            "salute" => "poppa confetti конфетти частицы фейерверк",
            "emoji" => "emojja смайлы",
            "chat" => "lingva chatta",
            _ => "",
        };
        buttons.push((
            format!(
                "{caption} {name} {terms} {}",
                if *name == "general" {
                    "language locale язык интерфейса"
                } else {
                    ""
                }
            )
            .to_lowercase(),
            b.clone(),
        ));
        if *name == initial {
            b.set_active(true)
        }
    }
    if !buttons.iter().any(|(_, b)| b.is_active()) {
        first.unwrap().set_active(true)
    }
    query.connect_changed(move |e| {
        let q = e.text().to_lowercase();
        let mut chosen = false;
        for (name, b) in &buttons {
            let good = name.contains(&q);
            b.set_visible(good);
            if good && !chosen && !q.is_empty() {
                b.set_active(true);
                chosen = true
            }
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
