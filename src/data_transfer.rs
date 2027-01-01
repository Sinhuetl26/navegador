use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashMap,
    fs,
    io::{self, Write},
    path::Path,
};

const MAX_IMPORT_BYTES: u64 = 32 * 1024 * 1024;
const BACKUP_FORMAT: &str = "navegador-backup";
const BACKUP_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Backup {
    format: String,
    version: u32,
    pub bookmarks: Vec<(String, String)>,
    pub history: Vec<(String, String)>,
    pub settings: HashMap<String, String>,
}

pub fn export_bookmarks(path: &Path, bookmarks: &[(String, String)]) -> io::Result<()> {
    let mut html = String::from(
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<meta charset=\"utf-8\">\n<TITLE>Marcadores</TITLE>\n<H1>Marcadores</H1>\n<DL><p>\n",
    );
    for (url, title) in bookmarks {
        if !is_web_url(url) {
            continue;
        }
        html.push_str("<DT><A HREF=\"");
        html.push_str(&escape_html(url));
        html.push_str("\">");
        html.push_str(&escape_html(title));
        html.push_str("</A>\n");
    }
    html.push_str("</DL><p>\n");
    fs::write(path, html)
}

pub fn import_bookmarks(path: &Path) -> Result<Vec<(String, String)>, String> {
    let bytes = fs::read(path).map_err(|error| format!("No se pudo leer el archivo: {error}"))?;
    if bytes.len() as u64 > MAX_IMPORT_BYTES {
        return Err("El archivo supera el límite de 32 MiB.".into());
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| "El archivo de marcadores no es texto UTF-8 válido.".to_string())?;
    if text.trim_start().starts_with('{') {
        import_chromium_json(&text)
    } else {
        import_netscape_html(&text)
    }
}

pub fn export_backup(
    path: &Path,
    bookmarks: &[(String, String)],
    history: &[(String, String)],
    settings: HashMap<String, String>,
) -> Result<(), String> {
    let backup = Backup {
        format: BACKUP_FORMAT.into(),
        version: BACKUP_VERSION,
        bookmarks: bookmarks
            .iter()
            .filter(|(url, _)| is_web_url(url))
            .cloned()
            .collect(),
        history: history
            .iter()
            .filter(|(url, _)| is_web_url(url))
            .take(500)
            .cloned()
            .collect(),
        settings: settings
            .into_iter()
            .filter(|(key, _)| {
                matches!(
                    key.as_str(),
                    "motor" | "motores_personalizados" | "inicio" | "bloqueador" | "tema" | "fondo" | "acento" | "autofill" | "password_save"
                )
            })
            .collect(),
    };
    let bytes = serde_json::to_vec_pretty(&backup)
        .map_err(|error| format!("No se pudo preparar la copia: {error}"))?;
    if bytes.len() as u64 > MAX_IMPORT_BYTES {
        return Err("La copia supera el límite de 32 MiB.".into());
    }
    let mut file = fs::File::create(path)
        .map_err(|error| format!("No se pudo crear el archivo de copia: {error}"))?;
    file.write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|error| format!("No se pudo guardar la copia: {error}"))
}

pub fn import_backup(path: &Path) -> Result<Backup, String> {
    let metadata = fs::metadata(path)
        .map_err(|error| format!("No se pudo leer la copia de seguridad: {error}"))?;
    if metadata.len() > MAX_IMPORT_BYTES {
        return Err("La copia supera el límite de 32 MiB.".into());
    }
    let bytes = fs::read(path)
        .map_err(|error| format!("No se pudo abrir la copia de seguridad: {error}"))?;
    let backup: Backup = serde_json::from_slice(&bytes)
        .map_err(|error| format!("El archivo no es una copia de Navegador válida: {error}"))?;
    if backup.format != BACKUP_FORMAT || backup.version != BACKUP_VERSION {
        return Err("El formato de esta copia no es compatible.".into());
    }
    let mut backup = backup;
    backup
        .bookmarks
        .retain(|(url, title)| is_web_url(url) && !title.trim().is_empty());
    backup.history.retain(|(url, _)| is_web_url(url));
    backup.history.truncate(500);
    backup.settings.retain(|key, value| {
        matches!(
            key.as_str(),
            "motor" | "motores_personalizados" | "inicio" | "bloqueador" | "tema" | "fondo" | "acento" | "autofill" | "password_save"
        ) && value.len() <= 2048
            && !value.contains(['\n', '\r'])
    });
    Ok(backup)
}

