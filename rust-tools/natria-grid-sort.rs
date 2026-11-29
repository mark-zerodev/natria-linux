use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

// Parse GSettings string array like "['a.desktop', 'b.desktop']"
fn parse_list(raw: &str) -> Vec<String> {
    raw.trim()
    .trim_start_matches("@as")
    .trim()
    .trim_matches(|c| c == '[' || c == ']')
    .split(',')
    .map(|s| s.trim().trim_matches('\'').to_string())
    .filter(|s| !s.is_empty())
    .collect()
}

// Read localized or default Name from .desktop / .directory file
fn read_entry_name(path: &Path, lang: &str) -> Option<(String, bool)> {
    let content = fs::read_to_string(path).ok()?;
    let mut in_main = false;
    let mut name_default = None;
    let mut name_local = None;
    let mut hidden = false;
    let lang_key = format!("Name[{}]=", lang);

    for line in content.lines().map(str::trim) {
        if line.starts_with('[') {
            in_main = line == "[Desktop Entry]";
            continue;
        }
        if !in_main {
            continue;
        }
        if line == "NoDisplay=true" || line == "Hidden=true" {
            hidden = true;
        } else if let Some(v) = line.strip_prefix(&lang_key) {
            name_local = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("Name=") {
            name_default = Some(v.to_string());
        }
    }

    name_local.or(name_default).map(|n| (n, hidden))
}

fn main() {
    let lang = env::var("LANG")
    .unwrap_or_default()
    .split(['_', '.'])
    .next()
    .unwrap_or("en")
    .to_string();

    let home = env::var("HOME").unwrap_or_default();
    let app_dirs = [
        "/usr/share/applications".to_string(),
        "/usr/local/share/applications".to_string(),
        "/var/lib/flatpak/exports/share/applications".to_string(),
        format!("{home}/.local/share/applications"),
            format!("{home}/.local/share/flatpak/exports/share/applications"),
    ];

    // Collect visible desktop entries (user paths override system paths)
    let mut apps: HashMap<String, String> = HashMap::new();
    for dir in &app_dirs {
        let Ok(entries) = fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("desktop") {
                continue;
            }
            let Some(id) = path.file_name().and_then(|s| s.to_str()) else { continue };
            if let Some((name, hidden)) = read_entry_name(&path, &lang) {
                if hidden {
                    apps.remove(id);
                } else {
                    apps.insert(id.to_string(), name);
                }
            }
        }
    }

    // Handle GNOME app folders and sort apps inside each folder
    let folders_raw = Command::new("gsettings")
    .args(["get", "org.gnome.desktop.app-folders", "folder-children"])
    .output()
    .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    .unwrap_or_default();

    let mut hidden_in_folders: HashSet<String> = HashSet::new();
    let mut grid_items: Vec<(String, String)> = Vec::new();

    for folder_id in parse_list(&folders_raw) {
        let schema_path = format!(
            "org.gnome.desktop.app-folders.folder:/org/gnome/desktop/app-folders/folders/{folder_id}/"
        );
        let f_apps_raw = Command::new("gsettings")
        .args(["get", &schema_path, "apps"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();

        let mut f_apps = parse_list(&f_apps_raw);
        for app_id in &f_apps {
            hidden_in_folders.insert(app_id.clone());
        }

        // Sort apps inside folder alphabetically
        f_apps.sort_by_cached_key(|id| apps.get(id).unwrap_or(id).to_lowercase());
        if !f_apps.is_empty() {
            let formatted = f_apps.iter().map(|a| format!("'{a}'")).collect::<Vec<_>>().join(", ");
            let _ = Command::new("gsettings")
            .args(["set", &schema_path, "apps", &format!("[{formatted}]")])
            .status();
        }

        // Resolve folder display name
        let raw_name = Command::new("gsettings")
        .args(["get", &schema_path, "name"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().trim_matches('\'').to_string())
        .unwrap_or_else(|_| folder_id.clone());

        let display_name = if raw_name.ends_with(".directory") {
            let dir_path = Path::new("/usr/share/desktop-directories").join(&raw_name);
            read_entry_name(&dir_path, &lang)
            .map(|(n, _)| n)
            .unwrap_or_else(|| folder_id.clone())
        } else if raw_name.is_empty() {
            folder_id.clone()
        } else {
            raw_name
        };

        grid_items.push((folder_id, display_name));
    }

    // Add root apps not placed inside any folder
    for (id, name) in &apps {
        if !hidden_in_folders.contains(id) {
            grid_items.push((id.clone(), name.clone()));
        }
    }

    // Sort all top-level items alphabetically
    grid_items.sort_by_cached_key(|(_, name)| name.to_lowercase());

    // Build GVariant pages (24 items per page) for GNOME app-picker-layout
    let pages: Vec<String> = grid_items
    .chunks(24)
    .map(|chunk| {
        let entries: Vec<String> = chunk
        .iter()
        .enumerate()
        .map(|(pos, (id, _))| format!("'{id}': <{{'position': <{pos}>}}>"))
        .collect();
        format!("{{{}}}", entries.join(", "))
    })
    .collect();

    let layout = if pages.is_empty() {
        "@aa{sv} []".to_string()
    } else {
        format!("[{}]", pages.join(", "))
    };

    let _ = Command::new("gsettings")
    .args(["set", "org.gnome.shell", "app-picker-layout", &layout])
    .status();
}
