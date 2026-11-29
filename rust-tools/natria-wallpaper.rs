use std::fs::{self, File};
use std::io::Read;
use std::process::Command;

const DIR: &str = "/usr/share/backgrounds/natria";
const SCHEMA: &str = "org.gnome.desktop.background";

// Get true random index from Linux kernel
fn rand_idx(len: usize) -> usize {
    let mut buf = [0u8; 8];
    if let Ok(mut f) = File::open("/dev/urandom") {
        let _ = f.read_exact(&mut buf);
    }
    usize::from_ne_bytes(buf) % len
}

fn main() {
    let Ok(entries) = fs::read_dir(DIR) else { return };
    let mut imgs: Vec<String> = entries
    .flatten()
    .filter_map(|e| {
        let p = e.path();
        p.is_file().then(|| format!("file://{}", p.display()))
    })
    .collect();

    if imgs.is_empty() { return; }

    // Prevent picking the exact same wallpaper twice in a row
    if imgs.len() > 1 {
        if let Ok(out) = Command::new("gsettings").args(["get", SCHEMA, "picture-uri-dark"]).output() {
            let cur = String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string();
            imgs.retain(|x| x != &cur);
        }
    }

    let pick = &imgs[rand_idx(imgs.len())];
    let _ = Command::new("gsettings").args(["set", SCHEMA, "picture-uri", pick]).status();
    let _ = Command::new("gsettings").args(["set", SCHEMA, "picture-uri-dark", pick]).status();
}