fn import_netscape_html(text: &str) -> Result<Vec<(String, String)>, String> {
    let lower = text.to_ascii_lowercase();
    let mut cursor = 0;
    let mut bookmarks = Vec::new();
    while let Some(relative) = lower[cursor..].find("<a") {
        let start = cursor + relative;
        let after_name = start + 2;
        if lower
            .as_bytes()
            .get(after_name)
            .is_some_and(|byte| !byte.is_ascii_whitespace() && *byte != b'>')
        {
            cursor = after_name;
            continue;
        }
        let Some(tag_end_relative) = lower[after_name..].find('>') else {
            break;
        };
        let tag_end = after_name + tag_end_relative;
        let Some(href) = attribute(&text[start..=tag_end], "href") else {
            cursor = tag_end + 1;
            continue;
        };
        let Some(close_relative) = lower[tag_end + 1..].find("</a") else {
            break;
        };
        let title_end = tag_end + 1 + close_relative;
        let title = strip_tags(&text[tag_end + 1..title_end]);
        push_bookmark(
            &mut bookmarks,
            decode_html(href.trim()),
            decode_html(&title),
        );
        cursor = title_end + 3;
    }
    if bookmarks.is_empty() {
        Err("No encontré marcadores HTTP o HTTPS en ese archivo.".into())
    } else {
        Ok(bookmarks)
    }
}

fn import_chromium_json(text: &str) -> Result<Vec<(String, String)>, String> {
    let value: Value = serde_json::from_str(text).map_err(|error| {
        format!("El archivo de marcadores de Chromium no es JSON válido: {error}")
    })?;
    let mut bookmarks = Vec::new();
    collect_chromium_bookmarks(&value, &mut bookmarks);
    if bookmarks.is_empty() {
        Err("No encontré marcadores HTTP o HTTPS en ese archivo.".into())
    } else {
        Ok(bookmarks)
    }
}

fn collect_chromium_bookmarks(value: &Value, output: &mut Vec<(String, String)>) {
    match value {
        Value::Array(items) => {
            for item in items {
                collect_chromium_bookmarks(item, output);
            }
        }
        Value::Object(fields) => {
            if fields.get("type").and_then(Value::as_str) == Some("url")
                && let (Some(url), Some(name)) = (
                    fields.get("url").and_then(Value::as_str),
                    fields.get("name").and_then(Value::as_str),
                )
            {
                push_bookmark(output, url.to_string(), name.to_string());
            }
            for value in fields.values() {
                collect_chromium_bookmarks(value, output);
            }
        }
        _ => {}
    }
}

fn push_bookmark(output: &mut Vec<(String, String)>, url: String, title: String) {
    if !is_web_url(&url) || title.trim().is_empty() || output.iter().any(|item| item.0 == url) {
        return;
    }
    output.push((url, title.trim().to_string()));
}

fn is_web_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let bytes = tag.as_bytes();
    let mut index = 2;
    while index < bytes.len() {
        while index < bytes.len() && !bytes[index].is_ascii_alphabetic() {
            index += 1;
        }
        let start = index;
        while index < bytes.len() && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'-')
        {
            index += 1;
        }
        if start == index {
            break;
        }
        let key = &tag[start..index];
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if bytes.get(index) != Some(&b'=') {
            continue;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let (value_start, value_end) = match bytes.get(index).copied() {
            Some(quote @ (b'\'' | b'"')) => {
                index += 1;
                let value_start = index;
                while index < bytes.len() && bytes[index] != quote {
                    index += 1;
                }
                (value_start, index)
            }
            Some(_) => {
                let value_start = index;
                while index < bytes.len()
                    && !bytes[index].is_ascii_whitespace()
                    && bytes[index] != b'>'
                {
                    index += 1;
                }
                (value_start, index)
            }
            None => break,
        };
        if key.eq_ignore_ascii_case(name) {
            return tag.get(value_start..value_end);
        }
        index = value_end.saturating_add(1);
    }
    None
}

fn strip_tags(text: &str) -> String {
    let mut output = String::new();
    let mut inside_tag = false;
    for character in text.chars() {
        match character {
            '<' => inside_tag = true,
            '>' => inside_tag = false,
            _ if !inside_tag => output.push(character),
            _ => {}
        }
    }
    output
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn decode_html(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        output.push_str(&rest[..start]);
        let entity_start = start + 1;
        let Some(end_relative) = rest[entity_start..].find(';') else {
            output.push_str(&rest[start..]);
            return output;
        };
        let end = entity_start + end_relative;
        let entity = &rest[entity_start..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "quot" => Some('"'),
            "apos" | "#39" => Some('\''),
            "lt" => Some('<'),
            "gt" => Some('>'),
            value if value.starts_with("#x") || value.starts_with("#X") => {
                u32::from_str_radix(&value[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            value if value.starts_with('#') => {
                value[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(character) = decoded {
            output.push(character);
        } else {
            output.push_str(&rest[start..=end]);
        }
        rest = &rest[end + 1..];
    }
    output.push_str(rest);
    output
}
