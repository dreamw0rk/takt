// Bundle Takt's private symbolic icons into the executable. No user icon
// theme is modified and GTK still resolves third-party application icons.
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=icons");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut files: Vec<String> = fs::read_dir("icons")
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("takt-") && name.ends_with("-symbolic.svg"))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    let mut xml = String::from(
        r#"<gresources><gresource prefix="/org/okolitsa/Takt/icons/scalable/actions">"#,
    );
    let mut names = String::new();
    for file in files {
        xml.push_str(&format!(r#"<file compressed="true">{file}</file>"#));
        names.push_str(file.trim_end_matches(".svg"));
        names.push('\n');
    }
    xml.push_str("</gresource></gresources>");
    fs::write(out.join("icons.txt"), names).unwrap();
    fs::write(out.join("icons.xml"), xml).unwrap();
    let status = Command::new("glib-compile-resources")
        .args(["--sourcedir", "icons", "--target"])
        .arg(out.join("icons.gresource"))
        .arg(out.join("icons.xml"))
        .status()
        .expect("Install glib-compile-resources to build the icon set");
    assert!(status.success(), "Failed to compile the Takt icon set");
}
