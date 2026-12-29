//! The preview and the Wayland overlay use the same time-based particle model.
use super::*;
use g::cairo::Context;
use serde::{Deserialize, Serialize};
use std::{
    f64::consts::{PI, TAU},
    time::Instant,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    pub launch: u32,
    pub shape: u32,
    pub palette: u32,
    pub pieces: u32,
    pub size: u32,
    pub gravity: u32,
    pub spread: u32,
    pub emoji_set: u32,
    pub all_screens: bool,
    pub still: bool,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            launch: 0,
            shape: 0,
            palette: 0,
            pieces: 390,
            size: 100,
            gravity: 100,
            spread: 52,
            emoji_set: 0,
            all_screens: true,
            still: false,
        }
    }
}
impl Style {
    fn clean(mut self) -> Self {
        self.launch = self.launch.min(2);
        self.shape = self.shape.min(6);
        self.palette = self.palette.min(4);
        self.pieces = self.pieces.clamp(60, 900);
        self.size = self.size.clamp(50, 200);
        self.gravity = self.gravity.clamp(50, 170);
        self.spread = self.spread.clamp(15, 100);
        self.emoji_set = self.emoji_set.min(4);
        self
    }
}
type Rgb = [u8; 3];
fn shapes() -> [&'static str; 7] {
    [
        tr!("Смесь", "Mixed"),
        tr!("Бумага", "Paper"),
        tr!("Круги", "Circles"),
        tr!("Ленты", "Ribbons"),
        tr!("Звёзды", "Stars"),
        tr!("Сердца", "Hearts"),
        tr!("Эмодзи", "Emoji"),
    ]
}
fn palettes() -> [&'static str; 5] {
    [
        tr!("Тема системы", "System theme"),
        tr!("Спектр", "Spectrum"),
        tr!("Золото", "Gold"),
        tr!("Пастель", "Pastel"),
        tr!("Монохром", "Monochrome"),
    ]
}
const EMOJI: [&[&str]; 5] = [
    &["🎉", "🥳", "🎈", "✨", "👏"],
    &["⭐", "🪐", "🚀", "🌙", "💫"],
    &["❄️", "🎁", "🎄", "⛄", "🔔"],
    &["🌷", "🌿", "🌼", "🌸", "🦋"],
    &["❤️", "💜", "💛", "🩷", "💙"],
];
fn palette(index: u32, accents: [Rgb; 4]) -> [Rgb; 6] {
    match index {
        1 => [
            [255, 101, 104],
            [255, 190, 75],
            [57, 216, 172],
            [69, 179, 255],
            [179, 140, 255],
            [255, 120, 196],
        ],
        2 => [
            [255, 174, 45],
            [254, 218, 115],
            [229, 143, 43],
            [255, 240, 190],
            [255, 255, 238],
            [255, 199, 92],
        ],
        3 => [
            [253, 181, 193],
            [197, 178, 255],
            [167, 211, 255],
            [156, 236, 218],
            [255, 215, 159],
            [253, 240, 186],
        ],
        4 => [
            [36, 38, 43],
            [240, 242, 243],
            [149, 154, 163],
            [245, 247, 249],
            [76, 84, 96],
            [200, 202, 206],
        ],
        _ => [
            accents[0],
            accents[1],
            accents[2],
            accents[3],
            [247, 187, 104],
            [243, 125, 132],
        ],
    }
}
struct Random(u64);
impl Random {
    fn n(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / 9007199254740992.
    }
    fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.n()
    }
}
struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    gravity: f64,
    drag: f64,
    delay: f64,
    life: f64,
    phase: f64,
    spin: f64,
    flip: f64,
    flutter: f64,
    radius: f64,
    shape: u32,
    color: Rgb,
    emoji: usize,
}
#[derive(Clone, Copy)]
struct Pose {
    x: f64,
    y: f64,
    angle: f64,
    tilt: f64,
    opacity: f64,
}
impl Particle {
    fn at(&self, t: f64, still: bool) -> Option<Pose> {
        let t = t - self.delay;
        if t < 0. || t > self.life {
            return None;
        }
        let opacity = ((self.life - t) / if still { 0.56 } else { 0.68 }).clamp(0., 1.);
        if still {
            return Some(Pose {
                x: self.x,
                y: self.y,
                angle: self.phase,
                tilt: 1.,
                opacity,
            });
        }
        // Linear air resistance and constant gravity have an exact solution.
        // Lateral oscillation grows as the initial horizontal velocity decays.
        let remaining = (-self.drag * t).exp();
        let travel = (1. - remaining) / self.drag;
        let terminal = self.gravity / self.drag;
        let x = self.x
            + self.vx * travel
            + self.flutter * (1. - remaining) * (t * 4. + self.phase).sin();
        let y = self.y + (self.vy - terminal) * travel + terminal * t;
        let angle = self.phase + self.spin * t;
        let tilt = if matches!(self.shape, 2 | 6) {
            1.
        } else {
            (self.phase + t * self.flip).cos()
        };
        Some(Pose {
            x,
            y,
            angle,
            tilt,
            opacity,
        })
    }
}
struct Rocket {
    x: f64,
    y: f64,
    time: f64,
    from: f64,
}
struct Burst {
    particles: Vec<Particle>,
    rockets: Vec<Rocket>,
    duration: f64,
    still: bool,
    glyphs: Vec<g::pango::Layout>,
}
fn tint(cr: &Context, c: Rgb, a: f64) {
    cr.set_source_rgba(
        c[0] as f64 / 255.,
        c[1] as f64 / 255.,
        c[2] as f64 / 255.,
        a.clamp(0., 1.),
    )
}
#[link(name = "pangocairo-1.0")]
unsafe extern "C" {
    fn pango_cairo_show_layout(cr: *mut g::cairo::ffi::cairo_t, l: *mut g::pango::ffi::PangoLayout);
}
fn draw_glyph(cr: &Context, layout: &g::pango::Layout, r: f64, opacity: f64) {
    use glib::translate::ToGlibPtr;
    let (w, h) = layout.pixel_size();
    let z = r * 2.4 / (w.max(h).max(1) as f64);
    cr.scale(z, z);
    cr.move_to(-0.5 * w as f64, -0.5 * h as f64);
    if opacity < 1. {
        cr.push_group()
    }
    // Both borrowed pointers stay valid until Pango has drawn the glyph.
    unsafe { pango_cairo_show_layout(cr.to_raw_none(), layout.to_glib_none().0) }
    if opacity < 1. {
        let _ = cr.pop_group_to_source();
        let _ = cr.paint_with_alpha(opacity);
    }
}
impl Burst {
    fn build(style: &Style, seed: u64, still: bool, accents: [Rgb; 4]) -> Self {
        let s = style.clone().clean();
        let colors = palette(s.palette, accents);
        let mut rng = Random(seed);
        let count = if still {
            12
        } else if s.shape == 6 {
            s.pieces.min(135)
        } else {
            s.pieces
        };
        let mut particles = Vec::with_capacity(count as usize);
        let mut duration: f64 = 0.;
        let rockets = if s.launch == 0 && !still {
            vec![
                Rocket {
                    x: 0.27,
                    y: 0.35,
                    time: 0.42,
                    from: 0.18,
                },
                Rocket {
                    x: 0.73,
                    y: 0.32,
                    time: 0.65,
                    from: 0.82,
                },
                Rocket {
                    x: 0.5,
                    y: 0.22,
                    time: 1.02,
                    from: 0.52,
                },
            ]
        } else {
            vec![]
        };
        for i in 0..count {
            let drag = rng.between(1.55, 2.65);
            let gravity = rng.between(0.55, 0.94) * s.gravity as f64 / 100.;
            let spread = s.spread as f64 / 52.;
            let (x, y, vx, vy, delay, life) = if still {
                (
                    rng.between(0.08, 0.92),
                    rng.between(0.15, 0.85),
                    0.,
                    0.,
                    0.,
                    1.9,
                )
            } else if s.launch == 0 {
                let host = &rockets[i as usize % 3];
                let theta = rng.n() * TAU;
                let speed = rng.between(0.23, 1.15) * drag * (0.40 + spread * 0.60);
                (
                    host.x,
                    host.y,
                    theta.cos() * speed * 0.37,
                    theta.sin() * speed * 0.61 - 0.32,
                    host.time + rng.between(0., 0.065),
                    rng.between(1.65, 3.50),
                )
            } else if s.launch == 1 {
                let sign = if i % 2 == 0 { 1. } else { -1. };
                let angle = rng.between(-0.48, 0.48) * spread + 0.68;
                let speed = drag * rng.between(0.88, 1.6);
                (
                    if sign > 0. { 0.0 } else { 1.0 },
                    1.015,
                    sign * angle.sin() * speed * 0.71,
                    -angle.cos() * speed * 1.23,
                    rng.between(0., 0.18),
                    rng.between(2.3, 4.20),
                )
            } else {
                (
                    rng.n(),
                    rng.between(-0.12, 0.),
                    rng.between(-0.16, 0.16) * spread,
                    rng.between(0.18, 0.75),
                    rng.between(0., 0.90),
                    rng.between(2.45, 3.95),
                )
            };
            let shape = if s.shape == 0 {
                match (rng.n() * 12.) as u32 {
                    0..=5 => 1,
                    6..=8 => 2,
                    9 => 3,
                    _ => 4,
                }
            } else {
                s.shape
            };
            let radius =
                rng.between(3.2, 7.3) * s.size as f64 / 100. * if shape == 6 { 2.55 } else { 1. };
            duration = duration.max(delay + life);
            particles.push(Particle {
                x,
                y,
                vx,
                vy,
                gravity,
                drag,
                delay,
                life,
                phase: rng.n() * TAU,
                spin: rng.between(-5.0, 5.0),
                flip: rng.between(3.3, 9.2),
                flutter: rng.between(0.007, 0.027),
                radius,
                shape,
                color: colors[(rng.n() * 6.) as usize],
                emoji: (rng.n() * 5.) as usize,
            });
        }
        Self {
            particles,
            rockets,
            duration,
            still,
            glyphs: vec![],
        }
    }
    fn new(area: &g::DrawingArea, s: &Style, skin: u8) -> Self {
        let animations = g::Settings::default().is_none_or(|g| g.is_gtk_enable_animations());
        let mut model = Self::build(
            s,
            Local::now().timestamp_micros() as u64,
            s.still || !animations,
            theme::accents(),
        );
        if s.shape == 6 {
            for glyph in EMOJI[s.emoji_set.min(4) as usize] {
                let l = area.create_pango_layout(Some(symbols::toned(glyph, skin)));
                l.set_font_description(Some(&g::pango::FontDescription::from_string(
                    "Noto Color Emoji 28",
                )));
                model.glyphs.push(l)
            }
        }
        model
    }
    fn draw(&self, cr: &Context, w: f64, h: f64, t: f64) {
        let scale = (w.min(h * 1.6) / 960.).clamp(0.38, 1.5);
        cr.set_line_cap(g::cairo::LineCap::Round);
        for rocket in &self.rockets {
            let u = 1. - (rocket.time - t) / 0.42;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            for k in (0..17).rev() {
                let a = 1. - k as f64 / 17.;
                let t = u - k as f64 * 0.014;
                if t < 0. {
                    continue;
                }
                let y = rocket.y + (1. - rocket.y) * (1. - t).powf(1.45);
                cr.arc(
                    (rocket.from + (rocket.x - rocket.from) * t) * w,
                    y * h,
                    scale * (0.6 + 2.5 * a),
                    0.,
                    TAU,
                );
                cr.set_source_rgba(1., 0.84, 0.52, a * a);
                let _ = cr.fill();
            }
        }
        for p in &self.particles {
            let Some(v) = p.at(t, self.still) else {
                continue;
            };
            let r = p.radius * scale;
            let x = v.x * w;
            let y = v.y * h;
            if x < -r * 4. || y < -r * 4. || x > w + r * 4. || y > h + r * 4. {
                continue;
            }
            let _ = cr.save();
            cr.translate(x, y);
            cr.rotate(if p.shape == 6 {
                v.angle.sin() * 0.38
            } else {
                v.angle
            });
            let flip = v.tilt.abs().max(0.09);
            cr.scale(1., flip);
            let alpha = v.opacity * (0.78 + 0.22 * flip);
            tint(cr, p.color, alpha);
            match p.shape {
                2 => cr.arc(0., 0., r * 0.66, 0., TAU),
                3 => {
                    cr.set_line_width(r * 0.54);
                    cr.move_to(-1.8 * r, 0.);
                    cr.curve_to(-0.5 * r, -1.7 * r, 0.15 * r, 1.5 * r, 1.8 * r, 0.);
                    let _ = cr.stroke();
                }
                4 => {
                    for i in 0..10 {
                        let th = i as f64 * PI / 5. - PI * 0.5;
                        let a = r * if i % 2 == 0 { 1.2 } else { 0.55 };
                        if i == 0 {
                            cr.move_to(a * th.cos(), a * th.sin())
                        } else {
                            cr.line_to(a * th.cos(), a * th.sin())
                        }
                    }
                    cr.close_path()
                }
                5 => {
                    cr.move_to(0., r);
                    cr.curve_to(-2. * r, -0.3 * r, -0.7 * r, -1.7 * r, 0., -0.5 * r);
                    cr.curve_to(0.7 * r, -1.7 * r, 2. * r, -0.3 * r, 0., r);
                    cr.close_path()
                }
                6 if !self.glyphs.is_empty() => draw_glyph(cr, &self.glyphs[p.emoji], r, alpha),
                _ => cr.rectangle(-r, -0.45 * r, 2. * r, 0.9 * r),
            }
            let _ = cr.fill();
            let _ = cr.restore();
        }
    }
}
pub fn surface(app: &g::Application, id: &str, layer: Layer) -> g::ApplicationWindow {
    let w = g::ApplicationWindow::builder()
        .application(app)
        .decorated(false)
        .build();
    if gtk4_layer_shell::is_supported() {
        w.init_layer_shell();
        w.set_namespace(Some(id));
        w.set_layer(layer);
        w.add_css_class("effect");
        w.set_keyboard_mode(KeyboardMode::None);
        w.set_exclusive_zone(-1);
        w.connect_map(|w| {
            if let Some(s) = w.surface() {
                s.set_input_region(Some(&g::cairo::Region::create()))
            }
        });
    } else {
        w.set_title(Some(tr!("Такт", "Takt")));
        w.set_resizable(false);
        if layer == Layer::Overlay {
            w.set_default_size(720, 480);
        }
    }
    w
}
fn play(app: &g::Application, style: &Style, skin: u8) {
    let targets: Vec<_> = if style.all_screens && gtk4_layer_shell::is_supported() {
        let monitors = gdk::Display::default().unwrap().monitors();
        (0..monitors.n_items())
            .filter_map(|i| monitors.item(i).and_downcast::<gdk::Monitor>().map(Some))
            .collect()
    } else {
        vec![None]
    };
    for monitor in targets {
        let win = surface(app, "takt-salute", Layer::Overlay);
        if gtk4_layer_shell::is_supported() {
            if let Some(screen) = monitor {
                LayerShell::set_monitor(&win, Some(&screen))
            }
            for edge in [Edge::Top, Edge::Left, Edge::Bottom, Edge::Right] {
                win.set_anchor(edge, true)
            }
        }
        let area = g::DrawingArea::new();
        win.set_child(Some(&area));
        let burst = Burst::new(&area, style, skin);
        let duration = burst.duration;
        let clock = Rc::new(Cell::new(None::<Instant>));
        let timer = clock.clone();
        area.set_draw_func(move |_, cr, w, h| {
            let epoch = clock.get().unwrap_or_else(|| {
                let now = Instant::now();
                clock.set(Some(now));
                now
            });
            burst.draw(cr, w as f64, h as f64, epoch.elapsed().as_secs_f64())
        });
        let weak = win.downgrade();
        area.add_tick_callback(move |v, _| {
            if timer
                .get()
                .is_some_and(|start| start.elapsed().as_secs_f64() >= duration)
            {
                if let Some(win) = weak.upgrade() {
                    win.close()
                }
                return glib::ControlFlow::Break;
            }
            v.queue_draw();
            glib::ControlFlow::Continue
        });
        let weak = win.downgrade();
        after((duration * 1000.) as u64 + 950, move || {
            if let Some(w) = weak.upgrade() {
                w.close()
            }
        });
        win.present()
    }
}
pub fn run() -> glib::ExitCode {
    let app = g::Application::new(
        Some(&format!("{}.Confetti", crate::platform::id())),
        gio::ApplicationFlags::HANDLES_COMMAND_LINE,
    );
    app.connect_startup(|_| stylesheet());
    let active = Rc::new(RefCell::new(std::collections::VecDeque::new()));
    app.connect_command_line(move |app, line| {
        let c: Config = read(&cfg("config.json"));
        let style = line
            .arguments()
            .get(1)
            .and_then(|v| v.to_str())
            .and_then(|s| serde_json::from_str::<Style>(s).ok())
            .unwrap_or(c.salute);
        let mut queue = active.borrow_mut();
        queue.retain(|burst: &Vec<glib::WeakRef<g::Window>>| {
            burst.iter().any(|v| v.upgrade().is_some())
        });
        while queue.len() >= 4 {
            if let Some(old) = queue.pop_front() {
                for w in old {
                    if let Some(w) = w.upgrade() {
                        w.close()
                    }
                }
            }
        }
        let previous = app.windows();
        play(app, &style, c.skin_tone);
        queue.push_back(
            app.windows()
                .iter()
                .filter(|w| !previous.contains(w))
                .map(|w| w.downgrade())
                .collect(),
        );
        0.into()
    });
    let arg = std::env::args().nth(2).unwrap_or_default();
    app.run_with_args(&["takt", &arg])
}

