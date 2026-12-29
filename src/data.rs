use chrono::{DateTime, Local, NaiveDate};
use gtk::{gio, prelude::*};
use regex::Regex;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::sync::LazyLock;
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Stdio,
};
pub fn home() -> PathBuf {
    std::env::var_os("HOME").unwrap().into()
}
pub fn cfg(f: &str) -> PathBuf {
    crate::platform::dir("XDG_CONFIG_HOME", ".config/takt").join(f)
}
pub fn data(f: &str) -> PathBuf {
    crate::platform::dir("XDG_DATA_HOME", ".local/share/takt").join(f)
}
pub fn read<T: DeserializeOwned + Default>(f: &Path) -> T {
    fs::read(f)
        .ok()
        .and_then(|x| serde_json::from_slice(&x).ok())
        .unwrap_or_default()
}
pub fn save<T: Serialize>(f: &Path, t: &T) -> std::io::Result<()> {
    write(f, &serde_json::to_vec_pretty(t)?)
}
pub fn write(f: &Path, s: &[u8]) -> std::io::Result<()> {
    let dir = f.parent().unwrap();
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".takt-{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    let r = file
        .write_all(s)
        .and_then(|_| file.sync_all())
        .and_then(|_| fs::rename(&tmp, f))
        .and_then(|_| fs::File::open(dir)?.sync_all());
    if r.is_err() {
        let _ = fs::remove_file(tmp);
    }
    r
}
pub fn run(cmd: &str, args: &[&str], stdin: Option<&[u8]>) -> Option<Vec<u8>> {
    let mut child = crate::platform::command(cmd, args)?
        .args(args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(s) = stdin {
        child.stdin.take()?.write_all(s).ok()?
    }
    let out = child.wait_with_output().ok()?;
    out.status.success().then_some(out.stdout)
}
pub fn out(cmd: &str, args: &[&str]) -> String {
    String::from_utf8_lossy(&run(cmd, args, None).unwrap_or_default())
        .trim_end()
        .to_owned()
}
pub fn pins() -> Vec<String> {
    read(&home().join(".config/niti/launcher-pinned.json"))
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Link {
    pub name: String,
    pub url: String,
    pub alias: String,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub remote: bool,
    pub base: String,
    pub model: String,
    pub clipboard: bool,
    pub note_size: u8,
    pub hide: bool,
    pub view: String,
    pub links: Vec<Link>,
    pub language: String,
    pub ui_language: crate::i18n::Language,
    pub widget: bool,
    pub summary: crate::summary::Layout,
    pub salute: crate::salute::Style,
    pub bindings: BTreeMap<String, String>,
    pub recent: Vec<String>,
    pub skin_tone: u8,
    pub extra_languages: Vec<usize>,
    pub uses: BTreeMap<String, u32>,
    pub history: bool,
}
impl Config {
    pub fn store(&self) -> std::io::Result<()> {
        save(&cfg("config.json"), self)
    }
}
#[derive(Clone, Default, Debug)]
pub struct Item {
    pub name: String,
    pub icon: String,
    pub action: String,
    pub hint: String,
    pub words: String,
    pub colors: Vec<u32>,
    pub key: String,
}
impl Item {
    pub fn new(n: &str, i: &str, a: &str, h: &str) -> Self {
        Self {
            name: n.into(),
            icon: i.into(),
            action: a.into(),
            hint: h.into(),
            ..Default::default()
        }
    }
    pub fn tags(mut self, s: &str) -> Self {
        self.words = s.to_string();
        self
    }
    pub fn key(mut self, s: &str) -> Self {
        self.key = s.to_uppercase();
        self
    }
}
pub fn apps() -> Vec<Item> {
    if crate::platform::sandbox() {
        return crate::platform::applications();
    }
    let list = pins();
    let mut rows = Vec::new();
    let mut seen = HashSet::new();
    let mut all = gio::AppInfo::all();
    all.sort_by_key(|a| {
        list.iter()
            .position(|x| {
                a.id()
                    .is_some_and(|id| id.trim_end_matches(".desktop") == x)
            })
            .unwrap_or(999)
    });
    for a in all {
        let Some(id) = a.id() else { continue };
        if !a.should_show()
            || matches!(
                id.as_str(),
                "org.okolitsa.Takt.desktop" | "io.github.dreamw0rk.Takt.desktop"
            )
        {
            continue;
        }
        let base = id.trim_end_matches(".desktop");
        let display = a.display_name();
        let name = match base {
            "org.plafon.Diski" => tr!("Диски Niti", "Niti Disks"),
            "org.gnome.DiskUtility" => tr!("Диски GNOME", "GNOME Disks"),
            "org.plafon.NitiSettings" => tr!("Настройки", "Settings"),
            "kitty" => tr!("Терминал", "Terminal"),
            _ => display.as_str(),
        };
        let desk = a.downcast_ref::<gio_unix::DesktopAppInfo>();
        let sig = (
            name.to_lowercase(),
            a.commandline().unwrap_or_else(|| base.into()),
            desk.is_some_and(|x| x.boolean("Terminal")),
            desk.and_then(|x| x.string("Path")),
        );
        if !seen.insert(sig) {
            continue;
        }
        let icon = a
            .icon()
            .and_then(|v| v.to_string())
            .unwrap_or_else(|| "application-x-executable".into());
        let hint = if list.iter().any(|x| x == base) {
            "★"
        } else {
            ""
        };
        rows.push(
            Item::new(name, &icon, &format!("app:{base}"), hint).tags(&format!(
                "{display} {base} {} {}",
                a.name(),
                a.executable().unwrap_or_default().display()
            )),
        );
    }
    rows.sort_by_key(|x| {
        (
            list.iter()
                .position(|p| x.action[4..] == **p)
                .unwrap_or(999),
            x.name.to_lowercase(),
        )
    });
    rows
}
pub fn open_url(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.contains(['\r', '\n']) {
        return None;
    }
    let path = if let Some(s) = text.strip_prefix("~/") {
        home().join(s)
    } else {
        PathBuf::from(text)
    };
    if path.is_absolute() {
        return url::Url::from_file_path(path).ok().map(|x| x.into());
    }
    let url = url::Url::parse(text)
        .or_else(|_| url::Url::parse(&format!("https://{text}")))
        .ok()?;
    matches!(
        url.scheme(),
        "https" | "http" | "mailto" | "tg" | "slack" | "zoommtg" | "ftp"
    )
    .then(|| url.into())
}
pub fn swap(s: &str) -> String {
    let en = "qwertyuiop[]asdfghjkl;'zxcvbnm,.";
    let ru = "йцукенгшщзхъфывапролджэячсмитьбю";
    s.chars()
        .map(|ch| {
            en.chars()
                .zip(ru.chars())
                .chain(ru.chars().zip(en.chars()))
                .find(|(c, _)| *c == ch)
                .map_or(ch, |(_, c)| c)
        })
        .collect()
}
fn typo(s: &str, q: &str) -> bool {
    let x: Vec<_> = s.chars().collect();
    let y: Vec<_> = q.chars().collect();
    if y.len() < 3 || x.len().abs_diff(y.len()) > 1 {
        return false;
    }
    let p = x.iter().zip(&y).take_while(|(a, b)| a == b).count();
    if p == x.len().min(y.len()) {
        return true;
    }
    if x.len() == y.len() {
        x[p + 1..] == y[p + 1..]
            || (p + 1 < x.len() && x[p] == y[p + 1] && x[p + 1] == y[p] && x[p + 2..] == y[p + 2..])
    } else if x.len() > y.len() {
        x[p + 1..] == y[p..]
    } else {
        x[p..] == y[p + 1..]
    }
}
pub fn rank(x: &Item, q: &str, alt: &str) -> Option<u8> {
    let name = x.name.to_lowercase().replace('ё', "е");
    let words = x.words.to_lowercase();
    let all = format!("{name} {words}");
    [q, alt]
        .into_iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let r = if t == name || t == words {
                0
            } else if name.starts_with(t) {
                1
            } else if name.contains(t) {
                2
            } else if t.split_whitespace().all(|w| all.contains(w)) {
                3
            } else if t.chars().count() >= 3
                && all.split_whitespace().any(|w| {
                    let mut it = w.chars();
                    t.chars().all(|c| it.any(|a| a == c))
                })
            {
                4
            } else if all.split_whitespace().any(|w| typo(w, t)) {
                5
            } else {
                return None;
            };
            // Keep a distinct range for approximate matches, including when
            // the user entered a literal alias with the opposite layout.
            Some(r * 2 + i as u8)
        })
        .min()
}
static UNIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(-?\d+(?:\.\d+)?)\s*([a-zа-я°]+)\s*(?:to|в|->)\s*([a-zа-я°]+)$").unwrap()
});
fn unit(s: &str) -> Option<(u8, f64, f64)> {
    Some(match s.trim_start_matches('°') {
        "mm" | "мм" => (0, 0.001, 0.),
        "cm" | "см" => (0, 0.01, 0.),
        "m" | "м" => (0, 1., 0.),
        "km" | "км" => (0, 1000., 0.),
        "mi" | "миль" => (0, 1609.344, 0.),
        "ft" => (0, 0.3048, 0.),
        "in" => (0, 0.0254, 0.),
        "g" | "г" => (1, 1., 0.),
        "kg" | "кг" => (1, 1000., 0.),
        "lb" => (1, 453.59237, 0.),
        "s" | "с" => (2, 1., 0.),
        "min" | "мин" => (2, 60., 0.),
        "h" | "ч" => (2, 3600., 0.),
        "d" | "д" => (2, 86400., 0.),
        "c" | "сelsius" => (3, 1., 0.),
        "f" => (3, 5. / 9., 32.),
        "k" => (3, 1., 273.15),
        "kb" | "кб" => (4, 1., 0.),
        "mb" | "мб" => (4, 1024., 0.),
        "gb" | "гб" => (4, 1048576., 0.),
        "tb" | "тб" => (4, 1073741824., 0.),
        _ => return None,
    })
}
fn number(v: f64) -> Option<String> {
    v.is_finite().then(|| {
        format!("{v:.9}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    })
}
pub fn calc(text: &str) -> Option<String> {
    let s = text
        .trim()
        .trim_start_matches('=')
        .trim()
        .to_lowercase()
        .replace(',', ".");
    if s.is_empty() || s.len() > 200 {
        return None;
    }
    if let Some(t) = s.strip_prefix("unix ") {
        if let Ok(d) = NaiveDate::parse_from_str(t, "%F") {
            return Some(
                d.and_hms_opt(0, 0, 0)?
                    .and_local_timezone(Local)
                    .earliest()?
                    .timestamp()
                    .to_string(),
            );
        }
        return Some(
            DateTime::from_timestamp(t.parse().ok()?, 0)?
                .with_timezone(&Local)
                .format("%F %T %:z")
                .to_string(),
        );
    }
    if let Some(c) = UNIT.captures(&s) {
        let (a, m, b) = unit(&c[2])?;
        let (d, n, e) = unit(&c[3])?;
        if a != d {
            return None;
        }
        let r = (c[1].parse::<f64>().ok()? - b) * m / n + e;
        return Some(format!("{} {}", number(r)?, &c[3]));
    }
    if let Some((a, b)) = s.split_once(" to ") {
        let v = if let Some(x) = a.strip_prefix("0x") {
            i64::from_str_radix(x, 16).ok()?
        } else if let Some(x) = a.strip_prefix("0b") {
            i64::from_str_radix(x, 2).ok()?
        } else {
            a.parse::<i64>().ok()?
        };
        return Some(match b {
            "hex" => format!("0x{v:x}"),
            "bin" => format!("0b{v:b}"),
            "dec" => v.to_string(),
            "oct" => format!("0o{v:o}"),
            _ => return None,
        });
    }
    if !s.chars().any(|c| c.is_ascii_digit())
        || (!text.starts_with('=') && s.parse::<f64>().is_ok())
    {
        return None;
    }
    number(meval::eval_str(s).ok()?)
}
pub fn windows() -> Vec<serde_json::Value> {
    serde_json::from_str(&out("niri", &["msg", "-j", "windows"])).unwrap_or_default()
}
pub fn files(query: &str) -> Vec<Item> {
    let q = query
        .trim()
        .trim_start_matches('~')
        .trim_start_matches('/')
        .trim()
        .to_lowercase();
    let alt = swap(&q);
    let mut dirs = std::collections::VecDeque::from([(home(), 0)]);
    let mut list = Vec::new();
    let mut seen = 0;
    while let Some((d, depth)) = dirs.pop_front() {
        let Ok(dir) = fs::read_dir(d) else { continue };
        for entry in dir.flatten() {
            seen += 1;
            if seen > 10000 || list.len() >= 40 {
                return list;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || matches!(name.as_str(), "node_modules" | "target") {
                continue;
            }
            let Ok(t) = entry.file_type() else { continue };
            if t.is_symlink() {
                continue;
            }
            let path = entry.path();
            if t.is_dir() && depth < 4 {
                dirs.push_back((path.clone(), depth + 1))
            }
            if name.to_lowercase().contains(&q) || name.to_lowercase().contains(&alt) {
                let Some(link) = url::Url::from_file_path(&path).ok() else {
                    continue;
                };
                let location = path
                    .parent()
                    .unwrap()
                    .strip_prefix(home())
                    .unwrap_or(Path::new(""))
                    .display()
                    .to_string();
                list.push(Item::new(
                    &name,
                    if t.is_dir() {
                        "takt-folder-symbolic"
                    } else {
                        "takt-file-symbolic"
                    },
                    &format!("url:{link}"),
                    &format!("~/{location}"),
                ));
            }
        }
    }
    list
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers() {
        assert_eq!(calc("12,5*2").unwrap(), "25");
        assert_eq!(calc("1 mi to km").unwrap(), "1.609344 km");
        assert_eq!(calc("32 f to c").unwrap(), "0 c");
        assert_eq!(calc("255 to hex").unwrap(), "0xff");
        assert_eq!(calc("1/0"), None);
        assert_eq!(calc("1 m to h"), None)
    }
    #[test]
    fn search() {
        let x = Item::new("Галерея", "", "", "");
        for s in ["ufkthtz", "глря", "галеряя"] {
            assert!(rank(&x, s, &swap(s)).is_some())
        }
    }
    #[test]
    fn url_safety() {
        assert!(open_url("javascript:alert(1)").is_none());
        assert!(open_url("~/Документы").unwrap().starts_with("file:"));
    }
}
