use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

const API: &str = "https://api.github.com/gists";
const FILE_NAME: &str = "navegador-sync.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncData {
    pub bookmarks: Vec<(String, String)>,
    pub history: Vec<(String, String)>,
    #[serde(default)]
    pub settings: std::collections::HashMap<String, String>,
}

#[derive(Serialize)]
struct CreateGist<'a> {
    description: &'a str,
    public: bool,
    files: std::collections::HashMap<&'a str, GistFile<'a>>,
}
#[derive(Serialize)]
struct GistFile<'a> {
    content: &'a str,
}
#[derive(Deserialize)]
struct CreatedGist {
    id: String,
}
#[derive(Deserialize)]
struct Gist {
    files: std::collections::HashMap<String, GistFileRead>,
}
#[derive(Deserialize)]
struct GistFileRead {
    content: String,
    truncated: Option<bool>,
    raw_url: Option<String>,
}

pub fn create(token: &str, data: &SyncData) -> Result<String, String> {
    let content = serde_json::to_string(data).map_err(|e| e.to_string())?;
    let body = CreateGist {
        description: "Sincronización privada de Navegador",
        public: false,
        files: [(FILE_NAME, GistFile { content: &content })]
            .into_iter()
            .collect(),
    };
    let response = client(token)?
        .post(API)
        .json(&body)
        .send()
        .map_err(net_error)?;
    if !response.status().is_success() {
        return Err(format!(
            "GitHub rechazó la creación del Gist ({}). Revisa el token y su permiso gist.",
            response.status()
        ));
    }
    response
        .json::<CreatedGist>()
        .map(|gist| gist.id)
        .map_err(net_error)
}

pub fn upload(token: &str, id: &str, data: &SyncData) -> Result<(), String> {
    let content = serde_json::to_string(data).map_err(|e| e.to_string())?;
    let body = CreateGist {
        description: "Sincronización privada de Navegador",
        public: false,
        files: [(FILE_NAME, GistFile { content: &content })]
            .into_iter()
            .collect(),
    };
    let response = client(token)?
        .patch(format!("{API}/{id}"))
        .json(&body)
        .send()
        .map_err(net_error)?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(format!(
            "GitHub rechazó la sincronización ({}).",
            response.status()
        ))
    }
}

pub fn download(token: &str, id: &str) -> Result<SyncData, String> {
    let response = client(token)?
        .get(format!("{API}/{id}"))
        .send()
        .map_err(net_error)?;
    if !response.status().is_success() {
        return Err(format!("No se pudo abrir el Gist ({}).", response.status()));
    }
    let gist: Gist = response.json().map_err(net_error)?;
    let file = gist
        .files
        .get(FILE_NAME)
        .ok_or("El Gist no contiene los datos de Navegador.")?;
    if file.truncated == Some(true) {
        let url = file
            .raw_url
            .as_deref()
            .ok_or("GitHub marcó el archivo como truncado.")?;
        return client(token)?
            .get(url)
            .send()
            .map_err(net_error)?
            .json()
            .map_err(net_error);
    }
    serde_json::from_str(&file.content)
        .map_err(|e| format!("Los datos del Gist no son válidos: {e}"))
}

pub fn save_credentials(path: &Path, token: &str, gist_id: &str) -> Result<(), String> {
    let encrypted = protect(token.as_bytes())?;
    let text = format!(
        "gist={gist_id}\ntoken={}\n",
        encrypted
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    fs::write(path, text).map_err(|e| format!("No se pudieron guardar las credenciales: {e}"))
}
pub fn load_credentials(path: &Path) -> Result<Option<(String, String)>, String> {
    let text = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut id = None;
    let mut token = None;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("gist=") {
            id = Some(v.to_string())
        }
        if let Some(v) = line.strip_prefix("token=") {
            token = Some(v.to_string())
        }
    }
    match (id, token) {
        (Some(id), Some(hex)) => {
            let bytes = decode_hex(&hex)?;
            let plain = unprotect(&bytes)?;
            let token = String::from_utf8(plain).map_err(|_| "Token local dañado.".to_string())?;
            Ok(Some((id, token)))
        }
        _ => Ok(None),
    }
}

fn client(token: &str) -> Result<reqwest::blocking::Client, String> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::ACCEPT,
        "application/vnd.github+json".parse().unwrap(),
    );
    headers.insert(
        reqwest::header::AUTHORIZATION,
        format!("Bearer {token}")
            .parse()
            .map_err(|_| "Token GitHub no válido.".to_string())?,
    );
    reqwest::blocking::Client::builder()
        .user_agent(concat!("Navegador/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(20))
        .default_headers(headers)
        .build()
        .map_err(net_error)
}
fn net_error(e: reqwest::Error) -> String {
    format!("Error de red con GitHub: {e}")
}
fn decode_hex(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 {
        return Err("Credenciales locales dañadas.".into());
    }
    s.as_bytes()
        .chunks_exact(2)
        .map(|p| {
            u8::from_str_radix(std::str::from_utf8(p).unwrap_or(""), 16)
                .map_err(|_| "Credenciales locales dañadas.".into())
        })
        .collect()
}

#[cfg(windows)]
fn protect(input: &[u8]) -> Result<Vec<u8>, String> {
    crypt(input, true)
}
#[cfg(windows)]
fn unprotect(input: &[u8]) -> Result<Vec<u8>, String> {
    crypt(input, false)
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
    let input_blob = Blob {
        size: input.len() as u32,
        data: input.as_ptr() as *mut u8,
    };
    let mut output = Blob {
        size: 0,
        data: ptr::null_mut(),
    };
    let ok = unsafe {
        if protect {
            CryptProtectData(
                &input_blob,
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                1,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input_blob,
                ptr::null_mut(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                1,
                &mut output,
            )
        }
    };
    if ok == 0 {
        return Err("Windows no pudo proteger el token con DPAPI.".into());
    }
    let bytes = unsafe { std::slice::from_raw_parts(output.data, output.size as usize).to_vec() };
    unsafe { LocalFree(output.data as *mut c_void) };
    Ok(bytes)
}
#[cfg(not(windows))]
fn protect(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("La protección del token está disponible en Windows.".into())
}
#[cfg(not(windows))]
fn unprotect(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("La protección del token está disponible en Windows.".into())
}
