//! Local desktop widgets. The settings preview uses exactly the same components
//! and Linux counters as the click-through Wayland surface.
use super::*;
use chrono::Timelike;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Layout {
    pub clock: bool,
    pub week: bool,
    pub usage: bool,
    pub uptime: bool,
    pub seconds: bool,
    pub row: bool,
    pub corner: u32,
    pub margin: u32,
    pub order: Vec<u8>,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            clock: true,
            week: true,
            usage: true,
            uptime: false,
            seconds: false,
            row: false,
            corner: 2,
            margin: 32,
            order: vec![0, 1, 2, 3],
        }
    }
}
impl Layout {
    fn visible(&self, index: u8) -> bool {
        match index {
            0 => self.clock,
            1 => self.week,
            2 => self.usage,
            3 => self.uptime,
            _ => false,
        }
    }
    pub fn any_enabled(&self) -> bool {
        self.clock || self.week || self.usage || self.uptime
    }
    fn blocks(&self) -> Vec<u8> {
        let mut list = vec![];
        for &item in self.order.iter().chain([0, 1, 2, 3].iter()) {
            if item < 4 && !list.contains(&item) {
                list.push(item)
            }
        }
        list
    }
}
#[derive(Clone, Copy)]
struct Cpu {
    total: u64,
    idle: u64,
}
impl Cpu {
    fn sample(data: &str) -> Option<Self> {
        let mut row = data.lines().next()?.split_whitespace();
        if row.next()? != "cpu" {
            return None;
        }
        // guest and guest_nice are already included in user/nice.
        let fields: Vec<u64> = row.take(8).map(str::parse).collect::<Result<_, _>>().ok()?;
        Some(Self {
            total: fields.iter().sum(),
            idle: *fields.get(3)? + fields.get(4).copied().unwrap_or(0),
        })
    }
    fn percent(self, prev: Self) -> Option<u32> {
        let elapsed = self.total.checked_sub(prev.total)?;
        if elapsed == 0 {
            return None;
        }
        let idle = self.idle.checked_sub(prev.idle)?;
        Some(((elapsed.saturating_sub(idle) as f64 / elapsed as f64) * 100.).round() as u32)
    }
}
fn memory(data: &str) -> Option<u32> {
    let field = |name: &str| {
        data.lines()
            .find_map(|l| l.strip_prefix(name))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()
    };
    let total = field("MemTotal:")?;
    let free = field("MemAvailable:")?;
    if total == 0 {
        return None;
    }
    Some((total.saturating_sub(free) as f64 / total as f64 * 100.).round() as u32)
}
fn elapsed(data: &str) -> String {
    let Some(seconds) = data
        .split_whitespace()
        .next()
        .and_then(|s| s.parse::<f64>().ok())
    else {
        return "—".into();
    };
    let mins = seconds as u64 / 60;
    if mins >= 1440 {
        tr_format!("{} д {} ч", "{} d {} h", mins / 1440, (mins % 1440) / 60)
    } else {
        tr_format!("{} ч {:02} мин", "{} h {:02} min", mins / 60, mins % 60)
    }
}
fn days() -> [&'static str; 7] {
    [
        tr!("Понедельник", "Monday"),
        tr!("Вторник", "Tuesday"),
        tr!("Среда", "Wednesday"),
        tr!("Четверг", "Thursday"),
        tr!("Пятница", "Friday"),
        tr!("Суббота", "Saturday"),
        tr!("Воскресенье", "Sunday"),
    ]
}
fn short_days() -> [&'static str; 7] {
    [
        tr!("Пн", "Mo"),
        tr!("Вт", "Tu"),
        tr!("Ср", "We"),
        tr!("Чт", "Th"),
        tr!("Пт", "Fr"),
        tr!("Сб", "Sa"),
        tr!("Вс", "Su"),
    ]
}
fn month() -> [&'static str; 12] {
    [
        tr!("января", "January"),
        tr!("февраля", "February"),
        tr!("марта", "March"),
        tr!("апреля", "April"),
        tr!("мая", "May"),
        tr!("июня", "June"),
        tr!("июля", "July"),
        tr!("августа", "August"),
        tr!("сентября", "September"),
        tr!("октября", "October"),
        tr!("ноября", "November"),
        tr!("декабря", "December"),
    ]
}
fn monday(d: NaiveDate) -> NaiveDate {
    d - Days::new(d.weekday().num_days_from_monday() as u64)
}
fn usage_meter(name: &str, row: bool) -> (g::Box, g::Label, g::ProgressBar) {
    let block = col(5);
    let bar = line(10);
    let l = label(name, "metric-name");
    l.set_hexpand(true);
    bar.append(&l);
    let text = label("—", "metric-value");
    text.set_xalign(1.);
    text.set_width_chars(4);
    bar.append(&text);
    let track = g::ProgressBar::new();
    track.set_hexpand(true);
    block.append(&bar);
    if !row {
        block.append(&track)
    }
    (block, text, track)
}
fn apply_percent(l: &g::Label, meter: &g::ProgressBar, pct: Option<u32>) {
    if let Some(p) = pct {
        l.set_text(&format!("{p}%"));
        meter.set_fraction(p as f64 / 100.);
        if p > 89 {
            meter.add_css_class("high")
        } else {
            meter.remove_css_class("high")
        }
    } else {
        l.set_text("—");
        meter.set_fraction(0.)
    }
}
fn card(layout: &Layout) -> g::Box {
    let row = layout.row;
    let card = if row { line(13) } else { col(12) };
    card.add_css_class("summary");
    card.add_css_class(if row { "summary-row" } else { "summary-card" });
    card.set_halign(Align::Center);
    card.set_valign(Align::Center);
    if !row {
        card.set_size_request(276, -1)
    }
    let clock = col(2);
    let time = label("", "summary-time");
    let date = label("", "summary-date");
    clock.append(&time);
    clock.append(&date);
    let week = line(3);
    week.set_homogeneous(true);
    week.set_valign(Align::Center);
    let mut numbers = vec![];
    for name in short_days() {
        let pair = col(3);
        pair.add_css_class("week-cell");
        let word = label(name, "week-key");
        word.set_xalign(0.5);
        let day = label("", "week-value");
        day.set_xalign(0.5);
        pair.append(&word);
        pair.append(&day);
        week.append(&pair);
        numbers.push((day, pair))
    }
    let (processor, cpu_label, cpu_track) = usage_meter(
        if row {
            tr!("ЦП", "CPU")
        } else {
            tr!("Процессор", "Processor")
        },
        row,
    );
    let (memory_bar, ram_label, ram_track) = usage_meter(
        if row {
            tr!("ОЗУ", "RAM")
        } else {
            tr!("Память", "Memory")
        },
        row,
    );
    let metrics = if row { col(3) } else { col(11) };
    metrics.set_valign(Align::Center);
    metrics.append(&processor);
    metrics.append(&memory_bar);
    let power = if row { col(3) } else { line(10) };
    power.set_valign(Align::Center);
    let uptime = label("", "metric-value");
    let up_title = label(tr!("В работе", "Uptime"), "metric-name");
    up_title.set_hexpand(true);
    power.append(&up_title);
    power.append(&uptime);
    let blocks = [clock, week, metrics, power];
    let mut first = true;
    for id in layout.blocks() {
        if layout.visible(id) {
            if !first {
                card.append(&g::Separator::new(if row { V } else { H }))
            }
            card.append(&blocks[id as usize]);
            first = false;
        }
    }
    if first {
        card.append(&label(
            tr!("Выберите блоки справа", "Choose blocks on the right"),
            "muted",
        ))
    }
    let layout = layout.clone();
    let prev = Cell::new(None::<Cpu>);
    let last_day = Cell::new(None::<NaiveDate>);
    let last_minute = Cell::new(None::<u32>);
    let update = move || {
        let now = Local::now();
        let d = now.date_naive();
        if layout.clock && (layout.seconds || last_minute.get() != Some(now.minute())) {
            time.set_text(
                &now.format(if layout.seconds { "%H:%M:%S" } else { "%H:%M" })
                    .to_string(),
            );
            last_minute.set(Some(now.minute()));
        }
        if last_day.get() != Some(d) {
            let start = monday(d);
            let idx = d.weekday().num_days_from_monday() as usize;
            date.set_text(&format!(
                "{}, {} {}",
                if row { short_days()[idx] } else { days()[idx] },
                d.day(),
                month()[d.month0() as usize]
            ));
            for (i, (day, pair)) in numbers.iter().enumerate() {
                let value = start + Days::new(i as u64);
                day.set_text(&value.day().to_string());
                if value == d {
                    pair.add_css_class("current")
                } else {
                    pair.remove_css_class("current")
                }
            }
            last_day.set(Some(d))
        }
        if layout.usage {
            let next = fs::read_to_string("/proc/stat")
                .ok()
                .and_then(|v| Cpu::sample(&v));
            let pct = next.and_then(|n| prev.replace(Some(n)).and_then(|old| n.percent(old)));
            apply_percent(&cpu_label, &cpu_track, pct);
            apply_percent(
                &ram_label,
                &ram_track,
                fs::read_to_string("/proc/meminfo")
                    .ok()
                    .and_then(|s| memory(&s)),
            )
        }
        if layout.uptime {
            uptime.set_text(&elapsed(
                &fs::read_to_string("/proc/uptime").unwrap_or_default(),
            ))
        }
    };
    update();
    let weak = card.downgrade();
    glib::timeout_add_local(Duration::from_secs(1), move || {
        let Some(root) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        if root.is_mapped() {
            update()
        }
        glib::ControlFlow::Continue
    });
    card
}
fn place(win: &g::ApplicationWindow, config: &Layout) {
    if !gtk4_layer_shell::is_supported() {
        return;
    }
    let position = config.corner.min(8);
    let vertical = position / 3;
    let horizontal = position % 3;
    for (edge, on) in [
        (Edge::Left, horizontal == 0),
        (Edge::Right, horizontal == 2),
        (Edge::Top, vertical == 0),
        (Edge::Bottom, vertical == 2),
    ] {
        win.set_anchor(edge, on);
        LayerShell::set_margin(
            win,
            edge,
            if on { config.margin.min(120) as i32 } else { 0 },
        );
    }
    win.set_child(Some(&card(config)));
}
pub fn run() -> glib::ExitCode {
    let app = g::Application::new(
        Some(&format!("{}.Widget", crate::platform::id())),
        gio::ApplicationFlags::empty(),
    );
    app.connect_activate(|app| {
        if !app.windows().is_empty() {
            return;
        }
        stylesheet();
        let w = salute::surface(app, "takt-summary", Layer::Bottom);
        if gtk4_layer_shell::is_supported() {
            w.set_exclusive_zone(0);
        }
        let mut layout = read::<Config>(&cfg("config.json")).summary;
        if !layout.any_enabled() {
            layout.clock = true
        }
        place(&w, &layout);
        w.present();
        let weak = w.downgrade();
        let file = cfg("config.json");
        let stamp = || fs::metadata(&file).ok()?.modified().ok();
        let mut modified = stamp();
        glib::timeout_add_local(Duration::from_secs(1), move || {
            let Some(w) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let new = fs::metadata(&file).and_then(|m| m.modified()).ok();
            if modified != new
                && let Ok(bytes) = fs::read(&file)
                && let Ok(c) = serde_json::from_slice::<Config>(&bytes)
            {
                if (i18n::apply(c.ui_language) || c.summary != layout) && c.summary.any_enabled() {
                    place(&w, &c.summary);
                    layout = c.summary
                }
                modified = new
            }
            glib::ControlFlow::Continue
        });
    });
    app.run_with_args(&["takt"])
}

