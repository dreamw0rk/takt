//! Typed GTK transfers. A file is a reference, not a snapshot of its contents.
use super::*;
use std::{
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::PathBuf,
};

pub const CAPACITY: usize = 64;
const MAX_TEXT: usize = 1024 * 1024;
const MAX_MEMORY: usize = 96 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum Payload {
    File(gio::File),
    Link(String),
    Text(String),
    Image(gdk::Texture),
}

impl Payload {
    pub fn text(s: String) -> Self {
        let candidate = s.trim();
        if !candidate.contains(char::is_whitespace)
            && let Ok(url) = url::Url::parse(candidate)
            && matches!(url.scheme(), "https" | "http")
            && url.has_host()
        {
            Self::Link(candidate.to_owned())
        } else {
            Self::Text(s)
        }
    }

    pub fn file(file: gio::File) -> Self {
        if file.is_native() {
            Self::File(file)
        } else {
            Self::text(file.uri().to_string())
        }
    }

    fn memory(&self) -> usize {
        match self {
            Self::File(f) => f.uri().len(),
            Self::Link(s) | Self::Text(s) => s.len(),
            Self::Image(tex) => (tex.width() as usize)
                .saturating_mul(tex.height() as usize)
                .saturating_mul(4),
        }
    }

    pub fn preview(&self) -> String {
        match self {
            Self::File(f) => f
                .basename()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| f.parse_name().into()),
            Self::Link(s) => s.clone(),
            Self::Text(s) => s
                .chars()
                .take(180)
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
            Self::Image(_) => tr!("Изображение", "Image").into(),
        }
    }

    pub fn detail(&self) -> String {
        match self {
            Self::File(f) => f
                .parent()
                .map(|p| p.parse_name().into())
                .unwrap_or_else(|| tr!("Файл", "File").into()),
            Self::Link(_) => tr!("Ссылка", "Link").into(),
            Self::Text(s) => tr_format!("Знаков · {}", "Characters · {}", s.chars().count()),
            Self::Image(tex) => format!("{} × {} px", tex.width(), tex.height()),
        }
    }
}

pub fn decode(value: &glib::Value) -> Vec<Payload> {
    if let Ok(files) = value.get::<gdk::FileList>() {
        files.files().into_iter().map(Payload::file).collect()
    } else if let Ok(f) = value.get::<gio::File>() {
        vec![Payload::file(f)]
    } else if let Ok(t) = value.get::<gdk::Texture>() {
        vec![Payload::Image(t)]
    } else if let Ok(s) = value.get::<String>() {
        vec![Payload::text(s)]
    } else {
        vec![]
    }
}

pub fn types() -> [glib::Type; 4] {
    [
        gdk::FileList::static_type(),
        gio::File::static_type(),
        gdk::Texture::static_type(),
        String::static_type(),
    ]
}

#[derive(Default)]
pub struct Shelf {
    pub entries: Vec<(u64, Payload)>,
    next: u64,
    outbox: Outbox,
}

