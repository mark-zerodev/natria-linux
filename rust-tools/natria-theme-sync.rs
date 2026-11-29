use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

const SCHEMA: &str = "org.gnome.desktop.interface";

fn get(key: &str) -> String {
    Command::new("gsettings")
    .args(["get", SCHEMA, key])
    .output()
    .map(|o| String::from_utf8_lossy(&o.stdout).trim().trim_matches('\'').to_string())
    .unwrap_or_default()
}

fn set(key: &str, val: &str) {
    let _ = Command::new("gsettings").args(["set", SCHEMA, key, val]).status();
}

// Find exact folder name ignoring letter case
fn find_dir(base: &str, expected: &str) -> Option<String> {
    let want = expected.to_lowercase();
    fs::read_dir(base).ok()?.flatten().find_map(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        (name.to_lowercase() == want).then_some(name)
    })
}

fn sync() {
    let accent = get("accent-color");
    let dark = get("color-scheme") == "prefer-dark";

    let color = match accent.as_str() {
        "teal" => "-Teal",
        "green" => "-Green",
        "yellow" => "-Yellow",
        "orange" => "-Orange",
        "red" => "-Red",
        "pink" => "-Pink",
        "purple" => "-Purple",
        "slate" => "-Grey",
        _ => "",
    };

    let mode = if dark { "-Dark" } else { "-Light" };
    let target = format!("Colloid{color}{mode}");

    if let Some(ic) = find_dir("/usr/share/icons", &target) {
        set("icon-theme", &ic);
    }
    if let Some(gt) = find_dir("/usr/share/themes", &target) {
        set("gtk-theme", &gt);
    }

    let cursor = if dark { "Colloid-dark-cursors" } else { "Colloid-cursors" };
    if let Some(cu) = find_dir("/usr/share/icons", cursor) {
        set("cursor-theme", &cu);
    }
}

fn main() {
    sync();

    // Listen to GNOME interface events without polling CPU
    let mut child = Command::new("gsettings")
    .args(["monitor", SCHEMA])
    .stdout(Stdio::piped())
    .spawn()
    .expect("Failed to start gsettings monitor");

    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if line.starts_with("accent-color:") || line.starts_with("color-scheme:") {
                sync();
            }
        }
    }
}
