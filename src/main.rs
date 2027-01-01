mod updater;

use adblock::{lists::{FilterSet, ParseOptions}, request::Request, Engine};
use std::{fs, path::PathBuf, rc::Rc};
use webview2_com::{
    take_pwstr, Microsoft::Web::WebView2::Win32::*, TrySuspendCompletedHandler,
    WebResourceRequestedEventHandler,
};
use windows::core::{w, Interface, PWSTR};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon, Window, WindowBuilder},
};
use wry::{
    dpi::{PhysicalPosition, PhysicalSize},
    MemoryUsageLevel, NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder,
    WebViewBuilderExtWindows, WebViewExtWindows,
};

const BARRA: &str = r#"<!doctype html><meta charset="utf-8">
<style>
*{box-sizing:border-box;margin:0;font:13px 'Segoe UI',sans-serif;color:#e8eaed}
body{background:#1b1d23;overflow:hidden;user-select:none}
#tabs{display:flex;gap:4px;padding:6px 8px 0;height:38px}
.t{display:flex;align-items:center;flex:0 1 200px;min-width:0;padding:0 4px 0 12px;border-radius:10px 10px 0 0}
.t.a{background:#2b2e36}
.t.arr{opacity:.5}
.t span{flex:1;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
button{border:0;background:none;border-radius:8px;min-width:30px;height:30px;cursor:pointer}
button:hover{background:#3a3e48}
#nav{display:flex;gap:4px;padding:6px 8px;background:#2b2e36;height:46px}
#url{flex:1;min-width:0;height:32px;padding:0 16px;border:1px solid transparent;border-radius:16px;background:#1b1d23;outline:0}
#url:focus{border-color:#7aa2f7}
</style>
<div id="tabs"></div>
<div id="nav">
<button data-m="atras" title="Atrás">←</button><button data-m="adelante" title="Adelante">→</button>
<button id="rec">⟳</button>
<input id="url" list="sug" spellcheck="false" placeholder="Busca o escribe una dirección"><datalist id="sug"></datalist>
<button data-m="marcar" id="star" title="Marcador">☆</button>
<button data-m="actualizar" id="actualizar" title="Buscar actualizaciones">⇧</button>
<button id="borrar" title="Borrar historial, caché y cookies">🗑</button>
</div>
<script>
const $=id=>document.getElementById(id), url=$('url'), send=m=>window.ipc.postMessage(m);
let cargando=false, seguro=0, arrastre=null, pendiente=null, evitarClickHasta=0;
function boton(txt,m){const b=document.createElement('button');b.textContent=txt;b.onclick=e=>{e.stopPropagation();send(m)};return b}
function pintar(tabs,activa,dir,marcado,carga){
 if(arrastre){pendiente=[tabs,activa,dir,marcado,carga];return}
 $('tabs').replaceChildren(...tabs.map(([id,t])=>{const d=document.createElement('div');d.className='t'+(id===activa?' a':'');d.dataset.id=id;
  const s=document.createElement('span');s.textContent=t;d.append(s,boton('×','cerrar:'+id));
  d.onclick=()=>{if(Date.now()<evitarClickHasta)return;send('ver:'+id)};
  d.onpointerdown=e=>{if(e.button!==0||e.target.closest('button'))return;arrastre={id,d,iniX:e.clientX,movido:false}};
  return d}),boton('+','nueva'));
 if(document.activeElement!==url)url.value=dir;
 $('star').textContent=marcado?'★':'☆';cargando=carga;$('rec').textContent=carga?'✕':'⟳';pendiente=null;
}
addEventListener('pointermove',e=>{
 if(!arrastre)return;
 const d=arrastre.d;
 if(!arrastre.movido){
  if(Math.abs(e.clientX-arrastre.iniX)<5)return;
  arrastre.movido=true;d.classList.add('arr');
 }
 const otros=[...$('tabs').querySelectorAll('.t:not(.arr)')];
 const siguiente=otros.find(x=>{const r=x.getBoundingClientRect();return e.clientX<r.left+r.width/2});
 const cont=$('tabs'),mas=cont.lastElementChild;
 cont.insertBefore(d,siguiente||mas);
});
function soltar(e,cancelado){
 if(!arrastre)return;
 const {d,movido}=arrastre;arrastre=null;d.classList.remove('arr');
 try{d.releasePointerCapture(e.pointerId)}catch(_){}
 if(cancelado||!movido){
  if(cancelado&&pendiente){const p=pendiente;pendiente=null;pintar(...p)}
  return;
 }
 pendiente=null;evitarClickHasta=Date.now()+200;
 send('mover:'+d.dataset.id+':'+[...$('tabs').querySelectorAll('.t')].indexOf(d));
}
addEventListener('pointerup',e=>soltar(e,false));
addEventListener('pointercancel',e=>soltar(e,true));
function sugerir(l){$('sug').replaceChildren(...l.map(([u,t])=>new Option(t,u)))}
function actualizacionDisponible(v){$('actualizar').disabled=false;$('actualizar').textContent='⇧';if(confirm('Hay una versión '+v+'. ¿Iniciar su instalación ahora?'))send('instalar')}
function actualizacionNoDisponible(){$('actualizar').disabled=false;$('actualizar').textContent='⇧';alert('Ya tienes la versión más reciente.')}
function errorActualizacion(m){$('actualizar').disabled=false;$('actualizar').textContent='⇧';alert('No se pudo comprobar o preparar la actualización: '+m)}
function buscandoActualizaciones(){$('actualizar').disabled=true;$('actualizar').textContent='…'}
function enfocar(){url.focus();url.select()}
document.querySelectorAll('[data-m]').forEach(b=>b.onclick=()=>send(b.dataset.m));
$('rec').onclick=()=>send(cargando?'detener':'recargar');
$('borrar').onclick=()=>{if(Date.now()-seguro<3000){send('borrar');$('borrar').textContent='✓'}else{seguro=Date.now();$('borrar').textContent='¿?'}setTimeout(()=>$('borrar').textContent='🗑',3000)};
url.onkeydown=e=>{if(e.key==='Enter'){send('ir:'+url.value);url.blur()}};
addEventListener('keydown',e=>{const k=e.key.toLowerCase();if(e.ctrlKey&&'ltw'.includes(k)){e.preventDefault();if(k==='l')enfocar();else send(k==='w'?'k:w':e.shiftKey?'k:T':'k:t')}});
send('lista');
</script>"#;

const ATAJOS: &str = r#"addEventListener('keydown',e=>{const k=e.key.toLowerCase();
if(e.isTrusted&&e.ctrlKey&&'ltw'.includes(k)){e.preventDefault();window.ipc.postMessage('k:'+(k==='t'&&e.shiftKey?'T':k))}},true);"#;

const ALTO_BARRA: f64 = 84.0;
const INICIO: &str = "https://duckduckgo.com";

enum Evento {
    Barra(String),
    Atajo(usize, String),
    Carga(usize, bool, String),
    Titulo(usize, String),
    Nueva(String),
    Actualizacion(Result<Option<updater::PendingUpdate>, String>),
}

struct Pestana {
    id: usize,
    vista: Option<WebView>,
    url: String,
    titulo: String,
    cargando: bool,
    visible: bool,
    fallo: bool,
}

// Pide a WebView2 que reduzca memoria y suspenda la vista (debe estar oculta).
fn suspender(vista: &WebView) {
    let _ = vista.set_memory_usage_level(MemoryUsageLevel::Low);
    if let Ok(w3) = vista.webview().cast::<ICoreWebView2_3>() {
        let manejador = TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
        // SAFETY: mismo hilo que creó el WebView.
        let _ = unsafe { w3.TrySuspend(&manejador) };
    }
}

// Muestra u oculta una vista. Al ocultarla baja su consumo y la suspende si WebView2 lo permite;
// al mostrarla la reanuda antes de hacerla visible.
fn visibilidad(vista: &WebView, visible: bool, estado: &mut bool) {
    if *estado == visible {
        return;
    }
    *estado = visible;
    if visible {
        if let Ok(w3) = vista.webview().cast::<ICoreWebView2_3>() {
            // SAFETY: mismo hilo que creó el WebView.
            let _ = unsafe { w3.Resume() };
        }
        let _ = vista.set_visible(true);
        let _ = vista.set_memory_usage_level(MemoryUsageLevel::Normal);
    } else {
        let _ = vista.set_visible(false);
        suspender(vista);
    }
}

fn reordenar(pestanas: &mut Vec<Pestana>, activa: &mut usize, id: usize, pos: usize) {
    let Some(desde) = pestanas.iter().position(|p| p.id == id) else {
        return;
    };
    let activa_id = pestanas[*activa].id;
    let pestana = pestanas.remove(desde);
    pestanas.insert(pos.min(pestanas.len()), pestana);
    if let Some(i) = pestanas.iter().position(|p| p.id == activa_id) {
        *activa = i;
    }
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

// Lee las listas .txt de %APPDATA%\Navegador\filtros. Si no hay ninguna, usa las listas base incluidas.
fn cargar_filtros() -> Engine {
    let mut reglas = FilterSet::new(false);
    let dir = carpeta().join("filtros");
    let _ = fs::create_dir_all(&dir);
    let mut listas = 0;
    for archivo in fs::read_dir(dir).into_iter().flatten().flatten() {
        let ruta = archivo.path();
        if ruta.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("txt")) != Some(true) {
            continue;
        }
        if let Ok(texto) = fs::read_to_string(ruta) {
            reglas.add_filter_list(texto, ParseOptions::default());
            listas += 1;
        }
    }
    if listas == 0 {
        reglas.add_filter_list(include_str!("../filtros/easylist.txt").to_string(), ParseOptions::default());
        reglas.add_filter_list(include_str!("../filtros/easyprivacy.txt").to_string(), ParseOptions::default());
        listas = 2;
        println!("Bloqueador: usando listas base incluidas ({listas})");
    } else {
        println!("Bloqueador: {listas} listas cargadas");
    }
    Engine::new_with_filter_set(reglas)
}

fn bloquear(vista: &WebView, motor: Rc<Engine>) -> windows::core::Result<()> {
    let web = vista.webview();
    let entorno = vista.environment();
    let manejador = WebResourceRequestedEventHandler::create(Box::new(move |origen, args| {
        let (Some(origen), Some(args)) = (origen, args) else { return Ok(()) };
        // SAFETY: WebView2 entrega punteros válidos durante el evento.
        unsafe {
            let (mut url, mut fuente) = (PWSTR::null(), PWSTR::null());
            let mut metodo = PWSTR::null();
            let peticion = args.Request()?;
            peticion.Uri(&mut url)?;
            peticion.Method(&mut metodo)?;
            let metodo = take_pwstr(metodo).to_lowercase();
            origen.Source(&mut fuente)?;
            let (url, fuente) = (take_pwstr(url), take_pwstr(fuente));
            // Solo tiene sentido analizar peticiones web; data:, blob:, etc. no se bloquean.
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                return Ok(());
            }
            let mut contexto = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
            args.ResourceContext(&mut contexto)?;
            let tipo = match contexto {
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => "document",
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST
                | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => "xmlhttprequest",
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
                _ => "other",
            };
            if let Ok(pedido) = Request::new(&url, &fuente, tipo, &metodo) {
                if motor.check_network_request(&pedido).should_block() {
                    let vacia = entorno.CreateWebResourceResponse(None, 403, w!("Blocked"), w!(""))?;
                    args.SetResponse(&vacia)?;
                }
            }
        }
        Ok(())
    }));
    let mut token = 0;
    // SAFETY: mismo hilo que creó el WebView.
    unsafe {
        web.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        web.add_WebResourceRequested(&manejador, &mut token)
    }
}

fn crear_vista(
    window: &Window,
    proxy: &EventLoopProxy<Evento>,
    motor: &Rc<Engine>,
    entorno: &ICoreWebView2Environment,
    id: usize,
    url: &str,
) -> wry::Result<WebView> {
    let (p1, p2, p3, p4) = (proxy.clone(), proxy.clone(), proxy.clone(), proxy.clone());
    let vista = WebViewBuilder::new()
        // Reutiliza el entorno de la barra: un solo proceso navegador, caché y cookies compartidos.
        .with_environment(entorno.clone())
        .with_bounds(areas(window).1)
        .with_hotkeys_zoom(true)
        .with_initialization_script(ATAJOS)
        // Filtra los anuncios de YouTube en la propia pagina, tambien dentro de iframes.
        .with_initialization_script_for_main_only(include_str!("youtube.js"), false)
        // Las páginas no son de confianza: solo se aceptan atajos.
        .with_ipc_handler(move |m| {
            if let Some(k) = m.body().strip_prefix("k:") {
                let _ = p1.send_event(Evento::Atajo(id, k.to_string()));
            }
        })
        .with_on_page_load_handler(move |fase, u| {
            let _ = p2.send_event(Evento::Carga(id, matches!(fase, PageLoadEvent::Started), u));
        })
        .with_document_title_changed_handler(move |t| {
            let _ = p3.send_event(Evento::Titulo(id, t));
        })
        .with_new_window_req_handler(move |u, _| {
            let _ = p4.send_event(Evento::Nueva(u));
            NewWindowResponse::Deny
        })
        .build_as_child(window)?;
    // Primero el bloqueador y después la carga, para filtrar desde el inicio.
    if let Err(e) = bloquear(&vista, motor.clone()) {
        eprintln!("No se pudo activar el bloqueador: {e}");
    }
    vista.load_url(url)?;
    Ok(vista)
}

// Crea el WebView de una pestaña solo cuando se necesita (al restaurar, las inactivas esperan).
fn asegurar_vista(
    pestanas: &mut [Pestana],
    i: usize,
    window: &Window,
    proxy: &EventLoopProxy<Evento>,
    motor: &Rc<Engine>,
    entorno: &ICoreWebView2Environment,
) {
    if pestanas[i].vista.is_some() || pestanas[i].fallo {
        return;
    }
    let id = pestanas[i].id;
    let url = pestanas[i].url.clone();
    match crear_vista(window, proxy, motor, entorno, id, &url) {
        Ok(vista) => {
            let t = &mut pestanas[i];
            t.vista = Some(vista);
            t.visible = true;
            t.cargando = false;
        }
        Err(e) => {
            pestanas[i].fallo = true;
            eprintln!("No se pudo abrir la pestaña: {e}");
        }
    }
}

fn carpeta() -> PathBuf {
    let dir = PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".into())).join("Navegador");
    let _ = fs::create_dir_all(&dir);
    dir
}

// Cada línea del archivo: url, tabulador, título.
fn leer(nombre: &str) -> Vec<(String, String)> {
    let texto = fs::read_to_string(carpeta().join(nombre)).unwrap_or_default();
    texto.lines().filter_map(|l| l.split_once('\t')).map(|(u, t)| (u.into(), t.into())).collect()
}

fn guardar(nombre: &str, datos: &[(String, String)]) {
    let texto: String = datos.iter().map(|(u, t)| format!("{u}\t{}\n", t.replace(['\n', '\r', '\t'], " "))).collect();
    if let Err(e) = fs::write(carpeta().join(nombre), texto) {
        eprintln!("No se pudo guardar {nombre}: {e}");
    }
}

fn pares(datos: &[(String, String)]) -> String {
    let l: Vec<String> = datos.iter().map(|(u, t)| format!("[{},{}]", cadena_js(u), cadena_js(t))).collect();
    format!("[{}]", l.join(","))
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

fn icono_ventana() -> Result<Icon, Box<dyn std::error::Error>> {
    const LADO: u32 = 32;
    let mut rgba = Vec::with_capacity((LADO * LADO * 4) as usize);
    for y in 0..LADO {
        for x in 0..LADO {
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let radio = (dx * dx + dy * dy).sqrt();
            let dentro = radio <= 14.0;
            let linea = dentro
                && (dx.abs() < 1.0
                    || (dy.abs() < 1.0 && radio < 13.0)
                    || ((dx.abs() - 6.0).abs() < 1.0 && radio < 12.0));
            let color = if !dentro {
                [0, 0, 0, 0]
            } else if linea {
                [245, 248, 255, 255]
            } else {
                [201, 126, 42, 255]
            };
            rgba.extend_from_slice(&color);
        }
    }
    Ok(Icon::from_rgba(rgba, LADO, LADO)?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<Evento>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Navegador")
        .with_window_icon(Some(icono_ventana()?))
        .with_inner_size(LogicalSize::new(1100.0, 750.0))
        .build(&event_loop)?;
    let proxy = event_loop.create_proxy();
    let p = proxy.clone();
    // WebView2's default data directory is not writable when installed in Program Files.
    let webview_data_dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "LOCALAPPDATA no está definida como una ruta absoluta",
            )
        })?
        .join("Navegador")
        .join("WebView2");
    fs::create_dir_all(&webview_data_dir)?;
    let mut web_context = WebContext::new(Some(webview_data_dir));
    let barra = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_html(BARRA)
        .with_bounds(areas(&window).0)
        .with_ipc_handler(move |m| {
            let _ = p.send_event(Evento::Barra(m.body().clone()));
        })
        .build_as_child(&window)?;

    let entorno = barra.environment();
    let motor = Rc::new(cargar_filtros());
    let mut historial = leer("historial.txt");
    let mut marcadores = leer("marcadores.txt");
    let mut sesion = leer("sesion.txt");
    if sesion.is_empty() {
        sesion.push((INICIO.into(), "Nueva pestaña".into()));
    }
    // Las pestañas restauradas se crean sin WebView; solo la activa se carga al arrancar.
    let mut pestanas: Vec<Pestana> = sesion
        .into_iter()
        .enumerate()
        .map(|(id, (url, titulo))| Pestana {
            id,
            vista: None,
            url,
            titulo: if titulo.trim().is_empty() { "Nueva pestaña".into() } else { titulo },
            cargando: false,
            visible: false,
            fallo: false,
        })
        .collect();
    let mut siguiente = pestanas.len();
    let mut activa = 0; // posición en la lista
    let mut cerradas: Vec<String> = Vec::new();
    let mut barra_visible = true;
    let mut minimizada = window.is_minimized();
    let mut actualizacion_pendiente = None;
    asegurar_vista(&mut pestanas, activa, &window, &proxy, &motor, &entorno);
    for (i, t) in pestanas.iter_mut().enumerate() {
        if let Some(v) = &t.vista {
            visibilidad(v, i == activa && !minimizada, &mut t.visible);
        }
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let mut abrir: Option<String> = None;
        let mut cerrar: Option<usize> = None;
        let mut sugerencias = false;
        let mut refrescar = false;
        let mut guardar_sesion = false;
        let mut iniciar_actualizacion = false;
        match event {
            Event::UserEvent(Evento::Nueva(u)) => {
                abrir = Some(u);
                refrescar = true;
            }
            Event::UserEvent(Evento::Actualizacion(resultado)) => {
                match resultado {
                    Ok(Some(update)) => {
                        let version = update.version.clone();
                        actualizacion_pendiente = Some(update);
                        let _ = barra.evaluate_script(&format!(
                            "actualizacionDisponible({})",
                            cadena_js(&version)
                        ));
                    }
                    Ok(None) => {
                        actualizacion_pendiente = None;
                        let _ = barra.evaluate_script("actualizacionNoDisponible()");
                    }
                    Err(error) => {
                        actualizacion_pendiente = None;
                        let _ = barra.evaluate_script(&format!(
                            "errorActualizacion({})",
                            cadena_js(&error)
                        ));
                    }
                }
                return;
            }
            Event::UserEvent(Evento::Carga(id, cargando, u)) => {
                if let Some(t) = pestanas.iter_mut().find(|t| t.id == id) {
                    t.cargando = cargando;
                    if t.url != u {
                        t.url = u.clone();
                        guardar_sesion = true;
                    }
                    refrescar = true;
                    if !cargando && !t.visible {
                        // Si la suspensión falló mientras cargaba, se reintenta al terminar.
                        if let Some(v) = &t.vista {
                            suspender(v);
                        }
                    }
                    if !cargando && u.starts_with("http") {
                        historial.retain(|h| h.0 != u);
                        historial.insert(0, (u, t.titulo.clone()));
                        historial.truncate(500);
                        guardar("historial.txt", &historial);
                        sugerencias = true;
                    }
                }
            }
            Event::UserEvent(Evento::Titulo(id, titulo)) => {
                if let Some(t) = pestanas.iter_mut().find(|t| t.id == id) {
                    if t.titulo != titulo {
                        t.titulo = titulo;
                        refrescar = true;
                        guardar_sesion = true;
                    }
                }
            }
            Event::UserEvent(Evento::Atajo(id, k)) if pestanas[activa].id == id => {
                refrescar = true;
                match k.as_str() {
                    "t" => abrir = Some(INICIO.into()),
                    "T" => abrir = cerradas.pop(),
                    "w" => cerrar = Some(id),
                    "l" => {
                        let _ = barra.focus();
                        let _ = barra.evaluate_script("enfocar()");
                    }
                    _ => {}
                }
            }
            Event::UserEvent(Evento::Barra(m)) => {
                refrescar = true;
                let t = &pestanas[activa];
                // SAFETY (GoBack, GoForward, Stop): mismo hilo que creó el WebView.
                match m.as_str() {
                    "lista" => sugerencias = true,
                    "nueva" | "k:t" => abrir = Some(INICIO.into()),
                    "k:T" => abrir = cerradas.pop(),
                    "k:w" => cerrar = Some(t.id),
                    "actualizar" => {
                        let _ = barra.evaluate_script("buscandoActualizaciones()");
                        let proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let resultado =
                                updater::download_latest().map_err(|error| error.to_string());
                            let _ = proxy.send_event(Evento::Actualizacion(resultado));
                        });
                    }
                    "instalar" => iniciar_actualizacion = true,
                    "atras" => if let Some(v) = &t.vista { let _ = unsafe { v.webview().GoBack() }; },
                    "adelante" => if let Some(v) = &t.vista { let _ = unsafe { v.webview().GoForward() }; },
                    "detener" => if let Some(v) = &t.vista { let _ = unsafe { v.webview().Stop() }; },
                    "recargar" => if let Some(v) = &t.vista { let _ = v.reload(); },
                    "marcar" => {
                        let antes = marcadores.len();
                        marcadores.retain(|x| x.0 != t.url);
                        if antes == marcadores.len() {
                            marcadores.push((t.url.clone(), t.titulo.clone()));
                        }
                        guardar("marcadores.txt", &marcadores);
                        sugerencias = true;
                    }
                    "borrar" => {
                        if let Some(v) = &t.vista { let _ = v.clear_all_browsing_data(); }
                        historial.clear();
                        guardar("historial.txt", &historial);
                        sugerencias = true;
                    }
                    otro => {
                        if let Some(id) = otro.strip_prefix("cerrar:").and_then(|x| x.parse().ok()) {
                            cerrar = Some(id);
                        } else if let Some(id) = otro.strip_prefix("ver:").and_then(|x| x.parse::<usize>().ok()) {
                            if let Some(i) = pestanas.iter().position(|t| t.id == id) {
                                activa = i;
                                pestanas[i].fallo = false;
                            }
                        } else if let Some((id, pos)) = otro.strip_prefix("mover:").and_then(|x| x.split_once(':')) {
                            if let (Ok(id), Ok(pos)) = (id.parse::<usize>(), pos.parse::<usize>()) {
                                reordenar(&mut pestanas, &mut activa, id, pos);
                                guardar_sesion = true;
                            }
                        } else if let Some(u) = otro.strip_prefix("ir:").and_then(completar) {
                            if let Some(v) = &t.vista {
                                let _ = v.load_url(&u);
                                let _ = v.focus();
                            }
                        }
                    }
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let ahora = window.is_minimized();
                if ahora != minimizada {
                    minimizada = ahora;
                    refrescar = true;
                }
                if !ahora {
                    let (a, b) = areas(&window);
                    let _ = barra.set_bounds(a);
                    for t in &pestanas {
                        if let Some(v) = &t.vista {
                            let _ = v.set_bounds(b);
                        }
                    }
                }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
                return;
            }
            _ => return,
        }
        if iniciar_actualizacion {
            if let Some(update) = actualizacion_pendiente.take() {
                if let Err(error) = updater::verify_pending(&update) {
                    let _ = barra.evaluate_script(&format!(
                        "errorActualizacion({})",
                        cadena_js(&error.to_string())
                    ));
                    return;
                }
                match std::process::Command::new(&update.installer_path).spawn() {
                    Ok(_) => {
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    Err(error) => {
                        let _ = barra.evaluate_script(&format!(
                            "errorActualizacion({})",
                            cadena_js(&format!("No se pudo iniciar el instalador: {error}"))
                        ));
                        return;
                    }
                }
            }
        }
        if let Some(i) = cerrar.and_then(|id| pestanas.iter().position(|t| t.id == id)) {
            cerradas.push(pestanas.remove(i).url);
            if i < activa || activa >= pestanas.len() {
                activa = activa.saturating_sub(1);
            }
            if pestanas.is_empty() {
                abrir = Some(INICIO.into());
            }
            guardar_sesion = true;
        }
        if let Some(u) = abrir {
            pestanas.push(Pestana {
                id: siguiente,
                vista: None,
                url: u,
                titulo: "Nueva pestaña".into(),
                cargando: false,
                visible: false,
                fallo: false,
            });
            siguiente += 1;
            activa = pestanas.len() - 1;
            guardar_sesion = true;
        }
        if pestanas.is_empty() {
            *control_flow = ControlFlow::Exit;
            return;
        }
        asegurar_vista(&mut pestanas, activa, &window, &proxy, &motor, &entorno);
        // La pestaña activa queda normal; las inactivas y todo al minimizar pasan a bajo consumo.
        let ventana_visible = !minimizada;
        visibilidad(&barra, ventana_visible, &mut barra_visible);
        for (i, t) in pestanas.iter_mut().enumerate() {
            if let Some(v) = &t.vista {
                visibilidad(v, ventana_visible && i == activa, &mut t.visible);
            }
        }
        if guardar_sesion {
            let abiertas: Vec<(String, String)> = pestanas.iter().map(|t| (t.url.clone(), t.titulo.clone())).collect();
            guardar("sesion.txt", &abiertas);
        }
        if refrescar {
            let t = &pestanas[activa];
            window.set_title(&format!("{} - Navegador", t.titulo));
            let lista: Vec<String> = pestanas.iter().map(|t| format!("[{},{}]", t.id, cadena_js(&t.titulo))).collect();
            let _ = barra.evaluate_script(&format!(
                "pintar([{}],{},{},{},{})",
                lista.join(","), t.id, cadena_js(&t.url), marcadores.iter().any(|x| x.0 == t.url), t.cargando
            ));
        }
        if sugerencias {
            let todo: Vec<_> = marcadores.iter().chain(historial.iter().take(100)).cloned().collect();
            let _ = barra.evaluate_script(&format!("sugerir({})", pares(&todo)));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloquea_anuncios_conocidos() {
        let mut reglas = FilterSet::new(false);
        reglas.add_filter_list(include_str!("../filtros/easylist.txt").to_string(), ParseOptions::default());
        reglas.add_filter_list(include_str!("../filtros/easyprivacy.txt").to_string(), ParseOptions::default());
        let motor = Engine::new_with_filter_set(reglas);
        let anuncio = Request::new(
            "https://www.youtube.com/youtubei/v1/player/ad_break?key=x",
            "https://www.youtube.com/",
            "xmlhttprequest",
            "post",
        )
        .unwrap();
        assert!(motor.check_network_request(&anuncio).should_block());
        let normal = Request::new(
            "https://www.youtube.com/watch?v=abc",
            "https://www.youtube.com/",
            "document",
            "get",
        )
        .unwrap();
        assert!(!motor.check_network_request(&normal).should_block());
    }
}