impl Shelf {
    // Admit batches atomically, never evict earlier items to make room.
    pub fn add(&mut self, inputs: Vec<Payload>) -> Result<usize, &'static str> {
        if inputs.is_empty() {
            return Err(tr!("Формат не поддерживается", "Unsupported format"));
        }
        let mut used: usize = self.entries.iter().map(|(_, v)| v.memory()).sum();
        let mut pending = vec![];
        for value in inputs {
            if let Payload::Text(s) | Payload::Link(s) = &value {
                if s.trim().is_empty() {
                    return Err(tr!("Пустой текст", "Empty text"));
                }
                if s.len() > MAX_TEXT {
                    return Err(tr!("Текст длиннее 1 МиБ", "Text exceeds 1 MiB"));
                }
            }
            if pending.contains(&value) || self.entries.iter().any(|(_, v)| v == &value) {
                continue;
            }
            if self.entries.len() + pending.len() >= CAPACITY {
                return Err(tr!(
                    "В Кармане помещается 64 объекта",
                    "Pocket holds up to 64 items"
                ));
            }
            used = used.saturating_add(value.memory());
            if used > MAX_MEMORY {
                return Err(tr!(
                    "Недостаточно места · лимит 96 МиБ",
                    "Not enough room · 96 MiB limit"
                ));
            }
            pending.push(value);
        }
        let count = pending.len();
        for v in pending {
            self.next += 1;
            self.entries.push((self.next, v));
        }
        Ok(count)
    }

    pub fn remove(&mut self, ids: &[u64]) {
        self.entries.retain(|(key, _)| !ids.contains(key));
        for id in ids {
            self.outbox.remove(*id);
        }
    }

    pub fn provider(
        &mut self,
        ids: &[u64],
        drag: bool,
    ) -> Result<gdk::ContentProvider, &'static str> {
        let items: Vec<_> = self
            .entries
            .iter()
            .filter(|(id, _)| ids.contains(id))
            .collect();
        if items.is_empty() {
            return Err(tr!("Выберите объект", "Select an item"));
        }
        let mut providers = Vec::new();
        let mut files = Vec::new();
        let mut text = Vec::new();
        let as_files = items
            .iter()
            .any(|(_, v)| matches!(v, Payload::File(_) | Payload::Image(_)));
        let single = items.len() == 1;
        for (id, v) in items {
            match v {
                Payload::File(f) => {
                    if !f.query_exists(gio::Cancellable::NONE) {
                        return Err(tr!(
                            "Файл перемещён или недоступен",
                            "File moved or unavailable"
                        ));
                    }
                    files.push(f.clone());
                    text.push(f.parse_name().to_string());
                }
                Payload::Text(s) | Payload::Link(s) => text.push(s.clone()),
                Payload::Image(t) if single => {
                    providers.push(gdk::ContentProvider::for_value(&t.to_value()))
                }
                Payload::Image(_) => {}
            }
            // Image editors accept a native texture. File managers need a URI.
            let export = if single {
                drag && matches!(v, Payload::Image(_))
            } else {
                as_files || drag
            };
            if export && !matches!(v, Payload::File(_)) {
                let file = self
                    .outbox
                    .export(*id, v)
                    .map_err(|_| tr!("Не удалось подготовить файлы", "Could not prepare files"))?;
                if !single && matches!(v, Payload::Image(_)) {
                    text.push(file.parse_name().into())
                }
                files.push(file);
            }
        }
        if !text.is_empty() {
            providers.push(gdk::ContentProvider::for_value(&text.join("\n").to_value()));
        }
        if !as_files
            && ids.len() == text.len()
            && text
                .iter()
                .all(|s| matches!(Payload::text(s.clone()), Payload::Link(_)))
        {
            let bytes = glib::Bytes::from_owned((text.join("\r\n") + "\r\n").into_bytes());
            providers.push(gdk::ContentProvider::for_bytes("text/uri-list", &bytes));
        }
        if !files.is_empty() {
            providers.push(gdk::ContentProvider::for_value(
                &gdk::FileList::from_array(&files).to_value(),
            ));
            if single {
                providers.push(gdk::ContentProvider::for_value(&files[0].to_value()));
            }
        }
        Ok(gdk::ContentProvider::new_union(&providers))
    }
}

// For a file manager accepting a mixed group, generate files only when the
// user requests a transfer. No network requests, no copied source files.
#[derive(Default)]
struct Outbox {
    dir: Option<PathBuf>,
    paths: std::collections::HashMap<u64, PathBuf>,
}