fn choose(labels: &[&str], id: u32) -> g::DropDown {
    let d = g::DropDown::from_strings(labels);
    d.set_selected(id);
    d.set_hexpand(true);
    d.add_css_class("fx-choice");
    d
}
fn slider(low: f64, high: f64, step: f64, start: u32) -> g::Scale {
    let scale = g::Scale::with_range(H, low, high, step);
    scale.set_hexpand(true);
    scale.set_draw_value(true);
    scale.set_digits(0);
    scale.set_value_pos(g::PositionType::Right);
    scale.set_value(start as f64);
    scale.add_css_class("fx-scale");
    scale
}
pub fn editor(body: &g::Box, c: &Config) -> Rc<RefCell<Style>> {
    body.add_css_class("fx-page");
    let start = c.salute.clone().clean();
    let skin = c.skin_tone;
    let settings = Rc::new(RefCell::new(start.clone()));
    let area = g::DrawingArea::new();
    area.add_css_class("fx-preview");
    area.set_size_request(-1, 172);
    let preview = Rc::new(RefCell::new(Burst::new(&area, &start, skin)));
    let epoch = Rc::new(Cell::new(None::<Instant>));
    let time = epoch.clone();
    let model = preview.clone();
    area.set_draw_func(move |_, cr, w, h| {
        let model = model.borrow();
        let t = time
            .get()
            .map(|s| s.elapsed().as_secs_f64())
            .unwrap_or_else(|| {
                if model.still {
                    0.2
                } else if model.rockets.is_empty() {
                    0.98
                } else {
                    1.55
                }
            });
        model.draw(cr, w as f64, h as f64, t);
    });
    body.append(&area);
    let buttons = line(8);
    let hint = label("Super P   M   B", "fx-meta");
    hint.set_tooltip_text(Some(tr!(
        "Быстрый запуск из меню «Такт»",
        "Quick launch from the Takt menu"
    )));
    hint.set_hexpand(true);
    buttons.append(&hint);
    let clock = epoch.clone();
    let screen = area.downgrade();
    let live = preview.clone();
    buttons.append(&btn(tr!("Повторить", "Retry"), "", move || {
        let Some(screen) = screen.upgrade() else {
            return;
        };
        let was_running = clock.replace(Some(Instant::now())).is_some();
        if was_running {
            return;
        }
        let clock = clock.clone();
        let live = live.clone();
        screen.add_tick_callback(move |v, _| {
            v.queue_draw();
            if clock
                .get()
                .is_some_and(|t| t.elapsed().as_secs_f64() < live.borrow().duration)
            {
                return glib::ControlFlow::Continue;
            }
            clock.set(None);
            glib::ControlFlow::Break
        });
    }));
    let temp = settings.clone();
    buttons.append(&btn(
        tr!("На весь экран", "Full screen"),
        "primary",
        move || {
            if let Ok(style) = serde_json::to_string(&*temp.borrow()) {
                let _ = Command::new(std::env::current_exe().unwrap())
                    .args(["confetti", &style])
                    .spawn();
            }
        },
    ));
    body.append(&buttons);
    let grid = g::Grid::builder()
        .column_spacing(14)
        .row_spacing(9)
        .column_homogeneous(false)
        .build();
    body.append(&grid);
    let launch = choose(
        &[
            tr!("Фейерверк", "Fireworks"),
            tr!("Фонтаны", "Fountains"),
            tr!("Дождь", "Rain"),
        ],
        start.launch,
    );
    let shape = choose(&shapes(), start.shape);
    let colors = choose(&palettes(), start.palette);
    let symbols = choose(
        &[
            tr!("Праздник", "Celebration"),
            tr!("Космос", "Space"),
            tr!("Зима", "Winter"),
            tr!("Весна", "Spring"),
            tr!("Сердца", "Hearts"),
        ],
        start.emoji_set,
    );
    let screens = choose(
        &[tr!("Активный", "Active"), tr!("Все экраны", "All displays")],
        start.all_screens as u32,
    );
    let color_title = label(tr!("Палитра", "Palette"), "");
    let emoji_title = label(tr!("Набор", "Set"), "");
    let particles = slider(60., 900., 30., start.pieces);
    let mut col_index = 0;
    for (name, field) in [
        (tr!("Запуск", "Launch"), &launch),
        (tr!("Фигуры", "Shapes"), &shape),
        (tr!("Палитра", "Palette"), &colors),
        (tr!("Экран", "Display"), &screens),
        (tr!("Набор", "Set"), &symbols),
    ] {
        let title = match name {
            _ if name == tr!("Палитра", "Palette") => color_title.clone(),
            _ if name == tr!("Набор", "Set") => emoji_title.clone(),
            _ => label(name, ""),
        };
        let pos = col_index % 2 * 2;
        let row = if name == tr!("Набор", "Set") {
            1
        } else {
            col_index / 2
        };
        field.update_property(&[g::accessible::Property::Label(name)]);
        grid.attach(&title, pos, row, 1, 1);
        grid.attach(field, pos + 1, row, 1, 1);
        col_index += 1
    }
    let refresh: Rc<dyn Fn()> = {
        let s = settings.clone();
        let area = area.downgrade();
        Rc::new(move || {
            if let Some(a) = area.upgrade() {
                preview.replace(Burst::new(&a, &s.borrow(), skin));
                a.queue_draw();
            }
        })
    };
    let pick = |kind: u32| {
        let emoji = kind == 6;
        colors.set_visible(!emoji);
        color_title.set_visible(!emoji);
        symbols.set_visible(emoji);
        emoji_title.set_visible(emoji)
    };
    pick(start.shape);
    let cap = |b: &g::Scale, emoji: bool| {
        b.set_range(60., if emoji { 135. } else { 900. });
        b.set_increments(if emoji { 5. } else { 30. }, if emoji { 15. } else { 60. });
    };
    cap(&particles, start.shape == 6);
    if start.shape == 6 {
        settings.borrow_mut().pieces = start.pieces.min(135);
    }
    let controls = (
        colors.downgrade(),
        color_title.downgrade(),
        symbols.downgrade(),
        emoji_title.downgrade(),
        particles.downgrade(),
    );
    shape.connect_selected_notify(move |d| {
        let emoji = d.selected() == 6;
        if let Some(scale) = controls.4.upgrade() {
            cap(&scale, emoji)
        }
        if let Some(b) = controls.0.upgrade() {
            b.set_visible(!emoji)
        }
        if let Some(b) = controls.1.upgrade() {
            b.set_visible(!emoji)
        }
        if let Some(b) = controls.2.upgrade() {
            b.set_visible(emoji)
        }
        if let Some(b) = controls.3.upgrade() {
            b.set_visible(emoji)
        }
    });
    for (i, d) in [launch, shape, colors, screens, symbols]
        .into_iter()
        .enumerate()
    {
        let s = settings.clone();
        let reload = refresh.clone();
        d.connect_selected_notify(move |d| {
            let idx = d.selected();
            {
                let mut data = s.borrow_mut();
                match i {
                    0 => data.launch = idx,
                    1 => data.shape = idx,
                    2 => data.palette = idx,
                    3 => data.all_screens = idx == 1,
                    _ => data.emoji_set = idx,
                }
            }
            reload()
        });
    }

    for (i, (title, scale, suffix)) in [
        (tr!("Количество", "Amount"), particles.clone(), ""),
        (
            tr!("Размер", "Size"),
            slider(50., 200., 10., start.size),
            "%",
        ),
        (
            tr!("Разлёт", "Spread"),
            slider(15., 100., 1., start.spread),
            "°",
        ),
        (
            tr!("Падение", "Fall speed"),
            slider(50., 170., 5., start.gravity),
            "%",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        scale.update_property(&[g::accessible::Property::Label(title)]);
        scale.set_format_value_func(move |_, v| format!("{}{suffix}", v as u32));
        let x = i as i32 % 2 * 2;
        let row = 2 + i as i32 / 2;
        grid.attach(&label(title, ""), x, row, 1, 1);
        grid.attach(&scale, x + 1, row, 1, 1);
        let s = settings.clone();
        let reload = refresh.clone();
        scale.connect_value_changed(move |d| {
            let val = d.value().round() as u32;
            {
                let mut data = s.borrow_mut();
                match i {
                    0 => data.pieces = val,
                    1 => data.size = val,
                    2 => data.spread = val,
                    _ => data.gravity = val,
                }
            }
            reload()
        });
    }
    let still = g::CheckButton::with_label(tr!("Без полёта частиц", "Reduce motion"));
    still.set_active(start.still);
    let s = settings.clone();
    still.connect_toggled(move |b| {
        s.borrow_mut().still = b.is_active();
        refresh()
    });
    body.append(&still);
    body.append(&wrap(tr!("Салют пропускает клики. Если анимации в системе выключены, фигуры плавно исчезают на месте.", "Clicks pass through the confetti. When system animations are off, shapes fade in place."),"muted",77));
    settings
}

#[cfg(test)]
mod tests {
    use super::*;
    const COLORS: [Rgb; 4] = [
        [126, 156, 216],
        [152, 187, 108],
        [149, 127, 184],
        [220, 215, 186],
    ];
    #[test]
    fn trajectories() {
        for launch in 0..3 {
            let style = Style {
                launch,
                ..Default::default()
            };
            let fx = Burst::build(&style, 42, false, COLORS);
            assert_eq!(fx.particles.len(), 390);
            assert!(
                fx.particles
                    .iter()
                    .all(|p| p.at(fx.duration + 0.001, false).is_none())
            );
            for p in &fx.particles {
                let pose = p.at(p.delay + 0.25, false).unwrap();
                assert!(pose.x.is_finite() && pose.y.is_finite());
                assert!((0.0..=1.0).contains(&pose.opacity));
            }
        }
    }
    #[test]
    fn reduced_motion() {
        let fx = Burst::build(&Style::default(), 123, true, COLORS);
        assert_eq!(fx.particles.len(), 12);
        assert!(fx.rockets.is_empty());
        let p = &fx.particles[0];
        let a = p.at(0.2, true).unwrap();
        let b = p.at(1.77, true).unwrap();
        assert_eq!((a.x, a.y, a.angle), (b.x, b.y, b.angle));
        assert!(b.opacity < a.opacity)
    }
    #[test]
    fn limits() {
        let s = Style {
            pieces: u32::MAX,
            shape: 400,
            gravity: 0,
            ..Default::default()
        }
        .clean();
        assert_eq!((s.pieces, s.shape, s.gravity), (900, 6, 50));
    }
    // Reproducible, offline capture of the same Cairo drawing function used by GTK.
    #[test]
    #[ignore]
    fn film() {
        use std::io::Write;
        let dir = std::env::var("TAKT_RENDER").unwrap();
        for launch in 0..3 {
            let style = Style {
                launch,
                ..Default::default()
            };
            let fx = Burst::build(&style, 709, false, COLORS);
            let mut out = std::io::BufWriter::new(
                fs::File::create(format!("{dir}/fx-{launch}.bgra")).unwrap(),
            );
            let mut frame =
                g::cairo::ImageSurface::create(g::cairo::Format::ARgb32, 960, 600).unwrap();
            for i in 0..150 {
                let cr = Context::new(&frame).unwrap();
                tint(&cr, [22, 28, 40], 1.);
                cr.paint().unwrap();
                fx.draw(&cr, 960., 600., i as f64 / 30.);
                drop(cr);
                out.write_all(&frame.data().unwrap()).unwrap()
            }
        }
    }
}
