use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Visita {
    pub veces: u32,
    pub ultima: u64,
    pub icono: Option<String>,
    pub consulta: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct Opcion {
    pub valor: String,
    pub titulo: String,
    pub tipo: &'static str,
    pub icono: Option<String>,
    pub descripcion: Option<String>,
    pub marcador: bool,
}

pub fn cargar(path: &Path) -> HashMap<String, Visita> {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn guardar(path: &Path, visitas: &HashMap<String, Visita>) {
    if let Ok(bytes) = serde_json::to_vec(visitas) {
        if let Err(error) = std::fs::write(path, bytes) {
            eprintln!("No se pudo guardar el uso de sugerencias: {error}");
        }
    }
}

pub fn ahora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn consulta_buscador(address: &str, plantilla: &str) -> Option<String> {
    let url = url::Url::parse(address).ok()?;
    let base = url::Url::parse(&plantilla.replace("{searchTerms}", "NAVEGADORQUERY")).ok()?;
    if url.host_str() != base.host_str() || url.path() != base.path() {
        return None;
    }
    let (key, _) = base
        .query_pairs()
        .find(|(_, v)| v.contains("NAVEGADORQUERY"))?;
    url.query_pairs()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v.trim().to_string())
        .filter(|v| !v.is_empty() && v.len() <= 300)
}

fn coincide(texto: &str, q: &str) -> bool {
    texto.to_lowercase().contains(&q.to_lowercase())
}

fn puntaje(v: &Visita, ahora: u64) -> f64 {
    // La frecuencia pierde peso con el paso de los días.
    let dias = ahora.saturating_sub(v.ultima) as f64 / 86400.0;
    f64::from(v.veces.max(1)) / (1.0 + dias / 7.0)
}

pub fn locales(
    q: &str,
    historial: &[(String, String)],
    marcadores: &[(String, String)],
    visitas: &HashMap<String, Visita>,
    iconos: &HashMap<String, String>,
    tiempo: u64,
) -> (Vec<Opcion>, Vec<Opcion>) {
    let q_normalizada = q.to_lowercase();
    let mut urls: Vec<_> = historial
        .iter()
        .filter_map(|entrada| {
            let visita = visitas.get(&entrada.0);
            let coincide = match visita.and_then(|v| v.consulta.as_ref()) {
                Some(consulta) => consulta.to_lowercase().contains(&q_normalizada),
                None => {
                    entrada.0.to_lowercase().contains(&q_normalizada)
                        || entrada.1.to_lowercase().contains(&q_normalizada)
                }
            };
            if !coincide {
                return None;
            }
            let vacia = Visita::default();
            let visita = visita.unwrap_or(&vacia);
            Some((entrada, puntaje(visita, tiempo), visita.ultima))
        })
        .collect();
    urls.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| b.2.cmp(&a.2)));
    let mut busquedas = Vec::new();
    let mut paginas = Vec::new();
    let mut vistas = HashSet::new();
    for ((url, titulo), _, _) in urls {
        if let Some(query) = visitas.get(url).and_then(|v| v.consulta.as_ref())
            && coincide(query, q)
            && !query.eq_ignore_ascii_case(q)
            && vistas.insert(query.to_lowercase())
            && busquedas.len() < 3
        {
            busquedas.push(Opcion {
                valor: query.clone(),
                titulo: query.clone(),
                tipo: "historial_busqueda",
                icono: None,
                descripcion: None,
                marcador: false,
            });
        }
        if visitas.get(url).and_then(|v| v.consulta.as_ref()).is_none()
            && (coincide(url, q) || coincide(titulo, q))
            && paginas.len() < 3
            && !paginas.iter().any(|p: &Opcion| p.valor == *url)
        {
            paginas.push(pagina(url, titulo, marcadores, visitas, iconos));
        }
    }
    for (url, titulo) in marcadores {
        if paginas.len() == 3 {
            break;
        }
        if (coincide(url, q) || coincide(titulo, q)) && !paginas.iter().any(|p| p.valor == *url) {
            paginas.push(pagina(url, titulo, marcadores, visitas, iconos));
        }
    }
    (busquedas, paginas)
}

fn pagina(
    url: &str,
    titulo: &str,
    marcadores: &[(String, String)],
    visitas: &HashMap<String, Visita>,
    iconos: &HashMap<String, String>,
) -> Opcion {
    Opcion {
        valor: url.into(),
        titulo: if titulo.is_empty() {
            url.into()
        } else {
            titulo.into()
        },
        tipo: "pagina",
        icono: iconos
            .get(url)
            .cloned()
            .or_else(|| visitas.get(url).and_then(|v| v.icono.clone())),
        descripcion: None,
        marcador: marcadores.iter().any(|(u, _)| u == url),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reconoce_busquedas_del_motor() {
        assert_eq!(
            consulta_buscador(
                "https://www.google.com/search?q=hola+dos",
                "https://www.google.com/search?q={searchTerms}"
            ),
            Some("hola dos".into())
        );
        assert!(
            consulta_buscador(
                "https://example.com/search?q=hola",
                "https://www.google.com/search?q={searchTerms}"
            )
            .is_none()
        );
    }
    #[test]
    fn limita_y_ordena_paginas_y_busquedas() {
        let h: Vec<(String, String)> = vec![
            ("https://a.test".into(), "Hola A".into()),
            ("https://b.test".into(), "Hola B".into()),
            ("https://c.test".into(), "Hola C".into()),
        ];
        let mut v = HashMap::new();
        v.insert(
            h[0].0.clone(),
            Visita {
                veces: 1,
                ultima: 100,
                ..Default::default()
            },
        );
        v.insert(
            h[1].0.clone(),
            Visita {
                veces: 8,
                ultima: 100,
                ..Default::default()
            },
        );
        v.insert(
            h[2].0.clone(),
            Visita {
                veces: 2,
                ultima: 100,
                consulta: Some("hola mundo".into()),
                ..Default::default()
            },
        );
        let (b, p) = locales("hola", &h, &[], &v, &HashMap::new(), 100);
        assert_eq!(b[0].valor, "hola mundo");
        assert_eq!(p[0].valor, "https://b.test");
    }
}
