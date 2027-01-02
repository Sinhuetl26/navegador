use reqwest::blocking::Client;
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs::{self, File},
    io::{Error as IoError, ErrorKind, Read},
    path::PathBuf,
    time::Duration,
};

const API_URL: &str = "https://api.github.com/repos/Sinhuetl26/navegador/releases/latest";
const RELEASE_ASSET_PREFIX: &str = "https://github.com/Sinhuetl26/navegador/releases/download/";
const MAX_INSTALLER_SIZE: u64 = 256 * 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug)]
pub struct PendingUpdate {
    pub version: String,
    pub installer_path: PathBuf,
    expected_sha256: String,
}

type UpdateResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub fn download_latest() -> UpdateResult<Option<PendingUpdate>> {
    let current = Version::parse(env!("CARGO_PKG_VERSION"))?;
    let client = Client::builder()
        .user_agent(format!("Navegador/{}", current))
        .timeout(Duration::from_secs(90))
        .build()?;
    let release = client
        .get(API_URL)
        .timeout(Duration::from_secs(8))
        .send()?
        .error_for_status()?
        .json::<Release>()?;
    let version = release
        .tag_name
        .strip_prefix('v')
        .unwrap_or(&release.tag_name);
    let version = Version::parse(version)?;
    if version <= current {
        return Ok(None);
    }

    let installer_name = format!("Navegador-Setup-{version}.exe");
    let checksum_name = format!("{installer_name}.sha256");
    let installer = release
        .assets
        .iter()
        .find(|asset| asset.name == installer_name)
        .ok_or_else(|| update_error("La versión nueva no incluye el instalador de Windows."))?;
    let checksum = release
        .assets
        .iter()
        .find(|asset| asset.name == checksum_name)
        .ok_or_else(|| update_error("La versión nueva no incluye el archivo SHA-256."))?;
    validate_release_url(&installer.browser_download_url)?;
    validate_release_url(&checksum.browser_download_url)?;

    let checksum_response = client
        .get(&checksum.browser_download_url)
        .send()?
        .error_for_status()?;
    if checksum_response.content_length().unwrap_or(0) > 1024 {
        return Err(update_error("El archivo SHA-256 es demasiado grande."));
    }
    let mut checksum_text = String::new();
    checksum_response
        .take(1025)
        .read_to_string(&mut checksum_text)?;
    if checksum_text.len() > 1024 {
        return Err(update_error("El archivo SHA-256 es demasiado grande."));
    }
    let expected_sha256 =
        parse_sha256_sidecar(&checksum_text, &installer_name).map_err(update_error)?;

    let installer_path = std::env::temp_dir()
        .join("Navegador")
        .join("updates")
        .join(&installer_name);
    if let Some(parent) = installer_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let response = client
        .get(&installer.browser_download_url)
        .send()?
        .error_for_status()?;
    if response.content_length().unwrap_or(0) > MAX_INSTALLER_SIZE {
        return Err(update_error(
            "El instalador supera el límite de tamaño permitido.",
        ));
    }
    let mut file = File::create(&installer_path)?;
    let downloaded = std::io::copy(&mut response.take(MAX_INSTALLER_SIZE + 1), &mut file)?;
    if downloaded > MAX_INSTALLER_SIZE {
        fs::remove_file(&installer_path)?;
        return Err(update_error(
            "El instalador supera el límite de tamaño permitido.",
        ));
    }
    file.sync_all()?;

    if hash_file(&installer_path)? != expected_sha256 {
        fs::remove_file(&installer_path)?;
        return Err(update_error(
            "El SHA-256 del instalador no coincide con el publicado.",
        ));
    }

    Ok(Some(PendingUpdate {
        version: version.to_string(),
        installer_path,
        expected_sha256,
    }))
}

