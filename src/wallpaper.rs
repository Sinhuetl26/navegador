use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_IMAGE_BYTES: u64 = 25 * 1024 * 1024;
const MAX_VIDEO_BYTES: u64 = 100 * 1024 * 1024;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FondoInicio {
    #[default]
    Aurora,
    Bosque,
    Grafito,
    Oceano,
    Desierto,
    Lavanda,
    Atardecer,
    Nebulosa,
    Nieve,
    Coral,
}

pub const FONDOS_INICIO: [FondoInicio; 10] = [
    FondoInicio::Aurora,
    FondoInicio::Bosque,
    FondoInicio::Grafito,
    FondoInicio::Oceano,
    FondoInicio::Desierto,
    FondoInicio::Lavanda,
    FondoInicio::Atardecer,
    FondoInicio::Nebulosa,
    FondoInicio::Nieve,
    FondoInicio::Coral,
];

impl FondoInicio {
    pub fn id(self) -> &'static str {
        match self {
            Self::Aurora => "aurora",
            Self::Bosque => "bosque",
            Self::Grafito => "grafito",
            Self::Oceano => "oceano",
            Self::Desierto => "desierto",
            Self::Lavanda => "lavanda",
            Self::Atardecer => "atardecer",
            Self::Nebulosa => "nebulosa",
            Self::Nieve => "nieve",
            Self::Coral => "coral",
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Aurora => "Aurora",
            Self::Bosque => "Bosque",
            Self::Grafito => "Grafito",
            Self::Oceano => "Océano",
            Self::Desierto => "Desierto",
            Self::Lavanda => "Lavanda",
            Self::Atardecer => "Atardecer",
            Self::Nebulosa => "Nebulosa",
            Self::Nieve => "Nieve",
            Self::Coral => "Coral",
        }
    }

    pub fn desde_id(id: &str) -> Option<Self> {
        FONDOS_INICIO.iter().copied().find(|fondo| fondo.id() == id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoMediaFondo {
    Imagen,
    Video,
}

impl TipoMediaFondo {
    fn limite(self) -> u64 {
        match self {
            Self::Imagen => MAX_IMAGE_BYTES,
            Self::Video => MAX_VIDEO_BYTES,
        }
    }

    fn codigo(self) -> &'static str {
        match self {
            Self::Imagen => "imagen-local",
            Self::Video => "video-local",
        }
    }

    fn prefijo_configuracion(self) -> &'static str {
        match self {
            Self::Imagen => "local-image:",
            Self::Video => "local-video:",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FondoPersonalizado {
    tipo: String,
    fuente: String,
    configuracion: String,
    nombre: String,
}

impl FondoPersonalizado {
    pub fn tipo(&self) -> &str {
        &self.tipo
    }

    pub fn fuente(&self) -> &str {
        &self.fuente
    }

    pub fn configuracion(&self) -> &str {
        &self.configuracion
    }

    pub fn nombre(&self) -> &str {
        &self.nombre
    }

    fn local(tipo: TipoMediaFondo, ruta: &Path, token: &str) -> Result<Self, String> {
        let canonical = fs::canonicalize(ruta)
            .map_err(|error| format!("No se pudo resolver el fondo guardado: {error}"))?;
        let nombre = canonical
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| "El fondo guardado no tiene un nombre válido.".to_string())?;
        let fuente = format!("http://wallpaper.localhost/{token}/{nombre}");
        Ok(Self {
            tipo: tipo.codigo().into(),
            fuente,
            configuracion: format!("{}{nombre}", tipo.prefijo_configuracion()),
            nombre: match tipo {
                TipoMediaFondo::Imagen => "Imagen local".into(),
                TipoMediaFondo::Video => "Vídeo local".into(),
            },
        })
    }
}

pub struct LocalWallpaperAsset {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
}

pub fn leer_fondo_local(
    nombre: &str,
    carpeta_fondos: &Path,
) -> Result<LocalWallpaperAsset, String> {
    let Some(extension) = nombre.rsplit_once('.').map(|(_, extension)| extension) else {
        return Err("El nombre del fondo local no es válido.".into());
    };
    let tipo = tipo_por_extension(extension)
        .ok_or_else(|| "El formato del fondo local no es compatible.".to_string())?;
    validar_nombre_guardado(nombre, tipo)?;

    let raiz = fs::canonicalize(carpeta_fondos)
        .map_err(|_| "No se encontró la carpeta del fondo personalizado.".to_string())?;
    let ruta = carpeta_fondos.join(nombre);
    let metadatos = fs::symlink_metadata(&ruta)
        .map_err(|_| "No se encontró el archivo de fondo.".to_string())?;
    if metadatos.file_type().is_symlink() || !metadatos.is_file() {
        return Err("El fondo debe ser un archivo normal.".into());
    }
    let ruta = fs::canonicalize(ruta)
        .map_err(|_| "No se pudo resolver el archivo de fondo.".to_string())?;
    if !ruta.starts_with(&raiz) {
        return Err("La ruta del fondo sale de la carpeta administrada.".into());
    }

    let archivo =
        File::open(ruta).map_err(|_| "No se pudo leer el archivo de fondo.".to_string())?;
    if archivo
        .metadata()
        .map_err(|_| "No se pudo validar el tamaño del fondo.".to_string())?
        .len()
        == 0
    {
        return Err("El archivo de fondo está vacío.".into());
    }
    let mut bytes = Vec::new();
    archivo
        .take(tipo.limite() + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "No se pudo leer el archivo de fondo.".to_string())?;
    if bytes.is_empty() || bytes.len() as u64 > tipo.limite() {
        return Err("El tamaño del fondo guardado no es válido.".into());
    }
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let hash = format!("{:x}", hasher.finalize());
    if hash != nombre.split('.').next().unwrap_or("")
        || !firma_valida_bytes(&bytes[..bytes.len().min(12)], extension)
    {
        return Err("El fondo guardado no coincide con su hash o formato.".into());
    }
    let content_type = match extension {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        _ => return Err("El formato del fondo local no es compatible.".into()),
    };
    Ok(LocalWallpaperAsset {
        bytes,
        content_type,
    })
}

impl FondoPersonalizado {
    fn wallhaven(url: String) -> Self {
        Self {
            tipo: "imagen-wallhaven".into(),
            fuente: url.clone(),
            configuracion: format!("wallhaven:{url}"),
            nombre: "Imagen de Wallhaven".into(),
        }
    }
}

pub fn crear_fondo_wallhaven(valor: &str) -> Result<FondoPersonalizado, String> {
    Ok(FondoPersonalizado::wallhaven(validar_url_wallhaven(valor)?))
}

pub fn validar_url_wallhaven(valor: &str) -> Result<String, String> {
    let valor = valor.trim();
    if valor.len() > 2048 {
        return Err("El enlace supera el límite de 2048 caracteres.".into());
    }
    let url = reqwest::Url::parse(valor)
        .map_err(|_| "Pega un enlace HTTPS directo de imagen de Wallhaven.".to_string())?;
    let autoridad = valor
        .strip_prefix("https://")
        .and_then(|resto| resto.split(['/', '?', '#']).next())
        .unwrap_or("");
    let extension = url
        .path()
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if url.scheme() != "https"
        || url.host_str() != Some("w.wallhaven.cc")
        || !autoridad.eq_ignore_ascii_case("w.wallhaven.cc")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !url.path().starts_with("/full/")
        || !matches!(extension.as_str(), "jpg" | "jpeg" | "png" | "webp")
    {
        return Err(
            "Usa un enlace HTTPS directo de imagen alojado en w.wallhaven.cc/full/ (JPG, PNG o WebP)."
                .into(),
        );
    }
    Ok(url.to_string())
}

pub fn validar_fondo_personalizado(
    valor: &str,
    carpeta_fondos: &Path,
    token: &str,
) -> Result<Option<FondoPersonalizado>, String> {
    if valor.is_empty() {
        return Ok(None);
    }
    if let Some(url) = valor.strip_prefix("wallhaven:") {
        return Ok(Some(FondoPersonalizado::wallhaven(validar_url_wallhaven(
            url,
        )?)));
    }

    let (tipo, nombre) = if let Some(nombre) = valor.strip_prefix("local-image:") {
        (TipoMediaFondo::Imagen, nombre)
    } else if let Some(nombre) = valor.strip_prefix("local-video:") {
        (TipoMediaFondo::Video, nombre)
    } else {
        return Err("La preferencia de fondo personalizado no es válida.".into());
    };
    validar_nombre_guardado(nombre, tipo)?;

    let raiz = fs::canonicalize(carpeta_fondos)
        .map_err(|_| "No se encontró la carpeta del fondo personalizado.".to_string())?;
    let ruta = carpeta_fondos.join(nombre);
    let metadatos = fs::symlink_metadata(&ruta)
        .map_err(|_| "El archivo de fondo personalizado ya no existe.".to_string())?;
    if metadatos.file_type().is_symlink() || !metadatos.is_file() {
        return Err("El fondo debe ser un archivo normal, no un enlace simbólico.".into());
    }
    let ruta = fs::canonicalize(ruta)
        .map_err(|error| format!("No se pudo validar la ruta del fondo: {error}"))?;
    if !ruta.starts_with(&raiz) {
        return Err("La ruta del fondo sale de la carpeta administrada.".into());
    }
    let metadata = fs::metadata(&ruta).map_err(|error| error.to_string())?;
    if metadata.len() == 0 || metadata.len() > tipo.limite() {
        return Err("El tamaño del fondo guardado no es válido.".into());
    }
    let hash = hash_archivo(&ruta).map_err(|error| error.to_string())?;
    let hash_esperado = nombre.split('.').next().unwrap_or("");
    if hash != hash_esperado || !firma_valida(&ruta, nombre.rsplit('.').next().unwrap_or(""))? {
        return Err("El fondo guardado no coincide con su hash o formato.".into());
    }
    Ok(Some(FondoPersonalizado::local(tipo, &ruta, token)?))
}

pub fn importar_fondo_local(
    origen: &Path,
    carpeta_fondos: &Path,
    esperado: TipoMediaFondo,
    token: &str,
) -> Result<FondoPersonalizado, String> {
    let origen = fs::canonicalize(origen)
        .map_err(|error| format!("No se pudo abrir el archivo seleccionado: {error}"))?;
    let metadata = fs::metadata(&origen)
        .map_err(|error| format!("No se pudo consultar el archivo: {error}"))?;
    if !metadata.is_file() {
        return Err("Selecciona un archivo de imagen o vídeo.".into());
    }
    let extension = origen
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| "El archivo no tiene una extensión compatible.".to_string())?;
    let tipo_detectado = tipo_por_extension(&extension).ok_or_else(|| {
        "Formato no admitido. Usa PNG, JPG, WebP, GIF, BMP, MP4 o WebM.".to_string()
    })?;
    if tipo_detectado != esperado {
        return Err(match esperado {
            TipoMediaFondo::Imagen => "Selecciona un archivo de imagen.".into(),
            TipoMediaFondo::Video => "Selecciona un archivo de vídeo.".into(),
        });
    }
    if metadata.len() == 0 || metadata.len() > esperado.limite() {
        return Err(match esperado {
            TipoMediaFondo::Imagen => "Las imágenes deben pesar entre 1 byte y 25 MiB.".into(),
            TipoMediaFondo::Video => "Los vídeos deben pesar entre 1 byte y 100 MiB.".into(),
        });
    }

    fs::create_dir_all(carpeta_fondos)
        .map_err(|error| format!("No se pudo preparar la carpeta local de fondos: {error}"))?;
    let temp_id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("No se pudo crear un archivo temporal: {error}"))?
        .as_nanos();
    let temporal = carpeta_fondos.join(format!(
        ".wallpaper-{}-{nanos}-{temp_id}.tmp",
        std::process::id()
    ));
    let copia = copiar_y_hash(&origen, &temporal, esperado, &extension);
    let (hash, nombre) = match copia {
        Ok(resultado) => resultado,
        Err(error) => {
            let _ = fs::remove_file(&temporal);
            return Err(error);
        }
    };
    let destino = carpeta_fondos.join(&nombre);
    if destino.exists() {
        let metadata = fs::symlink_metadata(&destino)
            .map_err(|error| format!("No se pudo validar el fondo existente: {error}"))?;
        if metadata.file_type().is_symlink()
            || !metadata.is_file()
            || hash_archivo(&destino).map_err(|error| error.to_string())? != hash
        {
            let _ = fs::remove_file(&temporal);
            return Err("Ya existe un archivo de fondo con contenido distinto.".into());
        }
        fs::remove_file(&temporal)
            .map_err(|error| format!("No se pudo limpiar la copia temporal: {error}"))?;
    } else if let Err(error) = fs::rename(&temporal, &destino) {
        let _ = fs::remove_file(&temporal);
        return Err(format!("No se pudo guardar el fondo localmente: {error}"));
    }
    let canonical_root = fs::canonicalize(carpeta_fondos)
        .map_err(|error| format!("No se pudo validar la carpeta de fondos: {error}"))?;
    let canonical_destino = fs::canonicalize(&destino)
        .map_err(|error| format!("No se pudo validar el fondo guardado: {error}"))?;
    if !canonical_destino.starts_with(canonical_root) {
        return Err("El fondo guardado sale de la carpeta administrada.".into());
    }
    FondoPersonalizado::local(esperado, &canonical_destino, token)
}

