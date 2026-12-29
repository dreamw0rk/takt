//! Desktop boundary. Archive installs keep their native behaviour. Inside
//! Flatpak both the explicit user flag and a real host grant are required.
use super::*;
use std::{
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{LazyLock, Mutex},
};

pub const ID: &str = "io.github.dreamw0rk.Takt";
pub fn limited_hint() -> &'static str {
    tr!(
        "Нужна интеграция с рабочим столом. Откройте настройки через Ctrl + ,.",
        "Desktop integration required. Open settings with Ctrl + ,."
    )
}
pub fn sandbox() -> bool {
    static INSIDE: LazyLock<bool> = LazyLock::new(|| Path::new("/.flatpak-info").is_file());
    *INSIDE
}
pub fn host() -> bool {
    static ENABLED: LazyLock<bool> = LazyLock::new(|| {
        sandbox()
            && std::env::var("TAKT_HOST").as_deref() == Ok("1")
            && Command::new("flatpak-spawn")
                .args(["--host", "/usr/bin/true"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
    });
    *ENABLED
}
pub fn limited() -> bool {
    sandbox() && !host()
}
pub fn id() -> &'static str {
    if sandbox() { ID } else { APP_ID }
}

pub fn dir(key: &str, normal: &str) -> PathBuf {
    if sandbox()
        && let Some(path) = std::env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    {
        return path.join("takt");
    }
    home().join(normal)
}
pub fn asset(name: &str) -> PathBuf {
    if sandbox() {
        Path::new("/app/share/takt").join(name)
    } else {
        data(name)
    }
}

pub fn host_command(name: &str) -> Option<Command> {
    if !host() {
        return None;
    }
    let mut cmd = Command::new("flatpak-spawn");
    cmd.args(["--host", name]);
    Some(cmd)
}
pub fn command(name: &str, args: &[&str]) -> Option<Command> {
    let external = matches!(name, "niri" | "niti-appgrid" | "python3" | "systemctl")
        || (name == "timeout" && args.get(1) == Some(&"cliphist"));
    if sandbox() && external {
        host_command(name)
    } else {
        Some(Command::new(name))
    }
}
fn catalog(option: &str) -> Option<Vec<u8>> {
    let output = host_command("python3")?
        .args([
            "-I",
            "-c",
            include_str!("../packaging/flatpak/desktop.py"),
            option,
            if i18n::english() { "en" } else { "ru" },
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output.status.success().then_some(output.stdout)
}
pub fn applications() -> Vec<Item> {
    let Some(bytes) = catalog("--list") else {
        return vec![];
    };
    let rows: Vec<[String; 5]> = serde_json::from_slice(&bytes).unwrap_or_default();
    rows.into_iter()
        .map(|[name, id, icon, hint, tags]| {
            Item::new(&name, &icon, &format!("app:{id}"), &hint).tags(&tags)
        })
        .collect()
}
pub fn launch(id: &str) -> bool {
    !id.starts_with('-') && !id.contains('/') && catalog(id).is_some()
}

pub fn service(enabled: bool, kind: &str) -> bool {
    if !sandbox() {
        return run(
            "systemctl",
            &[
                "--user",
                if enabled { "enable" } else { "disable" },
                "--now",
                &format!("takt-{kind}.service"),
            ],
            None,
        )
        .is_some();
    }
    let name = format!("takt-flatpak-{kind}.service");
    if !enabled {
        return run("systemctl", &["--user", "stop", &name], None).is_some();
    }
    let Some(mut cmd) = host_command("systemd-run") else {
        return false;
    };
    cmd.args([
        "--user",
        "--collect",
        "--quiet",
        "--unit",
        &name,
        "--property=PartOf=graphical-session.target",
        "--property=UMask=0077",
        "--service-type=exec",
    ]);
    match kind {
        "widget" => {
            cmd.args(["/usr/bin/flatpak", "run", ID, "widget"]);
        }
        "clipboard" => {
            let db = data("clipboard.db");
            if fs::create_dir_all(db.parent().unwrap()).is_err() {
                return false;
            }
            cmd.args([
                "/usr/bin/wl-paste",
                "--watch",
                "/usr/bin/cliphist",
                "-db-path",
            ])
            .arg(db)
            .args(["-max-items", "150", "store"]);
        }
        _ => return false,
    }
    cmd.status().is_ok_and(|s| s.success())
}

pub fn service_active(kind: &str) -> bool {
    run(
        "systemctl",
        &[
            "--user",
            "is-active",
            "--quiet",
            &format!("takt-flatpak-{kind}.service"),
        ],
        None,
    )
    .is_some()
}

// A private CPU server belongs to this Flatpak instance. No host systemd unit,
// external listening interface, or shared token with the native installation.
static MODEL: Mutex<Option<Child>> = Mutex::new(None);
pub fn start_model() -> Result<(), String> {
    let mut server = MODEL
        .lock()
        .map_err(|_| tr!("Модель недоступна", "Model unavailable"))?;
    if let Some(child) = server.as_mut()
        && child.try_wait().is_ok_and(|s| s.is_none())
    {
        return Ok(());
    }
    let model = data("models/qwen2.5-1.5b-instruct-q4_k_m.gguf");
    if !model.is_file() {
        return Err(tr!(
            "Сначала загрузите модель через takt-model.",
            "Download the model with takt-model first."
        )
        .into());
    }
    let dir = asset("llama");
    *server = Some(
        Command::new(dir.join("llama-server"))
            .current_dir(&dir)
            .env("LD_LIBRARY_PATH", &dir)
            .env("GGML_BACKEND_PATH", dir.join("libggml-cpu.so"))
            .args(["--host", "127.0.0.1", "--port", "17869", "-m"])
            .arg(model)
            .arg("--api-key-file")
            .arg(data("local.token"))
            .args([
                "--ctx-size",
                "4096",
                "--threads",
                "4",
                "--n-gpu-layers",
                "0",
                "--parallel",
                "1",
                "--log-disable",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?,
    );
    Ok(())
}
pub fn stop_model() {
    if let Ok(mut state) = MODEL.lock()
        && let Some(mut child) = state.take()
    {
        let _ = child.kill();
        let _ = child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_never_runs_the_flatpak_bridge() {
        if !sandbox() {
            assert!(!host());
            assert!(host_command("niri").is_none());
            assert_eq!(id(), "org.okolitsa.Takt");
            assert_eq!(asset("fonts"), data("fonts"));
        }
    }
}
