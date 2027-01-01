use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde_json::Value;
use std::{fs, path::PathBuf};

pub fn open_password_export(browser: &str, saved_path: Option<&str>) -> Result<(), String> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    let program = std::env::var_os("PROGRAMFILES")
        .map(PathBuf::from)
        .unwrap_or_default();
    let x86 = std::env::var_os("PROGRAMFILES(X86)")
        .map(PathBuf::from)
        .unwrap_or_default();
    let (url, candidates): (&str, Vec<PathBuf>) = match browser {
        "chrome" => (
            "chrome://password-manager/settings",
            vec![
                local.join("Google/Chrome/Application/chrome.exe"),
                program.join("Google/Chrome/Application/chrome.exe"),
                x86.join("Google/Chrome/Application/chrome.exe"),
            ],
        ),
        "edge" => (
            "edge://wallet/passwords",
            vec![
                program.join("Microsoft/Edge/Application/msedge.exe"),
                x86.join("Microsoft/Edge/Application/msedge.exe"),
            ],
        ),
        "opera" => (
            "opera://password-manager/settings",
            vec![
                local.join("Programs/Opera/launcher.exe"),
                local.join("Programs/Opera/opera.exe"),
                program.join("Opera/launcher.exe"),
                program.join("Opera/opera.exe"),
                x86.join("Opera/launcher.exe"),
                x86.join("Opera/opera.exe"),
            ],
        ),
        "opera-gx" => (
            "opera://password-manager/settings",
            vec![
                local.join("Programs/Opera GX/launcher.exe"),
                local.join("Programs/Opera GX/opera.exe"),
                local.join("Programs/Opera GX/opera_gx.exe"),
                program.join("Opera GX/launcher.exe"),
                program.join("Opera GX/opera.exe"),
                program.join("Opera GX/opera_gx.exe"),
                x86.join("Opera GX/launcher.exe"),
                x86.join("Opera GX/opera.exe"),
                x86.join("Opera GX/opera_gx.exe"),
            ],
        ),
        "firefox" => (
            "about:logins",
            vec![
                program.join("Mozilla Firefox/firefox.exe"),
                x86.join("Mozilla Firefox/firefox.exe"),
                local.join("Mozilla Firefox/firefox.exe"),
            ],
        ),
        _ => return Err("Elige Chrome, Edge, Opera, Opera GX o Firefox.".into()),
    };
    let executable = saved_path
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .or_else(|| candidates.into_iter().find(|path| path.is_file()))
        .ok_or_else(|| "No pude localizar esa instalación automáticamente.".to_string())?;
    std::process::Command::new(executable)
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("No se pudo abrir el gestor de contraseñas: {e}"))
}

#[derive(Clone, Debug, Serialize)]
pub struct SourceProfile {
    pub id: String,
    pub browser: String,
    pub name: String,
    pub bookmarks: bool,
    pub history: bool,
    pub extensions: usize,
    pub startup_pages: usize,
    #[serde(skip)]
    path: PathBuf,
}

impl SourceProfile {
    pub fn bookmarks_path(&self) -> PathBuf {
        self.path.join("Bookmarks")
    }
    pub fn preferences_path(&self) -> PathBuf {
        self.path.join("Preferences")
    }
    pub fn history_path(&self) -> PathBuf {
        self.path.join("History")
    }
    pub fn extension_folders(&self) -> Vec<PathBuf> {
        let root = self.path.join("Extensions");
        let mut folders = Vec::new();
        for entry in fs::read_dir(root).into_iter().flatten().flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let mut versions: Vec<PathBuf> = fs::read_dir(entry.path())
                .into_iter()
                .flatten()
                .flatten()
                .filter(|version| version.file_type().is_ok_and(|kind| kind.is_dir()))
                .map(|version| version.path())
                .collect();
            versions.sort();
            if let Some(path) = versions.pop() {
                folders.push(path);
            }
        }
        folders
    }
}

pub fn discover() -> Vec<SourceProfile> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    let roaming = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    let roots = [
        (
            "chrome",
            "Google Chrome",
            local.join("Google/Chrome/User Data"),
        ),
        (
            "edge",
            "Microsoft Edge",
            local.join("Microsoft/Edge/User Data"),
        ),
        (
            "opera",
            "Opera",
            roaming.join("Opera Software/Opera Stable"),
        ),
        (
            "opera-gx",
            "Opera GX",
            roaming.join("Opera Software/Opera GX Stable"),
        ),
    ];
    let mut output = Vec::new();
    for (key, browser, root) in roots {
        if !root.is_dir() {
            continue;
        }
        let mut dirs: Vec<PathBuf> = fs::read_dir(&root)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                entry
                    .file_type()
                    .ok()
                    .filter(|kind| kind.is_dir())
                    .map(|_| entry.path())
            })
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name == "Default" || name.starts_with("Profile "))
            })
            .collect();
        if root.join("Bookmarks").is_file()
            || root.join("History").is_file()
            || root.join("Preferences").is_file()
        {
            dirs.push(root.clone());
        }
        dirs.sort();
        dirs.dedup();
        let local_state = read_json(&root.join("Local State"));
        let names = local_state
            .as_ref()
            .and_then(|state| state.pointer("/profile/info_cache"))
            .and_then(Value::as_object);
        for path in dirs {
            let directory = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("Default");
            let profile_name = names
                .and_then(|items| items.get(directory))
                .and_then(|value| value.get("name"))
                .and_then(Value::as_str)
                .filter(|name| !name.trim().is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    if directory == "Default" {
                        "Predeterminado".into()
                    } else {
                        directory.into()
                    }
                });
            let bookmarks = path.join("Bookmarks").is_file();
            let history = path.join("History").is_file();
            let extension_root = path.join("Extensions");
            let extensions = fs::read_dir(extension_root)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                .count();
            let startup_pages = startup_pages(&path.join("Preferences")).len();
            if !(bookmarks || history || path.join("Preferences").is_file()) {
                continue;
            }
            output.push(SourceProfile {
                id: format!("{key}:{directory}"),
                browser: browser.into(),
                name: profile_name,
                bookmarks,
                history,
                extensions,
                startup_pages,
                path,
            });
        }
    }
    output
}

pub fn read_history(path: &std::path::Path) -> Result<Vec<(String, String)>, String> {
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| format!("No se pudo abrir el historial de origen: {error}"))?;
    let mut statement = connection.prepare("SELECT url, COALESCE(title, '') FROM urls WHERE url LIKE 'http://%' OR url LIKE 'https://%' ORDER BY last_visit_time DESC LIMIT 500")
        .map_err(|error| format!("El historial de origen no tiene el formato esperado: {error}"))?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|error| error.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("No se pudo leer el historial: {error}"))
}

pub fn search_engine(path: &std::path::Path) -> Option<&'static str> {
    let json = read_json(path)?;
    let url = json
        .pointer("/default_search_provider_data/template_url_data/url")
        .and_then(Value::as_str)?;
    if url.contains("duckduckgo.com") {
        Some("duckduckgo")
    } else if url.contains("google.") {
        Some("google")
    } else {
        None
    }
}

pub fn startup_pages(path: &std::path::Path) -> Vec<String> {
    let Some(json) = read_json(path) else {
        return Vec::new();
    };
    let Some(urls) = json
        .pointer("/session/startup_urls")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    urls.iter()
        .filter_map(Value::as_str)
        .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
        .take(20)
        .map(str::to_string)
        .collect()
}

fn read_json(path: &std::path::Path) -> Option<Value> {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
}