fn copiar_y_hash(
    origen: &Path,
    temporal: &Path,
    tipo: TipoMediaFondo,
    extension: &str,
) -> Result<(String, String), String> {
    let mut entrada = File::open(origen)
        .map_err(|error| format!("No se pudo leer el archivo seleccionado: {error}"))?;
    let mut salida = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporal)
        .map_err(|error| format!("No se pudo crear la copia temporal del fondo: {error}"))?;
    let mut hasher = Sha256::new();
    let mut bytes = [0u8; 64 * 1024];
    let mut cabecera = Vec::with_capacity(12);
    let mut total = 0u64;
    loop {
        let cantidad = entrada
            .read(&mut bytes)
            .map_err(|error| format!("No se pudo leer el fondo seleccionado: {error}"))?;
        if cantidad == 0 {
            break;
        }
        total = total.saturating_add(cantidad as u64);
        if total > tipo.limite() {
            return Err("El archivo supera el límite de tamaño permitido.".into());
        }
        if cabecera.len() < 12 {
            cabecera.extend_from_slice(&bytes[..cantidad.min(12 - cabecera.len())]);
        }
        hasher.update(&bytes[..cantidad]);
        salida
            .write_all(&bytes[..cantidad])
            .map_err(|error| format!("No se pudo guardar el fondo: {error}"))?;
    }
    if total == 0 || !firma_valida_bytes(&cabecera, extension) {
        return Err("El contenido no coincide con un archivo de imagen o vídeo admitido.".into());
    }
    salida
        .sync_all()
        .map_err(|error| format!("No se pudo finalizar la copia del fondo: {error}"))?;
    let hash = format!("{:x}", hasher.finalize());
    Ok((hash.clone(), format!("{hash}.{extension}")))
}

