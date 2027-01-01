mod extensions;
mod sidebar;
mod updater;
mod wallpaper;

use adblock::{
    Engine,
    lists::{FilterSet, ParseOptions},
    request::Request,
};
use extensions::{ExtensionRecord, InstalledExtension, PendingExtension};
use std::{borrow::Cow, cell::Cell, collections::HashMap, fs, path::PathBuf, rc::Rc};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon, Window, WindowBuilder},
};
use wallpaper::{FONDOS_INICIO, FondoInicio, FondoPersonalizado, TipoMediaFondo};
use webview2_com::{
    BrowserExtensionEnableCompletedHandler, BrowserExtensionRemoveCompletedHandler,
    FaviconChangedEventHandler, Microsoft::Web::WebView2::Win32::*,
    ProfileAddBrowserExtensionCompletedHandler, ProfileGetBrowserExtensionsCompletedHandler,
    TrySuspendCompletedHandler, WebResourceRequestedEventHandler, take_pwstr,
};
use windows::core::{Interface, PCWSTR, PWSTR, w};
use wry::{
    MemoryUsageLevel, NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder,
    WebViewBuilderExtWindows, WebViewExtWindows,
    dpi::{PhysicalPosition, PhysicalSize},
    http::{
        Method, Response, StatusCode, Uri,
        header::{CONTENT_TYPE, HeaderValue, X_CONTENT_TYPE_OPTIONS},
    },
};

