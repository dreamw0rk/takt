use super::*;
use serde::Deserialize;
use serde_json::{Value, json};
pub fn layout(cmd: &str) -> bool {
    if cmd == "save" || cmd == "restore" {
        let list = windows();
        let spaces: Vec<Value> =
            serde_json::from_str(&out("niri", &["msg", "-j", "workspaces"])).unwrap_or_default();
        let f = cfg("layout.json");
        if cmd == "save" {
            let mut saved = vec![];
            for w in list {
                if let Some(space) = spaces.iter().find(|s| s["id"] == w["workspace_id"]) {
                    saved.push(json!({"id":w["id"],"pid":w["pid"],"app":w["app_id"],"index":space["idx"],"width":w["layout"]["window_size"][0]}))
                }
            }
            return !saved.is_empty() && save(&f, &saved).is_ok();
        }
        let saved: Vec<Value> = read(&f);
        let mut count = 0;
        for item in saved {
            if let Some(w) = list.iter().find(|w| {
                w["id"] == item["id"] && w["pid"] == item["pid"] && w["app_id"] == item["app"]
            }) {
                let id = w["id"].to_string();
                if !item["index"].is_u64() || !item["width"].is_u64() {
                    continue;
                }
                if run(
                    "niri",
                    &[
                        "msg",
                        "action",
                        "move-window-to-workspace",
                        "--window-id",
                        &id,
                        "--focus",
                        "false",
                        &item["index"].to_string(),
                    ],
                    None,
                )
                .is_some()
                {
                    run(
                        "niri",
                        &[
                            "msg",
                            "action",
                            "set-window-width",
                            "--id",
                            &id,
                            &item["width"].to_string(),
                        ],
                        None,
                    );
                    count += 1
                }
            }
        }
        return count > 0;
    }
    let mut a = vec!["msg", "action"];
    a.extend(cmd.split_whitespace());
    run("niri", &a, None).is_some()
}
#[derive(Deserialize, Clone)]
struct Param {
    name: String,
    prompt: Option<String>,
    default: Option<String>,
    required: bool,
}
#[derive(Deserialize, Clone)]
struct Micro {
    format: String,
    name: String,
    description: String,
    command: String,
    input: String,
    #[serde(default)]
    params: Vec<Param>,
    #[serde(default)]
    hidden: bool,
}
fn definitions() -> Vec<(String, Micro)> {
    let mut v = vec![];
    if let Ok(entries) = fs::read_dir(cfg("micro")) {
        for f in entries.flatten() {
            let path = f.path();
            if path.extension().is_none_or(|s| s != "yaml") || path.is_symlink() || !path.is_file()
            {
                continue;
            }
            if let Ok(bytes) = fs::read(&path)
                && let Ok(m) = serde_yaml::from_slice::<Micro>(&bytes)
                && m.format == "ting.microapp/2"
                && !m.hidden
                && m.input == "none"
                && m.params.iter().all(|p| {
                    p.name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
                })
            {
                v.push((
                    format!("micro:{}", path.file_stem().unwrap().to_string_lossy()),
                    m,
                ))
            }
        }
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}
pub fn micros() -> Vec<Item> {
    definitions()
        .iter()
        .map(|(a, m)| {
            Item::new(
                &m.name,
                "takt-terminal-symbolic",
                a,
                tr!("Мини-приложение", "Mini app"),
            )
            .tags(&m.description)
        })
        .collect()
}
impl Ui {
    pub fn micro_panel(self: &App) {
        let Some((_, m)) = definitions().into_iter().find(|(a, _)| a == &self.here()) else {
            self.say(tr!("Файл недоступен", "File unavailable"));
            return;
        };
        self.head.set_text(&tr_format!(
            "ТАКТ   /   {}",
            "TAKT   /   {}",
            m.name.to_uppercase()
        ));
        self.body.append(&wrap(&m.description, "", 60));
        let mut fields = vec![];
        for p in &m.params {
            let e = entry(
                p.prompt.as_ref().unwrap_or(&p.name),
                p.default.as_deref().unwrap_or_default(),
            );
            self.body.append(&e);
            fields.push(e)
        }
        self.body.append(&label(
            tr!(
                "Команда выполнится в изоляции без сети и домашней папки.",
                "The command runs in isolation without network or home folder access."
            ),
            "muted",
        ));
        let code = wrap(&m.command, "micro", 68);
        code.set_selectable(true);
        self.body.append(&scroller(&code, 80));
        let u = self.clone();
        let result = wrap("", "", 64);
        result.set_selectable(true);
        let scroll = scroller(&result, 154);
        let ticket = self.ticket.get();
        let r = result.clone();
        self.body.append(&btn(tr!("Выполнить", "Run"),"primary",move||{
 let mut vars=vec![];
 for (p,f) in m.params.iter().zip(&fields){if p.required&&f.text().is_empty(){u.say(tr!("Заполните обязательные поля", "Fill in the required fields"));f.grab_focus();return}
 vars.push((format!("TING_{}",p.name.to_uppercase()),f.text().to_string()))}
 r.set_text(tr!("Выполняется…", "Running…"));u.say("");let t=r.clone();let x=u.clone();let script=m.command.clone();
 background(move||{
 let mut command=Command::new("timeout");
 command.args(["10","bwrap","--die-with-parent","--unshare-all","--new-session","--ro-bind","/usr","/usr","--symlink","usr/bin","/bin","--symlink","usr/lib","/lib","--symlink","usr/lib64","/lib64","--proc","/proc","--dev","/dev","--tmpfs","/tmp","--chdir","/tmp","--clearenv","--setenv","PATH","/usr/bin","--setenv","LANG","C.UTF-8"]);
 for (n,v) in vars{command.args(["--setenv",&n,&v]);}
 command.args(["/bin/bash","-c","ulimit -t 6 -v 262144 -f 128 -u 1000; ( /bin/bash -c \"$1\" ) 2>&1 | head -c 65536; exit ${PIPESTATUS[0]}","takt",&script]);
 match command.output(){Ok(o)if o.status.success()=>String::from_utf8_lossy(&o.stdout).to_string(),_=>tr!("Команда или изоляция bwrap недоступна", "Command or bwrap sandbox unavailable").to_owned()}
 },move|s|if x.ticket.get()==ticket{t.set_text(&s)})
 }));
        self.body.append(&scroll);
        self.footer.set_text(tr!(
            "Выделить текст    Ctrl C  Скопировать",
            "Select text    Ctrl C  Copy"
        ))
    }
}