fn firma_valida(ruta: &Path, extension: &str) -> Result<bool, String> {
    let mut archivo =
        File::open(ruta).map_err(|error| format!("No se pudo leer el fondo guardado: {error}"))?;
    let mut cabecera = [0u8; 12];
    let longitud = archivo
        .read(&mut cabecera)
        .map_err(|error| format!("No se pudo validar el formato del fondo: {error}"))?;
    Ok(firma_valida_bytes(&cabecera[..longitud], extension))
}

fn firma_valida_bytes(cabecera: &[u8], extension: &str) -> bool {
    match extension {
        "png" => cabecera.starts_with(b"\x89PNG\r\n\x1a\n"),
        "jpg" | "jpeg" => cabecera.starts_with(&[0xff, 0xd8, 0xff]),
        "gif" => cabecera.starts_with(b"GIF87a") || cabecera.starts_with(b"GIF89a"),
        "bmp" => cabecera.starts_with(b"BM"),
        "webp" => cabecera.len() >= 12 && &cabecera[0..4] == b"RIFF" && &cabecera[8..12] == b"WEBP",
        "mp4" => cabecera.len() >= 8 && &cabecera[4..8] == b"ftyp",
        "webm" => cabecera.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]),
        _ => false,
    }
}

fn tipo_por_extension(extension: &str) -> Option<TipoMediaFondo> {
    match extension {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => Some(TipoMediaFondo::Imagen),
        "mp4" | "webm" => Some(TipoMediaFondo::Video),
        _ => None,
    }
}

