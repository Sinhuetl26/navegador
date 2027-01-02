use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

const MAX_EXTENSION_BYTES: u64 = 256 * 1024 * 1024;
const MAX_EXTENSION_FILES: usize = 10_000;
const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug, Serialize)]
pub struct ExtensionPreview {
    pub name: String,
    pub version: String,
    pub manifest_version: u64,
    pub permissions: Vec<String>,
    pub source: String,
    pub sha256: String,
    pub compatibility_warnings: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct PendingExtension {
    pub source_dir: PathBuf,
    pub preview: ExtensionPreview,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionRecord {
    pub name: String,
    pub version: String,
    pub permissions: Vec<String>,
    pub source: String,
    pub installed_path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct InstalledExtension {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub enabled: bool,
    pub source: Option<String>,
    pub version: Option<String>,
    pub permissions: Vec<String>,
    pub sha256: Option<String>,
}

pub fn extension_icon(record: &ExtensionRecord) -> Option<String> {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let root = fs::canonicalize(&record.installed_path).ok()?;
    let manifest: Value = serde_json::from_slice(
        &read_limited(&root.join("manifest.json"), MAX_MANIFEST_BYTES).ok()?,
    )
    .ok()?;
    let icons = manifest.get("icons")?.as_object()?;
    let (_, path) = icons
        .iter()
        .filter_map(|(size, path)| Some((size.parse::<u32>().ok()?, path.as_str()?)))
        .filter(|(size, _)| *size <= 128)
        .max_by_key(|(size, _)| *size)?;
    let relative = Path::new(path);
    if relative
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return None;
    }
    let file = fs::canonicalize(root.join(relative)).ok()?;
    if !file.starts_with(&root) {
        return None;
    }
    let bytes = read_limited(&file, 128 * 1024).ok()?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return None;
    }
    Some(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

#[derive(Serialize, Deserialize, Default)]
struct ExtensionRegistry {
    extensions: HashMap<String, ExtensionRecord>,
}

struct ExtensionFile {
    path: PathBuf,
    relative: String,
    size: u64,
}

pub fn inspect_folder(path: &Path) -> Result<PendingExtension, String> {
    let root_meta = fs::symlink_metadata(path)
        .map_err(|error| format!("No se pudo leer la carpeta seleccionada: {error}"))?;
    ensure_not_link(&root_meta)?;
    if !root_meta.is_dir() {
        return Err("La ruta seleccionada no es una carpeta.".into());
    }

    let root = fs::canonicalize(path)
        .map_err(|error| format!("No se pudo resolver la carpeta seleccionada: {error}"))?;
    let files = collect_files(&root)?;
    let manifest_file = files
        .iter()
        .find(|file| file.relative == "manifest.json")
        .ok_or_else(|| "La carpeta no contiene manifest.json en su raíz.".to_string())?;
    if manifest_file.size > MAX_MANIFEST_BYTES {
        return Err("manifest.json supera el límite de 1 MiB.".into());
    }
    let manifest = read_limited(&manifest_file.path, MAX_MANIFEST_BYTES)?;
    let manifest: Value = serde_json::from_slice(&manifest)
        .map_err(|error| format!("manifest.json no es JSON válido: {error}"))?;

    let manifest_version = manifest
        .get("manifest_version")
        .and_then(Value::as_u64)
        .filter(|version| matches!(version, 2 | 3))
        .ok_or_else(|| "Solo se aceptan manifiestos de extensiones versión 2 o 3.".to_string())?;
    let raw_name = required_manifest_text(&manifest, "name")?;
    let name = localized_manifest_name(&manifest, &raw_name, &files).unwrap_or(raw_name);
    let version = required_manifest_text(&manifest, "version")?;
    let permissions = manifest_permissions(&manifest);
    let mut compatibility_warnings = Vec::new();
    for permission in &permissions {
        if matches!(
            permission.as_str(),
            "debugger" | "nativeMessaging" | "desktopCapture" | "management" | "sidePanel"
        ) {
            compatibility_warnings.push(format!(
                "La API/permisión {permission} puede no estar disponible completamente en WebView2."
            ));
        }
    }
    if manifest
        .get("background")
        .and_then(|value| value.get("service_worker"))
        .is_some()
    {
        compatibility_warnings.push(
            "El service worker de Manifest V3 puede comportarse distinto en WebView2.".into(),
        );
    }
    if manifest.get("side_panel").is_some()
        || manifest.get("action").is_some()
        || manifest.get("browser_action").is_some()
    {
        compatibility_warnings.push(
            "WebView2 no presenta la interfaz emergente de la extensión en esta ventana.".into(),
        );
    }
    let sha256 = hash_files(&root, &files, None)?;

    Ok(PendingExtension {
        source_dir: root.clone(),
        preview: ExtensionPreview {
            name,
            version,
            manifest_version,
            permissions,
            source: root.to_string_lossy().into_owned(),
            sha256,
            compatibility_warnings,
        },
    })
}

pub fn stage_confirmed(
    pending: &PendingExtension,
    extensions_dir: &Path,
) -> Result<PathBuf, String> {
    let current = inspect_folder(&pending.source_dir)?;
    if current.preview.sha256 != pending.preview.sha256
        || current.preview.name != pending.preview.name
        || current.preview.version != pending.preview.version
        || current.preview.permissions != pending.preview.permissions
    {
        return Err(
            "La extensión cambió desde que revisaste el manifiesto y el hash. Vuelve a seleccionarla."
                .into(),
        );
    }

    fs::create_dir_all(extensions_dir)
        .map_err(|error| format!("No se pudo preparar la carpeta local de extensiones: {error}"))?;
    let directory_meta = fs::symlink_metadata(extensions_dir)
        .map_err(|error| format!("No se pudo verificar la carpeta local: {error}"))?;
    ensure_not_link(&directory_meta)?;
    if !directory_meta.is_dir() {
        return Err("La carpeta local de extensiones no es un directorio.".into());
    }
    let root = fs::canonicalize(extensions_dir)
        .map_err(|error| format!("No se pudo resolver la carpeta local: {error}"))?;
    let destination = root.join(&pending.preview.sha256);

    if destination.exists() {
        let existing = inspect_folder(&destination)?;
        if existing.preview.sha256 == pending.preview.sha256 {
            return Ok(destination);
        }
        return Err("Ya existe una copia local con contenido distinto; no se sobrescribió.".into());
    }

    fs::create_dir(&destination)
        .map_err(|error| format!("No se pudo crear la copia local de la extensión: {error}"))?;
    let files = collect_files(&pending.source_dir)?;
    let result = hash_files(&pending.source_dir, &files, Some(&destination));
    match result {
        Ok(hash) if hash == pending.preview.sha256 => Ok(destination),
        Ok(_) => Err(
            "La extensión cambió mientras se copiaba. No se instaló; vuelve a seleccionarla."
                .into(),
        ),
        Err(error) => Err(error),
    }
}

pub fn load_registry(path: &Path) -> Result<HashMap<String, ExtensionRecord>, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice::<ExtensionRegistry>(&bytes)
            .map(|registry| registry.extensions)
            .map_err(|error| format!("No se pudo leer el registro local de extensiones: {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(error) => Err(format!(
            "No se pudo leer el registro local de extensiones: {error}"
        )),
    }
}

pub fn save_registry(
    path: &Path,
    extensions: &HashMap<String, ExtensionRecord>,
) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "La ruta del registro de extensiones no tiene carpeta.".to_string())?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("No se pudo crear el registro local: {error}"))?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let bytes = serde_json::to_vec_pretty(&ExtensionRegistry {
        extensions: extensions.clone(),
    })
    .map_err(|error| format!("No se pudo serializar el registro local: {error}"))?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| format!("No se pudo escribir el registro local: {error}"))?;
    file.write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|error| format!("No se pudo guardar el registro local: {error}"))?;
    fs::rename(&temporary, path)
        .map_err(|error| format!("No se pudo reemplazar el registro local: {error}"))
}

