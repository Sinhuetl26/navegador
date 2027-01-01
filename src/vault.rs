use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
use url::Url;

const MAX_CSV: u64 = 8 * 1024 * 1024;
const MAX_ROWS: usize = 10_000;

#[derive(Clone, Serialize, Deserialize)]
struct Credential {
    id: String,
    origin: String,
    name: String,
    username: String,
    password: String,
}

#[derive(Serialize)]
pub struct Summary {
    id: String,
    origin: String,
    name: String,
    username: String,
}

fn origin(value: &str) -> Option<String> {
    let url = Url::parse(value.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return None;
    }
    Some(format!(
        "{}://{}{}",
        url.scheme(),
        url.host_str()?,
        url.port().map(|p| format!(":{p}")).unwrap_or_default()
    ))
}

fn read(path: &Path) -> Result<Vec<Credential>, String> {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(format!("No se pudo leer el almacén: {e}")),
    };
    let plain = unprotect(&bytes)?;
    serde_json::from_slice(&plain)
        .map_err(|_| "El almacén cifrado está dañado o pertenece a otra cuenta de Windows.".into())
}

fn write(path: &Path, items: &[Credential]) -> Result<(), String> {
    let plain = serde_json::to_vec(items).map_err(|e| e.to_string())?;
    let encrypted = protect(&plain)?;
    let tmp = path.with_extension("dpapi.tmp");
    fs::write(&tmp, encrypted)
        .map_err(|e| format!("No se pudo escribir el almacén cifrado: {e}"))?;
    replace_file(&tmp, path)
        .map_err(|e| format!("No se pudo reemplazar el almacén cifrado: {e}"))?;
    Ok(())
}

#[cfg(windows)]
fn replace_file(source: &Path, destination: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(existing: *const u16, replacement: *const u16, flags: u32) -> i32;
    }
    let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination: Vec<u16> = destination.as_os_str().encode_wide().chain(Some(0)).collect();
    let ok = unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), 0x1 | 0x8) };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
fn replace_file(source: &Path, destination: &Path) -> std::io::Result<()> {
    fs::rename(source, destination)
}

pub fn summaries(path: &Path, active_url: &str) -> Result<Vec<Summary>, String> {
    let Some(active) = origin(active_url) else {
        return Ok(vec![]);
    };
    Ok(read(path)?
        .into_iter()
        .filter(|c| c.origin == active)
        .map(|c| Summary {
            id: c.id,
            origin: c.origin,
            name: c.name,
            username: c.username,
        })
        .collect())
}

pub fn get(path: &Path, id: &str, active_url: &str) -> Result<Option<(String, String)>, String> {
    let Some(active) = origin(active_url) else {
        return Ok(None);
    };
    Ok(read(path)?
        .into_iter()
        .find(|c| c.id == id && c.origin == active)
        .map(|c| (c.username, c.password)))
}

pub fn remove(path: &Path, id: &str) -> Result<(), String> {
    let mut items = read(path)?;
    items.retain(|c| c.id != id);
    write(path, &items)
}

pub fn import_csv(path: &Path, csv_path: &Path) -> Result<usize, String> {
    let meta = fs::metadata(csv_path).map_err(|e| format!("No se pudo abrir el CSV: {e}"))?;
    if meta.len() > MAX_CSV {
        return Err("El CSV supera el límite de 8 MiB.".into());
    }
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(csv_path)
        .map_err(|e| format!("CSV no válido: {e}"))?;
    let headers = rdr
        .headers()
        .map_err(|e| e.to_string())?
        .iter()
        .map(|s| s.trim().trim_start_matches('\u{feff}').to_ascii_lowercase())
        .collect::<Vec<_>>();
    let col = |names: &[&str]| headers.iter().position(|h| names.contains(&h.as_str()));
    let (Some(url_i), Some(user_i), Some(pass_i)) = (
        col(&["url", "origin", "website"]),
        col(&["username", "user", "login"]),
        col(&["password", "pass"]),
    ) else {
        return Err("El CSV debe incluir columnas URL, username y password.".into());
    };
    let name_i = col(&["name", "title"]);
    let mut items = read(path)?;
    let old = items.len();
    for (i, row) in rdr.records().enumerate() {
        if i >= MAX_ROWS {
            return Err("El CSV supera 10 000 filas.".into());
        }
        let row = row.map_err(|e| format!("Fila CSV no válida: {e}"))?;
        let Some(site) = row.get(url_i).and_then(origin) else {
            continue;
        };
        let username = row.get(user_i).unwrap_or("").trim().to_string();
        let password = row.get(pass_i).unwrap_or("").to_string();
        if password.is_empty()
            || items
                .iter()
                .any(|c| c.origin == site && c.username == username)
        {
            continue;
        }
        let name = name_i.and_then(|j| row.get(j)).unwrap_or("").to_string();
        items.push(Credential {
            id: format!("{}", rand::random::<u64>()),
            origin: site,
            name,
            username,
            password,
        });
    }
    let count = items.len() - old;
    if count > 0 {
        write(path, &items)?;
    }
    Ok(count)
}

#[cfg(windows)]
fn protect(input: &[u8]) -> Result<Vec<u8>, String> {
    crypt(input, true)
}
#[cfg(windows)]
fn unprotect(input: &[u8]) -> Result<Vec<u8>, String> {
    crypt(input, false)
}
#[cfg(not(windows))]
fn protect(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("El almacén DPAPI está disponible en Windows.".into())
}
#[cfg(not(windows))]
fn unprotect(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("El almacén DPAPI está disponible en Windows.".into())
}

#[cfg(windows)]
fn crypt(input: &[u8], protect: bool) -> Result<Vec<u8>, String> {
    use std::{ffi::c_void, ptr};
    #[repr(C)]
    struct Blob {
        size: u32,
        data: *mut u8,
    }
    #[link(name = "Crypt32")]
    unsafe extern "system" {
        fn CryptProtectData(
            a: *const Blob,
            desc: *const u16,
            entropy: *const Blob,
            res: *mut c_void,
            prompt: *mut c_void,
            flags: u32,
            out: *mut Blob,
        ) -> i32;
        fn CryptUnprotectData(
            a: *const Blob,
            desc: *mut *mut u16,
            entropy: *const Blob,
            res: *mut c_void,
            prompt: *mut c_void,
            flags: u32,
            out: *mut Blob,
        ) -> i32;
    }
    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn LocalFree(mem: *mut c_void) -> *mut c_void;
    }
    let src = Blob {
        size: input.len() as u32,
        data: input.as_ptr() as *mut u8,
    };
    let mut out = Blob {
        size: 0,
        data: ptr::null_mut(),
    };
    let ok = unsafe {
        if protect {
            CryptProtectData(
                &src,
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                1,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &src,
                ptr::null_mut(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                1,
                &mut out,
            )
        }
    };
    if ok == 0 {
        return Err("Windows DPAPI no pudo acceder al almacén.".into());
    }
    let bytes = unsafe { std::slice::from_raw_parts(out.data, out.size as usize).to_vec() };
    unsafe { LocalFree(out.data as *mut c_void) };
    Ok(bytes)
}