impl Outbox {
    fn export(&mut self, id: u64, item: &Payload) -> io::Result<gio::File> {
        if let Some(path) = self.paths.get(&id)
            && path.is_file()
        {
            return Ok(gio::File::for_path(path));
        }
        if self.dir.is_none() {
            let dir = glib::user_runtime_dir()
                .join(format!("takt-pocket-{}", glib::uuid_string_random()));
            fs::DirBuilder::new().mode(0o700).create(&dir)?;
            self.dir = Some(dir);
        }
        let (kind, ext) = match item {
            Payload::Image(_) => ("Image", "png"),
            Payload::Text(_) => ("Text", "txt"),
            Payload::Link(_) => ("Link", "txt"),
            Payload::File(_) => return Err(io::ErrorKind::InvalidInput.into()),
        };
        let path = self
            .dir
            .as_ref()
            .unwrap()
            .join(format!("{kind}-{id:02}.{ext}"));
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&path)?;
        let result = match item {
            Payload::Image(tex) => file.write_all(tex.save_to_png_bytes().as_ref()),
            Payload::Text(s) | Payload::Link(s) => file.write_all(s.as_bytes()),
            Payload::File(_) => unreachable!(),
        };
        if let Err(e) = result {
            let _ = fs::remove_file(&path);
            return Err(e);
        }
        self.paths.insert(id, path.clone());
        Ok(gio::File::for_path(path))
    }
    fn remove(&mut self, id: u64) {
        if let Some(path) = self.paths.remove(&id) {
            let _ = fs::remove_file(path);
        }
    }
}
impl Drop for Outbox {
    fn drop(&mut self) {
        for path in self.paths.values() {
            let _ = fs::remove_file(path);
        }
        if let Some(dir) = &self.dir {
            let _ = fs::remove_dir(dir);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_and_links_are_distinct() {
        let s = "  Привет\n  world  ";
        assert_eq!(Payload::text(s.into()), Payload::Text(s.into()));
        assert!(matches!(
            Payload::text("https://example.org/a".into()),
            Payload::Link(_)
        ));
        for value in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://example.org a",
        ] {
            assert!(matches!(Payload::text(value.into()), Payload::Text(_)));
        }
    }
    #[test]
    fn duplicates_and_removal_keep_stable_ids() {
        let mut s = Shelf::default();
        let a = Payload::text("a".into());
        assert_eq!(
            s.add(vec![a.clone(), a.clone(), Payload::text("b".into())]),
            Ok(2)
        );
        s.remove(&[1]);
        assert_eq!(s.add(vec![a.clone()]), Ok(1));
        assert_eq!(s.entries[0].0, 2);
        assert_eq!(s.entries[1].0, 3);
        assert_eq!(s.add(vec![a]), Ok(0));
    }
    #[test]
    fn temporary_transfer_cleanup_does_not_remove_originals() {
        let base = std::env::temp_dir().join(format!("pocket-test-{}", glib::uuid_string_random()));
        let dir = base.join("exports");
        fs::create_dir(&base).unwrap();
        fs::create_dir(&dir).unwrap();
        let original = base.join("source.txt");
        fs::write(&original, b"source").unwrap();
        {
            let mut s = Shelf::default();
            s.outbox.dir = Some(dir.clone());
            let note = Payload::text("one\ntwo".into());
            let file = Payload::File(gio::File::for_path(&original));
            s.add(vec![file.clone(), note.clone()]).unwrap();
            assert!(s.outbox.export(1, &file).is_err());
            let copy = s.outbox.export(2, &note).unwrap().path().unwrap();
            assert_eq!(fs::read_to_string(&copy).unwrap(), "one\ntwo");
            s.remove(&[1, 2]);
            assert!(!copy.exists());
            s.outbox.export(3, &note).unwrap();
        }
        assert!(!dir.exists());
        assert_eq!(fs::read(&original).unwrap(), b"source");
        fs::remove_file(original).unwrap();
        fs::remove_dir(base).unwrap();
    }
    #[test]
    fn no_partial_drop_or_eviction() {
        let mut s = Shelf::default();
        s.add(vec![Payload::text("saved".into())]).unwrap();
        assert!(
            s.add(
                (0..CAPACITY)
                    .map(|i| Payload::text(i.to_string()))
                    .collect()
            )
            .is_err()
        );
        assert!(
            s.add(vec![Payload::text("x".repeat(MAX_TEXT + 1))])
                .is_err()
        );
        assert_eq!(s.entries.len(), 1);
    }
}