pub fn remove_staged_folder(
    installed_path: &str,
    expected_hash: &str,
    extensions_dir: &Path,
) -> Result<(), String> {
    if expected_hash.len() != 64 || !expected_hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("No se eliminó la copia local: hash de ruta no válido.".into());
    }
    let root_meta = fs::symlink_metadata(extensions_dir)
        .map_err(|error| format!("No se pudo verificar la carpeta local: {error}"))?;
    ensure_not_link(&root_meta)?;
    let root = fs::canonicalize(extensions_dir)
        .map_err(|error| format!("No se pudo resolver la carpeta local: {error}"))?;
    let candidate = PathBuf::from(installed_path);
    let candidate_meta = fs::symlink_metadata(&candidate)
        .map_err(|error| format!("No se pudo verificar la copia local: {error}"))?;
    ensure_not_link(&candidate_meta)?;
    if !candidate_meta.is_dir() {
        return Err("No se eliminó la copia local: la ruta no es una carpeta.".into());
    }
    let candidate = fs::canonicalize(candidate)
        .map_err(|error| format!("No se pudo resolver la copia local: {error}"))?;
    if candidate.parent() != Some(root.as_path())
        || candidate.file_name().and_then(|name| name.to_str()) != Some(expected_hash)
    {
        return Err(
            "No se eliminó la copia local: la ruta está fuera del almacenamiento esperado.".into(),
        );
    }
    fs::remove_dir_all(candidate)
        .map_err(|error| format!("No se pudo borrar la copia local de la extensión: {error}"))
}

