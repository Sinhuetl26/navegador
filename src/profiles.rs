use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};

pub const DEFAULT_PROFILE_ID: &str = "personal";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

fn app_data_root(variable: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Navegador")
}

pub fn roaming_profile_dir(id: &str) -> PathBuf {
    let root = app_data_root("APPDATA");
    if id == DEFAULT_PROFILE_ID {
        root
    } else {
        root.join("Perfiles").join(id)
    }
}

pub fn local_profile_dir(id: &str) -> PathBuf {
    let root = app_data_root("LOCALAPPDATA");
    if id == DEFAULT_PROFILE_ID {
        root
    } else {
        root.join("Perfiles").join(id)
    }
}

fn registry_path() -> PathBuf {
    app_data_root("APPDATA").join("perfiles.json")
}

fn guardar(perfiles: &[Profile]) -> io::Result<()> {
    let path = registry_path();
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("La ruta de perfiles no tiene carpeta"))?;
    fs::create_dir_all(parent)?;
    let mut temporal = path.clone();
    temporal.set_extension(format!("{}.tmp", std::process::id()));
    let bytes = serde_json::to_vec_pretty(perfiles)
        .map_err(|error| io::Error::other(format!("No se pudo serializar perfiles: {error}")))?;
    let mut file = fs::File::create(&temporal)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(temporal, path)
}

pub fn load_or_create_default() -> io::Result<Vec<Profile>> {
    let path = registry_path();
    let mut profiles: Vec<Profile> = match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| {
            io::Error::other(format!("El registro de perfiles no es válido: {error}"))
        })?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error),
    };
    profiles.retain(|profile| valid_id(&profile.id) && valid_name(&profile.name));
    if !profiles
        .iter()
        .any(|profile| profile.id == DEFAULT_PROFILE_ID)
    {
        profiles.insert(
            0,
            Profile {
                id: DEFAULT_PROFILE_ID.into(),
                name: "Personal".into(),
            },
        );
        guardar(&profiles)?;
    }
    Ok(profiles)
}

pub fn profile_from_args() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let id = arg
            .strip_prefix("--profile=")
            .map(str::to_string)
            .or_else(|| (arg == "--profile").then(|| args.next()).flatten());
        if let Some(id) = id.filter(|id| valid_id(id)) {
            return Some(id);
        }
    }
    None
}

pub fn create_profile(name: &str, profiles: &mut Vec<Profile>) -> Result<Profile, String> {
    let name = name.trim();
    if !valid_name(name) {
        return Err("Escribe un nombre de perfil de 1 a 40 caracteres.".into());
    }
    let profile = Profile {
        id: format!("perfil-{:016x}", rand::random::<u64>()),
        name: name.to_string(),
    };
    profiles.push(profile.clone());
    if let Err(error) = guardar(profiles) {
        profiles.pop();
        return Err(format!("No se pudo guardar el perfil: {error}"));
    }
    Ok(profile)
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 40 && !name.chars().any(char::is_control)
}
