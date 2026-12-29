//! Private GTK symbols. The same mask draws a toolbar control or a coloured
//! section icon. The latter gets its tile, edge and ink from the shell palette.
use super::*;

const NAMES: &str = include_str!(concat!(env!("OUT_DIR"), "/icons.txt"));

pub fn install() {
    gio::resources_register_include!("icons.gresource").expect("Takt icons");
    let theme = g::IconTheme::for_display(&gdk::Display::default().unwrap());
    theme.add_resource_path("/org/okolitsa/Takt/icons");
}

pub fn check() -> bool {
    if g::init().is_err() {
        return false;
    }
    install();
    let theme = g::IconTheme::for_display(&gdk::Display::default().unwrap());
    for name in NAMES.lines() {
        if !theme.has_icon(name) {
            eprintln!("Missing {name}");
            return false;
        }
        for scale in [1, 2] {
            let paintable = theme.lookup_icon(
                name,
                &[],
                16,
                scale,
                g::TextDirection::Ltr,
                g::IconLookupFlags::empty(),
            );
            if !paintable.is_symbolic() || paintable.intrinsic_width() < 1 {
                eprintln!("Invalid symbolic icon: {name}");
                return false;
            }
        }
    }
    println!("OK {} symbolic icons at 1x and 2x", NAMES.lines().count());
    true
}

pub fn tile(name: &str, size: i32) -> g::Image {
    let image = g::Image::from_icon_name(name);
    image.set_pixel_size(size - 6);
    image.set_valign(Align::Center);
    image.add_css_class("takt-tile");
    image.add_css_class(match name {
        "takt-calendar-symbolic" | "takt-image-symbolic" | "takt-salute-symbolic" => "rose",
        "takt-pocket-symbolic"
        | "takt-chat-symbolic"
        | "takt-translate-symbolic"
        | "takt-save-symbolic"
        | "takt-restore-symbolic"
        | "takt-check-symbolic"
        | "takt-plus-symbolic" => "teal",
        "takt-tools-symbolic"
        | "takt-focus-symbolic"
        | "takt-layout-symbolic"
        | "takt-lock-symbolic"
        | "takt-palette-symbolic"
        | "takt-expand-symbolic"
        | "takt-center-symbolic" => "violet",
        "takt-notes-symbolic"
        | "takt-smile-symbolic"
        | "takt-package-symbolic"
        | "takt-history-symbolic" => "orange",
        "takt-clipboard-symbolic"
        | "takt-link-symbolic"
        | "takt-widgets-symbolic"
        | "takt-search-symbolic"
        | "takt-send-window-symbolic" => "sky",
        "takt-terminal-symbolic"
        | "takt-keys-symbolic"
        | "takt-text-symbolic"
        | "takt-list-symbolic"
        | "takt-file-symbolic" => "ink",
        _ => "blue",
    });
    image
}

pub fn palette(theme_name: Option<&str>, dark: bool) -> &'static str {
    let dark = match theme_name {
        Some("Okolitsa-Dark" | "Runy-Dark") => true,
        Some("Okolitsa-Light" | "Runy-Light") => false,
        _ => dark,
    };
    if dark {
        include_str!("../icons/dark.css")
    } else {
        include_str!("../icons/light.css")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_declared_icons_exist() {
        let used: std::collections::BTreeSet<_> = [
            include_str!("main.rs"),
            include_str!("pocket.rs"),
            include_str!("launcher.rs"),
            include_str!("commands.rs"),
            include_str!("calendar.rs"),
            include_str!("chrome.rs"),
            include_str!("clipboard.rs"),
            include_str!("conversation.rs"),
            include_str!("data.rs"),
            include_str!("panels.rs"),
            include_str!("scratch.rs"),
            include_str!("summary.rs"),
            include_str!("symbols.rs"),
            include_str!("tools.rs"),
            include_str!("translator.rs"),
        ]
        .into_iter()
        .flat_map(|src| src.split('"'))
        .filter(|name| name.starts_with("takt-") && name.ends_with("-symbolic"))
        .collect();
        assert_eq!(used, NAMES.lines().collect());
    }

    #[test]
    fn shell_palette_and_fallback() {
        let light = palette(None, false);
        let dark = palette(None, true);
        assert_ne!(light, dark);
        assert_eq!(palette(Some("Okolitsa-Dark"), false), dark);
        assert_eq!(palette(Some("Okolitsa-Light"), true), light);
        assert_eq!(palette(Some("Adwaita"), true), dark);
    }
}