const BARRA: &str = r#"<!doctype html><meta charset="utf-8">
<style>
:root{color-scheme:dark;--text:#e8edf6;--muted:#8794a8;--control-text:#c7d0df;--accent:#83b7ff;--focus:#78a9ff;--canvas:#272e3b;--surface:#202531;--surface-alt:#252b38;--control-bg:#1b202b;--chrome:var(--surface);--nav:var(--canvas);--tab:var(--surface-alt);--tab-active:#343d4d;--hover:#31394a;--input:var(--control-bg);--input-focus:#191e28;--border:#3a4557;--active-border:#414c60;--favicon-bg:#343d4d;--star:#ffc96a}
body[data-theme="claro"]{color-scheme:light;--text:#172033;--muted:#4b596f;--control-text:#40516a;--accent:#275d95;--focus:#1d5fa8;--canvas:#f4f6fa;--surface:#e8edf5;--surface-alt:#dfe5ef;--control-bg:#fff;--chrome:var(--surface);--nav:var(--canvas);--tab:var(--surface-alt);--tab-active:#fff;--hover:#dce3ee;--input:var(--control-bg);--input-focus:#fff;--border:#748397;--active-border:#748397;--favicon-bg:#e8edf5;--star:#815800}
*{box-sizing:border-box;margin:0;font:13px 'Segoe UI',sans-serif}
body{color:var(--text);background:var(--chrome);overflow:hidden;user-select:none}
button{display:inline-flex;align-items:center;justify-content:center;border:0;background:transparent;border-radius:9px;min-width:36px;height:36px;cursor:pointer;color:var(--control-text)}
button:hover{background:var(--hover);color:var(--text)}
button:focus-visible,input:focus-visible{outline:2px solid var(--focus);outline-offset:1px}
button:disabled{opacity:.55;cursor:default}
svg{width:18px;height:18px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
#chrome{position:relative;height:90px;background:var(--chrome)}
#tabs{display:flex;align-items:center;gap:4px;height:42px;padding:4px 7px 0}
.brand{display:flex;align-items:center;gap:7px;height:34px;min-width:0;padding:0 8px;flex:0 0 auto;color:var(--text);cursor:pointer}
.brand svg{width:22px;height:22px;color:var(--accent)}
.brand strong{font-size:12px;font-weight:600}
#tab-list{display:flex;align-items:center;gap:3px;flex:0 0 auto;min-width:0;height:36px;overflow-x:auto;overflow-y:hidden;scrollbar-width:thin;scrollbar-color:transparent transparent}
#tab-list[data-overflow="true"]{scrollbar-color:var(--muted) var(--tab)}
#tab-list::-webkit-scrollbar{height:3px}
#tab-list::-webkit-scrollbar-thumb{background:var(--muted);border-radius:3px}
.t{display:flex;align-items:center;gap:6px;flex:0 0 var(--tab-width,220px);width:var(--tab-width,220px);min-width:0;height:34px;padding:0 5px 0 10px;border:1px solid transparent;border-radius:9px;background:var(--tab)}
.t.a{background:var(--tab-active);border-color:var(--active-border)}
.t.arr{opacity:.55}
.t .page-icon{width:16px;height:16px;flex:0 0 16px;object-fit:contain;border-radius:4px;background:var(--favicon-bg)}
.t .page-fallback{color:var(--accent)}
.t .page-fallback svg{width:16px;height:16px}
.t .tab-title{flex:1;min-width:0;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;text-align:left;font-size:12px}
.t .tab-close{min-width:24px;width:24px;height:24px;border-radius:7px}
.t .tab-close svg{width:14px;height:14px}
#newtab{min-width:31px;width:31px;height:31px;border-radius:9px;color:var(--control-text)}
#drag-space{height:100%;min-width:4px;flex:1;cursor:default}
#window-controls{display:flex;align-items:center;height:42px;flex:0 0 auto}
.win{width:44px;height:38px;border-radius:7px}
.win.close:hover{background:#d43d4b}
.win.close:hover svg{color:white}
.restore-icon{display:none}
.maximized .max-icon{display:none}
.maximized .restore-icon{display:block}
#nav{display:flex;align-items:center;gap:5px;height:48px;padding:5px 9px 7px;background:var(--nav)}
.nav-button{flex:0 0 36px}
#url{flex:1;min-width:70px;height:34px;padding:0 15px;border:1px solid var(--border);border-radius:12px;background:var(--input);outline:0;font-size:13px;color:var(--text)}
#url:focus{border-color:var(--focus);background:var(--input-focus)}
#url::placeholder{color:var(--muted)}
#star.active{color:var(--star)}
@media(max-width:720px){.brand strong{display:none}.brand{padding:0 4px}.win{width:38px}}
 </style><body data-theme="__THEME__">
<div id="chrome">
 <div id="tabs">
  <button id="brand" class="brand" title="Menú principal" aria-label="Menú principal" aria-controls="browser-sidebar" aria-expanded="false">
   <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M4.5 8h8l4 7-4.5 5M19.5 8l-7 4-8-1"/></svg><strong>Navegador</strong>
  </button>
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
function ajustarPestanas(){
 const fila=$('tabs'),lista=$('tab-list'),cantidad=lista.children.length;
 if(!cantidad){lista.style.width='0px';lista.dataset.overflow='false';return}
 const estilo=getComputedStyle(fila),gapFila=parseFloat(estilo.columnGap)||0;
 const padding=(parseFloat(estilo.paddingLeft)||0)+(parseFloat(estilo.paddingRight)||0);
 const fijo=$('brand').getBoundingClientRect().width+$('newtab').offsetWidth+
  (parseFloat(getComputedStyle($('drag-space')).minWidth)||0)+$('window-controls').offsetWidth;
 const disponible=Math.max(0,fila.clientWidth-padding-fijo-gapFila*4);
 const gapPestana=parseFloat(getComputedStyle(lista).columnGap)||0;
 const ancho=Math.max(92,Math.min(280,Math.floor((disponible-gapPestana*(cantidad-1))/cantidad)));
 const contenido=cantidad*ancho+gapPestana*(cantidad-1);
 lista.style.setProperty('--tab-width',ancho+'px');
 lista.style.width=Math.min(disponible,contenido)+'px';
 lista.dataset.overflow=contenido>disponible?'true':'false';
 const activa=lista.querySelector('.t.a');
 if(activa)activa.scrollIntoView({block:'nearest',inline:'nearest'});
}
new ResizeObserver(ajustarPestanas).observe($('tabs'));
function iconoPagina(favicon){
 const fallback=document.createElement('span');fallback.className='page-icon page-fallback';fallback.innerHTML=icons.page;
 if(!favicon)return fallback;
 try{
  const uri=new URL(favicon);
  if(uri.protocol!=='https:'&&uri.protocol!=='http:')return fallback;
  const image=document.createElement('img');image.className='page-icon';image.alt='';image.draggable=false;
  image.onerror=()=>image.replaceWith(fallback);image.src=uri.href;return image
 }catch(_){return fallback}
}
function menuExpanded(open){$('brand').setAttribute('aria-expanded',open?'true':'false')}
function pintar(tabs,activa,dir,marcado,carga){
 if(arrastre){pendiente=[tabs,activa,dir,marcado,carga];return}
 $('tab-list').replaceChildren(...tabs.map(([id,t,favicon])=>{const d=document.createElement('div');d.className='t'+(id===activa?' a':'');d.dataset.id=id;d.setAttribute('role','tab');d.setAttribute('aria-selected',id===activa?'true':'false');d.title=t;
  const icon=iconoPagina(favicon),s=document.createElement('span');s.className='tab-title';s.textContent=t;d.append(icon,s,botonIcono('cerrar:'+id,'Cerrar pestaña',icons.close,'tab-close'));
  d.onclick=()=>{if(Date.now()<evitarClickHasta)return;send('ver:'+id)};
  d.onpointerdown=e=>{if(e.button!==0||e.target.closest('button'))return;arrastre={id,d,iniX:e.clientX,movido:false}};
  return d}));
 ajustarPestanas();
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
function actualizarApariencia(tema){document.body.dataset.theme=tema}
document.querySelectorAll('[data-m]').forEach(b=>b.onclick=()=>send(b.dataset.m));
$('newtab').onclick=()=>send('nueva');
$('brand').onclick=e=>{e.stopPropagation();send('menu:toggle')};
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
:root{color-scheme:dark;--text:#edf3ff;--muted:#aebbd0;--subtle:#9eacc0;--accent:#9bc8ff;--focus:#78a9ff;--canvas:#111722;--surface:#202a39;--surface-alt:#33445b;--control-bg:#35455b;--search-bg:var(--surface);--border:#ffffff20;--control-hover:#466385;--control-text:#e8f2ff;--tile-bg:#1c2634;--tile-border:#ffffff24;--tile-hover-bg:#263449;--tile-hover-border:#8ab9f866;--icon-bg:var(--surface-alt);--icon-border:#ffffff1c;--wallpaper-tint:radial-gradient(ellipse at 50% 50%,rgba(13,19,29,.90) 0%,rgba(13,19,29,.78) 48%,rgba(13,19,29,.22) 100%)}
body[data-theme="claro"]{color-scheme:light;--text:#172033;--muted:#4b596f;--subtle:#4b596f;--accent:#315b87;--focus:#1d5fa8;--canvas:#f3f6fb;--surface:#fff;--surface-alt:#eaf0f7;--control-bg:#dbe7f6;--search-bg:var(--surface);--border:#748397;--control-hover:#c6d9f0;--control-text:#294361;--tile-bg:var(--surface);--tile-border:#748397;--tile-hover-bg:#fff;--tile-hover-border:#356b9f;--icon-bg:var(--surface-alt);--icon-border:#748397;--wallpaper-tint:radial-gradient(ellipse at 50% 50%,rgba(255,255,255,.92) 0%,rgba(255,255,255,.82) 48%,rgba(255,255,255,.18) 100%)}
*{box-sizing:border-box}
body{position:relative;isolation:isolate;min-height:100vh;margin:0;color:var(--text);font:15px 'Segoe UI',sans-serif;background:radial-gradient(ellipse at 50% 20%,#263b58 0,transparent 44%),radial-gradient(ellipse at 8% 100%,#183b3d 0,transparent 38%),#111722}
body[data-fondo="aurora"]{background:radial-gradient(ellipse at 50% 20%,#263b58 0,transparent 44%),radial-gradient(ellipse at 8% 100%,#183b3d 0,transparent 38%),#111722}
body[data-fondo="bosque"]{background:radial-gradient(ellipse at 50% 10%,#315b48 0,transparent 43%),radial-gradient(ellipse at 4% 100%,#264c43 0,transparent 40%),#111a18}
body[data-fondo="grafito"]{background:radial-gradient(ellipse at 50% 0,#343b48 0,transparent 48%),#17191f}
body[data-fondo="oceano"]{background:radial-gradient(ellipse at 12% 12%,#15536b 0,transparent 45%),radial-gradient(ellipse at 88% 100%,#163e56 0,transparent 42%),#111d2a}
body[data-fondo="desierto"]{background:radial-gradient(ellipse at 80% 10%,#70502e 0,transparent 46%),radial-gradient(ellipse at 8% 100%,#533724 0,transparent 42%),#241b17}
body[data-fondo="lavanda"]{background:radial-gradient(ellipse at 50% 5%,#493766 0,transparent 46%),radial-gradient(ellipse at 0 100%,#30294c 0,transparent 45%),#1b1927}
body[data-fondo="atardecer"]{background:radial-gradient(ellipse at 50% 0,#87474a 0,transparent 48%),radial-gradient(ellipse at 90% 100%,#57405c 0,transparent 42%),#211923}
body[data-fondo="nebulosa"]{background:radial-gradient(ellipse at 80% 12%,#49357c 0,transparent 44%),radial-gradient(ellipse at 10% 90%,#174a55 0,transparent 40%),#101625}
body[data-fondo="nieve"]{background:radial-gradient(ellipse at 20% 0,#405d72 0,transparent 46%),radial-gradient(ellipse at 90% 100%,#394b62 0,transparent 42%),#17212c}
body[data-fondo="coral"]{background:radial-gradient(ellipse at 80% 10%,#874554 0,transparent 46%),radial-gradient(ellipse at 8% 100%,#2b5a59 0,transparent 42%),#1d202c}
body[data-theme="claro"][data-fondo="aurora"]{background:radial-gradient(ellipse at 50% 20%,#d7e8ff 0,transparent 48%),radial-gradient(ellipse at 8% 100%,#d3eee4 0,transparent 42%),#f3f6fb}
body[data-theme="claro"][data-fondo="bosque"]{background:radial-gradient(ellipse at 50% 10%,#d5ead8 0,transparent 46%),#f1f6f0}
body[data-theme="claro"][data-fondo="grafito"]{background:radial-gradient(ellipse at 50% 0,#e1e5ec 0,transparent 50%),#f3f4f6}
body[data-theme="claro"][data-fondo="oceano"]{background:radial-gradient(ellipse at 12% 12%,#c8e4f0 0,transparent 48%),#f0f7fa}
body[data-theme="claro"][data-fondo="desierto"]{background:radial-gradient(ellipse at 80% 10%,#f2dfc0 0,transparent 48%),#faf5eb}
body[data-theme="claro"][data-fondo="lavanda"]{background:radial-gradient(ellipse at 50% 5%,#e2d9f4 0,transparent 48%),#f7f4fc}
body[data-theme="claro"][data-fondo="atardecer"]{background:radial-gradient(ellipse at 50% 0,#f4d4c6 0,transparent 50%),#fcf3ef}
body[data-theme="claro"][data-fondo="nebulosa"]{background:radial-gradient(ellipse at 80% 12%,#dedaf4 0,transparent 46%),#f5f4fc}
body[data-theme="claro"][data-fondo="nieve"]{background:radial-gradient(ellipse at 20% 0,#d6e8f3 0,transparent 48%),#f2f8fb}
body[data-theme="claro"][data-fondo="coral"]{background:radial-gradient(ellipse at 80% 10%,#f5d5d1 0,transparent 48%),#fff4ef}
#wallpaper-video,#wallpaper-image,#wallpaper-overlay{position:fixed;inset:0;width:100%;height:100%;pointer-events:none}
#wallpaper-video{z-index:-1;object-fit:cover}
#wallpaper-image{z-index:0;background-position:center;background-size:cover;background-repeat:no-repeat}
#wallpaper-overlay{z-index:0}
body[data-wallpaper-kind="video-local"] #wallpaper-overlay{background:rgba(13,19,29,.74)}
body[data-theme="claro"][data-wallpaper-kind="video-local"] #wallpaper-overlay{background:rgba(255,255,255,.84)}
main{position:relative;z-index:1;width:min(760px,100%);margin:0 auto;padding:clamp(48px,12vh,112px) 24px 56px}
.intro{text-align:center;margin-bottom:27px}
.mark{display:grid;place-items:center;width:48px;height:48px;margin:0 auto 20px;border:1px solid #ffffff24;border-radius:17px;background:linear-gradient(145deg,#76aaff,#53d1c1);box-shadow:0 10px 30px #0004}
.mark svg{width:25px;height:25px;fill:none;stroke:#102234;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
h1{margin:0;font-size:30px;font-weight:650;letter-spacing:-.6px}
.intro p{margin:10px 0 0;color:var(--muted)}
.search{display:flex;align-items:center;gap:12px;height:54px;padding:0 14px;border:1px solid var(--border);border-radius:16px;background:var(--search-bg);box-shadow:0 14px 34px #0003}
.search:focus-within{border-color:var(--focus)}
.search button:focus-visible{outline:2px solid var(--focus);outline-offset:2px}
.search>svg{width:20px;height:20px;flex:0 0 auto;fill:none;stroke:var(--muted);stroke-width:1.8;stroke-linecap:round}
.search input{flex:1;min-width:0;border:0;outline:0;background:transparent;color:var(--text);font:15px 'Segoe UI',sans-serif}
.search input::placeholder{color:var(--subtle)}
.search button{display:grid;place-items:center;width:36px;height:36px;border:0;border-radius:11px;background:var(--control-bg);color:var(--control-text);cursor:pointer}
.search button:hover{background:var(--control-hover)}
.search button svg{width:18px;height:18px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.label{margin:36px 0 14px;color:var(--muted);font-size:12px;font-weight:600;letter-spacing:.08em;text-transform:uppercase}
.shortcuts{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}
.tile{display:flex;align-items:center;gap:13px;min-height:78px;padding:13px 15px;border:1px solid var(--tile-border);border-radius:15px;background:var(--tile-bg);color:var(--text);text-decoration:none;transition:transform .15s,border-color .15s,background .15s}
.tile:hover{transform:translateY(-2px);border-color:var(--tile-hover-border);background:var(--tile-hover-bg)}
.tile-icon{display:grid;place-items:center;width:42px;height:42px;flex:0 0 auto;border:1px solid var(--icon-border);border-radius:13px;background:var(--icon-bg);color:var(--accent)}
.tile:nth-child(2) .tile-icon{color:#ff9b9b}.tile:nth-child(3) .tile-icon{color:#f2a9df}.tile:nth-child(4) .tile-icon{color:#ffb0a5}.tile:nth-child(5) .tile-icon{color:#a5d6ff}.tile:nth-child(6) .tile-icon{color:#9ee1ca}
.tile-icon svg{width:21px;height:21px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
body[data-theme="claro"] .tile .tile-icon{color:var(--accent)}
.tile-copy{min-width:0}.tile-copy strong{display:block;font-size:14px;font-weight:600}.tile-copy small{display:block;margin-top:4px;color:var(--muted);font-size:11px}
#wallpaper-status{margin:12px 0 0;color:var(--muted);font-size:12px;text-align:center}
#wallpaper-status[hidden]{display:none}
@media(max-width:560px){.shortcuts{grid-template-columns:repeat(2,minmax(0,1fr))}main{padding-top:44px}h1{font-size:25px}.tile{gap:10px;padding:11px}}
</style></head><body data-theme="__THEME__" data-fondo="__BACKGROUND__">
<video id="wallpaper-video" autoplay muted loop playsinline hidden></video><div id="wallpaper-image" hidden aria-hidden="true"></div><div id="wallpaper-overlay" aria-hidden="true"></div>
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
  <p id="wallpaper-status" role="status" aria-live="polite" hidden></p>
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
  <script>
function actualizarAccionBusqueda(accion){document.getElementById('home-search').action=accion}
const videoFondo=document.getElementById('wallpaper-video'), imagenFondo=document.getElementById('wallpaper-image'), estadoFondo=document.getElementById('wallpaper-status');
let fuenteActiva='', solicitudFondo=0;
function restaurarFondo(mensaje,solicitud){
 if(solicitud!==solicitudFondo)return;
 videoFondo.pause();videoFondo.removeAttribute('src');videoFondo.hidden=true;
 imagenFondo.style.backgroundImage='';imagenFondo.hidden=true;
 delete document.body.dataset.wallpaperKind;
 fuenteActiva='';
 estadoFondo.textContent=mensaje;estadoFondo.hidden=false;
}
function actualizarApariencia(tema,fondo,tipo,fuente){
 document.body.dataset.theme=tema;
 document.body.dataset.fondo=fondo;
 const clave=tipo+'\n'+fuente;
 if(clave===fuenteActiva)return;
 fuenteActiva=clave;
 const solicitud=++solicitudFondo;
 if(tipo==='imagen-local'||tipo==='imagen-wallhaven'){
  const imagen=new Image();
  imagen.onload=()=>{
   if(solicitud!==solicitudFondo)return;
   document.body.dataset.wallpaperKind=tipo;
   imagenFondo.style.backgroundImage='var(--wallpaper-tint),url('+JSON.stringify(fuente)+')';
   imagenFondo.hidden=false;
   estadoFondo.hidden=true
  };
  imagen.onerror=()=>restaurarFondo('No se pudo cargar la imagen; se conserva el tema elegido.',solicitud);
  imagen.src=fuente
 }else if(tipo==='video-local'){
  videoFondo.onloadeddata=()=>{
   if(solicitud!==solicitudFondo)return;
   document.body.dataset.wallpaperKind=tipo;videoFondo.hidden=false;
   videoFondo.play().catch(()=>restaurarFondo('Este vídeo no se puede reproducir; se conserva el tema elegido.',solicitud))
  };
  videoFondo.onerror=()=>restaurarFondo('No se pudo reproducir el vídeo; se conserva el tema elegido.',solicitud);
  videoFondo.src=fuente;videoFondo.load()
 }else{
  videoFondo.pause();videoFondo.removeAttribute('src');videoFondo.hidden=true;
  imagenFondo.style.backgroundImage='';imagenFondo.hidden=true;
  delete document.body.dataset.wallpaperKind;
  estadoFondo.hidden=true;fuenteActiva=clave
 }
}
actualizarApariencia(document.body.dataset.theme,document.body.dataset.fondo,__WALLPAPER_KIND__,__WALLPAPER_SOURCE__);
  </script>
</body></html>"#;

const CONFIGURACION_HTML: &str = r#"<!doctype html>
<html lang="es"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Configuración</title>
<style>
:root{color-scheme:dark;--text:#edf3ff;--muted:#aebbd0;--accent:#91bfff;--canvas:#111722;--surface:#1c2634;--surface-alt:#263244;--control-bg:#151d29;--border:#ffffff1a;--input:var(--control-bg);--input-text:#f3f6fc;--focus:#78a9ff;--success:#9de0c8;--error:#ff9a9a;--page-background:radial-gradient(ellipse at 18% 0,#263b58 0,transparent 42%),#111722}
body[data-theme="claro"]{color-scheme:light;--text:#172033;--muted:#4b596f;--accent:#275d95;--canvas:#f3f6fb;--surface:#fff;--surface-alt:#eef2f7;--control-bg:#fff;--border:#748397;--input:var(--control-bg);--input-text:#172033;--focus:#1d5fa8;--success:#176b4b;--error:#a12626;--page-background:radial-gradient(ellipse at 18% 0,#d7e8ff 0,transparent 42%),#f3f6fb}
*{box-sizing:border-box}
body{min-height:100vh;margin:0;padding:54px 24px;color:var(--text);font:15px 'Segoe UI',sans-serif;background:var(--page-background)}
main{width:min(720px,100%);margin:0 auto}.eyebrow{color:var(--accent);font-size:12px;font-weight:650;letter-spacing:.1em;text-transform:uppercase}
body[data-theme="claro"] .eyebrow{color:var(--accent)}
h1{margin:10px 0 8px;font-size:30px;letter-spacing:-.5px}main>p{margin:0;color:#aebbd0;line-height:1.6}
.card{margin-top:30px;padding:24px;border:1px solid var(--border);border-radius:18px;background:var(--surface);box-shadow:0 18px 45px #0003}
h2{margin:0 0 8px;font-size:17px}.hint{margin:0 0 18px;color:#aebbd0;font-size:13px;line-height:1.5}
label{display:block;margin-bottom:8px;font-size:13px;font-weight:600}
main>p,.hint,#status{color:var(--muted)}
select{width:min(360px,100%);height:42px;padding:0 12px;border:1px solid var(--border);border-radius:10px;background:var(--control-bg);color:var(--input-text);font:14px 'Segoe UI',sans-serif}
select:focus-visible{outline:2px solid var(--focus);outline-offset:2px}
#status{min-height:22px;margin:13px 0 0;font-size:12px}#status.error{color:var(--error)}#status.ok{color:var(--success)}
</style></head><body data-theme="__THEME__">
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
function actualizarApariencia(tema){document.body.dataset.theme=tema}
selector.value='__SEARCH_ENGINE__';
selector.addEventListener('change',()=>{estado.className='';estado.textContent='Guardando…';window.ipc.postMessage('motor:'+selector.value)});
</script></body></html>"#;

const ATAJOS: &str = r#"addEventListener('keydown',e=>{const k=e.key.toLowerCase();
if(e.isTrusted&&e.ctrlKey&&'ltw'.includes(k)){e.preventDefault();window.ipc.postMessage('k:'+(k==='t'&&e.shiftKey?'T':k))}},true);"#;

const ALTO_BARRA: f64 = 90.0;
const ANCHO_LATERAL: f64 = 260.0;
const INICIO: &str = "about:blank";
const AJUSTES: &str = "navegador://configuracion";
const EDGE_ADDONS_URL: &str = "https://microsoftedge.microsoft.com/addons/";

enum Evento {
    Barra(String),
    Atajo(usize, String),
    Carga(usize, bool, String),
    Titulo(usize, String),
    Favicon(usize, Option<String>),
    Nueva(String),
    Configuracion(usize, String),
    Actualizacion(Result<Option<updater::PendingUpdate>, String>),
    ExtensionPreview(Result<PendingExtension, String>),
    ExtensionStaged(Result<(PendingExtension, PathBuf), String>),
    ExtensionList(Result<Vec<InstalledExtension>, String>),
    ExtensionChanged {
        id: String,
        action: String,
        result: Result<Option<ExtensionRecord>, String>,
    },
    WallpaperImported(Result<FondoPersonalizado, String>),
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tema {
    #[default]
    Oscuro,
    Claro,
}

impl Tema {
    fn id(self) -> &'static str {
        match self {
            Self::Oscuro => "oscuro",
            Self::Claro => "claro",
        }
    }

    fn desde_id(id: &str) -> Option<Self> {
        match id {
            "oscuro" => Some(Self::Oscuro),
            "claro" => Some(Self::Claro),
            _ => None,
        }
    }
}

struct Pestana {
    id: usize,
    vista: Option<WebView>,
    url: String,
    titulo: String,
    favicon: Option<String>,
    cargando: bool,
    visible: bool,
    fallo: bool,
}

fn enviar_favicon(webview: &ICoreWebView2_15, proxy: &EventLoopProxy<Evento>, id: usize) {
    let mut uri = PWSTR::null();
    if unsafe { webview.FaviconUri(&mut uri) }.is_ok() {
        let uri = take_pwstr(uri);
        let _ = proxy.send_event(Evento::Favicon(id, (!uri.is_empty()).then_some(uri)));
    }
}

fn registrar_favicon(vista: &WebView, proxy: &EventLoopProxy<Evento>, id: usize) {
    let Ok(webview) = vista.webview().cast::<ICoreWebView2_15>() else {
        return;
    };
    let proxy_favicon = proxy.clone();
    let handler = FaviconChangedEventHandler::create(Box::new(move |sender, _| {
        if let Some(sender) = sender
            && let Ok(webview) = sender.cast::<ICoreWebView2_15>()
        {
            enviar_favicon(&webview, &proxy_favicon, id);
        }
        Ok(())
    }));
    let mut token = 0;
    if let Err(error) = unsafe { webview.add_FaviconChanged(&handler, &mut token) } {
        eprintln!("No se pudo observar el favicon de la pestaña: {error}");
        return;
    }
    enviar_favicon(&webview, proxy, id);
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

fn alto_barra(total_height: u32, scale_factor: f64) -> u32 {
    ((ALTO_BARRA * scale_factor).round() as u32).min(total_height)
}

fn ancho_lateral(total_width: u32, scale_factor: f64, abierto: bool) -> u32 {
    if !abierto {
        return 0;
    }
    let deseado = (ANCHO_LATERAL * scale_factor).round() as u32;
    let maximo = ((total_width as f64) * 0.45).floor().max(1.0) as u32;
    deseado.min(maximo).min(total_width)
}

fn areas(window: &Window, lateral_abierto: bool) -> (Rect, Rect) {
    let total = window.inner_size();
    let alto = alto_barra(total.height, window.scale_factor());
    let lateral = ancho_lateral(total.width, window.scale_factor(), lateral_abierto);
    let barra = Rect {
        position: PhysicalPosition::new(0, 0).into(),
        size: PhysicalSize::new(total.width, alto).into(),
    };
    let pagina = Rect {
        position: PhysicalPosition::new(lateral as i32, alto as i32).into(),
        size: PhysicalSize::new(
            total.width.saturating_sub(lateral),
            total.height.saturating_sub(alto),
        )
        .into(),
    };
    (barra, pagina)
}

fn lateral_bounds(window: &Window) -> Rect {
    let total = window.inner_size();
    let alto = alto_barra(total.height, window.scale_factor());
    Rect {
        position: PhysicalPosition::new(0, alto as i32).into(),
        size: PhysicalSize::new(
            ancho_lateral(total.width, window.scale_factor(), true),
            total.height.saturating_sub(alto),
        )
        .into(),
    }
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
            if url.starts_with("http://wallpaper.localhost/") {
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
    tema: Tema,
    fondo: FondoInicio,
    fondo_personalizado: Option<&FondoPersonalizado>,
    token_fondo: &str,
    entorno: &ICoreWebView2Environment,
    id: usize,
    url: &str,
    panel_abierto: bool,
) -> wry::Result<WebView> {
    let (p1, p2, p3, p4) = (proxy.clone(), proxy.clone(), proxy.clone(), proxy.clone());
    let es_configuracion = url == AJUSTES;
    let configuracion_activa = Rc::new(Cell::new(es_configuracion));
    let configuracion_ipc = configuracion_activa.clone();
    let configuracion_carga = configuracion_activa.clone();
    let mut builder = WebViewBuilder::new()
        // Reutiliza el entorno de la barra: un solo proceso navegador, caché y cookies compartidos.
        .with_environment(entorno.clone())
        .with_bounds(areas(window, panel_abierto).1);
    if url == INICIO {
        let directorio_fondos = carpeta().join("Fondos");
        let html_inicio = pagina_inicio(buscador, tema, fondo, fondo_personalizado);
        let token_fondo = token_fondo.to_string();
        let url_inicio = format!("wallpaper://localhost/{token_fondo}/index.html");
        builder = builder.with_asynchronous_custom_protocol(
            "wallpaper".into(),
            move |_webview_id, request, responder| {
                let uri = request.uri().clone();
                let method = request.method().clone();
                let directorio_fondos = directorio_fondos.clone();
                let token_fondo = token_fondo.clone();
                let html_inicio = html_inicio.clone();
                std::thread::spawn(move || {
                    let head = method == Method::HEAD;
                    let respuesta =
                        if es_favicon_automatico(&uri) && (method == Method::GET || head) {
                            wallpaper_response(StatusCode::NO_CONTENT, "image/x-icon", Vec::new())
                        } else if method == Method::GET || head {
                            match nombre_fondo_uri(&uri, &token_fondo)
                                .ok_or_else(|| "Ruta local no válida".to_string())
                                .and_then(|nombre| {
                                    if nombre == "index.html" {
                                        Ok(wallpaper_response(
                                            StatusCode::OK,
                                            "text/html; charset=utf-8",
                                            if head {
                                                Vec::new()
                                            } else {
                                                html_inicio.into_bytes()
                                            },
                                        ))
                                    } else {
                                        wallpaper::leer_fondo_local(nombre, &directorio_fondos).map(
                                            |asset| {
                                                wallpaper_response(
                                                    StatusCode::OK,
                                                    asset.content_type,
                                                    if head { Vec::new() } else { asset.bytes },
                                                )
                                            },
                                        )
                                    }
                                }) {
                                Ok(response) => response,
                                Err(error) => {
                                    eprintln!("No se pudo servir el fondo local: {error}");
                                    wallpaper_response(
                                        StatusCode::NOT_FOUND,
                                        "text/plain; charset=utf-8",
                                        b"Fondo no disponible".to_vec(),
                                    )
                                }
                            }
                        } else {
                            wallpaper_response(
                                StatusCode::NOT_FOUND,
                                "text/plain; charset=utf-8",
                                b"Fondo no disponible".to_vec(),
                            )
                        };
                    responder.respond(respuesta);
                });
            },
        );
        builder = builder.with_url(url_inicio);
    } else if es_configuracion {
        builder = builder.with_html(&pagina_configuracion(buscador, tema));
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
    registrar_favicon(&vista, proxy, id);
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
    tema: Tema,
    fondo: FondoInicio,
    fondo_personalizado: Option<&FondoPersonalizado>,
    token_fondo: &str,
    entorno: &ICoreWebView2Environment,
    panel_abierto: bool,
) {
    if pestanas[i].vista.is_some() || pestanas[i].fallo {
        return;
    }
    let id = pestanas[i].id;
    let url = pestanas[i].url.clone();
    match crear_vista(
        window,
        proxy,
        motor,
        buscador,
        tema,
        fondo,
        fondo_personalizado,
        token_fondo,
        entorno,
        id,
        &url,
        panel_abierto,
    ) {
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

fn version_runtime(entorno: &ICoreWebView2Environment) -> Result<String, String> {
    let mut valor = PWSTR(std::ptr::null_mut());
    unsafe { entorno.BrowserVersionString(&mut valor) }
        .map_err(|error| format!("No se pudo consultar la versión de WebView2: {error}"))?;
    let version = take_pwstr(valor);
    if version.is_empty() {
        return Err("WebView2 devolvió una versión vacía.".into());
    }
    Ok(version)
}

fn runtime_admite_extensiones(version: &str) -> bool {
    let mut partes = version.split('.').take(4).map(str::parse::<u32>);
    let Some(Ok(major)) = partes.next() else {
        return false;
    };
    let Some(Ok(minor)) = partes.next() else {
        return false;
    };
    let Some(Ok(build)) = partes.next() else {
        return false;
    };
    let Some(Ok(revision)) = partes.next() else {
        return false;
    };
    (major, minor, build, revision) >= (120, 0, 2210, 55)
}

fn perfil_extensiones(barra: &WebView) -> Result<ICoreWebView2Profile7, String> {
    let webview = barra
        .webview()
        .cast::<ICoreWebView2_13>()
        .map_err(|error| format!("El runtime WebView2 no ofrece acceso al perfil: {error}"))?;
    let perfil = unsafe { webview.Profile() }
        .map_err(|error| format!("No se pudo abrir el perfil WebView2: {error}"))?;
    perfil.cast::<ICoreWebView2Profile7>().map_err(|_| {
        "Este WebView2 Runtime no expone Profile7; se requiere 120.0.2210.55 o posterior.".into()
    })
}

fn extension_id(extension: &ICoreWebView2BrowserExtension) -> windows::core::Result<String> {
    let mut value = PWSTR(std::ptr::null_mut());
    unsafe { extension.Id(&mut value)? };
    Ok(take_pwstr(value))
}

fn extension_nombre(extension: &ICoreWebView2BrowserExtension) -> windows::core::Result<String> {
    let mut value = PWSTR(std::ptr::null_mut());
    unsafe { extension.Name(&mut value)? };
    Ok(take_pwstr(value))
}

fn snapshot_extension(
    extension: &ICoreWebView2BrowserExtension,
    registro: &HashMap<String, ExtensionRecord>,
) -> windows::core::Result<InstalledExtension> {
    let id = extension_id(extension)?;
    let name = extension_nombre(extension)?;
    let mut enabled = windows::core::BOOL(0);
    unsafe { extension.IsEnabled(&mut enabled)? };
    let metadata = registro.get(&id);
    Ok(InstalledExtension {
        id,
        name,
        enabled: enabled.as_bool(),
        source: metadata.map(|record| record.source.clone()),
        version: metadata.map(|record| record.version.clone()),
        permissions: metadata
            .map(|record| record.permissions.clone())
            .unwrap_or_default(),
        sha256: metadata.map(|record| record.sha256.clone()),
    })
}

fn solicitar_lista_extensiones(
    barra: &WebView,
    proxy: &EventLoopProxy<Evento>,
    registro: &HashMap<String, ExtensionRecord>,
) -> Result<(), String> {
    let perfil = perfil_extensiones(barra)?;
    let registro = registro.clone();
    let proxy_resultado = proxy.clone();
    let handler =
        ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |resultado, lista| {
            let extensiones = (|| -> windows::core::Result<Vec<InstalledExtension>> {
                resultado?;
                let Some(lista) = lista else {
                    return Err(windows::core::Error::new(
                        windows::core::HRESULT(0x80004003u32 as i32),
                        "WebView2 no devolvió la lista de extensiones",
                    ));
                };
                let mut count = 0;
                unsafe { lista.Count(&mut count)? };
                let mut extensiones = Vec::with_capacity(count as usize);
                for index in 0..count {
                    let extension = unsafe { lista.GetValueAtIndex(index)? };
                    extensiones.push(snapshot_extension(&extension, &registro)?);
                }
                Ok(extensiones)
            })()
            .map_err(|error| error.to_string());
            let _ = proxy_resultado.send_event(Evento::ExtensionList(extensiones));
            Ok(())
        }));
    unsafe { perfil.GetBrowserExtensions(&handler) }
        .map_err(|error| format!("No se pudo enumerar las extensiones: {error}"))
}

fn cambiar_extension(
    barra: &WebView,
    proxy: &EventLoopProxy<Evento>,
    id: String,
    habilitada: Option<bool>,
) -> Result<(), String> {
    let perfil = perfil_extensiones(barra)?;
    let accion = habilitada
        .map(|enabled| if enabled { "habilitar" } else { "deshabilitar" })
        .unwrap_or("quitar")
        .to_string();
    let id_busqueda = id.clone();
    let proxy_lista = proxy.clone();
    let handler =
        ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |resultado, lista| {
            let encontro = (|| -> windows::core::Result<bool> {
                resultado?;
                let Some(lista) = lista else {
                    return Err(windows::core::Error::new(
                        windows::core::HRESULT(0x80004003u32 as i32),
                        "WebView2 no devolvió la lista de extensiones",
                    ));
                };
                let mut count = 0;
                unsafe { lista.Count(&mut count)? };
                for index in 0..count {
                    let extension = unsafe { lista.GetValueAtIndex(index)? };
                    if extension_id(&extension)? != id_busqueda {
                        continue;
                    }
                    let proxy_final = proxy_lista.clone();
                    let id_final = id_busqueda.clone();
                    let accion_final = accion.clone();
                    let completar = move |result: windows::core::Result<()>| {
                        let _ = proxy_final.send_event(Evento::ExtensionChanged {
                            id: id_final,
                            action: accion_final,
                            result: result.map(|()| None).map_err(|error| error.to_string()),
                        });
                        Ok(())
                    };
                    match habilitada {
                        Some(enabled) => {
                            let callback =
                                BrowserExtensionEnableCompletedHandler::create(Box::new(completar));
                            unsafe { extension.Enable(enabled, &callback)? };
                        }
                        None => {
                            let callback =
                                BrowserExtensionRemoveCompletedHandler::create(Box::new(completar));
                            unsafe { extension.Remove(&callback)? };
                        }
                    }
                    return Ok(true);
                }
                Ok(false)
            })();

            match encontro {
                Ok(true) => {}
                Ok(false) => {
                    let _ = proxy_lista.send_event(Evento::ExtensionChanged {
                        id: id_busqueda,
                        action: accion,
                        result: Err("No se encontró esa extensión en el perfil actual.".into()),
                    });
                }
                Err(error) => {
                    let _ = proxy_lista.send_event(Evento::ExtensionChanged {
                        id: id_busqueda,
                        action: accion,
                        result: Err(error.to_string()),
                    });
                }
            }
            Ok(())
        }));
    unsafe { perfil.GetBrowserExtensions(&handler) }
        .map_err(|error| format!("No se pudo consultar el perfil de extensiones: {error}"))
}

fn instalar_extension(
    barra: &WebView,
    proxy: &EventLoopProxy<Evento>,
    pending: PendingExtension,
    staged_path: PathBuf,
) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;

    let perfil = perfil_extensiones(barra)?;
    let ruta: Vec<u16> = staged_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let proxy_final = proxy.clone();
    let handler = ProfileAddBrowserExtensionCompletedHandler::create(Box::new(
        move |resultado, extension| {
            let registro = (|| -> windows::core::Result<(String, ExtensionRecord)> {
                resultado?;
                let Some(extension) = extension else {
                    return Err(windows::core::Error::new(
                        windows::core::HRESULT(0x80004003u32 as i32),
                        "WebView2 no devolvió la extensión instalada",
                    ));
                };
                let id = extension_id(&extension)?;
                let nombre = extension_nombre(&extension)?;
                Ok((
                    id,
                    ExtensionRecord {
                        name: nombre,
                        version: pending.preview.version.clone(),
                        permissions: pending.preview.permissions.clone(),
                        source: pending.preview.source.clone(),
                        installed_path: staged_path.to_string_lossy().into_owned(),
                        sha256: pending.preview.sha256.clone(),
                    },
                ))
            })();

            let evento = match registro {
                Ok((id, record)) => Evento::ExtensionChanged {
                    id,
                    action: "instalar".into(),
                    result: Ok(Some(record)),
                },
                Err(error) => Evento::ExtensionChanged {
                    id: String::new(),
                    action: "instalar".into(),
                    result: Err(error.to_string()),
                },
            };
            let _ = proxy_final.send_event(evento);
            Ok(())
        },
    ));
    unsafe { perfil.AddBrowserExtension(PCWSTR::from_raw(ruta.as_ptr()), &handler) }
        .map_err(|error| format!("No se pudo instalar la extensión local: {error}"))
}

fn pagina_inicio(
    buscador: Buscador,
    tema: Tema,
    fondo: FondoInicio,
    fondo_personalizado: Option<&FondoPersonalizado>,
) -> String {
    let kind = fondo_personalizado.map_or("ninguno", FondoPersonalizado::tipo);
    let source = fondo_personalizado.map_or("", FondoPersonalizado::fuente);
    PAGINA_INICIO
        .replace("__SEARCH_ACTION__", buscador.accion())
        .replace("__THEME__", tema.id())
        .replace("__BACKGROUND__", fondo.id())
        .replace("__WALLPAPER_KIND__", &cadena_js(kind))
        .replace("__WALLPAPER_SOURCE__", &cadena_js(source))
}

fn wallpaper_response(
    status: StatusCode,
    content_type: &'static str,
    body: Vec<u8>,
) -> Response<Cow<'static, [u8]>> {
    let mut response = Response::new(Cow::Owned(body));
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    response
        .headers_mut()
        .insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response
}

fn nombre_fondo_uri<'a>(uri: &'a Uri, token: &str) -> Option<&'a str> {
    if uri.scheme_str() != Some("wallpaper")
        || uri.authority().map(|authority| authority.as_str()) != Some("localhost")
        || uri.query().is_some()
    {
        return None;
    }
    let (token_uri, nombre) = uri.path().strip_prefix('/')?.split_once('/')?;
    if token_uri != token {
        return None;
    }
    (!nombre.is_empty() && !nombre.contains('/') && !nombre.contains('\\')).then_some(nombre)
}

fn es_favicon_automatico(uri: &Uri) -> bool {
    uri.scheme_str() == Some("wallpaper")
        && uri.authority().map(|authority| authority.as_str()) == Some("localhost")
        && uri.path() == "/favicon.ico"
        && uri.query().is_none()
}

fn render_barra(tema: Tema) -> String {
    BARRA.replace("__THEME__", tema.id())
}

fn render_lateral(tema: Tema, fondo: FondoInicio) -> String {
    let options = FONDOS_INICIO
        .iter()
        .map(|preset| {
            format!(
                "<option value=\"{}\">{}</option>",
                preset.id(),
                preset.nombre()
            )
        })
        .collect::<Vec<_>>()
        .join("");
    sidebar::HTML
        .replace("__THEME__", tema.id())
        .replace("__BACKGROUND_OPTIONS__", &options)
        .replace("__BACKGROUND__", fondo.id())
}

fn pagina_configuracion(buscador: Buscador, tema: Tema) -> String {
    CONFIGURACION_HTML
        .replace("__SEARCH_ENGINE__", buscador.id())
        .replace("__THEME__", tema.id())
}

fn cargar_valor_configuracion(clave: &str) -> Result<Option<String>, std::io::Error> {
    let texto = match fs::read_to_string(carpeta().join("configuracion.txt")) {
        Ok(texto) => texto,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(texto
        .lines()
        .find_map(|linea| linea.strip_prefix(&format!("{clave}=")))
        .map(str::to_string))
}

fn guardar_valor_configuracion(clave: &str, valor: &str) -> std::io::Result<()> {
    guardar_valores_configuracion(&[(clave, valor)])
}

fn guardar_valores_configuracion(valores: &[(&str, &str)]) -> std::io::Result<()> {
    let ruta = carpeta().join("configuracion.txt");
    let texto = match fs::read_to_string(&ruta) {
        Ok(texto) => texto,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    let prefijos: Vec<_> = valores
        .iter()
        .map(|(clave, _)| format!("{clave}="))
        .collect();
    let mut lineas: Vec<String> = texto
        .lines()
        .filter(|linea| !prefijos.iter().any(|prefijo| linea.starts_with(prefijo)))
        .map(str::to_string)
        .collect();
    lineas.extend(
        valores
            .iter()
            .map(|(clave, valor)| format!("{clave}={valor}")),
    );
    fs::write(ruta, format!("{}\n", lineas.join("\n")))
}

fn cargar_buscador() -> Buscador {
    match cargar_valor_configuracion("motor") {
        Ok(Some(id)) => match Buscador::desde_id(&id) {
            Some(motor) => motor,
            None => {
                eprintln!("Motor de búsqueda desconocido; se usará Google.");
                Buscador::default()
            }
        },
        Ok(None) => Buscador::default(),
        Err(e) => {
            eprintln!("No se pudo leer la configuración: {e}; se usará Google.");
            Buscador::default()
        }
    }
}

fn guardar_buscador(buscador: Buscador) -> std::io::Result<()> {
    guardar_valor_configuracion("motor", buscador.id())
}

fn cargar_tema() -> Tema {
    match cargar_valor_configuracion("tema") {
        Ok(Some(id)) => Tema::desde_id(&id).unwrap_or_else(|| {
            eprintln!("Tema desconocido; se usará el tema oscuro.");
            Tema::default()
        }),
        Ok(None) => Tema::default(),
        Err(error) => {
            eprintln!("No se pudo leer el tema: {error}; se usará el tema oscuro.");
            Tema::default()
        }
    }
}

fn cargar_fondo_inicio() -> FondoInicio {
    match cargar_valor_configuracion("fondo") {
        Ok(Some(id)) => FondoInicio::desde_id(&id).unwrap_or_else(|| {
            eprintln!("Fondo desconocido; se usará Aurora.");
            FondoInicio::default()
        }),
        Ok(None) => FondoInicio::default(),
        Err(error) => {
            eprintln!("No se pudo leer el fondo: {error}; se usará Aurora.");
            FondoInicio::default()
        }
    }
}

fn cargar_fondo_personalizado(token_fondo: &str) -> Option<FondoPersonalizado> {
    let valor = match cargar_valor_configuracion("fondo_personalizado") {
        Ok(Some(valor)) if !valor.is_empty() => valor,
        Ok(_) => return None,
        Err(error) => {
            eprintln!("No se pudo leer el fondo personalizado: {error}");
            return None;
        }
    };
    match wallpaper::validar_fondo_personalizado(&valor, &carpeta().join("Fondos"), token_fondo) {
        Ok(fondo) => fondo,
        Err(error) => {
            eprintln!("Se ignoró el fondo personalizado guardado: {error}");
            None
        }
    }
}

fn actualizar_apariencia_vistas(
    barra: &WebView,
    lateral: &WebView,
    pestanas: &[Pestana],
    tema: Tema,
    fondo: FondoInicio,
    fondo_personalizado: Option<&FondoPersonalizado>,
) {
    let script = format!(
        "actualizarApariencia({},{},{},{})",
        cadena_js(tema.id()),
        cadena_js(fondo.id()),
        cadena_js(fondo_personalizado.map_or("ninguno", FondoPersonalizado::tipo)),
        cadena_js(fondo_personalizado.map_or("", FondoPersonalizado::fuente))
    );
    let _ = barra.evaluate_script(&script);
    let _ = lateral.evaluate_script(&script);
    for pestana in pestanas {
        if (pestana.url == INICIO || pestana.url == AJUSTES)
            && let Some(vista) = &pestana.vista
        {
            let _ = vista.evaluate_script(&script);
        }
    }
}

fn guardar_y_aplicar_fondo_personalizado(
    nuevo: FondoPersonalizado,
    actual: &mut Option<FondoPersonalizado>,
    barra: &WebView,
    lateral: &WebView,
    pestanas: &[Pestana],
    tema: Tema,
    fondo: FondoInicio,
) -> Result<(), String> {
    guardar_valor_configuracion("fondo_personalizado", nuevo.configuracion())
        .map_err(|error| format!("No se pudo guardar la preferencia del fondo: {error}"))?;
    *actual = Some(nuevo);
    actualizar_apariencia_vistas(barra, lateral, pestanas, tema, fondo, actual.as_ref());
    Ok(())
}

fn informar_fondo(
    lateral: &WebView,
    ok: bool,
    mensaje: &str,
    tema: Tema,
    fondo: FondoInicio,
    personalizado: Option<&FondoPersonalizado>,
) {
    let _ = lateral.evaluate_script(&format!(
        "informarFondo({},{},{},{},{})",
        ok,
        cadena_js(mensaje),
        cadena_js(tema.id()),
        cadena_js(fondo.id()),
        cadena_js(personalizado.map_or("ninguno", FondoPersonalizado::tipo))
    ));
}

fn migrar_inicio_antiguo(sesion: &mut [(String, String)]) {
    for (url, titulo) in sesion {
        if url.trim_end_matches('/') == "https://duckduckgo.com" && titulo == "Nueva pestaña" {
            *url = INICIO.into();
        }
    }
}

fn es_inicio_interno(cargada: &str, token_fondo: &str) -> bool {
    let url_inicio = format!("wallpaper://localhost/{token_fondo}/index.html");
    let url_inicio_windows = format!("http://wallpaper.localhost/{token_fondo}/index.html");
    cargada == url_inicio || cargada == url_inicio_windows
}

fn url_pestana(actual: &str, cargada: &str, token_fondo: &str) -> Option<String> {
    if actual == cargada
        || (actual == INICIO && es_inicio_interno(cargada, token_fondo))
        || (actual == AJUSTES && cargada == "about:blank")
    {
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
    let app_local_data_dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "LOCALAPPDATA no está definida como una ruta absoluta",
            )
        })?
        .join("Navegador");
    let webview_data_dir = app_local_data_dir.join("WebView2");
    fs::create_dir_all(&webview_data_dir)?;
    let mut web_context = WebContext::new(Some(webview_data_dir));
    let mut buscador = cargar_buscador();
    let mut tema = cargar_tema();
    let mut fondo = cargar_fondo_inicio();
    let token_fondo = format!(
        "{:032x}{:032x}",
        rand::random::<u128>(),
        rand::random::<u128>()
    );
    let mut fondo_personalizado = cargar_fondo_personalizado(&token_fondo);
    let html_barra = render_barra(tema);
    let html_lateral = render_lateral(tema, fondo);
    let directorio_extensiones = app_local_data_dir.join("Extensiones");
    let ruta_registro_extensiones = app_local_data_dir.join("extensiones.json");
    let (mut registro_extensiones, problema_registro_extensiones) =
        match extensions::load_registry(&ruta_registro_extensiones) {
            Ok(registro) => (registro, None),
            Err(error) => {
                eprintln!("{error}");
                (HashMap::new(), Some(error))
            }
        };
    let barra = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_browser_extensions_enabled(true)
        .with_html(html_barra)
        .with_bounds(areas(&window, false).0)
        .with_ipc_handler(move |m| {
            let _ = p.send_event(Evento::Barra(m.body().clone()));
        })
        .build_as_child(&window)?;
    let entorno = barra.environment();
    let proxy_lateral = proxy.clone();
    let lateral = WebViewBuilder::new()
        .with_environment(entorno.clone())
        .with_html(html_lateral)
        .with_bounds(lateral_bounds(&window))
        .with_ipc_handler(move |m| {
            let _ = proxy_lateral.send_event(Evento::Barra(m.body().clone()));
        })
        .build_as_child(&window)?;
    lateral.set_visible(false)?;

    let (soporte_extensiones, version_extensiones, error_runtime_extensiones) =
        match version_runtime(&entorno) {
            Ok(version) => {
                let soportado = runtime_admite_extensiones(&version);
                (soportado, version, String::new())
            }
            Err(error) => (false, "desconocida".into(), error),
        };
    let motor = Rc::new(cargar_filtros());
    let mut historial = leer("historial.txt");
    let mut marcadores = leer("marcadores.txt");
    let mut sesion = leer("sesion.txt");
    migrar_inicio_antiguo(&mut sesion);
    if sesion.is_empty() {
        sesion.push((INICIO.into(), "Nueva pestaña".into()));
    }
    let mut panel_abierto = false;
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
            favicon: None,
            cargando: false,
            visible: false,
            fallo: false,
        })
        .collect();
    let mut siguiente = pestanas.len();
    let mut activa = 0; // posición en la lista
    let mut cerradas: Vec<String> = Vec::new();
    let mut barra_visible = true;
    let mut lateral_visible = false;
    let mut minimizada = window.is_minimized();
    let mut actualizacion_pendiente = None;
    let mut extension_pendiente: Option<PendingExtension> = None;
    asegurar_vista(
        &mut pestanas,
        activa,
        &window,
        &proxy,
        &motor,
        buscador,
        tema,
        fondo,
        fondo_personalizado.as_ref(),
        &token_fondo,
        &entorno,
        panel_abierto,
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
        let mut cambiar_areas = false;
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
            Event::UserEvent(Evento::ExtensionPreview(resultado)) => {
                match resultado {
                    Ok(pending) => {
                        extension_pendiente = Some(pending.clone());
                        match serde_json::to_string(&pending.preview) {
                            Ok(json) => {
                                let _ = lateral.evaluate_script(&format!(
                                    "mostrarRevisionExtension({json})"
                                ));
                                let _ = lateral.evaluate_script(
                                    "extensionStatus('Revisa el origen, los permisos y el hash antes de instalar.')",
                                );
                            }
                            Err(error) => {
                                extension_pendiente = None;
                                let _ = lateral.evaluate_script(&format!(
                                    "extensionStatus({},true)",
                                    cadena_js(&format!(
                                        "No se pudo mostrar la revisión de la extensión: {error}"
                                    ))
                                ));
                            }
                        }
                    }
                    Err(error) => {
                        extension_pendiente = None;
                        let _ = lateral.evaluate_script("mostrarRevisionExtension(null)");
                        let _ = lateral.evaluate_script(&format!(
                            "extensionStatus({},true)",
                            cadena_js(&error)
                        ));
                    }
                }
                return;
            }
            Event::UserEvent(Evento::ExtensionStaged(resultado)) => {
                match resultado {
                    Ok((pending, staged_path)) => {
                        extension_pendiente = None;
                        let _ = lateral.evaluate_script("mostrarRevisionExtension(null)");
                        if let Err(error) = instalar_extension(
                            &barra,
                            &proxy,
                            pending,
                            staged_path,
                        ) {
                            let _ = lateral.evaluate_script(&format!(
                                "extensionStatus({},true)",
                                cadena_js(&error)
                            ));
                        } else {
                            let _ = lateral.evaluate_script(
                                "extensionStatus('Solicitando la instalación a WebView2…')",
                            );
                        }
                    }
                    Err(error) => {
                        extension_pendiente = None;
                        let _ = lateral.evaluate_script("mostrarRevisionExtension(null)");
                        let _ = lateral.evaluate_script(&format!(
                            "extensionStatus({},true)",
                            cadena_js(&error)
                        ));
                    }
                }
                return;
            }
            Event::UserEvent(Evento::ExtensionList(resultado)) => {
                match resultado {
                    Ok(extensiones) => match serde_json::to_string(&extensiones) {
                        Ok(json) => {
                            let _ = lateral.evaluate_script(&format!("pintarExtensiones({json})"));
                            if let Some(error) = &problema_registro_extensiones {
                                let _ = lateral.evaluate_script(&format!(
                                    "extensionStatus({},true)",
                                    cadena_js(error)
                                ));
                            }
                        }
                        Err(error) => {
                            let _ = lateral.evaluate_script(&format!(
                                "extensionStatus({},true)",
                                cadena_js(&format!("No se pudo mostrar la lista: {error}"))
                            ));
                        }
                    },
                    Err(error) => {
                        let _ = lateral.evaluate_script(&format!(
                            "extensionStatus({},true)",
                            cadena_js(&error)
                        ));
                    }
                }
                return;
            }
            Event::UserEvent(Evento::ExtensionChanged { id, action, result }) => {
                match result {
                    Ok(record) => {
                        let mut mensaje = match action.as_str() {
                            "instalar" => "Extensión instalada.".to_string(),
                            "habilitar" => "Extensión habilitada.".to_string(),
                            "deshabilitar" => "Extensión deshabilitada.".to_string(),
                            "quitar" => "Extensión quitada.".to_string(),
                            _ => "Se actualizó la extensión.".to_string(),
                        };
                        if let Some(record) = record {
                            registro_extensiones.insert(id, record);
                            if let Err(error) = extensions::save_registry(
                                &ruta_registro_extensiones,
                                &registro_extensiones,
                            ) {
                                mensaje = format!(
                                    "Extensión instalada, pero no se pudo guardar su ficha local: {error}"
                                );
                            }
                        } else if action == "quitar" {
                            if let Some(record) = registro_extensiones.remove(&id) {
                                if let Err(error) = extensions::save_registry(
                                    &ruta_registro_extensiones,
                                    &registro_extensiones,
                                ) {
                                    mensaje = format!(
                                        "Extensión quitada, pero no se pudo actualizar su ficha local: {error}"
                                    );
                                }
                                if let Err(error) = extensions::remove_staged_folder(
                                    &record.installed_path,
                                    &record.sha256,
                                    &directorio_extensiones,
                                ) {
                                    mensaje = format!("{mensaje} {error}");
                                }
                            }
                        }
                        let _ = lateral.evaluate_script(&format!(
                            "extensionStatus({})",
                            cadena_js(&mensaje)
                        ));
                        let _ = solicitar_lista_extensiones(
                            &barra,
                            &proxy,
                            &registro_extensiones,
                        );
                    }
                    Err(error) => {
                        let _ = lateral.evaluate_script(&format!(
                            "extensionStatus({},true)",
                            cadena_js(&format!("No se pudo {action} la extensión: {error}"))
                        ));
                        let _ = solicitar_lista_extensiones(
                            &barra,
                            &proxy,
                            &registro_extensiones,
                        );
                    }
                }
                return;
            }
            Event::UserEvent(Evento::WallpaperImported(result)) => {
                match result {
                    Ok(custom) => {
                        let name = custom.nombre().to_string();
                        match guardar_y_aplicar_fondo_personalizado(
                            custom,
                            &mut fondo_personalizado,
                            &barra,
                            &lateral,
                            &pestanas,
                            tema,
                            fondo,
                        ) {
                            Ok(()) => informar_fondo(
                                &lateral,
                                true,
                                &format!("{name} guardado y aplicado en este dispositivo."),
                                tema,
                                fondo,
                                fondo_personalizado.as_ref(),
                            ),
                            Err(error) => informar_fondo(
                                &lateral,
                                false,
                                &error,
                                tema,
                                fondo,
                                fondo_personalizado.as_ref(),
                            ),
                        }
                    }
                    Err(error) => informar_fondo(
                        &lateral,
                        false,
                        &error,
                        tema,
                        fondo,
                        fondo_personalizado.as_ref(),
                    ),
                }
                return;
            }
            Event::UserEvent(Evento::Carga(id, cargando, u)) => {
                if let Some(t) = pestanas.iter_mut().find(|t| t.id == id) {
                    t.cargando = cargando;
                    if cargando && url_pestana(&t.url, &u, &token_fondo).is_some() {
                        t.favicon = None;
                    }
                    if let Some(url) = url_pestana(&t.url, &u, &token_fondo) {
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
                    if !cargando && u.starts_with("http") && !es_inicio_interno(&u, &token_fondo) {
                        historial.retain(|h| h.0 != u);
                        historial.insert(0, (u, t.titulo.clone()));
                        historial.truncate(500);
                        guardar("historial.txt", &historial);
                        sugerencias = true;
                    }
                }
            }
            Event::UserEvent(Evento::Favicon(id, favicon)) => {
                if let Some(t) = pestanas.iter_mut().find(|t| t.id == id)
                    && t.favicon != favicon
                {
                    t.favicon = favicon;
                    refrescar = true;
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
                    "menu:ready" => {
                        let _ = lateral.evaluate_script(&format!(
                            "actualizarApariencia({},{},{},{});configurarExtensiones({},{},{})",
                            cadena_js(tema.id()),
                            cadena_js(fondo.id()),
                            cadena_js(
                                fondo_personalizado
                                    .as_ref()
                                    .map_or("ninguno", FondoPersonalizado::tipo)
                            ),
                            cadena_js(
                                fondo_personalizado
                                    .as_ref()
                                    .map_or("", FondoPersonalizado::fuente)
                            ),
                            soporte_extensiones,
                            cadena_js(&version_extensiones),
                            cadena_js(&error_runtime_extensiones)
                        ));
                    }
                    "menu:toggle" => {
                        panel_abierto = !panel_abierto;
                        cambiar_areas = true;
                        let _ = barra.evaluate_script(&format!("menuExpanded({panel_abierto})"));
                    }
                    "lista" => sugerencias = true,
                    "wallpaper:choose:image" | "wallpaper:choose:video" => {
                        let tipo = if m == "wallpaper:choose:image" {
                            TipoMediaFondo::Imagen
                        } else {
                            TipoMediaFondo::Video
                        };
                        let dialog = match tipo {
                            TipoMediaFondo::Imagen => rfd::FileDialog::new()
                                .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]),
                            TipoMediaFondo::Video => rfd::FileDialog::new()
                                .add_filter("Vídeos", &["mp4", "webm"]),
                        };
                        if let Some(origen) = dialog.pick_file() {
                            let directorio = carpeta().join("Fondos");
                            let token_fondo = token_fondo.clone();
                            let proxy = proxy.clone();
                            std::thread::spawn(move || {
                                let resultado = wallpaper::importar_fondo_local(
                                    &origen,
                                    &directorio,
                                    tipo,
                                    &token_fondo,
                                );
                                let _ = proxy.send_event(Evento::WallpaperImported(resultado));
                            });
                        } else {
                            informar_fondo(
                                &lateral,
                                false,
                                "No se seleccionó ningún archivo.",
                                tema,
                                fondo,
                                fondo_personalizado.as_ref(),
                            );
                        }
                    }
                    "wallpaper:site" => {
                        match std::process::Command::new("cmd")
                            .args(["/C", "start", "", "https://wallhaven.cc/"])
                            .spawn()
                        {
                            Ok(_) => informar_fondo(
                                &lateral,
                                true,
                                "Wallhaven se abrió externamente. Explorar el sitio no instala ni descarga fondos.",
                                tema,
                                fondo,
                                fondo_personalizado.as_ref(),
                            ),
                            Err(error) => informar_fondo(
                                &lateral,
                                false,
                                &format!("No se pudo abrir Wallhaven: {error}"),
                                tema,
                                fondo,
                                fondo_personalizado.as_ref(),
                            ),
                        }
                    }
                    wallpaper_url if wallpaper_url.starts_with("wallpaper:url:") => {
                        let url = wallpaper_url.trim_start_matches("wallpaper:url:");
                        match wallpaper::crear_fondo_wallhaven(url) {
                            Ok(custom) => match guardar_y_aplicar_fondo_personalizado(
                                custom,
                                &mut fondo_personalizado,
                                &barra,
                                &lateral,
                                &pestanas,
                                tema,
                                fondo,
                            ) {
                                Ok(()) => informar_fondo(
                                    &lateral,
                                    true,
                                    "Enlace directo validado y aplicado. La imagen se carga desde Wallhaven.",
                                    tema,
                                    fondo,
                                    fondo_personalizado.as_ref(),
                                ),
                                Err(error) => informar_fondo(
                                    &lateral,
                                    false,
                                    &error,
                                    tema,
                                    fondo,
                                    fondo_personalizado.as_ref(),
                                ),
                            },
                            Err(error) => informar_fondo(
                                &lateral,
                                false,
                                &error,
                                tema,
                                fondo,
                                fondo_personalizado.as_ref(),
                            ),
                        }
                    }
                    "ext:catalog" => {
                        match std::process::Command::new("cmd")
                            .args([
                                "/C",
                                "start",
                                "",
                                EDGE_ADDONS_URL,
                            ])
                            .spawn()
                        {
                            Ok(_) => {
                                let _ = lateral.evaluate_script(
                                    "extensionStatus('Catálogo abierto en el navegador externo. Explorar no instala extensiones aquí.')",
                                );
                            }
                            Err(error) => {
                                let _ = lateral.evaluate_script(&format!(
                                    "extensionStatus({},true)",
                                    cadena_js(&format!(
                                        "No se pudo abrir el catálogo externamente: {error}"
                                    ))
                                ));
                            }
                        }
                    }
                    "ext:choose" => {
                        if !soporte_extensiones {
                            let _ = lateral.evaluate_script(
                                "extensionStatus('El runtime de WebView2 no cumple el mínimo requerido.',true)",
                            );
                        } else if let Some(path) = rfd::FileDialog::new().pick_folder() {
                            let proxy = proxy.clone();
                            std::thread::spawn(move || {
                                let resultado = extensions::inspect_folder(&path);
                                let _ = proxy.send_event(Evento::ExtensionPreview(resultado));
                            });
                        } else {
                            let _ = lateral.evaluate_script(
                                "extensionStatus('Selección de carpeta cancelada.')",
                            );
                        }
                    }
                    "ext:install" => {
                        if !soporte_extensiones {
                            let _ = lateral.evaluate_script(
                                "extensionStatus('El runtime de WebView2 no cumple el mínimo requerido.',true)",
                            );
                        } else if let Some(error) = &problema_registro_extensiones {
                            let _ = lateral.evaluate_script(&format!(
                                "extensionStatus({},true)",
                                cadena_js(error)
                            ));
                        } else if let Some(pending) = extension_pendiente.clone() {
                            let directorio = directorio_extensiones.clone();
                            let proxy = proxy.clone();
                            std::thread::spawn(move || {
                                let resultado = extensions::stage_confirmed(&pending, &directorio)
                                    .map(|path| (pending, path));
                                let _ = proxy.send_event(Evento::ExtensionStaged(resultado));
                            });
                        } else {
                            let _ = lateral.evaluate_script(
                                "extensionStatus('Selecciona y revisa una carpeta antes de instalar.',true)",
                            );
                        }
                    }
                    "ext:cancel" => {
                        extension_pendiente = None;
                    }
                    "ext:list" => {
                        if !soporte_extensiones {
                            let _ = lateral.evaluate_script(
                                "extensionStatus('Este runtime no ofrece gestión de extensiones. Se requiere WebView2 120.0.2210.55 o posterior.',true)",
                            );
                        } else if let Err(error) = solicitar_lista_extensiones(
                            &barra,
                            &proxy,
                            &registro_extensiones,
                        ) {
                            let _ = lateral.evaluate_script(&format!(
                                "extensionStatus({},true)",
                                cadena_js(&error)
                            ));
                        }
                    }
                    otro if otro.starts_with("ext:toggle:") => {
                        let parsed = otro
                            .strip_prefix("ext:toggle:")
                            .and_then(|rest| rest.rsplit_once(':'))
                            .and_then(|(id, enabled)| enabled.parse::<bool>().ok().map(|v| (id, v)));
                        if let Some((id, enabled)) = parsed {
                            if let Err(error) = cambiar_extension(
                                &barra,
                                &proxy,
                                id.to_string(),
                                Some(enabled),
                            ) {
                                let _ = lateral.evaluate_script(&format!(
                                    "extensionStatus({},true)",
                                    cadena_js(&error)
                                ));
                            }
                        }
                    }
                    otro if otro.starts_with("ext:remove:") => {
                        if let Some(id) = otro.strip_prefix("ext:remove:") {
                            if let Err(error) =
                                cambiar_extension(&barra, &proxy, id.to_string(), None)
                            {
                                let _ = lateral.evaluate_script(&format!(
                                    "extensionStatus({},true)",
                                    cadena_js(&error)
                                ));
                            }
                        }
                    }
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
                        if otro == "panel:cerrar" {
                            cambiar_areas = panel_abierto;
                            panel_abierto = false;
                            let _ = barra.evaluate_script("menuExpanded(false)");
                        } else if let Some(nuevo) =
                            otro.strip_prefix("tema:").and_then(Tema::desde_id)
                        {
                            let (guardado, resultado) =
                                match guardar_valor_configuracion("tema", nuevo.id()) {
                                    Ok(()) => {
                                        tema = nuevo;
                                        (
                                            true,
                                            "Preferencia guardada en este dispositivo.".to_string(),
                                        )
                                    }
                                    Err(error) => {
                                        eprintln!("No se pudo guardar el tema: {error}");
                                        (false, format!("No se pudo guardar el tema: {error}"))
                                    }
                                };
                            actualizar_apariencia_vistas(
                                &barra,
                                &lateral,
                                &pestanas,
                                tema,
                                fondo,
                                fondo_personalizado.as_ref(),
                            );
                                let _ = lateral.evaluate_script(&format!(
                                "informarApariencia({guardado},{},{},{},{})",
                                cadena_js(&resultado),
                                cadena_js(tema.id()),
                                cadena_js(fondo.id()),
                                cadena_js(fondo_personalizado.as_ref().map_or("ninguno", FondoPersonalizado::tipo))
                            ));
                        } else if let Some(nuevo) =
                            otro.strip_prefix("fondo:").and_then(FondoInicio::desde_id)
                        {
                            let (guardado, resultado) =
                                match guardar_valores_configuracion(&[
                                    ("fondo", nuevo.id()),
                                    ("fondo_personalizado", ""),
                                ]) {
                                    Ok(()) => {
                                        fondo = nuevo;
                                        fondo_personalizado = None;
                                        (
                                            true,
                                            "Preferencia guardada en este dispositivo.".to_string(),
                                        )
                                    }
                                    Err(error) => {
                                        eprintln!("No se pudo guardar el fondo: {error}");
                                        (false, format!("No se pudo guardar el fondo: {error}"))
                                    }
                                };
                            actualizar_apariencia_vistas(
                                &barra,
                                &lateral,
                                &pestanas,
                                tema,
                                fondo,
                                fondo_personalizado.as_ref(),
                            );
                                let _ = lateral.evaluate_script(&format!(
                                "informarApariencia({guardado},{},{},{},{})",
                                cadena_js(&resultado),
                                cadena_js(tema.id()),
                                cadena_js(fondo.id()),
                                cadena_js(fondo_personalizado.as_ref().map_or("ninguno", FondoPersonalizado::tipo))
                            ));
                        } else if let Some(id) =
                            otro.strip_prefix("cerrar:").and_then(|x| x.parse().ok())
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
                if cambiar_areas {
                    let (barra_bounds, pagina_bounds) = areas(&window, panel_abierto);
                    let _ = barra.set_bounds(barra_bounds);
                    let _ = lateral.set_bounds(lateral_bounds(&window));
                    for pestana in &pestanas {
                        if let Some(vista) = &pestana.vista {
                            let _ = vista.set_bounds(pagina_bounds);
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
                    let (a, b) = areas(&window, panel_abierto);
                    let _ = barra.set_bounds(a);
                    let _ = lateral.set_bounds(lateral_bounds(&window));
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
                favicon: None,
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
            tema,
            fondo,
            fondo_personalizado.as_ref(),
            &token_fondo,
            &entorno,
            panel_abierto,
        );
        // La pestaña activa queda normal; las inactivas y todo al minimizar pasan a bajo consumo.
        let ventana_visible = !minimizada;
        visibilidad(&barra, ventana_visible, &mut barra_visible);
        visibilidad(
            &lateral,
            ventana_visible && panel_abierto,
            &mut lateral_visible,
        );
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
            actualizar_apariencia_vistas(
                &barra,
                &lateral,
                &pestanas,
                tema,
                fondo,
                fondo_personalizado.as_ref(),
            );
            let lista: Vec<String> = pestanas
                .iter()
                .map(|t| {
                    format!(
                        "[{},{},{}]",
                        t.id,
                        cadena_js(&t.titulo),
                        cadena_js(t.favicon.as_deref().unwrap_or(""))
                    )
                })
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

    fn css_variable<'a>(css: &'a str, selector: &str, variable: &str) -> Option<&'a str> {
        let rule = css[css.find(selector)?..]
            .split_once('{')?
            .1
            .split_once('}')?
            .0;
        rule.split(';').find_map(|declaration| {
            let (name, value) = declaration.trim().split_once(':')?;
            (name == variable).then_some(value.trim())
        })
    }

    fn color_hex(value: &str) -> Option<[u8; 3]> {
        let hex = value.strip_prefix('#')?;
        let channels = match hex.len() {
            3 => [
                u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?,
                u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?,
                u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?,
            ],
            6 => [
                u8::from_str_radix(&hex[0..2], 16).ok()?,
                u8::from_str_radix(&hex[2..4], 16).ok()?,
                u8::from_str_radix(&hex[4..6], 16).ok()?,
            ],
            _ => return None,
        };
        Some(channels)
    }

    fn luminance(rgb: [u8; 3]) -> f64 {
        let linear = |channel: u8| {
            let value = f64::from(channel) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
    }

    fn contrast(foreground: [u8; 3], background: [u8; 3]) -> f64 {
        let (lighter, darker) = {
            let foreground = luminance(foreground);
            let background = luminance(background);
            if foreground >= background {
                (foreground, background)
            } else {
                (background, foreground)
            }
        };
        (lighter + 0.05) / (darker + 0.05)
    }

    #[test]
    fn tema_claro_cumple_contraste_en_las_vistas_internas() {
        let vistas = [
            ("barra", BARRA),
            ("menú lateral", sidebar::HTML),
            ("nueva pestaña", PAGINA_INICIO),
            ("configuración", CONFIGURACION_HTML),
        ];
        for (nombre, css) in vistas {
            assert!(
                css.contains("color-scheme:light"),
                "{nombre}: falta color-scheme"
            );
            let selector = "body[data-theme=\"claro\"]";
            let foregrounds = ["--text", "--muted", "--subtle"];
            let backgrounds = ["--canvas", "--surface", "--surface-alt", "--control-bg"];
            for foreground in foregrounds {
                let Some(value) = css_variable(css, selector, foreground) else {
                    continue;
                };
                let foreground = color_hex(value)
                    .unwrap_or_else(|| panic!("{nombre}: {value} no es un color hexadecimal"));
                for background in backgrounds {
                    let Some(value) = css_variable(css, selector, background) else {
                        continue;
                    };
                    let background = color_hex(value)
                        .unwrap_or_else(|| panic!("{nombre}: {value} no es un color hexadecimal"));
                    assert!(
                        contrast(foreground, background) >= 4.5,
                        "{nombre}: contraste insuficiente entre {value} y {background:?}"
                    );
                }
            }

            let background = color_hex(css_variable(css, selector, "--control-bg").unwrap())
                .expect("el fondo de control debe ser un hexadecimal");
            for variable in ["--border", "--accent", "--focus"] {
                let value = css_variable(css, selector, variable)
                    .unwrap_or_else(|| panic!("{nombre}: falta {variable}"));
                let color = color_hex(value)
                    .unwrap_or_else(|| panic!("{nombre}: {value} no es un color hexadecimal"));
                assert!(
                    contrast(color, background) >= 3.0,
                    "{nombre}: contraste insuficiente para {variable} {value}"
                );
            }
        }

        assert!(
            contrast(
                color_hex(
                    css_variable(
                        sidebar::HTML,
                        "body[data-theme=\"claro\"]",
                        "--warning-text"
                    )
                    .unwrap()
                )
                .unwrap(),
                color_hex(
                    css_variable(sidebar::HTML, "body[data-theme=\"claro\"]", "--warning-bg")
                        .unwrap()
                )
                .unwrap(),
            ) >= 4.5
        );
    }

    #[test]
    fn tema_guardado_se_inyecta_antes_de_cargar_toolbar_y_menu() {
        assert!(render_barra(Tema::Claro).contains("<body data-theme=\"claro\">"));
        assert!(
            render_lateral(Tema::Claro, FondoInicio::Aurora)
                .contains("<body data-theme=\"claro\">")
        );
        assert!(render_barra(Tema::Oscuro).contains("<body data-theme=\"oscuro\">"));
        assert!(
            render_lateral(Tema::Oscuro, FondoInicio::Aurora)
                .contains("<body data-theme=\"oscuro\">")
        );
    }

    #[test]
    fn nueva_pestana_muestra_accesos_solicitados_y_busca_con_google() {
        let html = pagina_inicio(Buscador::Google, Tema::Oscuro, FondoInicio::Aurora, None);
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
    fn nueva_pestana_define_los_diez_fondos_en_ambos_temas() {
        for fondo in FONDOS_INICIO {
            assert!(
                PAGINA_INICIO.contains(&format!("body[data-fondo=\"{}\"]", fondo.id())),
                "falta el fondo oscuro {}",
                fondo.id()
            );
            assert!(
                PAGINA_INICIO.contains(&format!(
                    "body[data-theme=\"claro\"][data-fondo=\"{}\"]",
                    fondo.id()
                )),
                "falta el fondo claro {}",
                fondo.id()
            );
        }
        assert!(
            PAGINA_INICIO.contains("body[data-wallpaper-kind=\"video-local\"] #wallpaper-overlay")
        );
        assert!(PAGINA_INICIO.contains("se conserva el tema elegido"));
    }

    #[test]
    fn pagina_inicio_inicializa_un_fondo_personalizado_validado() {
        let custom = wallpaper::crear_fondo_wallhaven(
            "https://w.wallhaven.cc/full/ab/wallhaven-ab12cd.webp",
        )
        .unwrap();
        let html = pagina_inicio(
            Buscador::Google,
            Tema::Claro,
            FondoInicio::Lavanda,
            Some(&custom),
        );
        assert!(html.contains(
            "actualizarApariencia(document.body.dataset.theme,document.body.dataset.fondo,\"imagen-wallhaven\",\"https://w.wallhaven.cc/full/ab/wallhaven-ab12cd.webp\")"
        ));
        assert!(html.contains("background:rgba(255,255,255,.84)"));
        assert!(PAGINA_INICIO.contains("#wallpaper-image{z-index:0"));
        assert!(
            PAGINA_INICIO
                .contains("imagenFondo.style.backgroundImage='var(--wallpaper-tint),url('")
        );
        assert!(!PAGINA_INICIO.contains("document.body.style.backgroundImage="));
    }

    #[test]
    fn recurso_local_exige_el_token_de_la_sesion_y_una_ruta_directa() {
        let token = "capability";
        let uri: Uri = "wallpaper://localhost/capability/fondo.png"
            .parse()
            .unwrap();
        assert_eq!(nombre_fondo_uri(&uri, token), Some("fondo.png"));
        for invalid in [
            "wallpaper://localhost/otro-token/fondo.png",
            "wallpaper://localhost/capability/subdir/fondo.png",
            "wallpaper://evil.localhost/capability/fondo.png",
            "wallpaper://localhost/capability/fondo.png?path=otro",
        ] {
            let uri: Uri = invalid.parse().unwrap();
            assert_eq!(nombre_fondo_uri(&uri, token), None, "{invalid}");
        }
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
        assert_eq!(url_pestana(AJUSTES, "about:blank", "token"), None);
        assert_eq!(
            url_pestana(AJUSTES, "https://example.com/", "token").as_deref(),
            Some("https://example.com/")
        );
        assert_eq!(
            url_pestana(
                INICIO,
                "http://wallpaper.localhost/token/index.html",
                "token"
            ),
            None
        );
    }

    #[test]
    fn configuracion_local_selecciona_el_motor_guardado() {
        assert!(
            pagina_configuracion(Buscador::Google, Tema::Oscuro)
                .contains("selector.value='google'")
        );
        assert!(
            pagina_configuracion(Buscador::DuckDuckGo, Tema::Claro)
                .contains("selector.value='duckduckgo'")
        );
        assert!(CONFIGURACION_HTML.contains("value=\"duckduckgo\">DuckDuckGo"));
    }

    #[test]
    fn temas_y_fondos_se_aplican_a_pestana_nueva_y_configuracion() {
        let inicio = pagina_inicio(Buscador::Google, Tema::Claro, FondoInicio::Bosque, None);
        assert!(inicio.contains("<body data-theme=\"claro\" data-fondo=\"bosque\">"));
        assert!(!inicio.contains("__THEME__"));
        assert!(!inicio.contains("__BACKGROUND__"));
        assert!(inicio.contains("data-fondo=\"oceano\""));
        assert!(inicio.contains("data-fondo=\"coral\""));
        assert!(inicio.contains("wallpaper-video"));
        assert!(inicio.contains("actualizarApariencia(document.body.dataset.theme"));
        assert!(
            pagina_configuracion(Buscador::Google, Tema::Claro)
                .contains("<body data-theme=\"claro\">")
        );
    }

    #[test]
    fn menu_lateral_conserva_las_secciones_y_el_estado_real_de_extensiones() {
        for nombre in ["Funciones", "Personalización", "Extensiones"] {
            assert!(sidebar::HTML.contains(&format!("</svg>{nombre}</summary>")));
        }
        assert!(BARRA.contains("id=\"brand\""));
        assert!(BARRA.contains("send('menu:toggle')"));
        assert!(!BARRA.contains("menu-actions"));
        assert!(!BARRA.contains("data-panel=\"funciones\""));
        assert!(BARRA.contains("overflow-x:auto"));
        assert!(sidebar::HTML.contains("no instala extensiones aquí"));
        assert_eq!(
            EDGE_ADDONS_URL,
            "https://microsoftedge.microsoft.com/addons/"
        );
        assert!(sidebar::HTML.contains("Elegir carpeta local"));
        assert!(sidebar::HTML.contains("SHA-256"));
        assert!(sidebar::HTML.contains("Confirmar e instalar"));
        assert!(sidebar::HTML.contains("pintarExtensiones"));
        assert!(sidebar::HTML.contains("Subir imagen"));
        assert!(sidebar::HTML.contains("Subir vídeo"));
        assert!(sidebar::HTML.contains("Explorar Wallhaven externamente"));
    }

    #[test]
    fn lateral_deja_espacio_de_pagina_y_no_cambia_el_alto_de_la_barra() {
        assert_eq!(alto_barra(750, 1.0), 90);
        assert_eq!(ancho_lateral(1100, 1.0, true), 260);
        assert_eq!(ancho_lateral(400, 1.0, true), 180);
        assert_eq!(ancho_lateral(320, 1.0, true), 144);
        for ancho in [320, 400, 720, 1100, 1920] {
            let menu = ancho_lateral(ancho, 1.0, true);
            assert!(menu < ancho, "el menú ocupa toda la ventana de {ancho}px");
            assert_eq!(ancho_lateral(ancho, 1.0, false), 0);
        }
    }

    #[test]
    fn pestañas_alinean_el_titulo_y_muestran_favicon_con_fallback() {
        assert!(BARRA.contains(".t .tab-title{flex:1;min-width:0"));
        assert!(BARRA.contains("white-space:nowrap;text-overflow:ellipsis"));
        assert!(BARRA.contains("function iconoPagina(favicon)"));
        assert!(BARRA.contains("uri.protocol!=='https:'&&uri.protocol!=='http:'"));
        assert!(BARRA.contains("image.onerror=()=>image.replaceWith(fallback)"));
        assert!(BARRA.contains("([id,t,favicon])"));
        assert!(BARRA.contains("overflow-x:auto"));
    }

    #[test]
    fn requiere_runtime_webview2_minimo_para_extensiones() {
        assert!(!runtime_admite_extensiones("119.0.2210.99"));
        assert!(!runtime_admite_extensiones("120.0.2210.54"));
        assert!(runtime_admite_extensiones("120.0.2210.55"));
        assert!(runtime_admite_extensiones("135.0.3179.98"));
        assert!(!runtime_admite_extensiones("version desconocida"));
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
