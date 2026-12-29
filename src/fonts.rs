// Fontconfig's application set is scoped to this process. Register before GTK
// creates the first Pango font map. Never write the user's shared font cache.
use super::*;
use std::{ffi::CString, os::unix::ffi::OsStrExt, ptr};
#[link(name = "fontconfig")]
unsafe extern "C" {
    fn FcConfigAppFontAddFile(config: *mut std::ffi::c_void, file: *const u8) -> i32;
}
const FACES: [&str; 3] = [
    "GolosText-Regular.ttf",
    "GolosText-Medium.ttf",
    "IBMPlexMono-Medium.otf",
];

pub fn register() {
    let dir = if let Ok(exe) = std::env::current_exe()
        && exe != home().join(".local/bin/takt")
        && let Some(root) = exe.parent()
        && root.join("fonts").is_dir()
    {
        root.join("fonts")
    } else {
        crate::platform::asset("fonts")
    };
    for file in FACES {
        let Ok(path) = CString::new(dir.join(file).as_os_str().as_bytes()) else {
            continue;
        };
        // SAFETY: null selects Fontconfig's current configuration. The
        // terminated path is valid for the duration of the synchronous call.
        if unsafe { FcConfigAppFontAddFile(ptr::null_mut(), path.as_ptr().cast()) } == 0 {
            eprintln!(
                "{}",
                tr_format!(
                    "Такт — шрифт {file} недоступен, использую системный",
                    "Takt — font {file} unavailable, using system font"
                )
            );
        }
    }
}
pub fn check() -> bool {
    if g::init().is_err() {
        return false;
    }
    let context = label("Аа Яя", "").pango_context();
    [
        ("Golos Text", "Regular"),
        ("Golos Text", "Medium"),
        ("IBM Plex Mono", "Medium"),
    ]
    .iter()
    .all(|(family, style)| {
        let desc = g::pango::FontDescription::from_string(&format!("{family} {style} 14"));
        let Some(font) = context.load_font(&desc) else {
            return false;
        };
        let actual = font.describe();
        println!("{actual}");
        actual.family().is_some_and(|name| name == *family)
            && actual.weight() == desc.weight()
            && "АаЯяЁёЫыШшФфДд123ABC".chars().all(|c| font.has_char(c))
    })
}