fn required_manifest_text(manifest: &Value, field: &str) -> Result<String, String> {
    let value = manifest
        .get(field)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 256)
        .ok_or_else(|| format!("El campo {field} debe ser texto de 1 a 256 caracteres."))?;
    Ok(value.to_string())
}

fn localized_manifest_name(
    manifest: &Value,
    name: &str,
    files: &[ExtensionFile],
) -> Option<String> {
    let key = name.strip_prefix("__MSG_")?.strip_suffix("__")?;
    let locale = manifest.get("default_locale")?.as_str()?;
    if key.is_empty()
        || locale.is_empty()
        || !key
            .bytes()
            .chain(locale.bytes())
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return None;
    }
    let relative = format!("_locales/{locale}/messages.json");
    let file = files.iter().find(|f| f.relative == relative)?;
    let bytes = read_limited(&file.path, MAX_MANIFEST_BYTES).ok()?;
    let messages: Value = serde_json::from_slice(&bytes).ok()?;
    let entry = messages
        .as_object()?
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))?
        .1;
    let value = entry.get("message")?.as_str()?.trim();
    (!value.is_empty() && value.len() <= 256).then(|| value.to_owned())
}

fn manifest_permissions(manifest: &Value) -> Vec<String> {
    let mut permissions = Vec::new();
    for field in [
        "permissions",
        "optional_permissions",
        "host_permissions",
        "optional_host_permissions",
    ] {
        if let Some(items) = manifest.get(field).and_then(Value::as_array) {
            for item in items {
                let value = item
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| item.to_string());
                permissions.push(format!("{field}: {value}"));
            }
        }
    }
    if let Some(scripts) = manifest.get("content_scripts").and_then(Value::as_array) {
        for script in scripts {
            if let Some(matches) = script.get("matches").and_then(Value::as_array) {
                permissions.extend(
                    matches
                        .iter()
                        .filter_map(Value::as_str)
                        .map(|pattern| format!("content_scripts.matches: {pattern}")),
                );
            }
        }
    }
    permissions.sort();
    permissions.dedup();
    permissions.truncate(200);
    if permissions.is_empty() {
        permissions.push("Sin permisos declarados en el manifiesto".into());
    }
    permissions
}

fn collect_files(root: &Path) -> Result<Vec<ExtensionFile>, String> {
    let mut files = Vec::new();
    let mut total_size = 0u64;
    visit_directory(root, root, &mut files, &mut total_size)?;
    if files.len() > MAX_EXTENSION_FILES {
        return Err(format!(
            "La extensión supera el límite de {MAX_EXTENSION_FILES} archivos."
        ));
    }
    files.sort_by(|left, right| left.relative.cmp(&right.relative));
    Ok(files)
}