// Solo una instalación administrada debe reemplazarse con el instalador del sistema.
pub fn installed_location() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(program_files) = std::env::var_os("ProgramFiles") else {
        return false;
    };
    let expected = PathBuf::from(program_files)
        .join("Navegador")
        .join("navegador.exe");
    exe.to_string_lossy()
        .eq_ignore_ascii_case(&expected.to_string_lossy())
}

pub fn launch_silent(update: &PendingUpdate) -> UpdateResult<()> {
    verify_pending(update)?;
    launch_installer(
        &update.installer_path,
        "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /NORESTARTAPPLICATIONS",
    )
}

pub fn launch_interactive(update: &PendingUpdate) -> UpdateResult<()> {
    verify_pending(update)?;
    launch_installer(&update.installer_path, "")
}

// ShellExecute solicita la elevación de Windows para instaladores con manifiesto admin.
fn launch_installer(path: &PathBuf, arguments: &str) -> UpdateResult<()> {
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt};
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: *mut std::ffi::c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }
    let wide = |s: &OsStr| s.encode_wide().chain(Some(0)).collect::<Vec<_>>();
    let verb = wide(OsStr::new("runas"));
    let file = wide(path.as_os_str());
    let args = wide(OsStr::new(arguments));
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            args.as_ptr(),
            std::ptr::null(),
            1,
        )
    };
    if result <= 32 {
        return Err(update_error(format!(
            "Windows no pudo iniciar el instalador (código {result})."
        )));
    }
    Ok(())
}

pub fn verify_pending(update: &PendingUpdate) -> UpdateResult<()> {
    if hash_file(&update.installer_path)? != update.expected_sha256 {
        return Err(update_error("El instalador cambió después de la descarga."));
    }
    Ok(())
}

fn validate_release_url(url: &str) -> UpdateResult<()> {
    if !url.starts_with(RELEASE_ASSET_PREFIX) {
        return Err(update_error(
            "GitHub devolvió una URL de descarga no válida.",
        ));
    }
    Ok(())
}

fn parse_sha256_sidecar(text: &str, expected_name: &str) -> Result<String, String> {
    let mut fields = text.split_whitespace();
    let hash = fields.next().ok_or("El archivo SHA-256 está vacío.")?;
    let name = fields
        .next()
        .ok_or("El archivo SHA-256 no incluye el nombre del instalador.")?;
    if fields.next().is_some()
        || hash.len() != 64
        || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        || name.trim_start_matches('*') != expected_name
    {
        return Err("El archivo SHA-256 tiene un formato o nombre inesperado.".into());
    }
    Ok(hash.to_ascii_lowercase())
}

fn hash_file(path: &PathBuf) -> UpdateResult<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let bytes = file.read(&mut buffer)?;
        if bytes == 0 {
            break;
        }
        hasher.update(&buffer[..bytes]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn update_error(message: impl Into<String>) -> Box<dyn Error + Send + Sync> {
    Box::new(IoError::new(ErrorKind::InvalidData, message.into()))
}

#[cfg(test)]
mod tests {
    use super::{parse_sha256_sidecar, validate_release_url};

    #[test]
    fn accepts_sha256_for_the_expected_installer() {
        let hash = "a".repeat(64);
        let sidecar = format!("{hash}  Navegador-Setup-1.2.3.exe\n");
        assert_eq!(
            parse_sha256_sidecar(&sidecar, "Navegador-Setup-1.2.3.exe").unwrap(),
            hash
        );
    }

    #[test]
    fn rejects_a_sidecar_for_a_different_asset() {
        let sidecar = format!("{}  other.exe\n", "a".repeat(64));
        assert!(parse_sha256_sidecar(&sidecar, "Navegador-Setup-1.2.3.exe").is_err());
    }

    #[test]
    fn rejects_malformed_hashes() {
        assert!(
            parse_sha256_sidecar(
                "not-a-hash  Navegador-Setup-1.2.3.exe",
                "Navegador-Setup-1.2.3.exe"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_asset_urls_outside_github_releases() {
        assert!(validate_release_url("https://example.com/Navegador-Setup-1.2.3.exe").is_err());
    }
}
