//! BobukKit roles driven by the session's resolved palette (Niti / Yantar).
use super::*;
use std::collections::BTreeMap;
type Colors = BTreeMap<String, String>;
type Rgb = [u8; 3];
fn rgb(value: &str) -> Option<Rgb> {
    let raw = value.strip_prefix('#')?;
    if raw.len() != 6 || !raw.is_ascii() {
        return None;
    }
    let i = u32::from_str_radix(raw, 16).ok()?;
    Some([(i >> 16) as u8, (i >> 8) as u8, i as u8])
}
fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
fn lum(c: Rgb) -> f64 {
    let [r, g, b] = c.map(|x| {
        let a = x as f64 / 255.;
        if a <= 0.04045 {
            a / 12.92
        } else {
            ((a + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (lum(a), lum(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|i| ((a[i] as f64) * (1. - t) + b[i] as f64 * t).round() as u8)
}
fn readable(ink: Rgb, bg: Rgb) -> Rgb {
    let end = if contrast([0; 3], bg) > contrast([255; 3], bg) {
        [0; 3]
    } else {
        [255; 3]
    };
    (0..=100)
        .map(|i| mix(ink, end, i as f64 / 100.))
        .find(|c| contrast(*c, bg) >= 4.5)
        .unwrap_or(end)
}
fn parse(s: &str) -> Colors {
    s.lines()
        .filter_map(|l| {
            let (k, v) = l.trim().strip_prefix('$')?.split_once(':')?;
            let v = v.trim().trim_end_matches(';');
            rgb(v)?;
            Some((k.into(), v.into()))
        })
        .collect()
}
fn roles(map: &Colors, dark: bool) -> Colors {
    let get = |k: &str, fallback: Rgb| map.get(k).and_then(|s| rgb(s)).unwrap_or(fallback);
    let panel = get("surface", if dark { [27, 29, 32] } else { [250, 250, 250] });
    let fg = get(
        "on_surface",
        if dark { [242, 243, 242] } else { [28, 29, 30] },
    );
    let primary = get(
        "primary",
        if dark { [135, 183, 244] } else { [40, 94, 159] },
    );
    let accent = readable(primary, panel);
    let elevated = mix(panel, fg, 0.06);
    let selected = mix(panel, accent, 0.16);
    let ink = readable(readable(fg, panel), selected);
    let muted = readable(
        readable(get("on_surface_variant", mix(panel, fg, 0.67)), panel),
        elevated,
    );
    let keybg = mix(panel, accent, 0.095);
    let keyink = readable(get("on_primary", panel), primary);
    [
        ("panel", panel),
        ("ink", ink),
        ("danger", readable(get("error", [201, 69, 64]), panel)),
        ("muted", muted),
        ("accent", accent),
        ("keycap", primary),
        ("keyink", keyink),
        ("keybg", keybg),
        ("keyfg", readable(accent, keybg)),
        ("detail", readable(muted, selected)),
        ("line", mix(panel, fg, 0.19)),
        ("rule", mix(panel, accent, 0.30)),
        ("hover", mix(panel, fg, 0.08)),
        ("elevated", elevated),
        ("selected", selected),
        ("success", readable(get("tertiary", accent), panel)),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), hex(v)))
    .collect()
}
fn render(s: &str, dark: bool, theme_name: Option<&str>) -> String {
    let colors = roles(&parse(s), dark);
    let mut css = include_str!("style.css").to_owned();
    let dark_panel = lum(rgb(&colors["panel"]).unwrap()) < 0.18;
    css.push_str(icons::palette(theme_name, dark_panel));
    for (k, v) in colors {
        css = css.replace(&format!("@{k}@"), &v)
    }
    css
}
fn reload(provider: &g::CssProvider) {
    let text = fs::read_to_string(home().join(".config/niti-vala/colors.scss")).unwrap_or_default();
    let dark = if text.is_empty() {
        out(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "color-scheme"],
        )
        .contains("dark")
    } else {
        false
    };
    let icon_theme = g::Settings::default().and_then(|s| s.gtk_icon_theme_name());
    provider.load_from_string(&render(&text, dark, icon_theme.as_deref()))
}
pub fn install() {
    let p = g::CssProvider::new();
    reload(&p);
    if let Some(settings) = g::Settings::default() {
        let css = p.clone();
        settings.connect_gtk_icon_theme_name_notify(move |_| reload(&css));
    }
    g::style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &p, 860);
    // Watch the directory, not the inode. Yantar atomically replaces colors.scss.
    let dir = gio::File::for_path(home().join(".config/niti-vala"));
    if let Ok(monitor) = dir.monitor_directory(
        gio::FileMonitorFlags::WATCH_MOVES,
        None::<&gio::Cancellable>,
    ) {
        let seq = Rc::new(Cell::new(0));
        monitor.connect_changed(move |_, a, b, _| {
            if ![Some(a), b].iter().flatten().any(|f| {
                f.basename()
                    .is_some_and(|n| n == std::path::Path::new("colors.scss"))
            }) {
                return;
            }
            let rev = seq.get() + 1;
            seq.set(rev);
            let seq = seq.clone();
            let css = p.clone();
            after(80, move || {
                if seq.get() == rev {
                    reload(&css)
                }
            })
        });
        WATCH.with(|w| w.replace(Some(monitor)));
    }
}
thread_local! {static WATCH:RefCell<Option<gio::FileMonitor>>=const{RefCell::new(None)};}
pub fn check() -> bool {
    let s = fs::read_to_string("/dev/stdin").unwrap_or_default();
    let colors = parse(&s);
    if !["primary", "on_primary", "surface", "on_surface"]
        .iter()
        .all(|k| colors.contains_key(*k))
    {
        return false;
    }
    let r = roles(&colors, false);
    let c = |k: &str| rgb(&r[k]).unwrap();
    let score = [
        ("keyink", "keycap"),
        ("keyfg", "keybg"),
        ("detail", "selected"),
        ("ink", "panel"),
        ("muted", "panel"),
        ("ink", "selected"),
        ("accent", "panel"),
    ]
    .into_iter()
    .map(|(a, b)| contrast(c(a), c(b)))
    .fold(21.0, f64::min);
    println!("{} {} {:.2}", r["panel"], r["keycap"], score);
    score >= 4.5
}
#[test]
fn themes() {
    for s in [
        "$surface: #fffffe;\n$primary: #fffcfa;\n$on_primary: #eeeeee;",
        "$surface: #1a1b26;\n$primary: #7aa2f7;\n$on_surface: #a9b1d6;",
    ] {
        let c = roles(&parse(s), false);
        assert!(contrast(rgb(&c["keyink"]).unwrap(), rgb(&c["keycap"]).unwrap()) >= 4.5);
        assert!(!render(s, false, None).contains('@'));
        assert_eq!(c["panel"], parse(s)["surface"])
    }
    assert!(parse("$primary: red; }").is_empty())
}

/// Keep the session's own accent family available to custom Cairo rendering.
pub fn accents() -> [[u8; 3]; 4] {
    let values = parse(
        &fs::read_to_string(home().join(".config/niti-vala/colors.scss")).unwrap_or_default(),
    );
    let c = |k: &str, fallback: Rgb| values.get(k).and_then(|v| rgb(v)).unwrap_or(fallback);
    [
        c("primary", [126, 156, 216]),
        c("secondary", [152, 187, 108]),
        c("tertiary", [149, 127, 184]),
        c("on_surface", [220, 215, 186]),
    ]
}