pub struct Editor {
    pub enabled: g::CheckButton,
    state: Rc<RefCell<Layout>>,
}
impl Editor {
    pub fn layout(&self) -> Layout {
        self.state.borrow().clone()
    }
}
fn names() -> [&'static str; 4] {
    [
        tr!("Часы и дата", "Clock and date"),
        tr!("Неделя", "Week"),
        tr!("Процессор и память", "CPU and memory"),
        tr!("Время работы", "Uptime"),
    ]
}
fn rows(parent: &g::Box, state: &Rc<RefCell<Layout>>, refresh: &Rc<dyn Fn()>) {
    clear(parent);
    let order = state.borrow().blocks();
    for (i, id) in order.into_iter().enumerate() {
        let row = line(7);
        let check = g::CheckButton::with_label(names()[id as usize]);
        check.set_hexpand(true);
        check.set_active(state.borrow().visible(id));
        row.append(&check);
        let s = state.clone();
        let render = refresh.clone();
        check.connect_toggled(move |b| {
            {
                let mut l = s.borrow_mut();
                let on = b.is_active();
                match id {
                    0 => l.clock = on,
                    1 => l.week = on,
                    2 => l.usage = on,
                    _ => l.uptime = on,
                }
            }
            render()
        });
        for (icon, title, down) in [
            (
                "takt-up-symbolic",
                tr!("Поднять блок", "Move block up"),
                false,
            ),
            (
                "takt-down-symbolic",
                tr!("Опустить блок", "Move block down"),
                true,
            ),
        ] {
            let b = g::Button::from_icon_name(icon);
            b.add_css_class("order-button");
            b.set_tooltip_text(Some(title));
            b.set_cursor_from_name(Some("pointer"));
            b.set_sensitive(if down { i < 3 } else { i > 0 });
            let p = parent.downgrade();
            let s = state.clone();
            let render = refresh.clone();
            b.connect_clicked(move |_| {
                if let Some(parent) = p.upgrade() {
                    let mut list = s.borrow().blocks();
                    list.swap(i, if down { i + 1 } else { i - 1 });
                    s.borrow_mut().order = list;
                    rows(&parent, &s, &render);
                    render()
                }
            });
            row.append(&b)
        }
        parent.append(&row)
    }
}
pub fn editor(body: &g::Box, c: &Config) -> Editor {
    let state = Rc::new(RefCell::new(c.summary.clone()));
    body.add_css_class("fx-page");
    let enabled = g::CheckButton::with_label(tr!(
        "Показывать сводку на рабочем столе",
        "Show overview on the desktop"
    ));
    enabled.set_active(c.widget);
    let top = line(10);
    top.add_css_class("preview-toggle");
    enabled.set_hexpand(true);
    top.append(&enabled);
    let info = label("Super P   M   D", "widget-key");
    top.append(&info);
    body.append(&top);
    let preview = col(0);
    preview.set_valign(Align::Center);
    preview.set_halign(Align::Center);
    let canvas = col(0);
    canvas.add_css_class("dashboard-canvas");
    canvas.set_size_request(-1, 246);
    preview.set_vexpand(true);
    canvas.append(&preview);
    body.append(&canvas);
    let controls = line(24);
    controls.set_homogeneous(true);
    let group = col(3);
    let options = col(9);
    controls.append(&group);
    controls.append(&options);
    body.append(&controls);
    let style = g::DropDown::from_strings(&[tr!("Карточка", "Card"), tr!("Строка", "Row")]);
    style.set_selected(c.summary.row as u32);
    let position = g::DropDown::from_strings(&[
        tr!("Сверху слева", "Top left"),
        tr!("Сверху по центру", "Top center"),
        tr!("Сверху справа", "Top right"),
        tr!("Слева", "Left"),
        tr!("По центру", "Center"),
        tr!("Справа", "Right"),
        tr!("Снизу слева", "Bottom left"),
        tr!("Снизу по центру", "Bottom center"),
        tr!("Снизу справа", "Bottom right"),
    ]);
    position.set_selected(c.summary.corner.min(8));
    for (title, field) in [
        (tr!("Вид", "View"), &style),
        (tr!("Положение", "Position"), &position),
    ] {
        let bar = line(6);
        let l = label(title, "");
        l.set_hexpand(true);
        bar.append(&l);
        field.add_css_class("fx-choice");
        field.update_property(&[g::accessible::Property::Label(title)]);
        bar.append(field);
        options.append(&bar)
    }
    let bar = line(6);
    bar.append(&label(tr!("Отступ", "Margin"), ""));
    let margin = g::Scale::with_range(H, 0., 120., 4.);
    margin.set_hexpand(true);
    margin.set_draw_value(true);
    margin.set_digits(0);
    margin.set_value_pos(g::PositionType::Right);
    margin.set_value(c.summary.margin.min(120) as f64);
    margin.add_css_class("fx-scale");
    margin.set_format_value_func(|_, v| format!("{} px", v as u32));
    bar.append(&margin);
    options.append(&bar);
    let seconds = g::CheckButton::with_label(tr!("Показывать секунды", "Show seconds"));
    seconds.set_active(c.summary.seconds);
    options.append(&seconds);
    let refresh: Rc<dyn Fn()> = {
        let s = state.clone();
        let p = preview.downgrade();
        let b = seconds.downgrade();
        Rc::new(move || {
            if let Some(view) = p.upgrade() {
                clear(&view);
                let config = s.borrow();
                if let Some(b) = b.upgrade() {
                    b.set_sensitive(config.clock)
                }
                view.append(&card(&config))
            }
        })
    };
    rows(&group, &state, &refresh);
    refresh();
    let s = state.clone();
    let update = refresh.clone();
    style.connect_selected_notify(move |d| {
        s.borrow_mut().row = d.selected() == 1;
        update()
    });
    let s = state.clone();
    position.connect_selected_notify(move |d| s.borrow_mut().corner = d.selected());
    let s = state.clone();
    margin.connect_value_changed(move |m| s.borrow_mut().margin = m.value().round() as u32);
    let s = state.clone();
    seconds.connect_toggled(move |b| {
        s.borrow_mut().seconds = b.is_active();
        refresh()
    });
    body.append(&wrap(
        tr!(
            "Виджет пропускает клики и обновляется раз в секунду.",
            "Clicks pass through the widget. It refreshes once a second."
        ),
        "muted",
        77,
    ));
    Editor { enabled, state }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counters() {
        let a = Cpu::sample("cpu  20 0 5 75 0 0 0 0 35").unwrap();
        let b = Cpu::sample("cpu  35 0 15 150 0 0 0 0 100").unwrap();
        assert_eq!(b.percent(a), Some(25));
        assert_eq!(a.percent(a), None);
        assert_eq!(memory("MemTotal: 1000 kB\nMemAvailable: 270 kB"), Some(73));
        assert_eq!(memory("MemTotal: 0 kB\nMemAvailable: 0 kB"), None);
        assert_eq!(elapsed("90400.12 1200"), tr!("1 д 1 ч", "1 d 1 h"))
    }
    #[test]
    fn layout() {
        let old: Config = serde_json::from_str(r#"{"widget":true}"#).unwrap();
        assert!(old.widget && old.summary.clock);
        let s = Layout {
            order: vec![3, 2, 50, 2],
            ..Layout::default()
        };
        assert_eq!(s.blocks(), vec![3, 2, 0, 1]);
        let d = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        assert_eq!(monday(d).to_string(), "2026-12-28")
    }
}