fn visit_directory(
    root: &Path,
    directory: &Path,
    files: &mut Vec<ExtensionFile>,
    total_size: &mut u64,
) -> Result<(), String> {
    let metadata = fs::symlink_metadata(directory)
        .map_err(|error| format!("No se pudo inspeccionar una carpeta: {error}"))?;
    ensure_not_link(&metadata)?;
    if !metadata.is_dir() {
        return Err("La extensión contiene una ruta que no es un directorio normal.".into());
    }
    let canonical = fs::canonicalize(directory)
        .map_err(|error| format!("No se pudo resolver una carpeta: {error}"))?;
    if !canonical.starts_with(root) {
        return Err("La extensión contiene una ruta que sale de la carpeta seleccionada.".into());
    }

    for entry in fs::read_dir(&canonical)
        .map_err(|error| format!("No se pudo leer una carpeta de la extensión: {error}"))?
    {
        let entry = entry.map_err(|error| format!("No se pudo leer un archivo: {error}"))?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("No se pudo inspeccionar un archivo: {error}"))?;
        ensure_not_link(&metadata)?;
        if metadata.is_dir() {
            visit_directory(root, &path, files, total_size)?;
        } else if metadata.is_file() {
            let canonical = fs::canonicalize(&path)
                .map_err(|error| format!("No se pudo resolver un archivo: {error}"))?;
            if !canonical.starts_with(root) {
                return Err(
                    "La extensión contiene una ruta que sale de la carpeta seleccionada.".into(),
                );
            }
            let relative = safe_relative_path(root, &canonical)?;
            *total_size = total_size
                .checked_add(metadata.len())
                .ok_or_else(|| "El tamaño total de la extensión no es válido.".to_string())?;
            if *total_size > MAX_EXTENSION_BYTES {
                return Err("La extensión supera el límite de 256 MiB.".into());
            }
            files.push(ExtensionFile {
                path: canonical,
                relative,
                size: metadata.len(),
            });
            if files.len() > MAX_EXTENSION_FILES {
                return Err(format!(
                    "La extensión supera el límite de {MAX_EXTENSION_FILES} archivos."
                ));
            }
        } else {
            return Err("La extensión contiene un archivo especial no compatible.".into());
        }
    }
    Ok(())
}

fn safe_relative_path(root: &Path, path: &Path) -> Result<String, String> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| "La extensión contiene una ruta fuera de su carpeta.".to_string())?;
    if relative
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("La extensión contiene una ruta no permitida.".into());
    }
    let relative = relative
        .to_str()
        .ok_or_else(|| "Las rutas de la extensión deben ser texto Unicode.".to_string())?
        .replace('\\', "/");
    if relative.is_empty() || relative.contains(':') {
        return Err("La extensión contiene un nombre de archivo no permitido.".into());
    }
    Ok(relative)
}

