use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Window, WindowBuilder},
};
use wry::{
    dpi::{PhysicalPosition, PhysicalSize},
    Rect, WebViewBuilder,
};

const BARRA: &str = r#"<!doctype html>
<body style="margin:0;padding:8px;background:#222">
<input id="url" autofocus spellcheck="false" placeholder="Escribe una dirección y presiona Enter"
 style="box-sizing:border-box;width:100%;height:32px;padding:0 10px">
<script>
document.getElementById('url').addEventListener('keydown', e => {
  if (e.key === 'Enter') window.ipc.postMessage(e.target.value);
});
</script>
</body>"#;

const ALTO_BARRA: f64 = 48.0;

enum Evento {
    Navegar(String),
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

fn completar(texto: &str) -> Option<String> {
    let texto = texto.trim();
    if texto.is_empty() {
        None
    } else if texto.contains("://") {
        Some(texto.to_string())
    } else {
        Some(format!("https://{texto}"))
    }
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
            if let Some(url) = completar(mensaje.body()) {
                let _ = proxy.send_event(Evento::Navegar(url));
            }
        })
        .build_as_child(&window)?;

    let pagina = WebViewBuilder::new()
        .with_url("https://example.com")
        .with_bounds(area_pagina)
        .build_as_child(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(Evento::Navegar(url)) => {
                if let Err(e) = pagina.load_url(&url) {
                    eprintln!("No se pudo cargar {url}: {e}");
                }
            }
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
