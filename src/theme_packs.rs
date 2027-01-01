use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

const MAX_MANIFEST_BYTES: u64 = 64 * 1024;

#[derive(Clone, Debug, Deserialize)]
pub struct ThemePack {
    pub name: String,
    pub theme: Option<String>,
    pub accent: Option<String>,
    pub wallpaper: Option<String>,
    #[serde(skip)]
    pub folder: PathBuf,
}

pub fn load(folder: &Path) -> Result<ThemePack, String> {
    let root_meta = fs::symlink_metadata(folder)
        .map_err(|error| format!("No se pudo leer el paquete visual: {error}"))?;
    if root_meta.file_type().is_symlink() || !root_meta.is_dir() {
        return Err("Selecciona una carpeta local normal, no un enlace.".into());
    }
    let root = fs::canonicalize(folder)
        .map_err(|error| format!("No se pudo resolver el paquete: {error}"))?;
    let path = root.join("theme.json");
    let metadata = fs::symlink_metadata(&path)
        .map_err(|error| format!("No se encontró theme.json: {error}"))?;
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || metadata.len() > MAX_MANIFEST_BYTES
    {
        return Err("theme.json debe ser un archivo local de hasta 64 KiB.".into());
    }
    let bytes = fs::read(&path).map_err(|error| format!("No se pudo leer theme.json: {error}"))?;
    let mut pack: ThemePack = serde_json::from_slice(&bytes)
        .map_err(|error| format!("theme.json no es válido: {error}"))?;
    pack.name = pack.name.trim().to_string();
    if pack.name.is_empty()
        || pack.name.chars().count() > 50
        || pack.name.chars().any(char::is_control)
    {
        return Err("El paquete necesita un nombre de 1 a 50 caracteres.".into());
    }
    if pack
        .theme
        .as_deref()
        .is_some_and(|theme| !matches!(theme, "claro" | "oscuro"))
    {
        return Err("El tema debe ser claro u oscuro.".into());
    }
    if pack.accent.as_deref().is_some_and(|accent| {
        !(accent.len() == 7
            && accent.starts_with('#')
            && accent[1..].bytes().all(|byte| byte.is_ascii_hexdigit()))
    }) {
        return Err("El color debe usar el formato #RRGGBB.".into());
    }
    if let Some(relative) = pack.wallpaper.as_deref() {
        let relative = Path::new(relative);
        if relative.is_absolute()
            || relative
                .components()
                .any(|component| !matches!(component, std::path::Component::Normal(_)))
        {
            return Err("La ruta del fondo debe ser un archivo dentro del paquete.".into());
        }
        let path = root.join(relative);
        let meta = fs::symlink_metadata(&path)
            .map_err(|error| format!("No se encontró el fondo del paquete: {error}"))?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err("El fondo debe ser un archivo regular del paquete.".into());
        }
        let canonical = fs::canonicalize(path).map_err(|error| error.to_string())?;
        if !canonical.starts_with(&root) {
            return Err("El fondo sale de la carpeta del paquete.".into());
        }
        pack.wallpaper = Some(relative.to_string_lossy().into_owned());
    }
    pack.folder = root;
    Ok(pack)
}