fn hash_files(
    root: &Path,
    files: &[ExtensionFile],
    destination: Option<&Path>,
) -> Result<String, String> {
    let mut hasher = Sha256::new();
    let mut total_size = 0u64;
    let mut buffer = [0u8; 64 * 1024];

    for entry in files {
        let relative_path = root.join(&entry.relative.replace('/', std::path::MAIN_SEPARATOR_STR));
        let mut source = open_regular_file(&relative_path)?;
        hasher.update(entry.relative.as_bytes());
        hasher.update([0]);

        let mut target = if let Some(destination) = destination {
            let target_path =
                destination.join(&relative_path.strip_prefix(root).map_err(|_| {
                    "La extensión contiene una ruta fuera de su carpeta.".to_string()
                })?);
            if let Some(parent) = target_path.parent() {
                fs::create_dir_all(parent).map_err(|error| {
                    format!("No se pudo preparar una subcarpeta local: {error}")
                })?;
            }
            Some(
                OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(target_path)
                    .map_err(|error| {
                        format!("No se pudo copiar un archivo de la extensión: {error}")
                    })?,
            )
        } else {
            None
        };

        loop {
            let read = source
                .read(&mut buffer)
                .map_err(|error| format!("No se pudo leer un archivo de la extensión: {error}"))?;
            if read == 0 {
                break;
            }
            total_size = total_size
                .checked_add(read as u64)
                .ok_or_else(|| "El tamaño total de la extensión no es válido.".to_string())?;
            if total_size > MAX_EXTENSION_BYTES {
                return Err("La extensión supera el límite de 256 MiB.".into());
            }
            hasher.update(&buffer[..read]);
            if let Some(target) = target.as_mut() {
                target.write_all(&buffer[..read]).map_err(|error| {
                    format!("No se pudo copiar un archivo de la extensión: {error}")
                })?;
            }
        }
        if let Some(target) = target.as_mut() {
            target
                .sync_all()
                .map_err(|error| format!("No se pudo finalizar la copia local: {error}"))?;
        }
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let file = open_regular_file(path)?;
    let size = file
        .metadata()
        .map_err(|error| format!("No se pudo revisar manifest.json: {error}"))?
        .len();
    if size > limit {
        return Err("manifest.json supera el límite de 1 MiB.".into());
    }
    let mut bytes = Vec::with_capacity(size as usize);
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("No se pudo leer manifest.json: {error}"))?;
    if bytes.len() as u64 > limit {
        return Err("manifest.json supera el límite de 1 MiB.".into());
    }
    Ok(bytes)
}

fn open_regular_file(path: &Path) -> Result<File, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("No se pudo inspeccionar un archivo de la extensión: {error}"))?;
    ensure_not_link(&metadata)?;
    if !metadata.is_file() {
        return Err("La extensión contiene una ruta que no es un archivo normal.".into());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000);
    }
    let file = options
        .open(path)
        .map_err(|error| format!("No se pudo abrir un archivo de la extensión: {error}"))?;
    let opened_metadata = file
        .metadata()
        .map_err(|error| format!("No se pudo verificar un archivo de la extensión: {error}"))?;
    ensure_not_link(&opened_metadata)?;
    Ok(file)
}

fn ensure_not_link(metadata: &fs::Metadata) -> Result<(), String> {
    if metadata.file_type().is_symlink() || is_reparse_point(metadata) {
        return Err("No se permiten enlaces simbólicos ni puntos de reanálisis.".into());
    }
    Ok(())
}