fn validar_nombre_guardado(nombre: &str, tipo: TipoMediaFondo) -> Result<(), String> {
    let Some((hash, extension)) = nombre.rsplit_once('.') else {
        return Err("El nombre del fondo local no es válido.".into());
    };
    if hash.len() != 64
        || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        || !matches!(tipo_por_extension(extension), Some(detectado) if detectado == tipo)
        || Path::new(nombre).file_name().and_then(|name| name.to_str()) != Some(nombre)
    {
        return Err("El nombre del fondo local no es válido.".into());
    }
    Ok(())
}

fn hash_archivo(ruta: &Path) -> std::io::Result<String> {
    let mut archivo = File::open(ruta)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let cantidad = archivo.read(&mut buffer)?;
        if cantidad == 0 {
            break;
        }
        hasher.update(&buffer[..cantidad]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_directory(name: &str) -> std::path::PathBuf {
        let directory = std::env::temp_dir().join(format!(
            "navegador-wallpaper-{}-{}-{name}",
            std::process::id(),
            NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&directory).unwrap();
        directory
    }

    #[test]
    fn ofrece_diez_presets_unicos() {
        let ids: Vec<_> = FONDOS_INICIO.iter().map(|fondo| fondo.id()).collect();
        assert_eq!(ids.len(), 10);
        assert_eq!(
            ids.iter().collect::<std::collections::HashSet<_>>().len(),
            10
        );
        for fondo in FONDOS_INICIO {
            assert_eq!(FondoInicio::desde_id(fondo.id()), Some(fondo));
        }
    }

    #[test]
    fn solo_acepta_imagenes_directas_https_de_wallhaven() {
        let valid = "https://w.wallhaven.cc/full/ab/wallhaven-ab12cd.jpg";
        assert_eq!(validar_url_wallhaven(valid).unwrap(), valid);
        for invalid in [
            "http://w.wallhaven.cc/full/ab/wallhaven-ab12cd.jpg",
            "https://wallhaven.cc/w/123",
            "https://w.wallhaven.cc/full/ab/wallhaven-ab12cd.svg",
            "https://w.wallhaven.cc:443/full/ab/wallhaven-ab12cd.jpg",
            "https://user@w.wallhaven.cc/full/ab/wallhaven-ab12cd.jpg",
            "https://w.wallhaven.cc/full/ab/wallhaven-ab12cd.jpg?redirect=x",
            "https://w.wallhaven.cc/full/ab/page.html",
        ] {
            assert!(validar_url_wallhaven(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn copia_y_recupera_un_fondo_local_con_hash_y_mime_validos() {
        let test_root = temporary_directory("import-test");
        let origen = test_root.join("fondo.png");
        let destino = test_root.join("fondos");
        fs::create_dir_all(&test_root).unwrap();
        fs::write(&origen, b"\x89PNG\r\n\x1a\nwallpaper fixture").unwrap();
        let token = "test-capability";
        let importado =
            importar_fondo_local(&origen, &destino, TipoMediaFondo::Imagen, token).unwrap();
        assert!(
            importado
                .fuente()
                .starts_with(&format!("http://wallpaper.localhost/{token}/"))
        );
        assert!(importado.configuracion().starts_with("local-image:"));
        let asset =
            leer_fondo_local(importado.fuente().rsplit('/').next().unwrap(), &destino).unwrap();
        assert_eq!(asset.content_type, "image/png");
        assert_eq!(
            asset.bytes,
            fs::read(&destino.join(importado.fuente().rsplit('/').next().unwrap())).unwrap()
        );
        let recuperado = validar_fondo_personalizado(importado.configuracion(), &destino, token)
            .unwrap()
            .unwrap();
        assert_eq!(recuperado, importado);
        let _ = fs::remove_dir_all(test_root);
    }

    #[test]
    fn rechaza_archivos_falsos_y_rutas_de_fondo_fuera_de_la_carpeta() {
        let test_root = temporary_directory("validation-test");
        let origen = test_root.join("wallpaper.png");
        let destino = test_root.join("fondos");
        fs::create_dir_all(&test_root).unwrap();
        fs::write(&origen, b"<html>not an image</html>").unwrap();
        assert!(importar_fondo_local(&origen, &destino, TipoMediaFondo::Imagen, "token").is_err());
        assert!(
            validar_fondo_personalizado("local-image:../../outside.png", &destino, "token")
                .is_err()
        );
        let _ = fs::remove_dir_all(test_root);
    }

    #[test]
    fn aplica_limites_y_no_confunde_imagenes_con_videos() {
        let test_root = temporary_directory("limits-test");
        let destino = test_root.join("fondos");
        fs::create_dir_all(&test_root).unwrap();
        let imagen = test_root.join("fondo.png");
        fs::write(&imagen, b"\x89PNG\r\n\x1a\nvalid image signature").unwrap();
        assert!(importar_fondo_local(&imagen, &destino, TipoMediaFondo::Video, "token").is_err());

        let video = test_root.join("fondo.mp4");
        fs::write(&video, b"\x00\x00\x00\x18ftypmp42").unwrap();
        assert!(importar_fondo_local(&video, &destino, TipoMediaFondo::Video, "token").is_ok());

        let oversized = test_root.join("oversized.png");
        let mut file = File::create(&oversized).unwrap();
        file.write_all(b"\x89PNG\r\n\x1a\n").unwrap();
        file.set_len(MAX_IMAGE_BYTES + 1).unwrap();
        assert!(
            importar_fondo_local(&oversized, &destino, TipoMediaFondo::Imagen, "token").is_err()
        );
        let _ = fs::remove_dir_all(test_root);
    }
}
