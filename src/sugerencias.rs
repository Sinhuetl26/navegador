use std::sync::OnceLock;
use std::time::Duration;

fn cliente() -> Option<&'static reqwest::blocking::Client> {
    static CLIENTE: OnceLock<Option<reqwest::blocking::Client>> = OnceLock::new();
    CLIENTE
        .get_or_init(|| {
            reqwest::blocking::Client::builder()
                .user_agent(concat!("Navegador/", env!("CARGO_PKG_VERSION"), " (desktop browser suggestions)"))
                .timeout(Duration::from_secs(4))
                .build()
                .ok()
        })
        .as_ref()
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Entidad {
    pub titulo: String,
    pub descripcion: String,
    pub imagen: String,
    pub url: String,
}

// Solo se muestra una entidad si Wikipedia y Wikidata aportan todos sus datos.
pub fn entidad(consulta: &str) -> Option<Entidad> {
    if !(3..=80).contains(&consulta.chars().count()) || consulta.contains(['/', '@', '.']) {
        return None;
    }
    let cliente = cliente()?;
    let data: serde_json::Value = cliente
        .get("https://es.wikipedia.org/w/api.php")
        .query(&[
            ("action", "query"),
            ("format", "json"),
            ("generator", "search"),
            ("gsrsearch", consulta),
            ("gsrlimit", "1"),
            ("prop", "pageimages|pageprops|info"),
            ("piprop", "thumbnail"),
            ("pithumbsize", "96"),
            ("inprop", "url"),
        ])
        .send()
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .ok()?;
    let pagina = data
        .get("query")?
        .get("pages")?
        .as_object()?
        .values()
        .next()?;
    let titulo = pagina.get("title")?.as_str()?;
    if !titulo.eq_ignore_ascii_case(consulta.trim()) {
        return None;
    }
    let imagen = pagina.get("thumbnail")?.get("source")?.as_str()?;
    let url = pagina.get("fullurl")?.as_str()?;
    let id = pagina.get("pageprops")?.get("wikibase_item")?.as_str()?;
    let datos: serde_json::Value = cliente
        .get("https://www.wikidata.org/w/api.php")
        .query(&[
            ("action", "wbgetentities"),
            ("format", "json"),
            ("ids", id),
            ("props", "descriptions"),
            ("languages", "es"),
        ])
        .send()
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .ok()?;
    let descripcion = datos
        .get("entities")?
        .get(id)?
        .get("descriptions")?
        .get("es")?
        .get("value")?
        .as_str()?;
    if descripcion.is_empty()
        || !imagen.starts_with("https://")
        || !url.starts_with("https://es.wikipedia.org/")
    {
        return None;
    }
    Some(Entidad {
        titulo: titulo.into(),
        descripcion: descripcion.into(),
        imagen: imagen.into(),
        url: url.into(),
    })
}

// Los proveedores personalizados conservan las sugerencias locales.
pub fn consultar(motor: &str, consulta: &str) -> Vec<String> {
    if consulta.chars().count() < 2
        || consulta.len() > 160
        || consulta.contains("://")
        || consulta.contains('@')
        || (!consulta.contains(char::is_whitespace) && consulta.contains('.'))
    {
        return Vec::new();
    }
    let endpoint = match motor {
        "google" => "https://suggestqueries.google.com/complete/search",
        "duckduckgo" => "https://duckduckgo.com/ac/",
        _ => return Vec::new(),
    };
    let Some(cliente) = cliente() else {
        return Vec::new();
    };
    let peticion = cliente.get(endpoint).query(&[("q", consulta)]);
    let peticion = if motor == "google" {
        peticion.query(&[("client", "firefox")])
    } else {
        peticion.query(&[("type", "list")])
    };
    let Ok(respuesta) = peticion
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.json::<serde_json::Value>())
    else {
        return Vec::new();
    };
    extraer(motor, &respuesta)
}

fn extraer(motor: &str, respuesta: &serde_json::Value) -> Vec<String> {
    let lista = if motor == "google" || respuesta.get(1).is_some_and(|v| v.is_array()) {
        respuesta.get(1)
    } else {
        Some(respuesta)
    };
    lista
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|v| {
            v.as_str()
                .or_else(|| v.get("phrase").and_then(|p| p.as_str()))
        })
        .filter(|s| !s.is_empty() && s.len() <= 200 && !s.chars().any(char::is_control))
        .take(8)
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interpreta_respuestas_de_proveedores() {
        assert_eq!(
            extraer("google", &serde_json::json!(["ru", ["rust", "rust libro"]])),
            ["rust", "rust libro"]
        );
        assert_eq!(
            extraer("duckduckgo", &serde_json::json!([{"phrase":"rust"}])),
            ["rust"]
        );
        assert_eq!(
            extraer("duckduckgo", &serde_json::json!(["ru", ["rust"]])),
            ["rust"]
        );
        assert!(extraer("google", &serde_json::json!({})).is_empty());
    }
}
