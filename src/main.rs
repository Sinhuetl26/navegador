use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Window, WindowBuilder},
};
use wry::{
    dpi::{PhysicalPosition, PhysicalSize},
    PageLoadEvent, Rect, WebViewBuilder, WebViewExtWindows,
};

const BARRA: &str = r#"<!doctype html>
<meta charset="utf-8">
<body style="margin:0;padding:8px;background:#222;display:flex;gap:6px">
<style>button{width:34px;height:32px;cursor:pointer}</style>
<button onclick="enviar('atras')" title="Atrás">←</button>
<button onclick="enviar('adelante')" title="Adelante">→</button>
<button id="recargar" title="Recargar">⟳</button>
<input id="url" spellcheck="false" placeholder="Busca o escribe una dirección"
 style="flex:1;min-width:0;height:32px;box-sizing:border-box;padding:0 10px">
<script>
const url = document.getElementById('url');
const boton = document.getElementById('recargar');
let cargando = false;
function enviar(m) { window.ipc.postMessage(m); }
function estado(c) {
  cargando = c;
  boton.textContent = c ? '✕' : '⟳';
  boton.title = c ? 'Detener' : 'Recargar';
}
function ponerUrl(u) { if (document.activeElement !== url) url.value = u; }
function enfocar() { url.focus(); url.select(); }
boton.onclick = () => enviar(cargando ? 'detener' : 'recargar');
url.addEventListener('keydown', e => {
  if (e.key === 'Enter') { enviar('ir:' + url.value); url.blur(); }
});
addEventListener('keydown', e => {
  if (e.ctrlKey && e.key.toLowerCase() === 'l') { e.preventDefault(); enfocar(); }
});
</script>
</body>"#;

// Se inyecta en las páginas para que Ctrl+L funcione también desde ellas.
const ATAJOS: &str = r#"
addEventListener('keydown', e => {
  if (e.isTrusted && e.ctrlKey && e.key.toLowerCase() === 'l') {
    e.preventDefault();
    window.ipc.postMessage('enfocar');
  }
}, true);
"#;

const ALTO_BARRA: f64 = 48.0;

enum Evento {
    Navegar(String),
    Atras,
    Adelante,
    Recargar,
    Detener,
    EnfocarBarra,
    Carga(bool, String),
    Titulo(String),
}

fn areas(window: &Window) -> (Rect, Rect) {
    let total = window.inner_size();
    let alto = (ALTO_BARRA * window.scale_factor()).round() as u32;
    let barra = Rect {
        position: PhysicalPosition::new(0, 0).into(),
        size: PhysicalSize::new(total.width, alto).into(),
    };
    let pagina = Rect {
        position: PhysicalPosition::new(0, alto as i32).into(),
        size: PhysicalSize::new(total.width, total.height.saturating_sub(alto)).into(),
    };
    (barra, pagina)
}

// Dirección si parece una; si no, búsqueda en DuckDuckGo.
fn completar(texto: &str) -> Option<String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return None;
    }
    if texto.contains("://") {
        return Some(texto.to_string());
    }
    let es_direccion =
        !texto.contains(' ') && (texto.contains('.') || texto.starts_with("localhost"));
    if es_direccion {
        Some(format!("https://{texto}"))
    } else {
        Some(format!("https://duckduckgo.com/?q={}", codificar(texto)))
    }
}

fn codificar(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

// Convierte un texto en una cadena segura de JavaScript.
fn cadena_js(texto: &str) -> String {
    let mut salida = String::from("\"");
    for c in texto.chars() {
        match c {
            '"' => salida.push_str("\\\""),
            '\\' => salida.push_str("\\\\"),
            c if c.is_control() || c == '\u{2028}' || c == '\u{2029}' => {
                salida.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => salida.push(c),
        }
    }
    salida.push('"');
    salida
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<Evento>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Navegador")
        .with_inner_size(LogicalSize::new(1000.0, 700.0))
        .build(&event_loop)?;

    let (area_barra, area_pagina) = areas(&window);

    let proxy = event_loop.create_proxy();
    let barra = WebViewBuilder::new()
        .with_html(BARRA)
        .with_bounds(area_barra)
        .with_ipc_handler(move |mensaje| {
            let evento = match mensaje.body().as_str() {
                "atras" => Some(Evento::Atras),
                "adelante" => Some(Evento::Adelante),
                "recargar" => Some(Evento::Recargar),
                "detener" => Some(Evento::Detener),
                otro => otro.strip_prefix("ir:").and_then(completar).map(Evento::Navegar),
            };
            if let Some(evento) = evento {
                let _ = proxy.send_event(evento);
            }
        })
        .build_as_child(&window)?;

    let proxy_ipc = event_loop.create_proxy();
    let proxy_carga = event_loop.create_proxy();
    let proxy_titulo = event_loop.create_proxy();
    let pagina = WebViewBuilder::new()
        .with_url("https://example.com")
        .with_bounds(area_pagina)
        .with_hotkeys_zoom(true)
        .with_initialization_script(ATAJOS)
        // Las páginas web no son de confianza: solo se acepta este mensaje.
        .with_ipc_handler(move |mensaje| {
            if mensaje.body().as_str() == "enfocar" {
                let _ = proxy_ipc.send_event(Evento::EnfocarBarra);
            }
        })
        .with_on_page_load_handler(move |fase, url| {
            let cargando = matches!(fase, PageLoadEvent::Started);
            let _ = proxy_carga.send_event(Evento::Carga(cargando, url));
        })
        .with_document_title_changed_handler(move |titulo| {
            let _ = proxy_titulo.send_event(Evento::Titulo(titulo));
        })
        .build_as_child(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(evento) => match evento {
                Evento::Navegar(url) => {
                    if let Err(e) = pagina.load_url(&url) {
                        eprintln!("No se pudo cargar {url}: {e}");
                    }
                    let _ = pagina.focus();
                }
                // SAFETY: llamadas a WebView2 desde el hilo que creó el WebView.
                Evento::Atras => {
                    let _ = unsafe { pagina.webview().GoBack() };
                }
                Evento::Adelante => {
                    let _ = unsafe { pagina.webview().GoForward() };
                }
                Evento::Detener => {
                    let _ = unsafe { pagina.webview().Stop() };
                    let _ = barra.evaluate_script("estado(false)");
                }
                Evento::Recargar => {
                    let _ = pagina.reload();
                }
                Evento::EnfocarBarra => {
                    let _ = barra.focus();
                    let _ = barra.evaluate_script("enfocar()");
                }
                Evento::Carga(cargando, url) => {
                    let _ = barra.evaluate_script(&format!(
                        "estado({cargando}); ponerUrl({})",
                        cadena_js(&url)
                    ));
                }
                Evento::Titulo(titulo) => {
                    window.set_title(&format!("{titulo} - Navegador"));
                }
            },
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let (area_barra, area_pagina) = areas(&window);
                let _ = barra.set_bounds(area_barra);
                let _ = pagina.set_bounds(area_pagina);
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
