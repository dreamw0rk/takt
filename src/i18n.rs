//! Interface language only. Translation targets, user content and action IDs
//! must never be translated. Both native and Flatpak builds use this module.
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Default, PartialEq, Eq, Copy, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Ru,
    En,
    #[default]
    #[serde(other)]
    System,
}
pub const LANGUAGES: [Language; 3] = [Language::System, Language::Ru, Language::En];
static ENGLISH: AtomicBool = AtomicBool::new(false);

fn resolve(preference: Language, env: impl Fn(&str) -> Option<String>) -> Language {
    use Language::*;
    if preference != System {
        return preference;
    }
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(&env)
        .find(|s| !s.is_empty())
        .unwrap_or_default();
    if matches!(locale.as_str(), "C" | "POSIX") {
        return En;
    }
    let languages = env("LANGUAGE").unwrap_or_default();
    languages
        .split(':')
        .chain([locale.as_str()])
        .find_map(|v| {
            match v
                .split(['_', '.', '-', '@'])
                .next()?
                .to_ascii_lowercase()
                .as_str()
            {
                "ru" => Some(Ru),
                "en" => Some(En),
                _ => None,
            }
        })
        .unwrap_or(En)
}

/// Returns true when visible UI needs refreshing.
pub fn apply(preference: Language) -> bool {
    let en = resolve(preference, |key| std::env::var(key).ok()) == Language::En;
    ENGLISH.swap(en, Ordering::Relaxed) != en
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

macro_rules! tr {
    ($ru:literal, $en:literal $(,)?) => {
        if crate::i18n::english() { $en } else { $ru }
    };
}

// Keep both templates literal so Rust checks the format arguments at build time.
macro_rules! tr_format {
    ($ru:literal, $en:literal $(, $($args:tt)*)?) => {
        if crate::i18n::english() {
            format!($en $(, $($args)*)?)
        } else {
            format!($ru $(, $($args)*)?)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::*;
    #[test]
    fn locale_priority() {
        let pick = |setting, vars: &[(&str, &str)]| {
            resolve(setting, |key| {
                vars.iter()
                    .find(|(k, _)| key == *k)
                    .map(|(_, v)| v.to_string())
            })
        };
        assert_eq!(pick(System, &[("LANG", "ru_RU.UTF-8")]), Ru);
        assert_eq!(
            pick(System, &[("LANG", "ru"), ("LC_MESSAGES", "en_GB")]),
            En
        );
        assert_eq!(
            pick(System, &[("LC_ALL", "ru-KZ"), ("LC_MESSAGES", "en")]),
            Ru
        );
        assert_eq!(
            pick(System, &[("LANGUAGE", "de:ru:en"), ("LANG", "en_US")]),
            Ru
        );
        assert_eq!(pick(System, &[("LANG", "fr_FR.UTF-8")]), En);
        assert_eq!(pick(System, &[]), En);
        assert_eq!(pick(Ru, &[("LANG", "en_US")]), Ru);
        assert_eq!(pick(En, &[("LANG", "ru_RU")]), En);
    }
    #[test]
    fn old_config_keeps_translator_target() {
        let c: crate::Config = serde_json::from_str(r#"{"language":"3"}"#).unwrap();
        assert_eq!(c.ui_language, System);
        assert_eq!(c.language, "3");
    }
}
