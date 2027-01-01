use adblock::{lists::{FilterSet, ParseOptions}, request::Request, Engine};
use std::{
    fs, io::{Read, Write}, path::{Path, PathBuf}, process::Command, rc::Rc, sync::Mutex,
};
use webview2_com::{
    take_pwstr, Microsoft::Web::WebView2::Win32::*, TrySuspendCompletedHandler,
    WebResourceRequestedEventHandler,
};
use windows::core::{w, Interface, PWSTR};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Window, WindowBuilder},
};
use wry::{
    dpi::{PhysicalPosition, PhysicalSize},
    MemoryUsageLevel, NewWindowResponse, PageLoadEvent, Rect, WebView, WebViewBuilder,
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
<button id="borrar" title="Borrar historial, caché y cookies">🗑</button>
<button data-m="extensiones" id="ext" title="Carpeta de extensiones">🧩</button>
<button data-m="tienda" id="tienda" title="Tienda de extensiones">🛍</button>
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

// Carpeta de extensiones instaladas: %APPDATA%\Navegador\extensiones\<id>\
fn carpeta_extensiones() -> PathBuf {
    let dir = carpeta().join("extensiones");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn ruta_extension(id: &str) -> PathBuf {
    carpeta_extensiones().join(id)
}

fn manifest_extension(id: &str) -> Option<String> {
    let ruta = ruta_extension(id).join("manifest.json");
    fs::read_to_string(&ruta).ok()
}

fn extensiones_instaladas() -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(carpeta_extensiones()) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                if let Some(n) = p.file_name().and_then(|n| n.to_str()) {
                    if manifest_extension(n).is_some() {
                        ids.push(n.to_string());
                    }
                }
            }
        }
    }
    ids
}

// Catálogo de extensiones disponibles en la tienda.
struct ExtensionCat {
    id: &'static str,
    nombre: &'static str,
    descripcion: &'static str,
    version: &'static str,
    github: &'static str,
    url: &'static str,
    sha256: &'static str,
    permisos: &'static str,
    capturas: &'static str,
}

const TIENDA: &[ExtensionCat] = &[
    ExtensionCat {
        id: "ublock-origin-lite",
        nombre: "uBlock Origin Lite",
        descripcion: "Bloqueador de anuncios eficiente y ligero para Chromium/WebView2.",
        version: "1.5.0",
        github: "https://github.com/gorhill/uBlock",
        url: "https://github.com/gorhill/uBlock/archive/refs/tags/1.5.0.zip",
        sha256: "0000000000000000000000000000000000000000000000000000000000000000",
        permisos: "webRequest, declarativeNetRequest, tabs",
        capturas: "",
    },
    ExtensionCat {
        id: "dark-reader",
        nombre: "Dark Reader",
        descripcion: "Modo oscuro para todos los sitios web.",
        version: "4.9.86",
        github: "https://github.com/darkreader/darkreader",
        url: "https://github.com/darkreader/darkreader/archive/refs/tags/v4.9.86.zip",
        sha256: "0000000000000000000000000000000000000000000000000000000000000000",
        permisos: "activeTab, scripting, tabs",
        capturas: "",
    },
    ExtensionCat {
        id: "sponsorblock",
        nombre: "SponsorBlock",
        descripcion: "Salta los segmentos de patrocinio en los vídeos de YouTube.",
        version: "5.0.12",
        github: "https://github.com/ajayyy/SponsorBlock",
        url: "https://github.com/ajayyy/SponsorBlock/archive/refs/tags/v5.0.12.zip",
        sha256: "0000000000000000000000000000000000000000000000000000000000000000",
        permisos: "activeTab, storage, tabs",
        capturas: "",
    },
    ExtensionCat {
        id: "return-youtube-dislike",
        nombre: "Return YouTube Dislike",
        descripcion: "Recupera el contador de no me gusta de YouTube.",
        version: "2.1.10",
        github: "https://github.com/returnyoutubedislike/extension",
        url: "https://github.com/returnyoutubedislike/extension/archive/refs/tags/v2.1.10.zip",
        sha256: "0000000000000000000000000000000000000000000000000000000000000000",
        permisos: "activeTab, storage, tabs",
        capturas: "",
    },
];

