use super::*;
fn months() -> [&'static str; 12] {
    [
        tr!("Январь", "January"),
        tr!("Февраль", "February"),
        tr!("Март", "March"),
        tr!("Апрель", "April"),
        tr!("Май", "May"),
        tr!("Июнь", "June"),
        tr!("Июль", "July"),
        tr!("Август", "August"),
        tr!("Сентябрь", "September"),
        tr!("Октябрь", "October"),
        tr!("Ноябрь", "November"),
        tr!("Декабрь", "December"),
    ]
}
fn week() -> [&'static str; 7] {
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
#[derive(serde::Deserialize, Clone)]
struct Event {
    name: String,
    start: String,
    end: String,
    all: bool,
}
fn monday(d: NaiveDate) -> NaiveDate {
    d - Days::new(d.weekday().num_days_from_monday() as u64)
}
fn month(d: NaiveDate) -> &'static str {
    months()[d.month0() as usize]
}
fn events(first: NaiveDate, last: NaiveDate) -> Option<Vec<Event>> {
    if platform::limited() {
        return Some(Vec::new());
    }
    let bytes = run(
        "python3",
        &[
            "-c",
            include_str!("../calendar.py"),
            &first.to_string(),
            &last.to_string(),
        ],
        None,
    )?;
    let mut events: Vec<Event> = serde_json::from_slice(&bytes).ok()?;
    events.sort_by_key(|e| e.start.clone());
    Some(events)
}
fn day_events(list: &[Event], d: NaiveDate) -> impl Iterator<Item = &Event> {
    let start = format!("{d} 00:00");
    let next = format!("{} 00:00", d + Days::new(1));
    list.iter()
        .filter(move |e| e.start < next && (e.end > start || e.start >= start))
}
fn event_text(e: &Event, d: NaiveDate, hide: bool) -> (String, String) {
    let time = if e.all {
        tr!("Весь день", "All day").into()
    } else {
        format!(
            "{} – {}",
            if e.start.starts_with(&d.to_string()) {
                &e.start[11..]
            } else {
                "00:00"
            },
            if e.end.starts_with(&d.to_string()) {
                &e.end[11..]
            } else {
                "24:00"
            }
        )
    };
    (
        time,
        if hide {
            tr!("Занято", "Busy").into()
        } else if e.name.is_empty() {
            tr!("Событие", "Event").into()
        } else {
            e.name.clone()
        },
    )
}
fn month_in_date() -> [&'static str; 12] {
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
fn date_name(d: NaiveDate) -> String {
    format!("{} {}", d.day(), month_in_date()[d.month0() as usize])
}
fn day_title(d: NaiveDate, today: NaiveDate) -> String {
    let name = match (d - today).num_days() {
        0 => tr!("Сегодня", "Today"),
        1 => tr!("Завтра", "Tomorrow"),
        -1 => tr!("Вчера", "Yesterday"),
        _ => days()[d.weekday().num_days_from_monday() as usize],
    };
    format!("{name}, {}", date_name(d))
}
fn before_month(d: NaiveDate) -> NaiveDate {
    monday(d.with_day(1).unwrap())
}
fn limits(d: NaiveDate, mode: &str, n: u32) -> (NaiveDate, NaiveDate) {
    let start = match mode {
        "s" | "m" => before_month(d),
        "w" => monday(d),
        _ => d,
    };
    let end = match mode {
        "s" => std::cmp::max(start + Days::new(42), d + Days::new(14)),
        "m" => start + Days::new(42),
        "w" => start + Days::new(7),
        _ => start + Days::new(n as u64),
    };
    (start, end)
}
fn clipped(e: &Event, d: NaiveDate) -> (u32, u32) {
    let mins = |s: &str| {
        s[11..13].parse::<u32>().unwrap_or(0) * 60 + s[14..16].parse::<u32>().unwrap_or(0)
    };
    (
        if e.start.starts_with(&d.to_string()) {
            mins(&e.start)
        } else {
            0
        },
        if e.end.starts_with(&d.to_string()) {
            mins(&e.end)
        } else {
            1440
        },
    )
}
fn interval(n: u32) -> String {
    match (n / 60, n % 60) {
        (0, m) => tr_format!("{m} мин", "{m} min"),
        (h, 0) => tr_format!("{h} ч", "{h} h"),
        (h, m) => tr_format!("{h} ч {m} мин", "{h} h {m} min"),
    }
}
fn availability(list: &[Event], d: NaiveDate, now: u32) -> Option<String> {
    let mut until = now;
    for event in day_events(list, d).filter(|e| !e.all) {
        let (a, b) = clipped(event, d);
        if a <= until {
            until = until.max(b)
        } else if until == now {
            return Some(tr_format!(
                "До следующей встречи {}",
                "Next meeting in {}",
                interval(a - now)
            ));
        } else {
            break;
        }
    }
    (until > now).then(|| {
        tr_format!(
            "Занято до {:02}:{:02}",
            "Busy until {:02}:{:02}",
            until / 60,
            until % 60
        )
    })
}
fn period(d: NaiveDate, months: i32) -> NaiveDate {
    let delta = Months::new(months.unsigned_abs());
    (if months < 0 {
        d.checked_sub_months(delta)
    } else {
        d.checked_add_months(delta)
    })
    .filter(|d| (1..9999).contains(&d.year()))
    .unwrap_or(d)
}
fn schedule_scroll(v: &g::Box, height: i32) -> g::ScrolledWindow {
    let scroll = scroller(v, height);
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll
}
impl Ui {
    fn cal_btn(self: &App, cmd: &'static str, icon_name: &str, tip: &str) -> g::Button {
        let ui = self.clone();
        let b = btn("", "icon-button", move || ui.cal_move(cmd));
        b.set_icon_name(icon_name);
        b.set_tooltip_text(Some(tip));
        b.update_property(&[g::accessible::Property::Label(tip)]);
        b
    }
    pub fn calendar(self: &App) {
        let c = self.config.borrow().clone();
        let d = self.date.get();
        let view = match c.view.as_str() {
            "d" => "d",
            "w" => "w",
            "m" => "m",
            "y" => "y",
            _ => "s",
        };
        let today = Local::now().date_naive();
        let header = line(8);
        header.add_css_class("schedule-top");
        header.append(&app_icon());
        if platform::limited() {
            header.append(&label(tr!("Без событий Niti", "No Niti events"), "muted"));
        }
        let title = label(tr!("Расписание", "Schedule"), "desk-title");
        title.set_hexpand(true);
        header.append(&title);
        let ui = self.clone();
        let reset = btn(tr!("Сегодня", "Today"), "jump-today", move || {
            ui.cal_move("t")
        });
        reset.set_tooltip_text(Some(tr!(
            "Вернуться к сегодняшней дате · T",
            "Go to today · T"
        )));
        header.append(&reset);
        let hide = self.cal_btn(
            "h",
            if c.hide {
                "takt-hidden-symbolic"
            } else {
                "takt-eye-symbolic"
            },
            if c.hide {
                tr!("Показать названия событий · H", "Show event titles · H")
            } else {
                tr!("Скрыть названия событий · H", "Hide event titles · H")
            },
        );
        if c.hide {
            hide.add_css_class("active")
        }
        header.append(&hide);
        header.append(&self.cal_btn(
            "r",
            "takt-update-symbolic",
            tr!("Обновить события · Ctrl R", "Refresh events · Ctrl R"),
        ));
        self.body.append(&header);
        self.body.append(&g::Separator::new(H));
        let nav = line(3);
        nav.add_css_class("cal-nav");
        nav.append(&self.cal_btn(
            "prev",
            "takt-left-symbolic",
            tr!("Предыдущий период", "Previous period"),
        ));
        let caption = match view {
            "y" => d.year().to_string(),
            "d" if self.day_count.get() == 1 => date_name(d),
            "w" | "d" => {
                let (a, b) = limits(d, view, self.day_count.get());
                let last = b - Days::new(1);
                if a.month() == last.month() {
                    format!("{}–{}", a.day(), date_name(last))
                } else {
                    format!("{} – {}", a.format("%d.%m"), last.format("%d.%m"))
                }
            }
            _ => format!("{} {}", month(d), d.year()),
        };
        let l = label(&caption, "cal-period");
        l.set_xalign(0.5);
        nav.append(&l);
        nav.append(&self.cal_btn(
            "next",
            "takt-right-symbolic",
            tr!("Следующий период", "Next period"),
        ));
        if view == "d" {
            let less = self.cal_btn(
                "minus",
                "takt-minus-symbolic",
                tr!("Убрать день · −", "Fewer days · −"),
            );
            let more = self.cal_btn(
                "plus",
                "takt-plus-symbolic",
                tr!("Добавить день · +", "More days · +"),
            );
            less.set_sensitive(self.day_count.get() > 1);
            more.set_sensitive(self.day_count.get() < 5);
            nav.append(&less);
            nav.append(&more)
        }
        let flexible = line(0);
        flexible.set_hexpand(true);
        nav.append(&flexible);
        for (k, name, tip) in [
            ("s", tr!("План", "Agenda"), tr!("События · S", "Events · S")),
            ("d", tr!("День", "Day"), tr!("День · D", "Day · D")),
            ("w", tr!("Неделя", "Week"), tr!("Неделя · W", "Week · W")),
            ("m", tr!("Месяц", "Month"), tr!("Месяц · M", "Month · M")),
            ("y", tr!("Год", "Year"), tr!("Год · Y", "Year · Y")),
        ] {
            let ui = self.clone();
            let b = btn(name, "cal-tab", move || ui.cal_move(k));
            if view == k {
                b.add_css_class("current")
            }
            b.set_tooltip_text(Some(tip));
            b.update_state(&[g::accessible::State::Selected(Some(view == k))]);
            nav.append(&b)
        }
        self.body.append(&nav);
        let content = col(10);
        content.set_vexpand(true);
        self.body.append(&content);
        chrome::key_hints(
            &self.footer,
            if c.hide {
                tr!(
                    "Названия скрыты     H  Показать     T  Сегодня",
                    "Titles hidden     H  Show     T  Today"
                )
            } else if view == "d" {
                tr!(
                    "← →  Дата     − +  Дни     T  Сегодня     H  Скрыть названия",
                    "← →  Date     − +  Days     T  Today     H  Hide titles"
                )
            } else {
                tr!(
                    "← →  Дата     S D W M Y  Вид     T  Сегодня     H  Скрыть названия",
                    "← →  Date     S D W M Y  View     T  Today     H  Hide titles"
                )
            },
        );
        if view == "y" {
            self.year(&content, d, today);
            return;
        }
        let n = self.day_count.get();
        let (first, last) = limits(d, view, n);
        let ui = self.clone();
        let id = self.ticket.get();
        let spinner = g::Spinner::new();
        spinner.set_valign(Align::Center);
        spinner.set_vexpand(true);
        spinner.start();
        content.append(&spinner);
        background(
            move || events(first, last),
            move |result| {
                if ui.ticket.get() != id {
                    return;
                }
                clear(&content);
                let Some(events) = result else {
                    let v = col(9);
                    v.set_valign(Align::Center);
                    v.set_vexpand(true);
                    v.append(&label(
                        tr!("Не удалось открыть календари", "Could not open calendars"),
                        "title",
                    ));
                    v.append(&label(
                        tr!(
                            "Проверьте доступ к календарям в Niti.",
                            "Check calendar access in Niti."
                        ),
                        "muted",
                    ));
                    let u = ui.clone();
                    let b = btn(tr!("Повторить", "Retry"), "gold", move || {
                        u.cal_move("r")
                    });
                    b.set_halign(Align::Start);
                    v.append(&b);
                    content.append(&v);
                    return;
                };
                if matches!(view, "m" | "s") {
                    ui.month_panel(&content, &events, d, today, c.hide, view == "s")
                } else {
                    ui.timeline(
                        &content,
                        &events,
                        d,
                        first,
                        if view == "w" { 7 } else { n },
                        today,
                        c.hide,
                    )
                }
            },
        );
    }

    fn month_panel(
        self: &App,
        content: &g::Box,
        list: &[Event],
        d: NaiveDate,
        today: NaiveDate,
        hide: bool,
        plan: bool,
    ) {
        let first = before_month(d);
        let layout = line(20);
        layout.set_vexpand(true);
        let grid = g::Grid::builder()
            .column_homogeneous(true)
            .row_spacing(4)
            .column_spacing(3)
            .build();
        grid.set_halign(Align::Fill);
        for (i, w) in week().iter().enumerate() {
            let l = label(w, "weekday");
            l.set_xalign(0.5);
            grid.attach(&l, i as i32, 0, 1, 1)
        }
        for i in 0..42 {
            let day = first + Days::new(i);
            let u = self.clone();
            let b = btn("", "date-cell", move || {
                u.date.set(day);
                u.show("calendar")
            });
            let busy = day_events(list, day).next().is_some();
            let cell = col(1);
            let number = label(&day.day().to_string(), "day-number");
            number.set_xalign(0.5);
            cell.append(&number);
            let mark = line(0);
            mark.set_halign(Align::Center);
            mark.add_css_class("event-marker");
            if busy {
                mark.add_css_class("occupied")
            }
            cell.append(&mark);
            b.set_child(Some(&cell));
            if day == d {
                b.add_css_class("picked")
            } else if day == today {
                b.add_css_class("today")
            } else if day.month() != d.month() {
                b.add_css_class("adjacent")
            }
            let desc = format!(
                "{}{}",
                day_title(day, today),
                if busy {
                    tr!(", есть события", ", has events")
                } else {
                    ""
                }
            );
            b.update_property(&[g::accessible::Property::Label(&desc)]);
            b.update_state(&[g::accessible::State::Selected(Some(day == d))]);
            grid.attach(&b, i as i32 % 7, (i / 7) as i32 + 1, 1, 1);
        }
        let left = col(10);
        left.set_size_request(if plan { 272 } else { 384 }, -1);
        if !plan {
            grid.add_css_class("wide-month")
        }
        left.append(&grid);
        let ui = self.clone();
        let day_mode = btn(
            tr!("Открыть день", "Open day"),
            "open-day",
            move || ui.cal_move("d"),
        );
        day_mode.set_halign(Align::Start);
        day_mode.set_tooltip_text(Some(tr!("Почасовой вид · Enter", "Hourly view · Enter")));
        left.append(&day_mode);
        layout.append(&left);
        layout.append(&g::Separator::new(V));
        let right = col(10);
        right.set_hexpand(true);
        right.set_margin_top(5);
        let heading = label(&day_title(d, today), "title");
        right.append(&heading);
        let any = day_events(list, d).next().is_some();
        if d == today && any {
            use chrono::Timelike;
            let t = Local::now();
            if let Some(s) = availability(list, d, t.hour() * 60 + t.minute()) {
                right.append(&label(&s, "gold"))
            }
        }
        let agenda = col(10);
        let width = if plan { 35 } else { 22 };
        if any {
            self.agenda(&agenda, list, d, hide, width)
        }
        if plan {
            let mut upcoming = false;
            for i in 1..14 {
                let next = d + Days::new(i);
                if day_events(list, next).next().is_none() {
                    continue;
                }
                if !any && !upcoming {
                    agenda.append(&label(
                        tr!("На этот день событий нет", "No events on this day"),
                        "muted",
                    ))
                }
                upcoming = true;
                let target = self.clone();
                let h = btn(&day_title(next, today), "upcoming", move || {
                    target.date.set(next);
                    target.show("calendar")
                });
                h.set_halign(Align::Start);
                agenda.append(&h);
                self.agenda(&agenda, list, next, hide, width)
            }
            if !any && !upcoming {
                let until = d + Days::new(13);
                agenda.append(&wrap(
                    &tr_format!(
                        "С {} по {} событий нет.",
                        "No events from {} to {}.",
                        date_name(d),
                        date_name(until)
                    ),
                    "muted",
                    width,
                ));
                agenda.append(&wrap(
                    tr!(
                        "Выберите другую дату в календаре слева.",
                        "Select another date on the left."
                    ),
                    "advice",
                    width,
                ));
            }
        } else if !any {
            agenda.append(&label(
                tr!("На этот день событий нет", "No events on this day"),
                "muted",
            ))
        }
        right.append(&schedule_scroll(&agenda, 252));
        layout.append(&right);
        content.append(&layout)
    }
    fn agenda(self: &App, v: &g::Box, list: &[Event], d: NaiveDate, hide: bool, width: i32) {
        let mut last = 0;
        for e in day_events(list, d) {
            if !e.all {
                let (start, end) = clipped(e, d);
                if last != 0 && start > last {
                    v.append(&label(
                        &tr_format!("Свободно {}", "Free for {}", interval(start - last)),
                        "gap-time",
                    ))
                }
                last = last.max(end)
            }
            self.event(v, e, d, hide, width)
        }
    }
    fn event(self: &App, v: &g::Box, e: &Event, d: NaiveDate, hide: bool, width: i32) {
        let (time, name) = event_text(e, d, hide);
        let block = col(3);
        block.append(&label(&time, "event-time"));
        let link = if hide {
            None
        } else {
            name.split_whitespace()
                .find(|w| w.starts_with("https://"))
                .and_then(open_url)
        };
        let t = if link.is_some() {
            name.split_whitespace()
                .filter(|w| !w.starts_with("https://"))
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            name
        };
        if !t.is_empty() {
            block.append(&wrap(&t, "event-name", width))
        }
        if let Some(url) = link {
            let b = self.action(
                tr!("Открыть ссылку", "Open link"),
                &format!("url:{url}"),
                "event-link",
            );
            b.set_halign(Align::Start);
            b.set_tooltip_text(Some(&url));
            block.append(&b)
        }
        v.append(&block)
    }

    fn timeline(
        self: &App,
        content: &g::Box,
        list: &[Event],
        d: NaiveDate,
        start: NaiveDate,
        n: u32,
        today: NaiveDate,
        hide: bool,
    ) {
        let grid = g::Grid::builder()
            .column_spacing(4)
            .row_spacing(3)
            .hexpand(true)
            .build();
        let pinned = g::Grid::builder().column_spacing(4).hexpand(true).build();
        let scale = label(tr!("Время", "Time"), "weekday");
        scale.set_size_request(60, -1);
        pinned.attach(&scale, 0, 0, 1, 1);
        content.append(&pinned);
        let events_all = list.iter().any(|e| e.all);

        if events_all {
            pinned.attach(&label(tr!("Весь день", "All day"), "weekday"), 0, 1, 1, 1)
        }
        let first_event = list
            .iter()
            .filter(|e| !e.all)
            .map(|e| {
                if e.start[..10] < start.to_string()[..] {
                    0
                } else {
                    e.start[11..13].parse::<i32>().unwrap_or(9)
                }
            })
            .min()
            .unwrap_or(9);
        let anchor = (first_event - 1).clamp(0, 16);
        let mut focus = None;
        for hour in 0..24 {
            let h = label(&format!("{hour:02}:00"), "hour");
            h.set_valign(Align::Start);
            h.set_size_request(60, 33);
            grid.attach(&h, 0, hour, 1, 1);
            if hour == anchor {
                focus = Some(h)
            }
        }
        for i in 0..n {
            let day = start + Days::new(i as u64);
            let column = i as i32 + 1;
            let u = self.clone();
            let caption = if n == 1 {
                day_title(day, today)
            } else {
                format!(
                    "{} {}",
                    week()[day.weekday().num_days_from_monday() as usize],
                    day.day()
                )
            };
            let header = btn(&caption, "time-head", move || {
                u.date.set(day);
                u.day_count.set(1);
                u.cal_move("d")
            });
            if day == d {
                header.add_css_class("current")
            }
            header.set_hexpand(true);
            pinned.attach(&header, column, 0, 1, 1);
            let group = g::SizeGroup::new(g::SizeGroupMode::Horizontal);
            group.add_widget(&header);
            let width = if n == 1 { 54 } else { (56 / n as i32).max(8) };
            if events_all {
                let all = col(4);
                for e in day_events(list, day).filter(|e| e.all) {
                    all.append(&wrap(&event_text(e, day, hide).1, "event-name", width))
                }
                pinned.attach(&all, column, 1, 1, 1)
            }
            for hour in 0..24 {
                let cell = col(6);
                cell.add_css_class("hour-cell");
                cell.set_hexpand(true);
                for e in
                    day_events(list, day).filter(|e| !e.all && (clipped(e, day).0 / 60) == hour)
                {
                    if n <= 3 {
                        self.event(&cell, e, day, hide, width)
                    } else {
                        let (t, name) = event_text(e, day, hide);
                        let item = wrap(&name, "week-name", width);
                        let slot = col(2);
                        slot.append(&label(&t[..5], "compact-time"));
                        item.set_tooltip_text(Some(&format!("{t}  {name}")));
                        slot.append(&item);
                        cell.append(&slot)
                    }
                }
                group.add_widget(&cell);
                grid.attach(&cell, column, hour as i32, 1, 1)
            }
        }
        let wrapper = col(0);
        wrapper.append(&grid);
        let sc = schedule_scroll(&wrapper, 300);
        content.append(&sc);
        if let Some(h) = focus {
            after(60, move || {
                if let Some(bounds) = h.compute_bounds(&wrapper) {
                    sc.vadjustment().set_value((bounds.y() as f64).max(0.))
                }
            })
        }
    }
    fn year(self: &App, v: &g::Box, d: NaiveDate, today: NaiveDate) {
        let grid = g::Grid::builder()
            .row_spacing(4)
            .column_spacing(5)
            .column_homogeneous(true)
            .build();
        for m in 1..=12 {
            let first = NaiveDate::from_ymd_opt(d.year(), m, 1).unwrap();
            let u = self.clone();
            let b = btn("", "mini-month", move || {
                u.date.set(first);
                u.cal_move("m")
            });
            let block = col(5);
            block.append(&label(
                month(first),
                if m == d.month() { "gold" } else { "caption" },
            ));
            let mut s = tr!("Пн Вт Ср Чт Пт Сб Вс\n", "Mo Tu We Th Fr Sa Su\n").to_owned();
            for i in 0..42 {
                let x = before_month(first) + Days::new(i);
                if x.month() != m {
                    s.push_str("  ")
                } else if x == today {
                    s.push_str(&format!("<u>{:2}</u>", x.day()))
                } else {
                    s.push_str(&format!("{:2}", x.day()))
                }
                if i < 41 {
                    s.push(if i % 7 == 6 { '\n' } else { ' ' })
                }
            }
            let l = label("", "month");
            l.set_markup(&s);
            block.append(&l);
            if m == d.month() {
                b.add_css_class("current")
            }
            b.set_child(Some(&block));
            grid.attach(&b, (m as i32 - 1) % 4, (m as i32 - 1) / 4, 1, 1)
        }
        v.append(&grid)
    }
    fn cal_move(self: &App, k: &str) {
        let mut d = self.date.get();
        let view = self.config.borrow().view.clone();
        match k {
            "s" | "d" | "w" | "m" | "y" => {
                self.update(|c| c.view = k.into());
            }
            "h" => {
                self.update(|c| c.hide = !c.hide);
            }
            "t" => d = Local::now().date_naive(),
            "prev" | "next" => {
                let sign = if k == "prev" { -1 } else { 1 };
                if matches!(view.as_str(), "w" | "d") {
                    let step = if view == "w" { 7 } else { self.day_count.get() };
                    d = d + chrono::Duration::days((sign as i64) * step as i64)
                } else {
                    d = period(d, if view == "y" { sign * 12 } else { sign })
                }
            }
            "plus" => self.day_count.set((self.day_count.get() + 1).min(5)),
            "minus" => self.day_count.set((self.day_count.get() - 1).max(1)),
            _ => {}
        }
        if (1..9999).contains(&d.year()) {
            self.date.set(d)
        }
        self.show("calendar")
    }
    pub fn cal_key(self: &App, k: gdk::Key, c: &str, ctrl: bool) -> bool {
        use gdk::Key as K;
        let view = self.config.borrow().view.clone();
        match k {
            K::Left | K::Right if ctrl => self.cal_move(if k == K::Left { "prev" } else { "next" }),
            K::Left | K::Right | K::Up | K::Down => {
                let d = self.date.get();
                let sign = if k == K::Left || k == K::Up { -1 } else { 1 };
                let vertical = k == K::Up || k == K::Down;
                let dest = if view == "y" {
                    period(d, sign * if vertical { 4 } else { 1 })
                } else {
                    d + chrono::Duration::days(
                        sign as i64
                            * if vertical && matches!(view.as_str(), "m" | "w") {
                                7
                            } else {
                                1
                            },
                    )
                };
                if (1..9999).contains(&dest.year()) {
                    self.date.set(dest);
                    self.show("calendar")
                }
            }
            K::Return | K::KP_Enter => self.cal_move(if view == "y" { "m" } else { "d" }),
            K::plus | K::equal | K::KP_Add if view == "d" => self.cal_move("plus"),
            K::minus | K::KP_Subtract if view == "d" => self.cal_move("minus"),
            K::BackSpace => self.back(),
            _ if matches!(c, "t" | "h" | "s" | "d" | "w" | "m" | "y" | "r") => self.cal_move(c),
            _ => return false,
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn item(from: &str, to: &str) -> Event {
        Event {
            name: "Встреча https://example.org".into(),
            start: format!("2026-12-27 {from}"),
            end: format!("2026-12-27 {to}"),
            all: false,
        }
    }
    #[test]
    fn overlaps_and_privacy() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        let v = [
            item("09:00", "10:30"),
            item("10:00", "11:30"),
            item("13:00", "14:00"),
        ];
        assert_eq!(
            availability(&v, d, 570).unwrap(),
            tr!("Занято до 11:30", "Busy until 11:30")
        );
        assert_eq!(
            availability(&v, d, 690).unwrap(),
            tr!(
                "До следующей встречи 1 ч 30 мин",
                "Next meeting in 1 h 30 min"
            )
        );
        assert_eq!(availability(&v, d, 840), None);
        assert_eq!(event_text(&v[0], d, true).1, tr!("Занято", "Busy"));
    }
    #[test]
    fn boundary() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        let mut e = item("23:00", "00:00");
        e.end = "2026-12-28 00:00".into();
        let a = [e];
        assert_eq!(clipped(&a[0], d), (1380, 1440));
        assert_eq!(day_events(&a, d + Days::new(1)).count(), 0);
        assert_eq!(monday(d).day(), 21);
        assert_eq!(limits(d, "w", 1).1.day(), 28);
        assert!(limits(d, "s", 1).1 >= d + Days::new(14));
        assert_eq!(
            period(NaiveDate::from_ymd_opt(2024, 1, 31).unwrap(), 1).day(),
            29
        );
    }
}