#[cfg(windows)]
fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_: &fs::Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT_TEMP: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn resuelve_nombre_localizado_del_manifiesto() {
        let root = temp_dir("localized");
        let locale = root.join("_locales/en");
        fs::create_dir_all(&locale).unwrap();
        fs::write(root.join("manifest.json"), r#"{"manifest_version":3,"name":"__MSG_extName__","version":"1.0","default_locale":"en"}"#).unwrap();
        fs::write(
            locale.join("messages.json"),
            r#"{"extName":{"message":"Gestor de contraseñas"}}"#,
        )
        .unwrap();
        assert_eq!(
            inspect_folder(&root).unwrap().preview.name,
            "Gestor de contraseñas"
        );
        fs::remove_dir_all(root).unwrap();
    }

    fn temp_dir(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "navegador-extension-{label}-{}-{}",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn fixture_inocua_muestra_manifiesto_permisos_y_hash() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("extension-inocua");
        let pending = inspect_folder(&path).unwrap();
        assert_eq!(pending.preview.name, "Navegador Fixture Inocua");
        assert_eq!(pending.preview.version, "1.0.0");
        assert_eq!(pending.preview.manifest_version, 3);
        assert_eq!(
            pending.preview.permissions,
            ["Sin permisos declarados en el manifiesto"]
        );
        assert_eq!(pending.preview.sha256.len(), 64);
    }

    #[test]
    fn lista_permisos_opcionales_hosts_y_content_scripts() {
        let manifest: Value = serde_json::from_str(
            r#"{
                "permissions":["storage"],
                "optional_permissions":["tabs"],
                "host_permissions":["https://example.com/*"],
                "content_scripts":[{"matches":["https://sample.test/*"]}]
            }"#,
        )
        .unwrap();
        let permissions = manifest_permissions(&manifest);
        assert!(permissions.contains(&"permissions: storage".into()));
        assert!(permissions.contains(&"optional_permissions: tabs".into()));
        assert!(permissions.contains(&"host_permissions: https://example.com/*".into()));
        assert!(permissions.contains(&"content_scripts.matches: https://sample.test/*".into()));
    }

    #[test]
    fn rechaza_archivos_de_extension_fuera_de_los_limites_de_ruta() {
        let root = Path::new(r"C:\extensions\fixture");
        assert!(safe_relative_path(root, Path::new(r"C:\extensions\fixture\..\secret")).is_err());
        assert!(safe_relative_path(root, Path::new(r"C:\outside\secret")).is_err());
    }

    #[test]
    fn la_copia_local_conserva_el_hash_aprobado() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("extension-inocua");
        let pending = inspect_folder(&source).unwrap();
        let destination = temp_dir("stage");
        let installed = stage_confirmed(&pending, &destination).unwrap();
        let copied = inspect_folder(&installed).unwrap();
        assert_eq!(copied.preview.sha256, pending.preview.sha256);
        fs::remove_dir_all(destination).unwrap();
    }

    #[test]
    fn registro_local_se_guarda_y_se_actualiza() {
        let root = temp_dir("registry");
        let path = root.join("extensiones.json");
        let record = ExtensionRecord {
            name: "Fixture".into(),
            version: "1".into(),
            permissions: vec!["permissions: storage".into()],
            source: "C:\\fixture".into(),
            installed_path: "C:\\local\\fixture".into(),
            sha256: "a".repeat(64),
        };
        let mut registry = HashMap::from([("fixture-id".into(), record.clone())]);
        save_registry(&path, &registry).unwrap();
        assert_eq!(
            load_registry(&path).unwrap().get("fixture-id"),
            Some(&record)
        );

        registry.get_mut("fixture-id").unwrap().version = "2".into();
        save_registry(&path, &registry).unwrap();
        assert_eq!(load_registry(&path).unwrap()["fixture-id"].version, "2");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn solo_elimina_copias_dentro_del_directorio_administrado() {
        let root = temp_dir("remove");
        let hash = "b".repeat(64);
        let copy = root.join(&hash);
        fs::create_dir(&copy).unwrap();
        fs::write(copy.join("manifest.json"), "{}").unwrap();
        let outside = root.with_extension("outside");
        fs::create_dir_all(&outside).unwrap();
        assert!(remove_staged_folder(outside.to_str().unwrap(), &hash, &root).is_err());
        remove_staged_folder(copy.to_str().unwrap(), &hash, &root).unwrap();
        assert!(!copy.exists());
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn detecta_cambio_entre_revision_y_confirmacion() {
        let source = temp_dir("changed");
        fs::write(
            source.join("manifest.json"),
            r#"{"manifest_version":3,"name":"A","version":"1"}"#,
        )
        .unwrap();
        let pending = inspect_folder(&source).unwrap();
        fs::write(source.join("extra.js"), "changed after confirmation").unwrap();
        let destination = temp_dir("changed-stage");
        assert!(stage_confirmed(&pending, &destination).is_err());
        fs::remove_dir_all(source).unwrap();
        fs::remove_dir_all(destination).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn rechaza_enlaces_simbolicos_en_la_carpeta_de_extension() {
        use std::os::windows::fs::symlink_file;

        let source = temp_dir("symlink");
        fs::write(
            source.join("manifest.json"),
            r#"{"manifest_version":3,"name":"A","version":"1"}"#,
        )
        .unwrap();
        let outside = source.with_extension("outside");
        fs::write(&outside, "outside").unwrap();
        if symlink_file(&outside, source.join("link.js")).is_ok() {
            let error = inspect_folder(&source).unwrap_err();
            assert!(error.contains("enlaces simbólicos"));
        }
        fs::remove_dir_all(source).unwrap();
        let _ = fs::remove_file(outside);
    }
}