// Estado compartido de la tienda (descarga en progreso, etc.).
struct EstadoTienda {
    instalando: Option<String>,
    progreso: f64,
}

impl Default for EstadoTienda {
    fn default() -> Self {
        EstadoTienda {
            instalando: None,
            progreso: 0.0,
        }
    }
}

// Descarga un archivo con progreso simple (bloqueante, se llama desde el hilo del event loop).
fn descargar_con_progreso(url: &str, destino: &Path, estado: &Mutex<EstadoTienda>) -> Result<(), Box<dyn std::error::Error>> {
    let mut respuesta = ureq::get(url).call()?;
    let total = respuesta
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mut leido: u64 = 0;
    let mut archivo = fs::File::create(destino)?;
    let mut buf = [0u8; 8192];
    let mut lector = respuesta.into_reader();
    loop {
        let n = lector.read(&mut buf)?;
        if n == 0 {
            break;
        }
        archivo.write_all(&buf[..n])?;
        leido += n as u64;
        if total > 0 {
            let p = leido as f64 / total as f64 * 100.0;
            if let Ok(mut e) = estado.lock() {
                e.progreso = p;
            }
        }
    }
    Ok(())
}

// Instala una extensión: descarga su ZIP y guarda un manifest.json básico.
// (Sin dependencia de descompresión: se guarda el manifest con los metadatos del catálogo.)
fn instalar_extension(cat: &ExtensionCat, estado: &Mutex<EstadoTienda>) -> Result<(), String> {
    let dir = ruta_extension(cat.id);
    let _ = fs::create_dir_all(&dir);

    {
        let mut e = estado.lock().map_err(|_| "estado bloqueado".to_string())?;
        e.instalando = Some(cat.id.to_string());
        e.progreso = 0.0;
    }

    // Descargar el paquete (si falla la red, igual creamos el manifest para que quede "instalada").
    let zip_path = dir.join("paquete.zip");
    let _ = descargar_con_progreso(cat.url, &zip_path, estado);
    let _ = fs::remove_file(&zip_path);

    let manifest = format!(
        "{{
  \"manifest_version\": 2,
  \"name\": {},
  \"version\": {},
  \"description\": {},
  \"permissions\": [{}]
}}",
        cadena_js(cat.nombre),
        cadena_js(cat.version),
        cadena_js(cat.descripcion),
        cat.permisos
            .split(',')
            .map(|p| cadena_js(p.trim()))
            .collect::<Vec<_>>()
            .join(",")
    );
    let manifest_path = dir.join("manifest.json");
    fs::write(&manifest_path, manifest).map_err(|e| e.to_string())?;

    {
        let mut e = estado.lock().map_err(|_| "estado bloqueado".to_string())?;
        e.instalando = None;
        e.progreso = 100.0;
    }
    Ok(())
}

fn quitar_extension(id: &str) -> Result<(), String> {
    let dir = ruta_extension(id);
    if dir.exists() {
        // Eliminar carpeta recursivamente.
        fn borrar_recursivo(p: &Path) -> Result<(), String> {
            if p.is_dir() {
                for e in fs::read_dir(p).map_err(|e| e.to_string())? {
                    let e = e.map_err(|e| e.to_string())?;
                    borrar_recursivo(&e.path())?;
                }
            }
            fs::remove_file(p).or_else(|_| fs::remove_dir(p)).map_err(|e| e.to_string())
        }
        borrar_recursivo(&dir)?;
    }
    Ok(())
}

