mod updater;

use adblock::{
    Engine,
    lists::{FilterSet, ParseOptions},
    request::Request,
};
use std::{cell::Cell, fs, path::PathBuf, rc::Rc};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon, Window, WindowBuilder},
};
use webview2_com::{
    Microsoft::Web::WebView2::Win32::*, TrySuspendCompletedHandler,
    WebResourceRequestedEventHandler, take_pwstr,
};
use windows::core::{Interface, PWSTR, w};
use wry::{
    MemoryUsageLevel, NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder,
    WebViewBuilderExtWindows, WebViewExtWindows,
    dpi::{PhysicalPosition, PhysicalSize},
};

const BARRA: &str = r#"<!doctype html><meta charset="utf-8">
<style>
*{box-sizing:border-box;margin:0;font:13px 'Segoe UI',sans-serif;color:#e8edf6}
body{background:#171b25;overflow:hidden;user-select:none}
button{display:inline-flex;align-items:center;justify-content:center;border:0;background:transparent;border-radius:9px;min-width:36px;height:36px;cursor:pointer;color:#c7d0df}
button:hover{background:#31394a;color:#fff}
button:focus-visible,input:focus-visible{outline:2px solid #78a9ff;outline-offset:1px}
button:disabled{opacity:.55;cursor:default}
svg{width:18px;height:18px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
#chrome{height:90px;background:#202531}
#tabs{display:flex;align-items:center;gap:5px;height:42px;padding:4px 7px 0}
.brand{display:flex;align-items:center;gap:7px;height:34px;padding:0 8px;flex:0 0 auto;color:#f3f6fc;cursor:default}
.brand svg{width:22px;height:22px;color:#83b7ff}
.brand strong{font-size:12px;font-weight:600}
#tab-list{display:flex;align-items:center;gap:4px;min-width:30px;max-width:62%;height:36px;overflow:hidden}
.t{display:flex;align-items:center;gap:6px;flex:0 1 190px;min-width:88px;max-width:220px;height:34px;padding:0 5px 0 10px;border:1px solid transparent;border-radius:9px;background:#252b38}
.t.a{background:#343d4d;border-color:#414c60}
.t.arr{opacity:.55}
.t .page-icon{width:15px;height:15px;flex:0 0 auto;color:#9eb6d7}
.t span{flex:1;min-width:0;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;font-size:12px}
.t .tab-close{min-width:24px;width:24px;height:24px;border-radius:7px}
.t .tab-close svg{width:14px;height:14px}
#newtab{min-width:31px;width:31px;height:31px;border-radius:9px;color:#d4deed}
#drag-space{height:100%;min-width:4px;flex:1;cursor:default}
#window-controls{display:flex;align-items:center;height:42px;flex:0 0 auto}
.win{width:44px;height:38px;border-radius:7px}
.win.close:hover{background:#d43d4b}
.win.close:hover svg{color:white}
.restore-icon{display:none}
.maximized .max-icon{display:none}
.maximized .restore-icon{display:block}
#nav{display:flex;align-items:center;gap:5px;height:48px;padding:5px 9px 7px;background:#272e3b}
.nav-button{flex:0 0 36px}
#url{flex:1;min-width:70px;height:34px;padding:0 15px;border:1px solid #3a4557;border-radius:12px;background:#1b202b;outline:0;font-size:13px;color:#eef3fc}
#url:focus{border-color:#78a9ff;background:#191e28}
#url::placeholder{color:#8794a8}
#star.active{color:#ffc96a}
@media(max-width:720px){.brand strong{display:none}.brand{padding:0 4px}#tab-list{max-width:58%}.t{min-width:76px}.win{width:38px}}
</style>
<div id="chrome">
 <div id="tabs">
  <div class="brand drag-area" title="Navegador">
   <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M4.5 8h8l4 7-4.5 5M19.5 8l-7 4-8-1"/></svg><strong>Navegador</strong>
  </div>
  <div id="tab-list" role="tablist" aria-label="Pestañas"></div>
  <button id="newtab" title="Nueva pestaña" aria-label="Nueva pestaña"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg></button>
  <div id="drag-space" class="drag-area" aria-hidden="true"></div>
  <div id="window-controls" aria-label="Controles de ventana">
   <button class="win" data-m="window:minimize" title="Minimizar" aria-label="Minimizar"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h14"/></svg></button>
   <button id="maximize" class="win" data-m="window:maximize" title="Maximizar" aria-label="Maximizar"><svg class="max-icon" viewBox="0 0 24 24" aria-hidden="true"><rect x="5" y="5" width="14" height="14" rx="1"/></svg><svg class="restore-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M8 8V5h11v11h-3M5 8h11v11H5z"/></svg></button>
   <button class="win close" data-m="window:close" title="Cerrar" aria-label="Cerrar"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m6 6 12 12M18 6 6 18"/></svg></button>
  </div>
 </div>
 <div id="nav">
  <button class="nav-button" data-m="atras" title="Atrás" aria-label="Atrás"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m14 5-7 7 7 7M7 12h13"/></svg></button>
  <button class="nav-button" data-m="adelante" title="Adelante" aria-label="Adelante"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m10 5 7 7-7 7m7-7H4"/></svg></button>
  <button id="rec" class="nav-button" title="Recargar" aria-label="Recargar"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.5 9a7 7 0 0 1 11.8-2L20 12M4 12l2.7 5a7 7 0 0 0 11.8-2"/></svg></button>
  <input id="url" list="sug" spellcheck="false" autocomplete="off" aria-label="Buscar o introducir dirección" placeholder="Busca o escribe una dirección"><datalist id="sug"></datalist>
  <button data-m="marcar" id="star" class="nav-button" title="Añadir a marcadores" aria-label="Añadir a marcadores"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 4.5h10a1 1 0 0 1 1 1V20l-6-3.5L6 20V5.5a1 1 0 0 1 1-1z"/></svg></button>
  <button data-m="configuracion" class="nav-button" title="Configuración" aria-label="Configuración"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="m19.4 15 .1.1 1.2.9-1.2 2.1-1.4-.6a8 8 0 0 1-1.8 1l-.2 1.5h-2.4l-.3-1.5a8 8 0 0 1-1.8-1l-1.4.6-1.2-2.1 1.2-.9a7 7 0 0 1 0-2l-1.2-.9 1.2-2.1 1.4.6a8 8 0 0 1 1.8-1l.3-1.5h2.4l.2 1.5a8 8 0 0 1 1.8 1l1.4-.6 1.2 2.1-1.2.9a7 7 0 0 1 0 2z" transform="translate(-1 -1)"/></svg></button>
  <button data-m="actualizar" id="actualizar" class="nav-button" title="Buscar actualizaciones" aria-label="Buscar actualizaciones"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.5 9a7 7 0 0 1 11.8-2L20 12M4 12l2.7 5a7 7 0 0 0 11.8-2"/></svg></button>
  <button id="borrar" class="nav-button" title="Borrar historial, caché y cookies" aria-label="Borrar historial, caché y cookies"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M10 11v6m4-6v6M6 7l1 13h10l1-13M9 7V4h6v3"/></svg></button>
 </div>
</div>
<script>
const $=id=>document.getElementById(id), url=$('url'), send=m=>window.ipc.postMessage(m);
const icons={page:'<svg class="page-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3.5h8l4 4V20H6z"/><path d="M14 3.5v5h4M9 13h6M9 16h6"/></svg>',close:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m7 7 10 10M17 7 7 17"/></svg>'};
let cargando=false, seguro=0, arrastre=null, pendiente=null, evitarClickHasta=0;
function botonIcono(m,etiqueta,icono,clase=''){const b=document.createElement('button');b.type='button';b.className=clase;b.title=etiqueta;b.setAttribute('aria-label',etiqueta);b.innerHTML=icono;b.onclick=e=>{e.stopPropagation();send(m)};return b}
function pintar(tabs,activa,dir,marcado,carga){
 if(arrastre){pendiente=[tabs,activa,dir,marcado,carga];return}
 $('tab-list').replaceChildren(...tabs.map(([id,t])=>{const d=document.createElement('div');d.className='t'+(id===activa?' a':'');d.dataset.id=id;d.setAttribute('role','tab');d.setAttribute('aria-selected',id===activa?'true':'false');d.title=t;
  const icon=document.createElement('span');icon.innerHTML=icons.page;const s=document.createElement('span');s.textContent=t;d.append(icon,s,botonIcono('cerrar:'+id,'Cerrar pestaña',icons.close,'tab-close'));
  d.onclick=()=>{if(Date.now()<evitarClickHasta)return;send('ver:'+id)};
  d.onpointerdown=e=>{if(e.button!==0||e.target.closest('button'))return;arrastre={id,d,iniX:e.clientX,movido:false}};
  return d}));
 if(document.activeElement!==url)url.value=dir;
 $('star').classList.toggle('active',marcado);cargando=carga;$('rec').title=carga?'Detener':'Recargar';$('rec').setAttribute('aria-label',$('rec').title);
 $('rec').innerHTML=carga?'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5h8v14H8z"/></svg>':'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.5 9a7 7 0 0 1 11.8-2L20 12M4 12l2.7 5a7 7 0 0 0 11.8-2"/></svg>';
 $('maximize').classList.toggle('maximized',window.maximized===true);
 pendiente=null;
}
addEventListener('pointermove',e=>{
 if(!arrastre)return;
 const d=arrastre.d;
 if(!arrastre.movido){
  if(Math.abs(e.clientX-arrastre.iniX)<5)return;
  arrastre.movido=true;d.classList.add('arr');
 }
 const otros=[...$('tab-list').querySelectorAll('.t:not(.arr)')];
 const siguiente=otros.find(x=>{const r=x.getBoundingClientRect();return e.clientX<r.left+r.width/2});
 $('tab-list').insertBefore(d,siguiente||null);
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
 send('mover:'+d.dataset.id+':'+[...$('tab-list').querySelectorAll('.t')].indexOf(d));
}
addEventListener('pointerup',e=>soltar(e,false));
addEventListener('pointercancel',e=>soltar(e,true));
function sugerir(l){$('sug').replaceChildren(...l.map(([u,t])=>new Option(t,u)))}
function actualizacionDisponible(v){$('actualizar').disabled=false;if(confirm('Hay una versión '+v+'. ¿Iniciar su instalación ahora?'))send('instalar')}
function actualizacionNoDisponible(){$('actualizar').disabled=false;alert('Ya tienes la versión más reciente.')}
function errorActualizacion(m){$('actualizar').disabled=false;alert('No se pudo comprobar o preparar la actualización: '+m)}
function buscandoActualizaciones(){$('actualizar').disabled=true}
function maximizada(v){window.maximized=v;const b=$('maximize');b.classList.toggle('maximized',v);b.title=v?'Restaurar':'Maximizar';b.setAttribute('aria-label',b.title)}
function enfocar(){url.focus();url.select()}
document.querySelectorAll('[data-m]').forEach(b=>b.onclick=()=>send(b.dataset.m));
$('newtab').onclick=()=>send('nueva');
$('rec').onclick=()=>send(cargando?'detener':'recargar');
$('borrar').onclick=()=>{if(Date.now()-seguro<3000){send('borrar');$('borrar').innerHTML='<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m5 12 5 5L20 7"/></svg>'}else{seguro=Date.now();$('borrar').textContent='¿?'}setTimeout(()=>{$('borrar').innerHTML='<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M10 11v6m4-6v6M6 7l1 13h10l1-13M9 7V4h6v3"/></svg>'},3000)};
url.onkeydown=e=>{if(e.key==='Enter'){send('ir:'+url.value);url.blur()}};
document.querySelectorAll('.drag-area').forEach(el=>{el.addEventListener('pointerdown',e=>{if(e.button===0)send('window:drag')});el.addEventListener('dblclick',()=>send('window:maximize'))});
addEventListener('keydown',e=>{const k=e.key.toLowerCase();if(e.ctrlKey&&'ltw'.includes(k)){e.preventDefault();if(k==='l')enfocar();else send(k==='w'?'k:w':e.shiftKey?'k:T':'k:t')}});
send('lista');
</script>"#;

const PAGINA_INICIO: &str = r#"<!doctype html>
<html lang="es"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Nueva pestaña</title>
<style>
*{box-sizing:border-box}
body{min-height:100vh;margin:0;color:#edf3ff;font:15px 'Segoe UI',sans-serif;background:radial-gradient(ellipse at 50% 20%,#263b58 0,transparent 44%),radial-gradient(ellipse at 8% 100%,#183b3d 0,transparent 38%),#111722}
main{width:min(760px,100%);margin:0 auto;padding:clamp(48px,12vh,112px) 24px 56px}
.intro{text-align:center;margin-bottom:27px}
.mark{display:grid;place-items:center;width:48px;height:48px;margin:0 auto 20px;border:1px solid #ffffff24;border-radius:17px;background:linear-gradient(145deg,#76aaff,#53d1c1);box-shadow:0 10px 30px #0004}
.mark svg{width:25px;height:25px;fill:none;stroke:#102234;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
h1{margin:0;font-size:30px;font-weight:650;letter-spacing:-.6px}
.intro p{margin:10px 0 0;color:#aebbd0}
.search{display:flex;align-items:center;gap:12px;height:54px;padding:0 14px;border:1px solid #ffffff20;border-radius:16px;background:#202a39dd;box-shadow:0 14px 34px #0003}
.search>svg{width:20px;height:20px;flex:0 0 auto;fill:none;stroke:#a7b8d1;stroke-width:1.8;stroke-linecap:round}
.search input{flex:1;min-width:0;border:0;outline:0;background:transparent;color:#f5f8ff;font:15px 'Segoe UI',sans-serif}
.search input::placeholder{color:#9aa9bf}
.search button{display:grid;place-items:center;width:36px;height:36px;border:0;border-radius:11px;background:#35455b;color:#e8f2ff;cursor:pointer}
.search button:hover{background:#466385}
.search button svg{width:18px;height:18px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.label{margin:36px 0 14px;color:#a9b7ca;font-size:12px;font-weight:600;letter-spacing:.08em;text-transform:uppercase}
.shortcuts{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}
.tile{display:flex;align-items:center;gap:13px;min-height:78px;padding:13px 15px;border:1px solid #ffffff15;border-radius:15px;background:#1c2634c9;color:#edf3ff;text-decoration:none;transition:transform .15s,border-color .15s,background .15s}
.tile:hover{transform:translateY(-2px);border-color:#8ab9f866;background:#263449}
.tile-icon{display:grid;place-items:center;width:42px;height:42px;flex:0 0 auto;border:1px solid #ffffff1c;border-radius:13px;background:linear-gradient(145deg,#33445b,#263344);color:#9bc8ff}
.tile:nth-child(2) .tile-icon{color:#ff9b9b}.tile:nth-child(3) .tile-icon{color:#f2a9df}.tile:nth-child(4) .tile-icon{color:#ffb0a5}.tile:nth-child(5) .tile-icon{color:#a5d6ff}.tile:nth-child(6) .tile-icon{color:#9ee1ca}
.tile-icon svg{width:21px;height:21px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.tile-copy{min-width:0}.tile-copy strong{display:block;font-size:14px;font-weight:600}.tile-copy small{display:block;margin-top:4px;color:#9eacc0;font-size:11px}
@media(max-width:560px){.shortcuts{grid-template-columns:repeat(2,minmax(0,1fr))}main{padding-top:44px}h1{font-size:25px}.tile{gap:10px;padding:11px}}
</style></head><body>
<main>
 <header class="intro">
  <div class="mark" aria-hidden="true"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M4.5 8h8l4 7-4.5 5M19.5 8l-7 4-8-1"/></svg></div>
  <h1>¿Qué quieres explorar?</h1><p>Busca en la web o continúa con uno de tus sitios</p>
 </header>
 <form id="home-search" class="search" action="__SEARCH_ACTION__" method="get">
  <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.8" cy="10.8" r="6.8"/><path d="m16 16 4.5 4.5"/></svg>
  <input name="q" type="search" aria-label="Buscar en la web" placeholder="Buscar en la web" autocomplete="off">
  <button type="submit" aria-label="Buscar"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h14m-6-6 6 6-6 6"/></svg></button>
 </form>
 <p class="label">Accesos rápidos</p>
 <nav class="shortcuts" aria-label="Sitios frecuentes">
  <a class="tile" href="https://www.google.com/"><span class="tile-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.8" cy="10.8" r="6.8"/><path d="m16 16 4.5 4.5"/></svg></span><span class="tile-copy"><strong>Google</strong><small>Buscar y explorar</small></span></a>
  <a class="tile" href="https://www.youtube.com/"><span class="tile-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3.5" y="6" width="17" height="12" rx="3"/><path d="m10 9 5 3-5 3z"/></svg></span><span class="tile-copy"><strong>YouTube</strong><small>Vídeos y canales</small></span></a>
  <a class="tile" href="https://www.tiktok.com/"><span class="tile-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14 4v11.2a4 4 0 1 1-3-3.9M14 6c1.1 2.1 2.8 3.2 5 3.4"/></svg></span><span class="tile-copy"><strong>TikTok</strong><small>Vídeos cortos</small></span></a>
  <a class="tile" href="https://mail.google.com/"><span class="tile-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="m4.5 7 7.5 6 7.5-6"/></svg></span><span class="tile-copy"><strong>Gmail</strong><small>Correo electrónico</small></span></a>
  <a class="tile" href="https://github.com/"><span class="tile-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m8 8-4 4 4 4m8-8 4 4-4 4m-3-9-2 10"/></svg></span><span class="tile-copy"><strong>GitHub</strong><small>Proyectos y código</small></span></a>
  <a class="tile" href="https://www.linkedin.com/"><span class="tile-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="8" cy="8" r="1"/><path d="M7 11v6m5 0v-6m0 2a2 2 0 0 1 4 0v4M4 4h16v16H4z"/></svg></span><span class="tile-copy"><strong>LinkedIn</strong><small>Red profesional</small></span></a>
 </nav>
</main>
  <script>function actualizarAccionBusqueda(accion){document.getElementById('home-search').action=accion}</script>
</body></html>"#;

const CONFIGURACION_HTML: &str = r#"<!doctype html>
<html lang="es"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Configuración</title>
<style>
*{box-sizing:border-box}body{min-height:100vh;margin:0;padding:54px 24px;color:#edf3ff;font:15px 'Segoe UI',sans-serif;background:radial-gradient(ellipse at 18% 0,#263b58 0,transparent 42%),#111722}
main{width:min(720px,100%);margin:0 auto}.eyebrow{color:#91bfff;font-size:12px;font-weight:650;letter-spacing:.1em;text-transform:uppercase}
h1{margin:10px 0 8px;font-size:30px;letter-spacing:-.5px}main>p{margin:0;color:#aebbd0;line-height:1.6}
.card{margin-top:30px;padding:24px;border:1px solid #ffffff1a;border-radius:18px;background:#1c2634dd;box-shadow:0 18px 45px #0003}
h2{margin:0 0 8px;font-size:17px}.hint{margin:0 0 18px;color:#aebbd0;font-size:13px;line-height:1.5}
label{display:block;margin-bottom:8px;font-size:13px;font-weight:600}
select{width:min(360px,100%);height:42px;padding:0 12px;border:1px solid #46566d;border-radius:10px;background:#151d29;color:#f3f6fc;font:14px 'Segoe UI',sans-serif}
select:focus-visible{outline:2px solid #78a9ff;outline-offset:2px}
#status{min-height:22px;margin:13px 0 0;color:#aebbd0;font-size:12px}#status.error{color:#ff9a9a}#status.ok{color:#9de0c8}
</style></head><body>
<main>
 <div class="eyebrow">Navegador</div><h1>Configuración</h1>
 <p>Personaliza cómo buscas y navegas. Tus preferencias se guardan en este dispositivo.</p>
 <section class="card" aria-labelledby="search-heading">
  <h2 id="search-heading">Búsqueda</h2>
  <p class="hint">Este motor se usa en la barra de direcciones y en el buscador de las pestañas nuevas.</p>
  <label for="search-engine">Motor de búsqueda</label>
  <select id="search-engine" aria-label="Motor de búsqueda"><option value="google">Google</option><option value="duckduckgo">DuckDuckGo</option></select>
  <p id="status" role="status" aria-live="polite">Preferencia guardada en este dispositivo.</p>
 </section>
</main>
<script>
const selector=document.getElementById('search-engine'), estado=document.getElementById('status');
function informarConfiguracion(ok,mensaje){estado.textContent=mensaje;estado.className=ok?'ok':'error'}
selector.value='__SEARCH_ENGINE__';
selector.addEventListener('change',()=>{estado.className='';estado.textContent='Guardando…';window.ipc.postMessage('motor:'+selector.value)});
</script></body></html>"#;

const ATAJOS: &str = r#"addEventListener('keydown',e=>{const k=e.key.toLowerCase();
if(e.isTrusted&&e.ctrlKey&&'ltw'.includes(k)){e.preventDefault();window.ipc.postMessage('k:'+(k==='t'&&e.shiftKey?'T':k))}},true);"#;

const ALTO_BARRA: f64 = 90.0;
const INICIO: &str = "about:blank";
const AJUSTES: &str = "navegador://configuracion";

enum Evento {
    Barra(String),
    Atajo(usize, String),
    Carga(usize, bool, String),
    Titulo(usize, String),
    Nueva(String),
    Configuracion(usize, String),
    Actualizacion(Result<Option<updater::PendingUpdate>, String>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Buscador {
    #[default]
    Google,
    DuckDuckGo,
}

impl Buscador {
    fn id(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::DuckDuckGo => "duckduckgo",
        }
    }

    fn desde_id(id: &str) -> Option<Self> {
        match id {
            "google" => Some(Self::Google),
            "duckduckgo" => Some(Self::DuckDuckGo),
            _ => None,
        }
    }

    fn accion(self) -> &'static str {
        match self {
            Self::Google => "https://www.google.com/search",
            Self::DuckDuckGo => "https://duckduckgo.com/",
        }
    }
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
        if ruta
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("txt"))
            != Some(true)
        {
            continue;
        }
        if let Ok(texto) = fs::read_to_string(ruta) {
            reglas.add_filter_list(texto, ParseOptions::default());
            listas += 1;
        }
    }
    if listas == 0 {
        reglas.add_filter_list(
            include_str!("../filtros/easylist.txt").to_string(),
            ParseOptions::default(),
        );
        reglas.add_filter_list(
            include_str!("../filtros/easyprivacy.txt").to_string(),
            ParseOptions::default(),
        );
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
        let (Some(origen), Some(args)) = (origen, args) else {
            return Ok(());
        };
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
                    let vacia =
                        entorno.CreateWebResourceResponse(None, 403, w!("Blocked"), w!(""))?;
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
    buscador: Buscador,
    entorno: &ICoreWebView2Environment,
    id: usize,
    url: &str,
) -> wry::Result<WebView> {
    let (p1, p2, p3, p4) = (proxy.clone(), proxy.clone(), proxy.clone(), proxy.clone());
    let es_configuracion = url == AJUSTES;
    let configuracion_activa = Rc::new(Cell::new(es_configuracion));
    let configuracion_ipc = configuracion_activa.clone();
    let configuracion_carga = configuracion_activa.clone();
    let mut builder = WebViewBuilder::new()
        // Reutiliza el entorno de la barra: un solo proceso navegador, caché y cookies compartidos.
        .with_environment(entorno.clone())
        .with_bounds(areas(window).1);
    if url == INICIO {
        builder = builder.with_html(&pagina_inicio(buscador));
    } else if es_configuracion {
        builder = builder.with_html(&pagina_configuracion(buscador));
    }
    let vista = builder
        .with_hotkeys_zoom(true)
        .with_initialization_script(ATAJOS)
        // Filtra los anuncios de YouTube en la propia pagina, tambien dentro de iframes.
        .with_initialization_script_for_main_only(include_str!("youtube.js"), false)
        // Solo la página local de configuración puede enviar cambios; las páginas web solo atajos.
        .with_ipc_handler(move |m| {
            if let Some(k) = m.body().strip_prefix("k:") {
                let _ = p1.send_event(Evento::Atajo(id, k.to_string()));
            } else if configuracion_ipc.get() && m.uri().to_string() == "about:blank" {
                let _ = p1.send_event(Evento::Configuracion(id, m.body().clone()));
            }
        })
        .with_on_page_load_handler(move |fase, u| {
            if es_configuracion && matches!(fase, PageLoadEvent::Started) {
                configuracion_carga.set(u == "about:blank");
            }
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
    if url != INICIO && url != AJUSTES {
        vista.load_url(url)?;
    }
    Ok(vista)
}

// Crea el WebView de una pestaña solo cuando se necesita (al restaurar, las inactivas esperan).
fn asegurar_vista(
    pestanas: &mut [Pestana],
    i: usize,
    window: &Window,
    proxy: &EventLoopProxy<Evento>,
    motor: &Rc<Engine>,
    buscador: Buscador,
    entorno: &ICoreWebView2Environment,
) {
    if pestanas[i].vista.is_some() || pestanas[i].fallo {
        return;
    }
    let id = pestanas[i].id;
    let url = pestanas[i].url.clone();
    match crear_vista(window, proxy, motor, buscador, entorno, id, &url) {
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
    let dir =
        PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".into())).join("Navegador");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn pagina_inicio(buscador: Buscador) -> String {
    PAGINA_INICIO.replace("__SEARCH_ACTION__", buscador.accion())
}

fn pagina_configuracion(buscador: Buscador) -> String {
    CONFIGURACION_HTML.replace("__SEARCH_ENGINE__", buscador.id())
}

fn cargar_buscador() -> Buscador {
    let ruta = carpeta().join("configuracion.txt");
    match fs::read_to_string(ruta) {
        Ok(texto) => match texto.lines().find_map(|linea| linea.strip_prefix("motor=")) {
            Some(id) => match Buscador::desde_id(id) {
                Some(motor) => motor,
                None => {
                    eprintln!("Motor de búsqueda desconocido; se usará Google.");
                    Buscador::default()
                }
            },
            None => Buscador::default(),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Buscador::default(),
        Err(e) => {
            eprintln!("No se pudo leer la configuración: {e}; se usará Google.");
            Buscador::default()
        }
    }
}

fn guardar_buscador(buscador: Buscador) -> std::io::Result<()> {
    fs::write(
        carpeta().join("configuracion.txt"),
        format!("motor={}\n", buscador.id()),
    )
}

fn migrar_inicio_antiguo(sesion: &mut [(String, String)]) {
    for (url, titulo) in sesion {
        if url.trim_end_matches('/') == "https://duckduckgo.com" && titulo == "Nueva pestaña" {
            *url = INICIO.into();
        }
    }
}

fn url_pestana(actual: &str, cargada: &str) -> Option<String> {
    if actual == cargada || (actual == AJUSTES && cargada == "about:blank") {
        None
    } else {
        Some(cargada.into())
    }
}

// Cada línea del archivo: url, tabulador, título.
fn leer(nombre: &str) -> Vec<(String, String)> {
    let texto = fs::read_to_string(carpeta().join(nombre)).unwrap_or_default();
    texto
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(u, t)| (u.into(), t.into()))
        .collect()
}

fn guardar(nombre: &str, datos: &[(String, String)]) {
    let texto: String = datos
        .iter()
        .map(|(u, t)| format!("{u}\t{}\n", t.replace(['\n', '\r', '\t'], " ")))
        .collect();
    if let Err(e) = fs::write(carpeta().join(nombre), texto) {
        eprintln!("No se pudo guardar {nombre}: {e}");
    }
}

fn pares(datos: &[(String, String)]) -> String {
    let l: Vec<String> = datos
        .iter()
        .map(|(u, t)| format!("[{},{}]", cadena_js(u), cadena_js(t)))
        .collect();
    format!("[{}]", l.join(","))
}

// Dirección si parece una; si no, búsqueda con el motor elegido.
fn completar(texto: &str, buscador: Buscador) -> Option<String> {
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
        Some(format!("{}?q={}", buscador.accion(), codificar(texto)))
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
        .with_decorations(false)
        .with_resizable(true)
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
    migrar_inicio_antiguo(&mut sesion);
    if sesion.is_empty() {
        sesion.push((INICIO.into(), "Nueva pestaña".into()));
    }
    let mut buscador = cargar_buscador();
    // Las pestañas restauradas se crean sin WebView; solo la activa se carga al arrancar.
    let mut pestanas: Vec<Pestana> = sesion
        .into_iter()
        .enumerate()
        .map(|(id, (url, titulo))| Pestana {
            id,
            vista: None,
            url,
            titulo: if titulo.trim().is_empty() {
                "Nueva pestaña".into()
            } else {
                titulo
            },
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
    asegurar_vista(
        &mut pestanas,
        activa,
        &window,
        &proxy,
        &motor,
        buscador,
        &entorno,
    );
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
            Event::UserEvent(Evento::Configuracion(id, mensaje)) => {
                let Some(nuevo) = mensaje.strip_prefix("motor:").and_then(Buscador::desde_id)
                else {
                    return;
                };
                buscador = nuevo;
                let (guardado, resultado) = match guardar_buscador(nuevo) {
                    Ok(()) => (
                        true,
                        "Preferencia guardada en este dispositivo.".to_string(),
                    ),
                    Err(e) => {
                        eprintln!("No se pudo guardar la configuración: {e}");
                        (false, format!("No se pudo guardar la preferencia: {e}"))
                    }
                };
                if let Some(vista) = pestanas
                    .iter()
                    .find(|t| t.id == id)
                    .and_then(|t| t.vista.as_ref())
                {
                    let _ = vista.evaluate_script(&format!(
                        "informarConfiguracion({guardado},{})",
                        cadena_js(&resultado)
                    ));
                }
                return;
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
                        let _ = barra
                            .evaluate_script(&format!("errorActualizacion({})", cadena_js(&error)));
                    }
                }
                return;
            }
            Event::UserEvent(Evento::Carga(id, cargando, u)) => {
                if let Some(t) = pestanas.iter_mut().find(|t| t.id == id) {
                    t.cargando = cargando;
                    if let Some(url) = url_pestana(&t.url, &u) {
                        t.url = url;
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
                    "atras" => {
                        if let Some(v) = &t.vista {
                            let _ = unsafe { v.webview().GoBack() };
                        }
                    }
                    "adelante" => {
                        if let Some(v) = &t.vista {
                            let _ = unsafe { v.webview().GoForward() };
                        }
                    }
                    "detener" => {
                        if let Some(v) = &t.vista {
                            let _ = unsafe { v.webview().Stop() };
                        }
                    }
                    "recargar" => {
                        if let Some(v) = &t.vista {
                            let _ = v.reload();
                        }
                    }
                    "marcar" => {
                        if t.url != INICIO && t.url != AJUSTES {
                            let antes = marcadores.len();
                            marcadores.retain(|x| x.0 != t.url);
                            if antes == marcadores.len() {
                                marcadores.push((t.url.clone(), t.titulo.clone()));
                            }
                            guardar("marcadores.txt", &marcadores);
                            sugerencias = true;
                        }
                    }
                    "borrar" => {
                        if let Some(v) = &t.vista {
                            let _ = v.clear_all_browsing_data();
                        }
                        historial.clear();
                        guardar("historial.txt", &historial);
                        sugerencias = true;
                    }
                    otro => {
                        if let Some(id) = otro.strip_prefix("cerrar:").and_then(|x| x.parse().ok())
                        {
                            cerrar = Some(id);
                        } else if otro == "configuracion" {
                            if let Some(i) = pestanas.iter().position(|t| t.url == AJUSTES) {
                                activa = i;
                            } else {
                                abrir = Some(AJUSTES.into());
                            }
                        } else if let Some(id) = otro
                            .strip_prefix("ver:")
                            .and_then(|x| x.parse::<usize>().ok())
                        {
                            if let Some(i) = pestanas.iter().position(|t| t.id == id) {
                                activa = i;
                                pestanas[i].fallo = false;
                            }
                        } else if let Some((id, pos)) =
                            otro.strip_prefix("mover:").and_then(|x| x.split_once(':'))
                        {
                            if let (Ok(id), Ok(pos)) = (id.parse::<usize>(), pos.parse::<usize>()) {
                                reordenar(&mut pestanas, &mut activa, id, pos);
                                guardar_sesion = true;
                            }
                        } else if let Some(u) = otro
                            .strip_prefix("ir:")
                            .and_then(|texto| completar(texto, buscador))
                        {
                            if let Some(v) = &t.vista {
                                let _ = v.load_url(&u);
                                let _ = v.focus();
                            }
                        } else if otro == "window:minimize" {
                            window.set_minimized(true);
                        } else if otro == "window:maximize" {
                            window.set_maximized(!window.is_maximized());
                        } else if otro == "window:close" {
                            *control_flow = ControlFlow::Exit;
                            return;
                        } else if otro == "window:drag" {
                            let _ = window.drag_window();
                        }
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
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
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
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
        asegurar_vista(
            &mut pestanas,
            activa,
            &window,
            &proxy,
            &motor,
            buscador,
            &entorno,
        );
        // La pestaña activa queda normal; las inactivas y todo al minimizar pasan a bajo consumo.
        let ventana_visible = !minimizada;
        visibilidad(&barra, ventana_visible, &mut barra_visible);
        for (i, t) in pestanas.iter_mut().enumerate() {
            if let Some(v) = &t.vista {
                visibilidad(v, ventana_visible && i == activa, &mut t.visible);
            }
        }
        if guardar_sesion {
            let abiertas: Vec<(String, String)> = pestanas
                .iter()
                .map(|t| (t.url.clone(), t.titulo.clone()))
                .collect();
            guardar("sesion.txt", &abiertas);
        }
        if refrescar {
            let t = &pestanas[activa];
            window.set_title(&format!("{} - Navegador", t.titulo));
            let lista: Vec<String> = pestanas
                .iter()
                .map(|t| format!("[{},{}]", t.id, cadena_js(&t.titulo)))
                .collect();
            let direccion = if t.url == INICIO || t.url == AJUSTES {
                String::new()
            } else {
                t.url.clone()
            };
            let _ = barra.evaluate_script(&format!("maximizada({})", window.is_maximized()));
            let _ = barra.evaluate_script(&format!(
                "pintar([{}],{},{},{},{})",
                lista.join(","),
                t.id,
                cadena_js(&direccion),
                marcadores.iter().any(|x| x.0 == t.url),
                t.cargando
            ));
        }
        if pestanas[activa].url == INICIO {
            if let Some(vista) = &pestanas[activa].vista {
                let _ = vista.evaluate_script(&format!(
                    "actualizarAccionBusqueda({})",
                    cadena_js(buscador.accion())
                ));
            }
        }
        if sugerencias {
            let todo: Vec<_> = marcadores
                .iter()
                .chain(historial.iter().take(100))
                .cloned()
                .collect();
            let _ = barra.evaluate_script(&format!("sugerir({})", pares(&todo)));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nueva_pestana_muestra_accesos_solicitados_y_busca_con_google() {
        let html = pagina_inicio(Buscador::Google);
        for sitio in [
            "https://www.google.com/",
            "https://www.youtube.com/",
            "https://www.tiktok.com/",
            "https://mail.google.com/",
            "https://github.com/",
            "https://www.linkedin.com/",
        ] {
            assert!(html.contains(sitio), "falta el acceso {sitio}");
        }
        assert!(html.contains("action=\"https://www.google.com/search\""));
        assert!(!html.contains("duckduckgo.com"));
    }

    #[test]
    fn busqueda_usa_motor_configurado_y_conserva_direcciones() {
        assert_eq!(
            completar("hola mundo", Buscador::Google).as_deref(),
            Some("https://www.google.com/search?q=hola%20mundo")
        );
        assert_eq!(
            completar("hola mundo", Buscador::DuckDuckGo).as_deref(),
            Some("https://duckduckgo.com/?q=hola%20mundo")
        );
        assert_eq!(
            completar("ejemplo.com", Buscador::DuckDuckGo).as_deref(),
            Some("https://ejemplo.com")
        );
    }

    #[test]
    fn migra_solo_la_pestana_inicial_antigua() {
        let mut sesion = vec![
            ("https://duckduckgo.com/".into(), "Nueva pestaña".into()),
            ("https://duckduckgo.com/".into(), "DuckDuckGo".into()),
            ("https://example.com/".into(), "Nueva pestaña".into()),
        ];
        migrar_inicio_antiguo(&mut sesion);
        assert_eq!(sesion[0].0, INICIO);
        assert_eq!(sesion[1].0, "https://duckduckgo.com/");
        assert_eq!(sesion[2].0, "https://example.com/");
    }

    #[test]
    fn configura_url_logica_sin_perder_navegacion_desde_configuracion() {
        assert_eq!(url_pestana(AJUSTES, "about:blank"), None);
        assert_eq!(
            url_pestana(AJUSTES, "https://example.com/").as_deref(),
            Some("https://example.com/")
        );
    }

    #[test]
    fn configuracion_local_selecciona_el_motor_guardado() {
        assert!(pagina_configuracion(Buscador::Google).contains("selector.value='google'"));
        assert!(pagina_configuracion(Buscador::DuckDuckGo).contains("selector.value='duckduckgo'"));
        assert!(CONFIGURACION_HTML.contains("value=\"duckduckgo\">DuckDuckGo"));
    }

    #[test]
    fn bloquea_anuncios_conocidos() {
        let mut reglas = FilterSet::new(false);
        reglas.add_filter_list(
            include_str!("../filtros/easylist.txt").to_string(),
            ParseOptions::default(),
        );
        reglas.add_filter_list(
            include_str!("../filtros/easyprivacy.txt").to_string(),
            ParseOptions::default(),
        );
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