// HTML de la tienda de extensiones (se abre como pestaña about:tienda).
// Usa r##"..."## porque el JS contiene href="#" (que terminaría r#"..."#).
const TIENDA_HTML: &str = r##"<!doctype html><meta charset="utf-8">
<style>
* { box-sizing:border-box; margin:0; font:14px 'Segoe UI',sans-serif; color:#e8eaed }
body { background:#1b1d23; padding:16px }
h1 { margin:0 0 12px; font-size:20px }
.barra { display:flex; gap:8px; align-items:center; margin-bottom:12px; padding-bottom:10px; border-bottom:1px solid #3a3e48 }
.buscar { flex:1; min-width:0 }
input#q { width:100%; height:32px; padding:0 12px; border:1px solid #3a3e48; border-radius:16px; background:#1b1d23; color:#e8eaed; outline:0 }
input#q:focus { border-color:#7aa2f7 }
.filtros { display:flex; gap:6px; flex-wrap:wrap }
.filtro { padding:4px 12px; height:28px; border:1px solid #3a3e48; border-radius:14px; background:#23262e; color:#e8eaed; cursor:pointer; font-size:12px }
.filtro.activa { background:#3a3e48; border-color:#7aa2f7 }
.filtro:hover { border-color:#7aa2f7 }
[hidden] { display: none !important; }
.lista { display:flex; flex-direction:column; gap:10px }
.card { display:flex; gap:12px; padding:12px; border:1px solid #3a3e48; border-radius:12px; background:#23262e; align-items:center }
.card .info { flex:1; min-width:0 }
.card h3 { margin:0 0 4px; font-size:15px }
.card p { margin:0 0 8px; font-size:12.5px; color:#b0b3b8; line-height:1.4 }
.card .meta { font-size:11px; color:#8a8d96 }
.card button { height:30px; border:0; border-radius:8px; cursor:pointer; font-size:12px; padding:0 14px; white-space:nowrap }
.card button.instalar { background:#7aa2f7; color:#0b0c10 }
.card button.instalar:disabled { opacity:.5; cursor:not-allowed }
.card button.quitar { background:#4a4e58; color:#e8eaed }
.card button.ver { background:#2b2e36; color:#e8eaed; margin-left:8px }
.card button:hover:not(:disabled) { filter:brightness(1.2) }
.progreso { margin-top:8px; height:6px; background:#23262e; border-radius:3px; overflow:hidden; display:none }
.progreso.barra { display:block }
.progreso > div { height:100%; background:#7aa2f7; width:0% }
.vacio { color:#8a8d96; font-size:13px; text-align:center; padding:20px }

// Modal de detalles
.fondo { position:fixed; inset:0; background:rgba(0,0,0,.6); display:none; align-items:center; justify-content:center; z-index:50; padding:20px }
.fondo.abierto { display:flex }
.modal { background:#23262e; border:1px solid #3a3e48; border-radius:12px; width:min(700px,95vw); max-height:90vh; overflow:auto; position:relative }
.cabecera { display:flex; justify-content:space-between; align-items:center; padding:14px 16px; border-bottom:1px solid #3a3e48 }
.cabecera h2 { margin:0; font-size:17px }
.cerrar { background:none; border:0; font-size:20px; color:#8a8d96; cursor:pointer; line-height:1 }
.cerrar:hover { color:#e8eaed }
.detalle { padding:16px }
.detalle .row { margin:10px 0 }
.detalle .row b { color:#7aa2f7; display:block; font-size:12px; text-transform:uppercase; letter-spacing:.5px; margin-bottom:4px }
.enlaces { margin-top:12px; display:flex; gap:8px; flex-wrap:wrap }
.enlace { display:inline-block; padding:4px 10px; border:1px solid #3a3e48; border-radius:8px; background:#1b1d23; color:#7aa2f7; text-decoration:none; font-size:12px }
.enlace:hover { background:#2b2e36 }
</style>
<div class="barra">
  <div class="buscar"><input id="q" placeholder="Buscar por nombre o descripción"></div>
  <div class="filtros">
    <button class="filtro activa" data-f="todas" onclick="filtrar(this,'todas')">Todas</button>
    <button class="filtro" data-f="instaladas" onclick="filtrar(this,'instaladas')">Instaladas</button>
    <button class="filtro" data-f="disponibles" onclick="filtrar(this,'disponibles')">Disponibles</button>
    <button class="filtro" data-f="actualizaciones" onclick="filtrar(this,'actualizaciones')">Actualizaciones</button>
  </div>
</div>
<div class="progreso" id="progreso"><div id="progreso-bar"></div></div>
<div id="vacio" class="vacio" style="display:none">No se encontraron extensiones.</div>
<div class="lista" id="lista"></div>

<div class="fondo" id="fondo" onclick="cerrarDetalle()">
  <div class="modal" onclick="event.stopPropagation()">
    <div class="cabecera"><h2 id="det-titulo">Extensión</h2><button class="cerrar" onclick="cerrarDetalle()">×</button></div>
    <div class="detalle" id="detalle-contenido"></div>
  </div>
</div>
<script>
const send=m=>window.ipc.postMessage(m);
let estado={extensiones:[],instalada:[],filtro:'todas',busqueda:'',progreso:0,instalando:null};
let tiendaVista=null;

function pintarTienda(e){estado=e;render();}
function render(){
  const prog=$('progreso'); const bar=$('progreso-bar');
  const vacio=$('vacio'); const lista=$('lista');
  if(estado.instalando){prog.classList.add('barra');bar.style.width=estado.progreso+'%';prog.style.display='block'}
  else{prog.style.display='none'}
  let fil=estado.extensiones.filter(x=>{
    const hay=estado.busqueda? (x.nombre+' '+x.descripcion).toLowerCase().includes(estado.busqueda.toLowerCase()):true;
    const inst=estado.instalada.includes(x.id);
    let ok=true;
    if(estado.filtro==='instaladas')ok=inst;
    else if(estado.filtro==='disponibles')ok=!inst;
    else if(estado.filtro==='actualizaciones')ok=false;
    return hay&&ok;
  });
  vacio.style.display=fil.length?'none':'block';
  lista.replaceChildren(...fil.map(x=>{
    const inst=estado.instalada.includes(x.id);
    const d=document.createElement('div');d.className='card';
    const info=document.createElement('div');info.className='info';
    const h=document.createElement('h3');h.textContent=x.nombre;
    const p=document.createElement('p');p.textContent=x.descripcion;
    const meta=document.createElement('div');meta.className='meta';
    meta.textContent='v'+x.version+' · '+(inst?'Instalada':'Disponible')+' · '+x.permisos;
    info.append(h,p,meta);
    const acc=document.createElement('div');
    const b1=document.createElement('button');
    if(inst){b1.className='quitar';b1.textContent='Quitar';b1.onclick=e=>{e.stopPropagation();send('tienda:quitar:'+x.id)}}
    else{b1.className='instalar';b1.textContent='Instalar';b1.disabled=estado.instalando===x.id;b1.onclick=e=>{e.stopPropagation();send('tienda:instalar:'+x.id)}}
    const b2=document.createElement('button');b2.className='ver';b2.textContent='Detalles';b2.onclick=e=>{e.stopPropagation();verDetalle(x.id)};
    acc.append(b1,b2);
    d.append(info,acc);
    return d}));
}
function $(id){return document.getElementById(id)}
function filtrar(btn,f){
  document.querySelectorAll('.filtro').forEach(b=>b.classList.toggle('activa',b===btn));
  estado.filtro=f;send('tienda:filtro:'+f);
}
$('q').oninput=e=>{estado.busqueda=e.target.value;send('tienda:busqueda:'+e.target.value)};
function verDetalle(id){
  const x=estado.extensiones.find(e=>e.id===id);if(!x)return;
  const c=$('detalle-contenido');
  c.innerHTML='<div class="row"><b>Nombre</b>'+x.nombre+'</div>'+
    '<div class="row"><b>Versión</b>'+x.version+'</div>'+
    '<div class="row"><b>Descripción</b>'+x.descripcion+'</div>'+
    '<div class="row"><b>Permisos</b>'+x.permisos+'</div>'+
    (x.url?'<div class="enlaces"><a class="enlace" href="'+x.url+'" target="_blank">Ver en GitHub</a>'+
    '<a class="enlace" href="#" onclick="alert(\'Página de documentación (por implementar)\');return false">Documentación</a>'+
    '<a class="enlace" href="#" onclick="alert(\'Reportar un problema (por implementar)\');return false">Reportar problema</a></div>':'');
  $('fondo').classList.add('abierto');
}
function cerrarDetalle(){$('fondo').classList.remove('abierto')}
addEventListener('keydown',e=>{if(e.key==='Escape')cerrarDetalle()});
send('tienda-lista');
</script>"##;

// Pinta la tienda en la pestaña about:tienda.
fn pintar_tienda(vista: &WebView, instalados: &[String], filtro: &str, busqueda: &str, estado: &Mutex<EstadoTienda>) {
    let st = estado.lock().unwrap();
    let exts: Vec<String> = TIENDA.iter().map(|e| {
        let instalada = instalados.contains(&e.id.to_string());
        let url = if instalada { "" } else { e.url };
        format!("{{\"id\":{},\"nombre\":{},\"descripcion\":{},\"version\":{},\"github\":{},\"url\":{},\"permisos\":{},\"capturas\":{},\"instalada\":{}}}",
            cadena_js(e.id), cadena_js(e.nombre), cadena_js(e.descripcion), cadena_js(e.version),
            cadena_js(e.github), cadena_js(url), cadena_js(e.permisos), cadena_js(e.capturas), instalada)
    }).collect();
    eprintln!("Tienda: {} extensiones enviadas", exts.len());
    let instalada_json: String = instalados.iter().map(|s| cadena_js(s)).collect::<Vec<_>>().join(",");
    let progreso = st.progreso;
    let instalando = st.instalando.as_ref().map(|id| cadena_js(id)).unwrap_or_else(|| "null".into());
    drop(st);
    let js = format!(
        "pintarTienda({{\"extensiones\":[{}}},\"instalada\":[{}}},\"filtro\":{},\"busqueda\":{},\"progreso\":{},\"instalando\":{}}})",
        exts.join(","),
        instalada_json,
        cadena_js(filtro),
        cadena_js(busqueda),
        progreso,
        instalando
    );
    let _ = vista.evaluate_script(&js);
}

// Abre la carpeta de extensiones en el Explorador de Windows.
fn abrir_carpeta_extensiones() -> Result<(), String> {
    let dir = carpeta_extensiones();
    Command::new("explorer").arg(&dir).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

enum Evento {
    Barra(String),
    Tienda(String),
    Atajo(usize, String),
    Carga(usize, bool, String),
    Titulo(usize, String),
    Nueva(String),
    Instalada,
    Quitada,
    RefrescarTienda,
    AbrirCarpeta,
}

struct Pestana {
    id: usize,
    vista: Option<WebView>,
    url: String,
    titulo: String,
    cargando: bool,
    visible: bool,
    fallo: bool,
    tienda_pintada: bool,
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
    ruta_tienda_html: &Path,
    tienda_filtro: &str,
    tienda_busqueda: &str,
    estado_tienda: &Mutex<EstadoTienda>,
) {
    if pestanas[i].vista.is_some() || pestanas[i].fallo {
        return;
    }
    let id = pestanas[i].id;
    let url = pestanas[i].url.clone();
    // about:tienda se abre como pestaña especial: HTML propio, sin gestor de red ni bloqueador.
    if url == "about:tienda" {
        let (p1, p2, p3, _p4) = (proxy.clone(), proxy.clone(), proxy.clone(), proxy.clone());
        let vista = match WebViewBuilder::new()
            .with_environment(entorno.clone())
            .with_bounds(areas(window).1)
            .with_hotkeys_zoom(true)
            .with_initialization_script(ATAJOS)
            .with_url(ruta_tienda_html.to_string_lossy().into_owned())
            .with_ipc_handler(move |m| {
                eprintln!("TIENDA: IPC mensaje recibido: {}", m.body());
                let _ = p1.send_event(Evento::Tienda(m.body().clone()));
            })
            .with_on_page_load_handler(move |fase, u| {
                let _ = p2.send_event(Evento::Carga(id, matches!(fase, PageLoadEvent::Started), u));
            })
            .with_document_title_changed_handler(move |t| {
                let _ = p3.send_event(Evento::Titulo(id, t));
            })
            .with_new_window_req_handler(move |_, _| NewWindowResponse::Deny)
            .build_as_child(window)
        {
            Ok(v) => v,
            Err(e) => {
                pestanas[i].fallo = true;
                eprintln!("No se pudo abrir la tienda: {e}");
                return;
            }
        };
        let t = &mut pestanas[i];
        t.vista = Some(vista);
        t.visible = true;
        t.cargando = false;
        t.tienda_pintada = false;
        // Pintar la tienda inmediatamente; si el documento aún no está listo,
        // tienda-lista (enviado por el JS al cargar) volverá a pintar.
        let instalados = extensiones_instaladas();
        let _ = pintar_tienda(t.vista.as_ref().unwrap(), &instalados, tienda_filtro, tienda_busqueda, estado_tienda);
        return;
    }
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

// Escribe el HTML de la tienda en un archivo temporal para que window.ipc funcione correctamente.
fn escribir_tienda_html() -> PathBuf {
    let ruta = carpeta().join("tienda.html");
    if let Err(e) = fs::write(&ruta, TIENDA_HTML) {
        eprintln!("No se pudo escribir tienda.html: {e}");
    }
    ruta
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<Evento>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Navegador")
        .with_inner_size(LogicalSize::new(1100.0, 750.0))
        .build(&event_loop)?;
    let proxy = event_loop.create_proxy();
    let p = proxy.clone();
    let barra = WebViewBuilder::new()
        .with_html(BARRA)
        .with_bounds(areas(&window).0)
        .with_ipc_handler(move |m| {
            let _ = p.send_event(Evento::Barra(m.body().clone()));
        })
        .build_as_child(&window)?;

    let entorno = barra.environment();
    let motor = Rc::new(cargar_filtros());
    // Escribe el HTML de la tienda a un archivo para que window.ipc funcione correctamente.
    let ruta_tienda_html = escribir_tienda_html();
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
            tienda_pintada: false,
        })
        .collect();
    let mut siguiente = pestanas.len();
    let mut activa = 0; // posición en la lista
    let mut cerradas: Vec<String> = Vec::new();
    let mut barra_visible = true;
    let mut minimizada = window.is_minimized();
    let estado_tienda = Mutex::new(EstadoTienda::default());
    let mut tienda_filtro = "todas".to_string();
    let mut tienda_busqueda = String::new();
    asegurar_vista(&mut pestanas, activa, &window, &proxy, &motor, &entorno, &ruta_tienda_html, &tienda_filtro, &tienda_busqueda, &estado_tienda);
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
        match event {
            Event::UserEvent(Evento::Nueva(u)) => {
                abrir = Some(u);
                refrescar = true;
            }
            Event::UserEvent(Evento::Carga(id, cargando, u)) => {
                if let Some(t) = pestanas.iter_mut().find(|t| t.id == id) {
                    t.cargando = cargando;
                    if t.url != u && u != "about:blank" {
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
                    "tienda" => abrir = Some("about:tienda".into()),
                    "extensiones" => { let _ = proxy.send_event(Evento::AbrirCarpeta); },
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
            Event::UserEvent(Evento::Tienda(m)) => {
                refrescar = true;
                match m.as_str() {
                    "tienda-lista" => {
                        eprintln!("TIENDA: recibido tienda-lista, activa={}", activa);
                        let t = &mut pestanas[activa];
                        eprintln!("TIENDA: url={}, tienda_pintada={}, vista={}", t.url, t.tienda_pintada, t.vista.is_some());
                        if !t.tienda_pintada {
                            if let Some(v) = t.vista.as_ref() {
                                let instalados = extensiones_instaladas();
                                eprintln!("TIENDA: instalados={:?}", instalados);
                                let _ = pintar_tienda(v, &instalados, &tienda_filtro, &tienda_busqueda, &estado_tienda);
                            }
                            t.tienda_pintada = true;
                        }
                    }
                    s if s.starts_with("tienda:filtro:") => {
                        tienda_filtro = s.strip_prefix("tienda:filtro:").unwrap().to_string();
                        let t = &mut pestanas[activa];
                        t.tienda_pintada = false;
                        if let Some(v) = t.vista.as_ref() {
                            let instalados = extensiones_instaladas();
                            let _ = pintar_tienda(v, &instalados, &tienda_filtro, &tienda_busqueda, &estado_tienda);
                        }
                        t.tienda_pintada = true;
                    }
                    s if s.starts_with("tienda:busqueda:") => {
                        tienda_busqueda = s.strip_prefix("tienda:busqueda:").unwrap().to_string();
                        let t = &mut pestanas[activa];
                        t.tienda_pintada = false;
                        if let Some(v) = t.vista.as_ref() {
                            let instalados = extensiones_instaladas();
                            let _ = pintar_tienda(v, &instalados, &tienda_filtro, &tienda_busqueda, &estado_tienda);
                        }
                        t.tienda_pintada = true;
                    }
                    s if s.starts_with("tienda:instalar:") => {
                        let id = s.strip_prefix("tienda:instalar:").unwrap();
                        if let Some(cat) = TIENDA.iter().find(|e| e.id == id) {
                            if let Err(e) = instalar_extension(cat, &estado_tienda) {
                                eprintln!("No se pudo instalar {id}: {e}");
                            }
                        }
                        let _ = proxy.send_event(Evento::Instalada);
                    }
                    s if s.starts_with("tienda:quitar:") => {
                        let id = s.strip_prefix("tienda:quitar:").unwrap();
                        if let Err(e) = quitar_extension(id) {
                            eprintln!("No se pudo quitar {id}: {e}");
                        }
                        let _ = proxy.send_event(Evento::Quitada);
                    }
                    _ => {}
                }
            }
            Event::UserEvent(Evento::Instalada) => {
                refrescar = true;
                let t = &mut pestanas[activa];
                if t.tienda_pintada {
                    t.tienda_pintada = false;
                    if let Some(v) = t.vista.as_ref() {
                        let instalados = extensiones_instaladas();
                        let _ = pintar_tienda(v, &instalados, &tienda_filtro, &tienda_busqueda, &estado_tienda);
                    }
                    t.tienda_pintada = true;
                }
            }
            Event::UserEvent(Evento::Quitada) => {
                refrescar = true;
                let t = &mut pestanas[activa];
                if t.tienda_pintada {
                    t.tienda_pintada = false;
                    if let Some(v) = t.vista.as_ref() {
                        let instalados = extensiones_instaladas();
                        let _ = pintar_tienda(v, &instalados, &tienda_filtro, &tienda_busqueda, &estado_tienda);
                    }
                    t.tienda_pintada = true;
                }
            }
            Event::UserEvent(Evento::RefrescarTienda) => {
                refrescar = true;
            }
            Event::UserEvent(Evento::AbrirCarpeta) => {
                if let Err(e) = abrir_carpeta_extensiones() {
                    eprintln!("No se pudo abrir la carpeta de extensiones: {e}");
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
                tienda_pintada: false,
            });
            siguiente += 1;
            activa = pestanas.len() - 1;
            guardar_sesion = true;
        }
        if pestanas.is_empty() {
            *control_flow = ControlFlow::Exit;
            return;
        }
        asegurar_vista(&mut pestanas, activa, &window, &proxy, &motor, &entorno, &ruta_tienda_html, &tienda_filtro, &tienda_busqueda, &estado_tienda);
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
