#![windows_subsystem = "windows"]

mod data_transfer;
mod downloads;
mod extensions;
mod gist_sync;
mod migration;
mod omnibox;
mod permissions;
mod profiles;
mod session_store;
mod sidebar;
mod sugerencias;
mod theme_packs;
mod updater;
mod vault;
mod wallpaper;

use adblock::{
    Engine,
    lists::{FilterSet, ParseOptions},
    request::Request,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use extensions::{ExtensionRecord, InstalledExtension, PendingExtension};
use serde::{Deserialize, Serialize};
use std::{
    borrow::Cow,
    cell::Cell,
    collections::{HashMap, VecDeque},
    fs,
    path::PathBuf,
    rc::Rc,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon, Window, WindowBuilder},
};
use wallpaper::{FONDOS_INICIO, FondoInicio, FondoPersonalizado, TipoMediaFondo};
use webview2_com::{
    BrowserExtensionEnableCompletedHandler, BrowserExtensionRemoveCompletedHandler,
    CapturePreviewCompletedHandler, FaviconChangedEventHandler, GetFaviconCompletedHandler,
    IsDocumentPlayingAudioChangedEventHandler, Microsoft::Web::WebView2::Win32::*,
    ProcessFailedEventHandler, ProfileAddBrowserExtensionCompletedHandler,
    ProfileGetBrowserExtensionsCompletedHandler, TrySuspendCompletedHandler,
    WebResourceRequestedEventHandler, take_pwstr,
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
.t{display:flex;align-items:center;gap:6px;flex:0 0 var(--tab-width,220px);width:var(--tab-width,220px);min-width:0;height:34px;padding:0 5px 0 10px;border:1px solid transparent;border-radius:9px;background:var(--tab);cursor:default;transition:background-color 100ms ease,border-color 100ms ease}
.t:hover{background:var(--hover);border-color:var(--border)}
.t.a{background:var(--tab-active);border-color:var(--active-border)}
.t.a:hover{border-color:var(--accent)}
.t.fijada{flex-basis:38px;width:38px;padding:0;justify-content:center}
.t.fijada .tab-title,.t.fijada .tab-close{display:none}
.t.grouped{border-bottom:2px solid var(--group-color)}
.t .group-label{font:600 11px 'Segoe UI',sans-serif;color:var(--text);border:1px solid var(--group-color);border-radius:8px;padding:2px 5px;max-width:82px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex:none}
.t.group-hidden{display:none}
.t.group-collapsed{flex:0 0 110px;width:110px;padding:0 5px;justify-content:center}
.t.group-collapsed .page-icon,.t.group-collapsed .tab-title,.t.group-collapsed .tab-close{display:none}
.t.group-collapsed .group-label{max-width:98px}
@media(prefers-reduced-motion:reduce){.t{transition:none}}
.t.arr{opacity:.55}
.t .page-icon{width:16px;height:16px;flex:0 0 16px;object-fit:contain;border-radius:4px;background:var(--favicon-bg)}
.t .page-fallback{color:var(--accent)}
.t .page-fallback svg{width:16px;height:16px}
.t .tab-title{flex:1;min-width:0;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;text-align:left;font-size:12px}
.t .tab-close{min-width:24px;width:24px;height:24px;border-radius:7px}
.t .tab-close svg{width:14px;height:14px}
.t .tab-audio{min-width:23px;width:23px;height:23px;padding:2px;color:var(--accent)}
.t .tab-audio[hidden]{display:none}
.t.fijada .tab-audio{position:absolute;right:0;bottom:0;width:14px;height:14px;min-width:14px;background:var(--tab-active)}
.t.fijada{position:relative}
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
#bookmarks-bar{height:35px;display:flex;align-items:center;gap:4px;padding:0 10px;overflow-x:auto;scrollbar-width:none;background:var(--nav);border-top:1px solid var(--border)}
#bookmarks-bar button{display:flex;align-items:center;gap:7px;flex:0 0 auto;max-width:190px;height:28px;padding:0 9px;border:0;border-radius:7px;background:transparent;color:var(--text);cursor:pointer;font-size:12px}
#bookmarks-bar button:hover{background:var(--hover)}
#bookmarks-bar .page-icon{width:16px;height:16px;flex:none}
#bookmarks-bar button span:last-child{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
#bookmarks-bar .empty-bookmarks{font-size:11px;color:var(--muted);padding-left:6px}
#downloads-nav{position:relative}
#downloads-dot{position:absolute;top:5px;right:5px;width:8px;height:8px;background:#56a4ff;border:1px solid var(--nav);border-radius:50%;display:none}
#downloads-nav[data-unread="true"] #downloads-dot{display:block}
.download-flight{position:fixed;z-index:20;pointer-events:none;width:20px;height:20px;color:var(--accent)}
@media(prefers-reduced-motion:reduce){.download-flight{display:none}}
@media(max-width:720px){.brand strong{display:none}.brand{padding:0 4px}.win{width:38px}}
 </style><body data-theme="__THEME__" style="--accent:__ACCENT__;--focus:__ACCENT__">
<div id="chrome">
 <div id="tabs">
  <button id="brand" class="brand" title="Menú principal" aria-label="Menú principal" aria-controls="browser-sidebar" aria-expanded="false">
   <svg viewBox="0 0 64 64" aria-hidden="true"><path d="M13 13 19 27 28 33 32 43 36 33 45 27 51 13 44 21 39 22 35 30 32 33 29 30 25 22 20 21Z" fill="currentColor" stroke="none"/><path d="M13 13 17 23 11 19 8 12M17 27 28 33 32 43 36 33 45 27M51 13 47 23 53 19 56 12" stroke-width="2.5"/><path d="M27 38 32 51 37 38 32 43ZM15 29 25 32 29 39 20 36ZM49 29 39 32 35 39 44 36Z" fill="currentColor" stroke="none"/><path d="M26 36 30 39 26 38ZM38 36 34 39 38 38Z" fill="var(--chrome)" stroke="none"/></svg><strong>Mazatl</strong>
  </button>
  <div id="tab-list" role="tablist" aria-label="Pestañas"></div>
  <button id="newtab" title="Nueva pestaña" aria-label="Nueva pestaña"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg></button>
  <button id="searchtabs" class="tool" title="Buscar pestañas (Ctrl+Mayús+A)" aria-label="Buscar pestañas"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10" cy="10" r="6"/><path d="m15 15 5 5"/></svg></button>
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
  <input id="url" spellcheck="false" autocomplete="off" aria-label="Buscar o introducir dirección" placeholder="Busca o escribe una dirección">
  <button data-m="marcar" id="star" class="nav-button" title="Añadir a marcadores" aria-label="Añadir a marcadores"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 4.5h10a1 1 0 0 1 1 1V20l-6-3.5L6 20V5.5a1 1 0 0 1 1-1z"/></svg></button>
  <button data-m="configuracion" class="nav-button" title="Configuración" aria-label="Configuración"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="m19.4 15 .1.1 1.2.9-1.2 2.1-1.4-.6a8 8 0 0 1-1.8 1l-.2 1.5h-2.4l-.3-1.5a8 8 0 0 1-1.8-1l-1.4.6-1.2-2.1 1.2-.9a7 7 0 0 1 0-2l-1.2-.9 1.2-2.1 1.4.6a8 8 0 0 1 1.8-1l.3-1.5h2.4l.2 1.5a8 8 0 0 1 1.8 1l1.4-.6 1.2 2.1-1.2.9a7 7 0 0 1 0 2z" transform="translate(-1 -1)"/></svg></button>
  <button data-m="descargas:panel" id="downloads-nav" class="nav-button" title="Descargas" aria-label="Descargas"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v12m-5-5 5 5 5-5M4 17v4h16v-4"/></svg><span id="downloads-dot"></span></button>
  <button data-m="ext:panel" class="nav-button" title="Extensiones" aria-label="Extensiones"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 4h3v3a2 2 0 1 0 4 0V4h3v5h-2a2 2 0 1 0 0 4h2v6h-6v-2a2 2 0 1 0-4 0v2H4v-6h2a2 2 0 1 0 0-4H4V4z"/></svg></button>
 </div>
 <div id="bookmarks-bar" role="navigation" aria-label="Barra de marcadores"></div>
</div>
<script>
const $=id=>document.getElementById(id), url=$('url'), send=m=>window.ipc.postMessage(m);
const icons={page:'<svg class="page-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3.5h8l4 4V20H6z"/><path d="M14 3.5v5h4M9 13h6M9 16h6"/></svg>',close:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m7 7 10 10M17 7 7 17"/></svg>'};
let cargando=false, seguro=0, arrastre=null, pendiente=null, evitarClickHasta=0;
function botonIcono(m,etiqueta,icono,clase=''){const b=document.createElement('button');b.type='button';b.className=clase;b.title=etiqueta;b.setAttribute('aria-label',etiqueta);b.innerHTML=icono;b.onclick=e=>{e.stopPropagation();send(m)};return b}
function ajustarPestanas(){
 const fila=$('tabs'),lista=$('tab-list'),cantidad=lista.querySelectorAll('.t:not(.group-hidden)').length;
 if(!cantidad){lista.style.width='0px';lista.dataset.overflow='false';return}
 const estilo=getComputedStyle(fila),gapFila=parseFloat(estilo.columnGap)||0;
 const padding=(parseFloat(estilo.paddingLeft)||0)+(parseFloat(estilo.paddingRight)||0);
 const fijo=$('brand').getBoundingClientRect().width+$('newtab').offsetWidth+$('searchtabs').offsetWidth+
  (parseFloat(getComputedStyle($('drag-space')).minWidth)||0)+$('window-controls').offsetWidth;
 const disponible=Math.max(0,fila.clientWidth-padding-fijo-gapFila*4);
 const gapPestana=parseFloat(getComputedStyle(lista).columnGap)||0;
 const fijadas=lista.querySelectorAll('.fijada').length,colapsadas=lista.querySelectorAll('.group-collapsed').length,normales=cantidad-fijadas-colapsadas;
 const ancho=normales?Math.max(92,Math.min(280,Math.floor((disponible-fijadas*38-colapsadas*110-gapPestana*(cantidad-1))/normales))):0;
 const contenido=fijadas*38+colapsadas*110+normales*ancho+gapPestana*(cantidad-1);
 lista.style.setProperty('--tab-width',ancho+'px');
 lista.style.width=Math.min(disponible,contenido)+'px';
 lista.dataset.overflow=contenido>disponible?'true':'false';
 const activa=lista.querySelector('.t.a');
 if(activa)activa.scrollIntoView({block:'nearest',inline:'nearest'});
}
new ResizeObserver(ajustarPestanas).observe($('tabs'));
function claveFavicon(favicon){
 if(!favicon)return '';
 try{const uri=new URL(favicon);return uri.protocol==='https:'||uri.protocol==='http:'?uri.href:favicon}catch(_){return favicon}
}
function iconoPagina(favicon){
 const fallback=document.createElement('span');fallback.className='page-icon page-fallback';fallback.dataset.favicon=claveFavicon(favicon);fallback.innerHTML=icons.page;
 if(!favicon)return fallback;
 try{
  const uri=new URL(favicon);
  if(!(favicon.startsWith('data:image/png;base64,')||uri.protocol==='https:'||uri.protocol==='http:'))return fallback;
  const image=document.createElement('img');image.className='page-icon';image.dataset.favicon=claveFavicon(favicon);image.alt='';image.draggable=false;
  image.onerror=()=>image.replaceWith(fallback);image.src=favicon;return image
 }catch(_){return fallback}
}
function conservarIcono(d,favicon){
 const actual=d.querySelector('.page-icon');
 if(actual&&actual.dataset.favicon===claveFavicon(favicon))return;
 const nuevo=iconoPagina(favicon);
 if(actual)actual.replaceWith(nuevo);else d.prepend(nuevo)
}
function menuExpanded(open){$('brand').setAttribute('aria-expanded',open?'true':'false')}
function pintar(tabs,activa,dir,marcado,carga){
 if(arrastre){pendiente=[tabs,activa,dir,marcado,carga];return}
 const lista=$('tab-list'),anteriorActiva=lista.querySelector('.t.a')?.dataset.id;
 const layoutAnterior=lista.dataset.layout;
 const gruposVistos=new Set();
 const fijadasAnterior=lista.querySelectorAll('.fijada').length;
 const ordenAnterior=[...lista.children].map(d=>d.dataset.id).join(',');
 const existentes=new Map([...lista.children].map(d=>[Number(d.dataset.id),d])),ids=new Set();
 const nodos=tabs.map(([id,t,favicon,fijada,grupo,audio,silenciada])=>{
  let d=existentes.get(id);
  if(!d){
   d=document.createElement('div');d.dataset.id=id;d.setAttribute('role','tab');d.tabIndex=0;
   const s=document.createElement('span');s.className='tab-title';
   const sonido=botonIcono('tab:mute:'+id,'Silenciar pestaña','<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 9h4l5-4v14l-5-4H3zM15 8a5 5 0 0 1 0 8m2-11a9 9 0 0 1 0 14"/></svg>','tab-audio');
   d.append(iconoPagina(favicon),s,sonido,botonIcono('cerrar:'+id,'Cerrar pestaña',icons.close,'tab-close'));
   d.onclick=()=>{if(Date.now()<evitarClickHasta)return;send('ver:'+id)};
   d.oncontextmenu=e=>{e.preventDefault();send('tab:context:'+id+':'+e.clientX)};
   d.onkeydown=e=>{if(e.target!==d)return;if(e.key==='Enter'||e.key===' '){e.preventDefault();send('ver:'+id)}else if(e.key==='ContextMenu'||(e.shiftKey&&e.key==='F10')){e.preventDefault();send('tab:context:'+id+':'+d.getBoundingClientRect().left)}};
   d.onpointerdown=e=>{if(e.button!==0||e.target.closest('button'))return;arrastre={id,d,iniX:e.clientX,movido:false}}
   let espera;d.onmouseenter=()=>{espera=setTimeout(()=>{if(!arrastre)send('tab:preview:'+id+':'+d.getBoundingClientRect().left)},650)};
   d.onmouseleave=()=>{clearTimeout(espera);send('tab:preview:hide')};
  }else conservarIcono(d,favicon);
  const primero=grupo&&!gruposVistos.has(grupo.id);if(grupo)gruposVistos.add(grupo.id);
  const clase='t'+(id===activa?' a':'')+(fijada?' fijada':'')+(grupo?' grouped':'')+(grupo?.contraido?(primero?' group-collapsed':' group-hidden'):'');if(d.className!==clase)d.className=clase;
  let etiqueta=d.querySelector('.group-label');
  if(primero){
   if(!etiqueta){etiqueta=document.createElement('button');etiqueta.className='group-label';d.prepend(etiqueta)}
   etiqueta.textContent=grupo.nombre;etiqueta.style.setProperty('--group-color',grupo.color);
   etiqueta.onclick=e=>{e.stopPropagation();send('tab:group:toggle:'+grupo.id)};
   etiqueta.oncontextmenu=e=>{e.preventDefault();e.stopPropagation();send('tab:group:menu:'+grupo.id+':'+e.clientX)};
  }else if(etiqueta)etiqueta.remove();
  if(grupo)d.style.setProperty('--group-color',grupo.color);else d.style.removeProperty('--group-color');
  const sonido=d.querySelector('.tab-audio');sonido.hidden=!audio&&!silenciada;
  sonido.title=silenciada?'Activar sonido':'Silenciar pestaña';sonido.setAttribute('aria-label',sonido.title);
  sonido.style.opacity=silenciada?'0.65':'1';
  const elegida=String(id===activa);if(d.getAttribute('aria-selected')!==elegida)d.setAttribute('aria-selected',elegida);
  if(d.getAttribute('aria-label')!==t)d.setAttribute('aria-label',t);
  const titulo=d.querySelector('.tab-title');if(titulo.textContent!==t)titulo.textContent=t;
  ids.add(id);return d
 });
 for(let i=0;i<nodos.length;i++)if(lista.children[i]!==nodos[i])lista.insertBefore(nodos[i],lista.children[i]||null);
 for(const d of [...lista.children])if(!ids.has(Number(d.dataset.id)))d.remove();
 lista.dataset.layout=tabs.map(([id,,,,g])=>id+':'+(g?.id||'')+':'+(g?.contraido||false)).join(',');
 if(layoutAnterior!==lista.dataset.layout||fijadasAnterior!==lista.querySelectorAll('.fijada').length||ordenAnterior!==[...lista.children].map(d=>d.dataset.id).join(','))ajustarPestanas();
 else if(anteriorActiva!==String(activa))lista.querySelector('.t.a')?.scrollIntoView({block:'nearest',inline:'nearest'});
 if(document.activeElement!==url)url.value=dir;
 $('star').classList.toggle('active',marcado);cargando=carga;$('rec').title=carga?'Detener':'Recargar';$('rec').setAttribute('aria-label',$('rec').title);
 if($('rec').dataset.carga!==String(carga)){
  $('rec').dataset.carga=String(carga);
  $('rec').innerHTML=carga?'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5h8v14H8z"/></svg>':'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.5 9a7 7 0 0 1 11.8-2L20 12M4 12l2.7 5a7 7 0 0 0 11.8-2"/></svg>';
 }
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
let opciones=[],seleccion=-1,temporizador,temporizadorEntidad,consultaActual='',localesBusqueda=[],paginasLocales=[],remotasBusqueda=[],entidadActual=null;
let frameSugerencias=0,envioPendiente='',ultimoEnvio='';
function publicarSugerencias(datos){
 envioPendiente=JSON.stringify(datos);
 if(!frameSugerencias)frameSugerencias=requestAnimationFrame(()=>{
  frameSugerencias=0;
  if(envioPendiente!==ultimoEnvio){ultimoEnvio=envioPendiente;send('sug:show:'+envioPendiente)}
 });
}
function cerrarSugerencias(){
 if(frameSugerencias)cancelAnimationFrame(frameSugerencias);
 frameSugerencias=0;envioPendiente='';ultimoEnvio='';send('sug:close');
}
function mostrarOpciones(q){
 if(document.activeElement!==url||url.value.trim()!==q||consultaActual!==q)return;
 const anterior=opciones[seleccion]?.valor, vistos=new Set(), nuevas=[];
 const agregar=o=>{const k=o.valor.trim().toLocaleLowerCase();if(!k||vistos.has(k))return;vistos.add(k);nuevas.push(o)};
 const direccion=/^(https?:\/\/|[^\s]+\.[^\s]+$)/i.test(q);
 if(!direccion)agregar({valor:q,titulo:q,tipo:'actual'});
 localesBusqueda.forEach(agregar);
 if(entidadActual)agregar({valor:entidadActual.url,titulo:entidadActual.titulo,tipo:'entidad',icono:entidadActual.imagen,descripcion:entidadActual.descripcion});
 remotasBusqueda.slice(0,5).forEach(s=>agregar({valor:s,titulo:s,tipo:'busqueda'}));
 paginasLocales.slice(0,3).forEach(agregar);
 opciones=nuevas;
 seleccion=Math.max(0,opciones.findIndex(x=>x.valor===anterior));
 const r=url.getBoundingClientRect();
 publicarSugerencias({q,items:opciones,sel:seleccion,x:r.left,width:r.width});
}
function recibirLocales(q,datos){if(q!==consultaActual)return;[localesBusqueda,paginasLocales]=datos;mostrarOpciones(q)}
function recibirSugerencias(q,lista){if(q!==consultaActual)return;remotasBusqueda=lista;mostrarOpciones(q)}
function recibirEntidad(q,entidad){if(q!==consultaActual)return;entidadActual=entidad;mostrarOpciones(q)}
function limpiarRemotas(){remotasBusqueda=[];entidadActual=null;if(consultaActual)mostrarOpciones(consultaActual)}
url.addEventListener('input',()=>{
 clearTimeout(temporizador);clearTimeout(temporizadorEntidad);const q=url.value.trim();
 const coincide=o=>(o.titulo+' '+o.valor).toLocaleLowerCase().includes(q.toLocaleLowerCase());
 consultaActual=q;opciones=[];seleccion=-1;localesBusqueda=localesBusqueda.filter(coincide);paginasLocales=paginasLocales.filter(coincide);
 remotasBusqueda=remotasBusqueda.filter(s=>s.toLocaleLowerCase().startsWith(q.toLocaleLowerCase()));
 if(entidadActual?.titulo.toLocaleLowerCase()!==q.toLocaleLowerCase())entidadActual=null;
 if(!q){opciones=[];cerrarSugerencias();return}
 mostrarOpciones(q);send('sug:local:'+JSON.stringify(q));
 temporizador=setTimeout(()=>send('sug:query:'+JSON.stringify(q)),75);
 temporizadorEntidad=setTimeout(()=>send('sug:entity:'+JSON.stringify(q)),400);
});
url.addEventListener('blur',()=>{clearTimeout(temporizador);clearTimeout(temporizadorEntidad);setTimeout(()=>{if(document.activeElement!==url)cerrarSugerencias()},600)});
const estadosDescarga=new Map();
function notificarDescarga(id,estado,ruta){
 const anterior=estadosDescarga.get(id);estadosDescarga.set(id,estado);
 if(anterior===estado)return;
 const boton=$('downloads-nav');boton.dataset.unread='true';boton.title='Descargas · '+(ruta.split(/[\\/]/).pop()||'Archivo');
 if(anterior||estado!=='En curso'||matchMedia('(prefers-reduced-motion: reduce)').matches)return;
 const r=boton.getBoundingClientRect(),f=document.createElement('span');f.className='download-flight';
 f.innerHTML='<svg viewBox="0 0 24 24"><path d="M6 3h8l4 4v14H6zM14 3v5h4"/></svg>';
 f.style.left=(r.left-85)+'px';f.style.top=(r.top+30)+'px';document.body.append(f);
 const a=f.animate([{transform:'translate(0,0)',opacity:1},{transform:'translate(50px,-12px)',opacity:1},{transform:'translate(85px,-30px) scale(.35)',opacity:0}],{duration:650,easing:'ease-in-out'});
 a.onfinish=()=>f.remove();
}
function maximizada(v){window.maximized=v;const b=$('maximize');b.classList.toggle('maximized',v);b.title=v?'Restaurar':'Maximizar';b.setAttribute('aria-label',b.title)}
function enfocar(){url.focus();url.select()}
function enfocarNueva(){url.value='';opciones=[];seleccion=-1;url.focus()}
function actualizarApariencia(tema,fondo,tipo,fuente,acento){document.body.dataset.theme=tema;if(/^#[0-9a-fA-F]{6}$/.test(acento)){document.body.style.setProperty('--accent',acento);document.body.style.setProperty('--focus',acento)}}
document.querySelectorAll('[data-m]').forEach(b=>b.onclick=()=>send(b.dataset.m));
$('downloads-nav').addEventListener('click',()=>{$('downloads-nav').dataset.unread='false';$('downloads-nav').title='Descargas'});
$('newtab').onclick=()=>send('nueva');
$('searchtabs').onclick=()=>send('tab:search');
addEventListener('keydown',e=>{if(e.ctrlKey&&e.key.toLowerCase()==='f'){e.preventDefault();send('find:open')}});
addEventListener('keydown',e=>{if(e.ctrlKey&&e.shiftKey&&e.key.toLowerCase()==='a'){e.preventDefault();send('tab:search')}});
$('brand').onclick=e=>{e.stopPropagation();send('menu:toggle')};
$('rec').onclick=()=>send(cargando?'detener':'recargar');
function pintarMarcadores(items){
 const bar=$('bookmarks-bar');bar.replaceChildren();
 if(!items.length){const hint=document.createElement('span');hint.className='empty-bookmarks';hint.textContent='Tus marcadores aparecerán aquí';bar.append(hint);return}
 for(const [address,title,icon] of items){
  const b=document.createElement('button');b.title=title+' · '+address;
  const label=document.createElement('span');label.textContent=title||address;
  b.append(iconoPagina(icon),label);b.onclick=()=>send('ir:'+address);bar.append(b)
 }
}
url.onkeydown=e=>{
 if(e.key==='ArrowDown'||e.key==='ArrowUp'){
  if(!opciones.length)return;e.preventDefault();
  seleccion=seleccion<0?(e.key==='ArrowDown'?0:opciones.length-1):(seleccion+(e.key==='ArrowDown'?1:-1)+opciones.length)%opciones.length;
  send('sug:select:'+seleccion);return;
 }
 if(e.key==='Escape'){clearTimeout(temporizador);clearTimeout(temporizadorEntidad);opciones=[];seleccion=-1;cerrarSugerencias();return}
 if(e.key==='Enter'){e.preventDefault();clearTimeout(temporizador);clearTimeout(temporizadorEntidad);send('ir:'+(opciones[seleccion]?.valor||url.value));opciones=[];seleccion=-1;url.blur();cerrarSugerencias()}
};
document.querySelectorAll('.drag-area').forEach(el=>{el.addEventListener('pointerdown',e=>{if(e.button===0)send('window:drag')});el.addEventListener('dblclick',()=>send('window:maximize'))});
addEventListener('keydown',e=>{const k=e.key.toLowerCase();if(e.ctrlKey&&'ltw'.includes(k)){e.preventDefault();if(k==='l')enfocar();else send(k==='w'?'k:w':e.shiftKey?'k:T':'k:t')}});
send('lista');
</script>"#;

const PAGINA_INICIO: &str = r#"<!doctype html>
<html lang="es"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Nueva pestaña</title>
<style>
:root{color-scheme:dark;--text:#edf3ff;--muted:#aebbd0;--subtle:#9eacc0;--accent:#9bc8ff;--focus:#78a9ff;--canvas:#111722;--surface:rgba(32,42,57,.46);--surface-alt:rgba(51,68,91,.58);--control-bg:rgba(53,69,91,.54);--search-bg:var(--surface);--border:#ffffff45;--control-hover:rgba(70,99,133,.68);--control-text:#e8f2ff;--tile-bg:rgba(28,38,52,.48);--tile-border:#ffffff52;--tile-hover-bg:rgba(38,52,73,.66);--tile-hover-border:#8ab9f8b8;--icon-bg:rgba(51,68,91,.58);--icon-border:#ffffff45;--wallpaper-panel:rgba(17,23,34,.38);--wallpaper-panel-border:#ffffff4d}
body[data-theme="claro"]{color-scheme:light;--text:#172033;--muted:#4b596f;--subtle:#4b596f;--accent:#315b87;--focus:#1d5fa8;--canvas:#f3f6fb;--surface:rgba(255,255,255,.48);--surface-alt:rgba(234,240,247,.58);--control-bg:rgba(219,231,246,.62);--search-bg:var(--surface);--border:#52657dbf;--control-hover:rgba(198,217,240,.72);--control-text:#294361;--tile-bg:rgba(255,255,255,.48);--tile-border:#52657d99;--tile-hover-bg:rgba(255,255,255,.66);--tile-hover-border:#356b9f;--icon-bg:rgba(234,240,247,.58);--icon-border:#52657d80;--wallpaper-panel:rgba(255,255,255,.42);--wallpaper-panel-border:#52657d80}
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
#wallpaper-video,#wallpaper-image{position:fixed;inset:0;width:100%;height:100%;pointer-events:none}
#wallpaper-video{z-index:-1;object-fit:cover}
#wallpaper-image{z-index:0;background-position:center;background-size:cover;background-repeat:no-repeat}
main{position:relative;z-index:1;width:min(760px,100%);margin:0 auto;padding:clamp(48px,12vh,112px) 24px 56px}
.intro{text-align:center;margin-bottom:27px}
body[data-wallpaper-kind] .intro{width:fit-content;max-width:100%;margin:0 auto 27px;padding:14px 22px;border:1px solid var(--wallpaper-panel-border);border-radius:18px;background:var(--wallpaper-panel);box-shadow:0 12px 32px rgba(0,0,0,.18);backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px)}
.mark{display:grid;place-items:center;width:48px;height:48px;margin:0 auto 20px;border:1px solid #ffffff24;border-radius:17px;background:linear-gradient(145deg,#76aaff,#53d1c1);box-shadow:0 10px 30px #0004}
.mark svg{width:25px;height:25px;fill:none;stroke:#102234;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
h1{margin:0;font-size:30px;font-weight:650;letter-spacing:-.6px}
.intro p{margin:10px 0 0;color:var(--muted)}
.search{display:flex;align-items:center;gap:12px;height:54px;padding:0 14px;border:1px solid var(--border);border-radius:16px;background:var(--search-bg);box-shadow:0 14px 34px #0003;backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px)}
.search:focus-within{border-color:var(--focus)}
.search button:focus-visible{outline:2px solid var(--focus);outline-offset:2px}
.search>svg{width:20px;height:20px;flex:0 0 auto;fill:none;stroke:var(--muted);stroke-width:1.8;stroke-linecap:round}
.search input{flex:1;min-width:0;border:0;outline:0;background:transparent;color:var(--text);font:15px 'Segoe UI',sans-serif}
.search input::placeholder{color:var(--subtle)}
.search button{display:grid;place-items:center;width:36px;height:36px;border:0;border-radius:11px;background:var(--control-bg);color:var(--control-text);cursor:pointer}
.search button:hover{background:var(--control-hover)}
.search button svg{width:18px;height:18px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
#home-suggestions{position:absolute;left:24px;right:24px;z-index:3;padding:8px;border:1px solid var(--border);border-radius:14px;background:var(--canvas);box-shadow:0 12px 30px #0004}
#home-suggestions button{display:block;width:100%;padding:9px 12px;text-align:left;border:0;border-radius:8px;background:transparent;color:var(--text);font:inherit;cursor:pointer}
#home-suggestions button:hover,#home-suggestions button.selected{background:var(--surface-alt)}
#home-suggestions[hidden]{display:none}
.label{margin:36px 0 14px;color:var(--muted);font-size:12px;font-weight:600;letter-spacing:.08em;text-transform:uppercase}
body[data-wallpaper-kind] .label{width:fit-content;padding:7px 10px;border:1px solid var(--wallpaper-panel-border);border-radius:9px;background:var(--wallpaper-panel);backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px)}
.shortcuts{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}
.tile{display:flex;align-items:center;gap:13px;min-height:78px;padding:13px 15px;border:1px solid var(--tile-border);border-radius:15px;background:var(--tile-bg);color:var(--text);text-decoration:none;backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);transition:transform .15s,border-color .15s,background .15s}
.tile:hover{transform:translateY(-2px);border-color:var(--tile-hover-border);background:var(--tile-hover-bg)}
.tile-icon{display:grid;place-items:center;width:42px;height:42px;flex:0 0 auto;border:1px solid var(--icon-border);border-radius:13px;background:var(--icon-bg);color:var(--accent)}
.tile:nth-child(2) .tile-icon{color:#ff9b9b}.tile:nth-child(3) .tile-icon{color:#f2a9df}.tile:nth-child(4) .tile-icon{color:#ffb0a5}.tile:nth-child(5) .tile-icon{color:#a5d6ff}.tile:nth-child(6) .tile-icon{color:#9ee1ca}
.tile-icon svg{width:21px;height:21px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
body[data-theme="claro"] .tile .tile-icon{color:var(--accent)}
.tile-copy{min-width:0}.tile-copy strong{display:block;font-size:14px;font-weight:600}.tile-copy small{display:block;margin-top:4px;color:var(--muted);font-size:11px}
#wallpaper-status{margin:12px 0 0;color:var(--muted);font-size:12px;text-align:center}
#wallpaper-status[hidden]{display:none}
@media(max-width:560px){.shortcuts{grid-template-columns:repeat(2,minmax(0,1fr))}main{padding-top:44px}h1{font-size:25px}.tile{gap:10px;padding:11px}}
</style></head><body data-theme="__THEME__" data-fondo="__BACKGROUND__" style="--accent:__ACCENT__;--focus:__ACCENT__">
<video id="wallpaper-video" autoplay muted loop playsinline hidden></video><div id="wallpaper-image" hidden aria-hidden="true"></div>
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
 <div id="home-suggestions" hidden></div>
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
function actualizarAccionBusqueda(plantilla){const form=document.getElementById('home-search'),input=form.querySelector('input[name=q]');form.onsubmit=e=>{e.preventDefault();location.href=plantilla.replace('{searchTerms}',encodeURIComponent(input.value.trim()))}}
actualizarAccionBusqueda(__SEARCH_TEMPLATE__);
const homeInput=document.querySelector('#home-search input'),homeList=document.getElementById('home-suggestions');
let homeTimer,homeIndex=-1,homeOptions=[];
function sugerenciasInicio(q,lista){
 if(document.activeElement!==homeInput||homeInput.value.trim()!==q)return;
 homeOptions=lista;homeIndex=-1;homeList.replaceChildren();homeList.hidden=!lista.length;
 for(const item of lista){const b=document.createElement('button');b.type='button';b.textContent=item;b.onclick=()=>{homeInput.value=item;homeList.hidden=true;document.getElementById('home-search').requestSubmit()};homeList.append(b)}
}
homeInput.addEventListener('input',()=>{
 clearTimeout(homeTimer);homeList.hidden=true;homeOptions=[];homeIndex=-1;
 const q=homeInput.value.trim();if(q.length>=2)homeTimer=setTimeout(()=>{try{window.ipc.postMessage('home:suggest:'+JSON.stringify(q))}catch(_){}},75)
});
homeInput.addEventListener('blur',()=>{clearTimeout(homeTimer);setTimeout(()=>{homeList.hidden=true},200)});
homeInput.addEventListener('keydown',e=>{
 if(e.key==='Escape'){homeList.hidden=true;return}
 if(homeList.hidden||!homeOptions.length)return;
 if(e.key==='ArrowDown'||e.key==='ArrowUp'){
  e.preventDefault();homeIndex=(homeIndex+(e.key==='ArrowDown'?1:-1)+homeOptions.length)%homeOptions.length;
  [...homeList.children].forEach((b,i)=>b.classList.toggle('selected',i===homeIndex))
 }else if(e.key==='Enter'&&homeIndex>=0){e.preventDefault();homeInput.value=homeOptions[homeIndex];homeList.hidden=true;document.getElementById('home-search').requestSubmit()}
});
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
function actualizarApariencia(tema,fondo,tipo,fuente,acento){
 document.body.dataset.theme=tema;
  if(/^#[0-9a-fA-F]{6}$/.test(acento)){document.body.style.setProperty('--accent',acento);document.body.style.setProperty('--focus',acento)}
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
   imagenFondo.style.backgroundImage='url('+JSON.stringify(fuente)+')';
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
actualizarApariencia(document.body.dataset.theme,document.body.dataset.fondo,__WALLPAPER_KIND__,__WALLPAPER_SOURCE__,document.body.dataset.accent);
  </script>
</body></html>"#;

#[cfg(test)]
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
</style></head><body data-theme="__THEME__" style="--accent:__ACCENT__;--focus:__ACCENT__">
<main>
 <div class="eyebrow">Mazatl</div><h1>Configuración</h1>
 <p>Personaliza cómo buscas y navegas. Tus preferencias se guardan en este dispositivo.</p>
 <section class="card" aria-labelledby="search-heading">
  <h2 id="search-heading">Búsqueda</h2>
  <p class="hint">Este motor se usa en la barra de direcciones y en el buscador de las pestañas nuevas.</p>
  <label for="search-engine">Motor de búsqueda</label>
  <select id="search-engine" aria-label="Motor de búsqueda"><option value="google">Google</option><option value="duckduckgo">DuckDuckGo</option></select>
  <p id="status" role="status" aria-live="polite">Preferencia guardada en este dispositivo.</p>
 </section>
 <section class="card" aria-labelledby="security-heading">
  <h2 id="security-heading">Formularios y contraseñas</h2>
  <p class="hint">WebView2 puede completar formularios y ofrecer guardar contraseñas nuevas. El ajuste solo afecta a este perfil de Mazatl.</p>
  <label><input id="autofill-enabled" type="checkbox" __AUTOFILL__> Autorrellenar datos de formularios</label>
  <label><input id="password-save-enabled" type="checkbox" __PASSWORD_SAVE__> Guardar y completar contraseñas nuevas</label>
 </section>
</main>
<script>
const selector=document.getElementById('search-engine'), estado=document.getElementById('status');
function informarConfiguracion(ok,mensaje){estado.textContent=mensaje;estado.className=ok?'ok':'error'}
function actualizarApariencia(tema,fondo,tipo,fuente,acento){document.body.dataset.theme=tema;if(/^#[0-9a-fA-F]{6}$/.test(acento)){document.body.style.setProperty('--accent',acento);document.body.style.setProperty('--focus',acento)}}
selector.value='__SEARCH_ENGINE__';
selector.addEventListener('change',()=>{estado.className='';estado.textContent='Guardando…';window.ipc.postMessage('motor:'+selector.value)});
const auto=document.getElementById('autofill-enabled'),passwords=document.getElementById('password-save-enabled');
auto.addEventListener('change',()=>window.ipc.postMessage('autofill:'+(auto.checked?'true':'false')));
passwords.addEventListener('change',()=>window.ipc.postMessage('passwords:'+(passwords.checked?'true':'false')));
</script></body></html>"#;

const CONFIGURACION_HTML_V2: &str = r##"<!doctype html><html lang="es"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Configuración</title>
<style>
:root{color-scheme:dark;--text:#edf3ff;--muted:#aebbd0;--accent:#91bfff;--canvas:#111722;--surface:#1c2634;--surface2:#263244;--input:#151d29;--border:#ffffff1a;--focus:#78a9ff;--ok:#9de0c8;--error:#ff9a9a}
body[data-theme="claro"]{color-scheme:light;--text:#172033;--muted:#4b596f;--accent:#275d95;--canvas:#f3f6fb;--surface:#fff;--surface2:#eef2f7;--input:#fff;--border:#748397;--focus:#1d5fa8;--ok:#176b4b;--error:#a12626}
*{box-sizing:border-box}body{margin:0;min-height:100vh;background:var(--canvas);color:var(--text);font:14px 'Segoe UI',sans-serif}.layout{display:grid;grid-template-columns:230px minmax(0,1fr);min-height:100vh}.rail{position:sticky;top:0;height:100vh;padding:26px 13px;border-right:1px solid var(--border);background:var(--surface)}.brand{padding:0 12px 24px;font-size:18px;font-weight:650}.nav{display:grid;gap:4px}.nav a{padding:11px 12px;border-radius:9px;color:var(--muted);text-decoration:none}.nav a:hover,.nav a.active{background:var(--surface2);color:var(--text)}main{width:min(900px,100%);padding:40px clamp(18px,5vw,60px) 70px}.eyebrow{color:var(--accent);font-size:11px;font-weight:650;letter-spacing:.1em;text-transform:uppercase}h1{margin:8px 0 5px;font-size:30px}main>p{margin:0;color:var(--muted);line-height:1.5}.toolbar{position:sticky;top:0;z-index:2;padding:17px 0;background:var(--canvas)}input[type=search]{width:100%;height:42px;padding:0 13px;border:1px solid var(--border);border-radius:10px;background:var(--input);color:var(--text);font:14px 'Segoe UI',sans-serif}.group{scroll-margin-top:75px;margin:12px 0 30px}.group h2{margin:0 0 10px;font-size:20px}.card{display:grid;grid-template-columns:minmax(0,1fr) minmax(190px,270px);align-items:center;gap:20px;margin-top:9px;padding:17px 19px;border:1px solid var(--border);border-radius:13px;background:var(--surface)}.card[hidden],.group[hidden]{display:none}.copy h3{margin:0 0 5px;font-size:14px}.hint{margin:0;color:var(--muted);font-size:12px;line-height:1.5}.control{justify-self:stretch}.control select,.control input[type=text]{width:100%;height:38px;padding:0 10px;border:1px solid var(--border);border-radius:9px;background:var(--input);color:var(--text);font:13px 'Segoe UI',sans-serif}.toggle{display:flex;align-items:center;gap:9px;cursor:pointer}.toggle input{width:18px;height:18px;accent-color:var(--accent)}.quick-link{padding:9px 12px;border:1px solid var(--border);border-radius:9px;background:var(--surface2);color:var(--text);cursor:pointer}.quick-link:hover{border-color:var(--accent)}#status{min-height:20px;color:var(--muted);font-size:12px}#status.error{color:var(--error)}#status.ok{color:var(--ok)}
@media(max-width:740px){.layout{grid-template-columns:1fr}.rail{position:relative;height:auto;padding:14px;border-right:0;border-bottom:1px solid var(--border)}.brand{padding:0 5px 10px}.nav{grid-template-columns:repeat(2,1fr)}main{padding:24px 15px 50px}.card{grid-template-columns:1fr;gap:12px}}
</style></head><body data-theme="__THEME__" style="--accent:__ACCENT__;--focus:__ACCENT__"><div class="layout"><aside class="rail"><div class="brand">Configuración</div><nav class="nav" aria-label="Categorías"><a href="#general" class="active">General</a><a href="#appearance">Apariencia</a><a href="#privacy">Privacidad y seguridad</a><a href="#data">Perfiles y datos</a><a href="#system">Sistema</a></nav></aside><main><div class="eyebrow">Mazatl</div><h1>Configuración</h1><p>Preferencias de este perfil. Busca una opción o entra por categoría.</p><div class="toolbar"><input id="settings-search" type="search" placeholder="Buscar configuración" aria-label="Buscar configuración"></div>
<section id="general" class="group"><h2>General</h2><article class="card" data-search="búsqueda motor buscador"><div class="copy"><h3>Motor de búsqueda</h3><p class="hint">Se usa en la barra de direcciones y en nueva pestaña.</p></div><div class="control"><select id="search-engine">__SEARCH_OPTIONS__</select></div></article><article class="card" data-search="proveedor motor búsqueda personalizado plantilla"><div class="copy"><h3>Agregar proveedor</h3><p class="hint">Pega una plantilla HTTPS que incluya {searchTerms}. Los motores se guardan en este perfil.</p></div><div class="control"><input id="provider-name" type="text" maxlength="60" placeholder="Nombre (p. ej. Ecosia)"><input id="provider-template" type="text" maxlength="2048" placeholder="https://…/?q={searchTerms}"><button id="provider-add" class="quick-link" type="button">Agregar motor</button><div id="provider-list"></div></div></article><article class="card" data-search="inicio sesión pestañas nueva"><div class="copy"><h3>Al iniciar</h3><p class="hint">Abre nueva pestaña o continúa con las pestañas anteriores.</p></div><div class="control"><select id="startup-mode"><option value="nueva">Abrir nueva pestaña</option><option value="sesion">Continuar donde lo dejé</option></select></div></article></section>
<section id="appearance" class="group"><h2>Apariencia</h2><article class="card" data-search="tema color fondo wallpaper personalización"><div class="copy"><h3>Tema, color y fondo</h3><p class="hint">Tema claro u oscuro, acento, fondos y paquetes visuales.</p></div><div class="control"><button class="quick-link" onclick="window.ipc.postMessage('config:sidebar:appearance')">Abrir personalización</button></div></article></section>
<section id="privacy" class="group"><h2>Privacidad y seguridad</h2><article class="card" data-search="anuncios rastreadores filtros"><div class="copy"><h3>Bloqueo de anuncios y rastreadores</h3><p class="hint">Usa las listas de filtros instaladas para solicitudes web.</p></div><label class="toggle control"><input id="adblock-enabled" type="checkbox" __ADBLOCK__> Activado</label></article><article class="card" data-search="autorrelleno formularios"><div class="copy"><h3>Autorrelleno de formularios</h3><p class="hint">Permite a WebView2 completar datos de formularios.</p></div><label class="toggle control"><input id="autofill-enabled" type="checkbox" __AUTOFILL__> Activado</label></article><article class="card" data-search="contraseñas guardar"><div class="copy"><h3>Guardar contraseñas nuevas</h3><p class="hint">Permite a WebView2 ofrecer guardar y completar credenciales.</p></div><label class="toggle control"><input id="password-save-enabled" type="checkbox" __PASSWORD_SAVE__> Activado</label></article><article class="card" data-search="borrar cookies caché historial"><div class="copy"><h3>Datos de navegación</h3><p class="hint">Borra el historial y solicita a WebView2 limpiar caché y cookies.</p></div><button id="clear-data" class="quick-link control">Borrar datos…</button></article></section>
<section id="data" class="group"><h2>Perfiles y datos</h2><article class="card" data-search="importar exportar copia sincronizar"><div class="copy"><h3>Migración y copias</h3><p class="hint">Detecta perfiles, importa datos compatibles y administra copias locales.</p></div><button class="quick-link control" onclick="window.ipc.postMessage('config:sidebar:data')">Abrir datos y perfiles</button></article></section><section id="system" class="group"><h2>Sistema</h2><article class="card" data-search="webview2 motor extensiones"><div class="copy"><h3>Compatibilidad del motor</h3><p class="hint">Las funciones disponibles dependen de Microsoft Edge WebView2 y de sus APIs para aplicaciones de escritorio.</p></div><span class="hint control">Microsoft Edge WebView2</span></article></section><p id="status" role="status" aria-live="polite">Preferencias guardadas en este dispositivo.</p></main></div>
<script>const $=id=>document.getElementById(id),estado=$('status');function informarConfiguracion(ok,m){estado.textContent=m;estado.className=ok?'ok':'error'}function actualizarApariencia(t,f,k,s,a){document.body.dataset.theme=t;if(/^#[0-9a-fA-F]{6}$/.test(a)){document.body.style.setProperty('--accent',a);document.body.style.setProperty('--focus',a)}}$('search-engine').value='__SEARCH_ENGINE__';$('startup-mode').value='__STARTUP_MODE__';let providers=JSON.parse(__PROVIDERS_JSON__);function renderProviders(){const host=$('provider-list');host.replaceChildren();for(const p of providers.filter(x=>x.id.startsWith('custom-'))){const row=document.createElement('div');row.style.cssText='display:flex;align-items:center;gap:5px;margin-top:5px';const name=document.createElement('span');name.textContent=p.nombre;name.style.flex='1';const del=document.createElement('button');del.className='quick-link';del.textContent='Quitar';del.onclick=()=>window.ipc.postMessage('motor:remove:'+p.id);row.append(name,del);host.append(row)}}function actualizarProveedores(data,selected){providers=data;const select=$('search-engine');select.replaceChildren(...providers.map(p=>{const option=document.createElement('option');option.value=p.id;option.textContent=p.nombre;return option}));select.value=selected;renderProviders()}renderProviders();function sendSetting(key,value){estado.className='';estado.textContent='Guardando…';window.ipc.postMessage(key+':'+value)}$('search-engine').onchange=e=>window.ipc.postMessage('motor:'+e.target.value);$('provider-add').onclick=()=>{const name=$('provider-name').value.trim(),template=$('provider-template').value.trim();if(!name||!template){informarConfiguracion(false,'Completa el nombre y la plantilla del motor.');return}window.ipc.postMessage('motor:add:'+JSON.stringify([name,template]))};$('startup-mode').onchange=e=>sendSetting('inicio',e.target.value);for(const [id,key] of [['adblock-enabled','bloqueador'],['autofill-enabled','autofill'],['password-save-enabled','password_save']])$(id).onchange=e=>sendSetting(key,e.target.checked?'true':'false');$('clear-data').onclick=()=>{if(confirm('¿Borrar el historial, la caché y las cookies de este perfil?'))window.ipc.postMessage('borrar')};const input=$('settings-search'),cards=[...document.querySelectorAll('.card[data-search]')],nav=[...document.querySelectorAll('.nav a')];input.oninput=()=>{const q=input.value.trim().toLocaleLowerCase();for(const c of cards)c.hidden=!!q&&!((c.dataset.search+' '+c.innerText).toLocaleLowerCase().includes(q));for(const g of document.querySelectorAll('.group'))g.hidden=!!q&&!g.querySelector('.card:not([hidden])')};const obs=new IntersectionObserver(es=>es.forEach(e=>{if(e.isIntersecting)nav.forEach(a=>a.classList.toggle('active',a.hash==='#'+e.target.id))}),{rootMargin:'-20% 0px -70% 0px'});document.querySelectorAll('.group').forEach(g=>obs.observe(g));</script></body></html>"##;

const ATAJOS: &str = r#"addEventListener('keydown',e=>{const k=e.key.toLowerCase();
if(e.isTrusted&&e.ctrlKey&&k==='f'){e.preventDefault();window.ipc.postMessage('k:f');return}
if(e.isTrusted&&e.ctrlKey&&e.shiftKey&&k==='a'){e.preventDefault();window.ipc.postMessage('k:A');return}
if(e.isTrusted&&e.ctrlKey&&'ltw'.includes(k)){e.preventDefault();window.ipc.postMessage('k:'+(k==='t'&&e.shiftKey?'T':k))}},true);"#;

const ALTO_BARRA: f64 = 125.0;
const ANCHO_LATERAL: f64 = 260.0;
const INICIO: &str = "about:blank";
const AJUSTES: &str = "navegador://configuracion";
const EDGE_ADDONS_URL: &str = "https://microsoftedge.microsoft.com/addons/";

enum Evento {
    Barra(String),
    Atajo(usize, String),
    Media(usize, bool),
    Audio(usize, bool),
    Preview(usize, Option<String>),
    Find(usize, usize, usize),
    SugerenciasBusqueda(String, Vec<String>),
    EntidadBusqueda(String, Option<sugerencias::Entidad>),
    ConsultarSugerenciasInicio(usize, String),
    SugerenciasInicio(usize, String, Vec<String>),
    Carga(usize, bool, String),
    Titulo(usize, String),
    Favicon(usize, Option<String>),
    Descarga(downloads::Actualizacion),
    FalloProceso(usize, i32),
    Permisos(Result<Vec<permissions::Permiso>, String>),
    PermisosCambiados(Result<(), String>),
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

static PERFIL_ACTUAL: OnceLock<String> = OnceLock::new();
fn privado() -> bool {
    static PRIVADO: OnceLock<bool> = OnceLock::new();
    *PRIVADO.get_or_init(|| std::env::args().any(|a| a == "--private-session"))
}

fn abrir_privado() -> std::io::Result<()> {
    let carpeta =
        std::env::temp_dir().join(format!("Navegador-privado-{:032x}", rand::random::<u128>()));
    std::fs::create_dir(&carpeta)?;
    let resultado = std::process::Command::new(std::env::current_exe()?)
        .arg("--private-session")
        .env("APPDATA", carpeta.join("roaming"))
        .env("LOCALAPPDATA", carpeta.join("local"))
        .status();
    for _ in 0..5 {
        if std::fs::remove_dir_all(&carpeta).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    resultado.map(|_| ())
}
static BLOQUEADOR_ACTIVO: AtomicBool = AtomicBool::new(true);
static CONSULTA_SUGERENCIAS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Buscador {
    id: String,
    nombre: String,
    plantilla: String,
}

impl Default for Buscador {
    fn default() -> Self {
        Self::google()
    }
}

impl Buscador {
    fn google() -> Self {
        Self {
            id: "google".into(),
            nombre: "Google".into(),
            plantilla: "https://www.google.com/search?q={searchTerms}".into(),
        }
    }
    fn duckduckgo() -> Self {
        Self {
            id: "duckduckgo".into(),
            nombre: "DuckDuckGo".into(),
            plantilla: "https://duckduckgo.com/?q={searchTerms}".into(),
        }
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn accion(&self) -> &str {
        &self.plantilla
    }
    fn form_action(&self) -> &str {
        self.plantilla.split('?').next().unwrap_or(&self.plantilla)
    }
    fn lista() -> Vec<Self> {
        let mut list = vec![Self::google(), Self::duckduckgo()];
        if let Ok(Some(raw)) = cargar_valor_configuracion("motores_personalizados") {
            if let Ok(extra) = serde_json::from_str::<Vec<Self>>(&raw) {
                list.extend(extra.into_iter().filter(Self::valido));
            }
        }
        list
    }
    fn valido(&self) -> bool {
        self.id.starts_with("custom-")
            && !self.nombre.trim().is_empty()
            && self.nombre.len() <= 60
            && !self
                .nombre
                .chars()
                .any(|c| c.is_control() || c == '<' || c == '>')
            && self.plantilla.len() <= 2048
            && !self.plantilla.chars().any(char::is_control)
            && self.plantilla.matches("{searchTerms}").count() == 1
            && self
                .plantilla
                .replace("{searchTerms}", "consulta")
                .parse::<url::Url>()
                .is_ok_and(|url| {
                    url.scheme() == "https"
                        && url.host_str().is_some()
                        && url.username().is_empty()
                        && url.password().is_none()
                })
    }
    fn desde_id(id: &str) -> Option<Self> {
        Self::lista().into_iter().find(|provider| provider.id == id)
    }
    fn guardar_lista(list: &[Self]) -> std::io::Result<()> {
        guardar_valor_configuracion(
            "motores_personalizados",
            &serde_json::to_string(list).unwrap_or_else(|_| "[]".into()),
        )
    }
}

fn consulta_historial(url: &str, actual: &Buscador) -> Option<String> {
    std::iter::once(actual.clone())
        .chain([Buscador::google(), Buscador::duckduckgo()])
        .find_map(|motor| omnibox::consulta_buscador(url, motor.accion()))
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
    fijada: bool,
    grupo: Option<u64>,
    audio: bool,
    silenciada: bool,
    preview: Option<String>,
}

struct PestanaCerrada {
    url: String,
    titulo: String,
    favicon: Option<String>,
    fijada: bool,
    grupo: Option<u64>,
    silenciada: bool,
    posicion: usize,
}

impl PestanaCerrada {
    fn desde(tab: &Pestana, posicion: usize) -> Self {
        Self {
            url: tab.url.clone(),
            titulo: tab.titulo.clone(),
            favicon: tab.favicon.clone(),
            fijada: tab.fijada,
            grupo: tab.grupo,
            silenciada: tab.silenciada,
            posicion,
        }
    }

    fn restaurar(self, id: usize, pestanas: &mut Vec<Pestana>, grupos: &[GrupoPestanas]) -> usize {
        let fijadas = pestanas.iter().filter(|p| p.fijada).count();
        let grupo = self
            .grupo
            .filter(|id| !self.fijada && grupos.iter().any(|g| g.id == *id));
        let mut posicion = if self.fijada {
            self.posicion.min(fijadas)
        } else {
            self.posicion.clamp(fijadas, pestanas.len())
        };
        if let Some(grupo) = grupo {
            let miembros: Vec<_> = pestanas
                .iter()
                .enumerate()
                .filter(|(_, p)| p.grupo == Some(grupo))
                .map(|(i, _)| i)
                .collect();
            if let (Some(&primero), Some(&ultimo)) = (miembros.first(), miembros.last()) {
                posicion = posicion.clamp(primero, ultimo + 1);
            }
        }
        pestanas.insert(
            posicion,
            Pestana {
                id,
                vista: None,
                url: self.url,
                titulo: self.titulo,
                favicon: self.favicon,
                cargando: false,
                visible: false,
                fallo: false,
                fijada: self.fijada,
                grupo,
                audio: false,
                silenciada: self.silenciada,
                preview: None,
            },
        );
        posicion
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct GrupoPestanas {
    id: u64,
    nombre: String,
    color: String,
    contraido: bool,
}

fn color_grupo_valido(color: &str) -> bool {
    color.len() == 7 && color.starts_with('#') && color[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

fn guardar_grupos(grupos: &[GrupoPestanas]) {
    if !privado()
        && let Ok(json) = serde_json::to_vec(grupos)
    {
        let _ = fs::write(carpeta().join("grupos-pestanas.json"), json);
    }
}

// Conserva únicamente los iconos de las pestañas abiertas de este perfil.
fn favicon_guardable(valor: &str) -> bool {
    valor.len() <= 4096
        && url::Url::parse(valor).is_ok_and(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.username().is_empty()
                && u.password().is_none()
        })
}

fn imagen_favicon_guardable(valor: &str) -> bool {
    const PREFIJO: &str = "data:image/png;base64,";
    valor.strip_prefix(PREFIJO).is_some_and(|datos| {
        datos.len() <= 350_000
            && STANDARD
                .decode(datos)
                .is_ok_and(|png| png.starts_with(b"\x89PNG\r\n\x1a\n"))
    })
}

fn leer_favicons_sesion() -> std::collections::HashMap<String, String> {
    let datos = fs::read(carpeta().join("favicons-sesion.json")).unwrap_or_default();
    let mut iconos: std::collections::HashMap<String, String> =
        serde_json::from_slice(&datos).unwrap_or_default();
    iconos.retain(|pagina, icono| favicon_guardable(pagina) && imagen_favicon_guardable(icono));
    iconos
}

fn guardar_favicons_sesion(pestanas: &[Pestana]) {
    if privado() {
        return;
    }
    let iconos: std::collections::HashMap<&str, &str> = pestanas
        .iter()
        .filter_map(|p| {
            let icono = p.favicon.as_deref()?;
            (favicon_guardable(&p.url) && imagen_favicon_guardable(icono))
                .then_some((p.url.as_str(), icono))
        })
        .collect();
    if let Ok(datos) = serde_json::to_vec(&iconos)
        && let Err(error) = fs::write(carpeta().join("favicons-sesion.json"), datos)
    {
        eprintln!("No se pudieron guardar los favicons de sesión: {error}");
    }
}

fn borrar_favicons_sesion() {
    let _ = fs::remove_file(carpeta().join("favicons-sesion.json"));
}

fn registrar_recuperacion(vista: &WebView, proxy: &EventLoopProxy<Evento>, id: usize) {
    let web = vista.webview();
    let proxy = proxy.clone();
    let handler = ProcessFailedEventHandler::create(Box::new(move |_, args| {
        if let Some(args) = args {
            let mut tipo = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            unsafe {
                args.ProcessFailedKind(&mut tipo)?;
            }
            if tipo == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                || tipo == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
            {
                let _ = proxy.send_event(Evento::FalloProceso(id, tipo.0));
            }
        }
        Ok(())
    }));
    if let Err(error) = unsafe { web.add_ProcessFailed(&handler, &mut Default::default()) } {
        eprintln!("No se pudo observar el fallo de WebView2: {error}");
    }
}

fn enviar_favicon(webview: &ICoreWebView2_15, proxy: &EventLoopProxy<Evento>, id: usize) {
    let proxy = proxy.clone();
    let handler = GetFaviconCompletedHandler::create(Box::new(move |resultado, stream| {
        if resultado.is_err() {
            return Ok(());
        }
        let mut png = Vec::new();
        if let Some(stream) = stream {
            let mut buffer = [0u8; 8192];
            loop {
                let mut leidos = 0;
                let status = unsafe {
                    stream.Read(
                        buffer.as_mut_ptr().cast(),
                        buffer.len() as u32,
                        Some(&mut leidos),
                    )
                };
                if status.is_err() || leidos == 0 || png.len() + leidos as usize > 262_144 {
                    break;
                }
                png.extend_from_slice(&buffer[..leidos as usize]);
            }
        }
        let imagen = png
            .starts_with(b"\x89PNG\r\n\x1a\n")
            .then(|| format!("data:image/png;base64,{}", STANDARD.encode(png)));
        let _ = proxy.send_event(Evento::Favicon(id, imagen));
        Ok(())
    }));
    if let Err(error) =
        unsafe { webview.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, &handler) }
    {
        eprintln!("No se pudo obtener la imagen del favicon: {error}");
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

fn registrar_audio(vista: &WebView, proxy: &EventLoopProxy<Evento>, id: usize) {
    let Ok(core) = vista.webview().cast::<ICoreWebView2_8>() else {
        return;
    };
    let proxy = proxy.clone();
    let handler = IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |sender, _| {
        if let Some(sender) = sender
            && let Ok(core) = sender.cast::<ICoreWebView2_8>()
        {
            let mut audio = Default::default();
            if unsafe { core.IsDocumentPlayingAudio(&mut audio).is_ok() } {
                let _ = proxy.send_event(Evento::Audio(id, audio.as_bool()));
            }
        }
        Ok(())
    }));
    let _ = unsafe { core.add_IsDocumentPlayingAudioChanged(&handler, &mut 0) };
}

fn silenciar_vista(vista: &WebView, silenciada: bool) -> bool {
    vista
        .webview()
        .cast::<ICoreWebView2_8>()
        .is_ok_and(|core| unsafe { core.SetIsMuted(silenciada).is_ok() })
}

// WebView2 only captures a view that has already rendered. Keep the result in
// memory and discard oversized captures instead of writing screenshots to disk.
fn capturar_pestana(vista: &WebView, proxy: &EventLoopProxy<Evento>, id: usize) {
    use windows::Win32::System::Com::{STREAM_SEEK_SET, StructuredStorage::CreateStreamOnHGlobal};
    let Ok(stream) = (unsafe { CreateStreamOnHGlobal(Default::default(), true) }) else {
        return;
    };
    let lectura = stream.clone();
    let proxy = proxy.clone();
    let handler = CapturePreviewCompletedHandler::create(Box::new(move |resultado| {
        let imagen = resultado.ok().and_then(|_| {
            unsafe { lectura.Seek(0, STREAM_SEEK_SET, None).ok()? };
            let mut bytes = Vec::new();
            let mut bloque = [0u8; 16384];
            loop {
                let mut leidos = 0;
                unsafe {
                    lectura
                        .Read(
                            bloque.as_mut_ptr().cast(),
                            bloque.len() as u32,
                            Some(&mut leidos),
                        )
                        .ok()
                        .ok()?
                };
                bytes.extend_from_slice(&bloque[..leidos as usize]);
                if bytes.len() > 2 * 1024 * 1024 {
                    return None;
                }
                if leidos < bloque.len() as u32 {
                    break;
                }
            }
            (!bytes.is_empty()).then(|| format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
        });
        let _ = proxy.send_event(Evento::Preview(id, imagen));
        Ok(())
    }));
    let _ = unsafe {
        vista.webview().CapturePreview(
            COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
            &stream,
            &handler,
        )
    };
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

const ESPERA_SUSPENSION: std::time::Duration = std::time::Duration::from_secs(20);
const OBSERVAR_MEDIA: &str = r#"(() => {
 const report = () => {
  const playing = [...document.querySelectorAll('video,audio')].some(m => !m.paused && !m.ended && m.readyState > 1);
  try { window.ipc.postMessage('media:' + (playing ? '1' : '0')); } catch (_) {}
 };
 for (const event of ['playing','pause','ended','emptied']) document.addEventListener(event, report, true);
})()"#;

// Si el runtime no permite consultar el audio, se conserva la vista activa.
fn puede_suspender(vista: &WebView, descargas_activas: bool) -> bool {
    if descargas_activas {
        return false;
    }
    let Ok(w8) = vista.webview().cast::<ICoreWebView2_8>() else {
        return false;
    };
    let mut audio = Default::default();
    unsafe { w8.IsDocumentPlayingAudio(&mut audio).is_ok() && !audio.as_bool() }
}

fn visibilidad_pestana(
    vista: &WebView,
    visible: bool,
    estado: &mut bool,
    id: usize,
    pendientes: &mut HashMap<usize, std::time::Instant>,
    pagina: Rect,
) {
    if *estado == visible {
        return;
    }
    if visible {
        let seguia_activa = pendientes.remove(&id).is_some();
        let _ = vista.set_bounds(pagina);
        if seguia_activa {
            *estado = true;
        } else {
            visibilidad(vista, true, estado);
        }
    } else {
        *estado = false;
        // Mantiene el controlador visible fuera del área cliente mientras puede haber media.
        // Ocultarlo inmediatamente cambia la visibilidad de la página y puede pausar el vídeo.
        colocar_fuera_de_vista(vista, pagina);
        pendientes.insert(id, std::time::Instant::now() + ESPERA_SUSPENSION);
    }
}

fn colocar_fuera_de_vista(vista: &WebView, pagina: Rect) {
    let _ = vista.set_bounds(Rect {
        position: PhysicalPosition::new(-32000, -32000).into(),
        size: pagina.size,
    });
}

fn ajustar_pestana(tab: &Pestana, pagina: Rect) {
    if let Some(vista) = &tab.vista {
        if tab.visible {
            let _ = vista.set_bounds(pagina);
        } else {
            colocar_fuera_de_vista(vista, pagina);
        }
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
    let fijadas = pestanas.iter().filter(|p| p.fijada).count();
    let mut destino = if pestanas[desde].fijada {
        pos.min(fijadas.saturating_sub(1))
    } else {
        pos.max(fijadas).min(pestanas.len() - 1)
    };
    if let Some(grupo) = pestanas[desde].grupo {
        let primero = pestanas
            .iter()
            .position(|p| p.grupo == Some(grupo))
            .unwrap_or(desde);
        let ultimo = pestanas
            .iter()
            .rposition(|p| p.grupo == Some(grupo))
            .unwrap_or(desde);
        destino = destino.clamp(primero, ultimo);
    } else if pestanas[destino].grupo.is_some() {
        let grupo = pestanas[destino].grupo;
        let primero = pestanas
            .iter()
            .position(|p| p.grupo == grupo)
            .unwrap_or(destino);
        let ultimo = pestanas
            .iter()
            .rposition(|p| p.grupo == grupo)
            .unwrap_or(destino);
        destino = if desde < primero {
            primero.saturating_sub(1)
        } else {
            (ultimo + 1).min(pestanas.len() - 1)
        };
    }
    let pestana = pestanas.remove(desde);
    pestanas.insert(destino, pestana);
    if let Some(i) = pestanas.iter().position(|p| p.id == activa_id) {
        *activa = i;
    }
}

fn asignar_grupo(pestanas: &mut Vec<Pestana>, activa: &mut usize, id: usize, grupo: Option<u64>) {
    let Some(desde) = pestanas.iter().position(|p| p.id == id && !p.fijada) else {
        return;
    };
    let activa_id = pestanas[*activa].id;
    let anterior = pestanas[desde].grupo;
    let mut tab = pestanas.remove(desde);
    tab.grupo = grupo;
    let destino = grupo
        .or(anterior)
        .and_then(|g| pestanas.iter().rposition(|p| p.grupo == Some(g)))
        .map_or(pestanas.len(), |i| i + 1);
    pestanas.insert(destino, tab);
    if let Some(i) = pestanas.iter().position(|p| p.id == activa_id) {
        *activa = i;
    }
}

fn candidatas_cierre(pestanas: &[Pestana], referencia: usize, todas: bool) -> Vec<usize> {
    pestanas
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            !p.fijada
                && if todas {
                    *i != referencia
                } else {
                    *i > referencia
                }
        })
        .map(|(_, p)| p.id)
        .collect()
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

fn buscar_bounds(window: &Window) -> Rect {
    let total = window.inner_size();
    let escala = window.scale_factor();
    let arriba = alto_barra(total.height, escala);
    let ancho = ((390.0 * escala) as u32).min(total.width);
    Rect {
        position: PhysicalPosition::new(
            total.width.saturating_sub(ancho + (8.0 * escala) as u32) as i32,
            arriba as i32,
        )
        .into(),
        size: PhysicalSize::new(
            ancho,
            ((38.0 * escala) as u32).min(total.height.saturating_sub(arriba)),
        )
        .into(),
    }
}

fn popup_bounds(window: &Window) -> Rect {
    let total = window.inner_size();
    let scale = window.scale_factor();
    let top = alto_barra(total.height, scale);
    let width = ((360.0 * scale) as u32).min(total.width);
    let height = ((410.0 * scale) as u32).min(total.height.saturating_sub(top));
    Rect {
        position: PhysicalPosition::new(
            total.width.saturating_sub(width + (8.0 * scale) as u32) as i32,
            top as i32,
        )
        .into(),
        size: PhysicalSize::new(width, height).into(),
    }
}

fn busqueda_pestanas_bounds(window: &Window, alto: u32) -> Rect {
    let mut bounds = popup_bounds(window);
    let total = window.inner_size();
    let escala = window.scale_factor();
    let top = alto_barra(total.height, escala);
    bounds.size = PhysicalSize::new(
        ((380.0 * escala) as u32).min(total.width),
        ((alto.clamp(110, 410) as f64 * escala) as u32).min(total.height.saturating_sub(top)),
    ).into();
    bounds.position = PhysicalPosition::new(
        total.width.saturating_sub(((388.0 * escala) as u32).min(total.width)) as i32,
        top as i32,
    ).into();
    bounds
}

fn vista_previa_bounds(window: &Window, x: f64) -> Rect {
    let total = window.inner_size();
    let escala = window.scale_factor();
    let ancho = ((240.0 * escala) as u32).min(total.width);
    let arriba = ((42.0 * escala) as u32).min(total.height);
    let alto = ((174.0 * escala) as u32).min(total.height.saturating_sub(arriba));
    Rect {
        position: PhysicalPosition::new(
            ((x.max(0.0) * escala) as u32).min(total.width.saturating_sub(ancho)) as i32,
            arriba as i32,
        )
        .into(),
        size: PhysicalSize::new(ancho, alto).into(),
    }
}

fn menu_pestana_bounds(window: &Window, x: f64, opciones: usize) -> Rect {
    let total = window.inner_size();
    let escala = window.scale_factor();
    let ancho = ((220.0 * escala) as u32).min(total.width);
    let arriba = ((42.0 * escala) as u32).min(total.height);
    let alto = ((200.max(14 + 38 * opciones) as f64 * escala) as u32)
        .min(total.height.saturating_sub(arriba));
    Rect {
        position: PhysicalPosition::new(
            ((x.max(0.0) * escala) as u32).min(total.width.saturating_sub(ancho)) as i32,
            arriba as i32,
        )
        .into(),
        size: PhysicalSize::new(ancho, alto).into(),
    }
}

fn sugerencias_bounds(window: &Window, x: f64, width: f64, items: &serde_json::Value) -> Rect {
    let total = window.inner_size();
    let escala = window.scale_factor();
    let ancho = ((width * escala).max(1.0) as u32).min(total.width);
    let izquierda = ((x * escala).max(0.0) as u32).min(total.width.saturating_sub(ancho));
    let lista = items.as_array().map(Vec::as_slice).unwrap_or(&[]);
    let filas: usize = lista
        .iter()
        .map(|item| if item["tipo"] == "entidad" { 50 } else { 36 })
        .sum();
    let encabezado = if lista.iter().any(|item| item["tipo"] == "pagina") {
        26
    } else {
        0
    };
    let alto = ((14 + filas + encabezado) as f64 * escala) as u32;
    let arriba = ((90.0 * escala).round() as u32).min(total.height);
    Rect {
        position: PhysicalPosition::new(izquierda as i32, arriba as i32).into(),
        size: PhysicalSize::new(ancho, alto.min(total.height.saturating_sub(arriba))).into(),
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
        if !BLOQUEADOR_ACTIVO.load(Ordering::Relaxed) {
            return Ok(());
        }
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
    let inicio_vista = std::time::Instant::now();
    let (autofill, passwords) = preferencias_vista();
    let (p1, p2, p3, p4) = (proxy.clone(), proxy.clone(), proxy.clone(), proxy.clone());
    let es_configuracion = url == AJUSTES;
    let es_inicio = url == INICIO;
    let token_inicio = token_fondo.to_string();
    let configuracion_activa = Rc::new(Cell::new(es_configuracion));
    let configuracion_ipc = configuracion_activa.clone();
    let configuracion_carga = configuracion_activa.clone();
    let mut builder = WebViewBuilder::new()
        // Reutiliza el entorno de la barra: un solo proceso navegador, caché y cookies compartidos.
        .with_environment(entorno.clone())
        .with_general_autofill_enabled(autofill)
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
        .with_initialization_script(OBSERVAR_MEDIA)
        .with_initialization_script(include_str!("atajos-navegacion.js"))
        .with_initialization_script(include_str!("picture-in-picture.js"))
        .with_initialization_script_for_main_only(include_str!("buscar-en-pagina.js"), false)
        // Filtra los anuncios de YouTube en la propia pagina, tambien dentro de iframes.
        .with_initialization_script_for_main_only(include_str!("youtube.js"), false)
        // Solo la página local de configuración puede enviar cambios; las páginas web solo atajos.
        .with_ipc_handler(move |m| {
            if es_inicio
                && es_inicio_interno(&m.uri().to_string(), &token_inicio)
                && m.body().starts_with("home:suggest:")
            {
                if let Ok(q) = serde_json::from_str::<String>(&m.body()[13..]) {
                    let _ = p1.send_event(Evento::ConsultarSugerenciasInicio(id, q));
                }
            } else if m.body() == "popup:dismiss" {
                let _ = p1.send_event(Evento::Barra("popup:close".into()));
            } else if let Some(json) = m.body().strip_prefix("find:result:") {
                if let Ok([actual, total]) = serde_json::from_str::<[usize; 2]>(json) {
                    let _ = p1.send_event(Evento::Find(id, actual, total));
                }
            } else if let Some(accion) = m.body().strip_prefix("shortcut:") {
                let _ = p1.send_event(Evento::Atajo(id, format!("shortcut:{accion}")));
            } else if let Some(k) = m.body().strip_prefix("k:") {
                let _ = p1.send_event(Evento::Atajo(id, k.to_string()));
            } else if let Some(value) = m.body().strip_prefix("media:") {
                if matches!(value, "0" | "1") {
                    let _ = p1.send_event(Evento::Media(id, value == "1"));
                }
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
    if let Err(error) = configurar_opciones_formularios(&vista, autofill, passwords) {
        eprintln!("No se pudo configurar el guardado de contraseñas: {error}");
    }
    registrar_favicon(&vista, proxy, id);
    registrar_audio(&vista, proxy, id);
    registrar_recuperacion(&vista, proxy, id);
    downloads::registrar(&vista, proxy);
    // Primero el bloqueador y después la carga, para filtrar desde el inicio.
    if let Err(e) = bloquear(&vista, motor.clone()) {
        eprintln!("No se pudo activar el bloqueador: {e}");
    }
    if url != INICIO && url != AJUSTES {
        vista.load_url(url)?;
    }
    medir_pestanas("crear_vista", inicio_vista, 1);
    Ok(vista)
}

// Las mediciones son locales y optativas. No se registran direcciones ni datos privados.
fn medir_pestanas(operacion: &str, inicio: std::time::Instant, cantidad: usize) {
    use std::io::Write;
    use std::sync::Mutex;
    static ARCHIVO: OnceLock<Option<Mutex<fs::File>>> = OnceLock::new();
    if privado() {
        return;
    }
    let archivo = ARCHIVO.get_or_init(|| {
        if std::env::var_os("NAVEGADOR_MEDIR_PESTANAS").as_deref()
            != Some(std::ffi::OsStr::new("1"))
        {
            return None;
        }
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(carpeta().join("rendimiento-pestanas.csv"))
            .ok()
            .map(Mutex::new)
    });
    if let Some(archivo) = archivo
        && let Ok(mut archivo) = archivo.lock()
    {
        let microsegundos = inicio.elapsed().as_micros();
        let _ = writeln!(archivo, "{operacion},{microsegundos},{cantidad}");
    }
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
        buscador.clone(),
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
            if t.silenciada {
                let _ = silenciar_vista(&vista, true);
            }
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
    let id = PERFIL_ACTUAL
        .get()
        .map(String::as_str)
        .unwrap_or(profiles::DEFAULT_PROFILE_ID);
    let dir = profiles::roaming_profile_dir(id);
    let _ = fs::create_dir_all(&dir);
    dir
}

fn abrir_perfil(id: &str) -> Result<(), String> {
    if id
        == PERFIL_ACTUAL
            .get()
            .map(String::as_str)
            .unwrap_or(profiles::DEFAULT_PROFILE_ID)
    {
        return Ok(());
    }
    let executable = std::env::current_exe()
        .map_err(|error| format!("No se encontró el ejecutable del navegador: {error}"))?;
    std::process::Command::new(executable)
        .arg("--profile")
        .arg(id)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("No se pudo abrir el perfil: {error}"))
}

fn configurar_opciones_formularios(
    webview: &WebView,
    autofill: bool,
    passwords: bool,
) -> Result<(), String> {
    let core = webview.webview();
    let settings = unsafe { core.Settings() }
        .map_err(|error| format!("No se pudo abrir la configuración WebView2: {error}"))?;
    let settings = settings
        .cast::<ICoreWebView2Settings4>()
        .map_err(|error| format!("Este runtime no ofrece el control de contraseñas: {error}"))?;
    unsafe { settings.SetIsGeneralAutofillEnabled(autofill) }
        .map_err(|error| format!("No se pudo cambiar el autorrelleno: {error}"))?;
    unsafe { settings.SetIsPasswordAutosaveEnabled(passwords) }
        .map_err(|error| format!("No se pudo cambiar el guardado de contraseñas: {error}"))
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
        icon: metadata.and_then(extensions::extension_icon),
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

fn inspeccionar_siguiente_extension(
    queue: &mut VecDeque<PathBuf>,
    proxy: &EventLoopProxy<Evento>,
    lateral: &WebView,
) {
    if let Some(path) = queue.pop_front() {
        let proxy = proxy.clone();
        std::thread::spawn(move || {
            let result = extensions::inspect_folder(&path);
            let _ = proxy.send_event(Evento::ExtensionPreview(result));
        });
    } else {
        let _ = lateral
            .evaluate_script("extensionStatus('Terminó la revisión de extensiones migradas.')");
    }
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
        .replace("__SEARCH_ACTION__", &html_escape(buscador.form_action()))
        .replace("__SEARCH_TEMPLATE__", &cadena_js(buscador.accion()))
        .replace("__THEME__", tema.id())
        .replace("__ACCENT__", &cargar_acento())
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
    BARRA
        .replace("__THEME__", tema.id())
        .replace("__ACCENT__", &cargar_acento())
        .replace(
            "</body>",
            &format!(
                "<script>{} {} aplicarBarraPersonalizada({});</script></body>",
                include_str!("barra-personalizada.js"),
                include_str!("atajos-navegacion.js"),
                serde_json::to_string(&orden_barra()).unwrap_or_else(|_| "[]".into())
            ),
        )
}

fn validar_orden_barra(orden: &[String]) -> bool {
    let permitidos = ["favoritos", "ajustes", "descargas", "extensiones"];
    orden.iter().any(|id| id == "ajustes")
        && orden
            .iter()
            .enumerate()
            .all(|(i, id)| permitidos.contains(&id.as_str()) && !orden[..i].contains(id))
}

fn destino_atajo(accion: &str, actual: usize, cantidad: usize) -> Option<usize> {
    if cantidad == 0 || actual >= cantidad {
        return None;
    }
    match accion {
        "siguiente" => Some((actual + 1) % cantidad),
        "anterior" => Some((actual + cantidad - 1) % cantidad),
        _ => {
            let numero = accion.strip_prefix("numero:")?.parse::<usize>().ok()?;
            match numero {
                1..=8 if numero <= cantidad => Some(numero - 1),
                9 => Some(cantidad - 1),
                _ => None,
            }
        }
    }
}

fn orden_barra() -> Vec<String> {
    cargar_valor_configuracion("barra_orden")
        .ok()
        .flatten()
        .and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok())
        .filter(|orden| validar_orden_barra(orden))
        .unwrap_or_else(|| {
            ["favoritos", "ajustes", "descargas", "extensiones"]
                .map(str::to_owned)
                .to_vec()
        })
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
        .replace("__ACCENT__", &cargar_acento())
        .replace("__BACKGROUND_OPTIONS__", &options)
        .replace("__BACKGROUND__", fondo.id())
}

fn pagina_configuracion(buscador: Buscador, tema: Tema) -> String {
    let providers = Buscador::lista();
    let options = providers
        .iter()
        .map(|p| {
            format!(
                "<option value=\"{}\">{}</option>",
                html_escape(&p.id),
                html_escape(&p.nombre)
            )
        })
        .collect::<String>();
    let providers_json = serde_json::to_string(&providers).unwrap_or_else(|_| "[]".into());
    CONFIGURACION_HTML_V2
        .replace(
            "<section id=\"appearance\" class=\"group\"><h2>Apariencia</h2>",
            "<section id=\"appearance\" class=\"group\"><h2>Apariencia</h2><article class=\"card\" data-search=\"barra herramientas botones orden personalizar\"><div class=\"copy\"><h3>Barra de herramientas</h3><p class=\"hint\">Elige los botones visibles y su orden. Configuración permanece disponible.</p></div><div class=\"control\"><div id=\"toolbar-options\"></div><button id=\"toolbar-save\" class=\"quick-link\">Guardar barra</button></div></article>"
        )
        .replace("</body>", &format!(
            "<script>{}</script></body>",
            include_str!("barra-configuracion.js").replace("__TOOLBAR_JSON__",
                &serde_json::to_string(&orden_barra()).unwrap_or_else(|_| "[]".into()))
        ))
        .replace("__SEARCH_ENGINE__", buscador.id())
        .replace("__SEARCH_OPTIONS__", &options)
        .replace("__PROVIDERS_JSON__", &cadena_js(&providers_json))
        .replace("__THEME__", tema.id())
        .replace("__ACCENT__", &cargar_acento())
        .replace(
            "__STARTUP_MODE__",
            if cargar_valor_configuracion("inicio")
                .ok()
                .flatten()
                .as_deref()
                == Some("nueva")
            {
                "nueva"
            } else {
                "sesion"
            },
        )
        .replace(
            "__ADBLOCK__",
            if cargar_booleano("bloqueador", true) {
                "checked"
            } else {
                ""
            },
        )
        .replace(
            "__AUTOFILL__",
            if cargar_booleano("autofill", true) {
                "checked"
            } else {
                ""
            },
        )
        .replace(
            "__PASSWORD_SAVE__",
            if cargar_booleano("password_save", false) {
                "checked"
            } else {
                ""
            },
        )
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn cargar_booleano(clave: &str, valor_por_defecto: bool) -> bool {
    match cargar_valor_configuracion(clave).ok().flatten().as_deref() {
        Some("true") => true,
        Some("false") => false,
        _ => valor_por_defecto,
    }
}

thread_local! {
    static PREFERENCIAS_VISTA: Cell<Option<(bool, bool)>> = const { Cell::new(None) };
}

fn preferencias_vista() -> (bool, bool) {
    PREFERENCIAS_VISTA.with(|cache| {
        if let Some(valor) = cache.get() {
            return valor;
        }
        let valor = (
            cargar_booleano("autofill", true),
            cargar_booleano("password_save", false),
        );
        cache.set(Some(valor));
        valor
    })
}

fn message_bool(message: &str, key: &str) -> Option<bool> {
    match message.strip_prefix(&format!("{key}:"))? {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn cargar_acento() -> String {
    let id = cargar_valor_configuracion("acento")
        .ok()
        .flatten()
        .unwrap_or_default();
    match id.as_str() {
        "violeta" => "#8a61c9".into(),
        "esmeralda" => "#167b55".into(),
        "coral" => "#b44352".into(),
        "cian" => "#087a83".into(),
        value if acento_valido(value) => value.to_string(),
        _ => "#83b7ff".into(),
    }
}

fn acento_valido(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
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
    fs::write(ruta, format!("{}\n", lineas.join("\n")))?;
    PREFERENCIAS_VISTA.with(|cache| cache.set(None));
    Ok(())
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

fn guardar_buscador(buscador: &Buscador) -> std::io::Result<()> {
    guardar_valor_configuracion("motor", buscador.id())
}

fn agregar_motor(nombre: &str, plantilla: &str) -> Result<Buscador, String> {
    let provider = Buscador {
        id: format!("custom-{:x}", rand::random::<u64>()),
        nombre: nombre.trim().to_string(),
        plantilla: plantilla.trim().to_string(),
    };
    if !provider.valido() {
        return Err("Usa un nombre corto y una URL HTTPS con exactamente un {searchTerms}.".into());
    }
    let mut custom = Buscador::lista()
        .into_iter()
        .filter(|p| p.id.starts_with("custom-"))
        .collect::<Vec<_>>();
    if custom.len() >= 20 {
        return Err("Este perfil ya tiene 20 motores personalizados.".into());
    }
    custom.push(provider.clone());
    Buscador::guardar_lista(&custom).map_err(|e| format!("No se pudo guardar el motor: {e}"))?;
    Ok(provider)
}

fn quitar_motor(id: &str) -> Result<(), String> {
    let mut custom = Buscador::lista()
        .into_iter()
        .filter(|p| p.id.starts_with("custom-"))
        .collect::<Vec<_>>();
    let before = custom.len();
    custom.retain(|p| p.id != id);
    if custom.len() == before {
        return Err("Ese motor personalizado ya no existe.".into());
    }
    Buscador::guardar_lista(&custom).map_err(|e| format!("No se pudo quitar el motor: {e}"))?;
    Ok(())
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
        "actualizarApariencia({},{},{},{},{})",
        cadena_js(tema.id()),
        cadena_js(fondo.id()),
        cadena_js(fondo_personalizado.map_or("ninguno", FondoPersonalizado::tipo)),
        cadena_js(fondo_personalizado.map_or("", FondoPersonalizado::fuente)),
        cadena_js(&cargar_acento())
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
        "informarFondo({},{},{},{},{},{})",
        ok,
        cadena_js(mensaje),
        cadena_js(tema.id()),
        cadena_js(fondo.id()),
        cadena_js(personalizado.map_or("ninguno", FondoPersonalizado::tipo)),
        cadena_js(&cargar_acento())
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
    if privado() && matches!(nombre, "historial.txt" | "sesion.txt") {
        return;
    }
    let texto: String = datos
        .iter()
        .map(|(u, t)| format!("{u}\t{}\n", t.replace(['\n', '\r', '\t'], " ")))
        .collect();
    if let Err(e) = fs::write(carpeta().join(nombre), texto) {
        eprintln!("No se pudo guardar {nombre}: {e}");
    }
}

fn guardar_estado_sesion(pestanas: &[Pestana], activa: usize) {
    if !privado() && !pestanas.is_empty() {
        let snapshot = session_store::Session {
            version: 1,
            active: activa.min(pestanas.len() - 1),
            tabs: pestanas
                .iter()
                .map(|p| session_store::Tab {
                    url: p.url.clone(),
                    title: p.titulo.clone(),
                    pinned: p.fijada,
                    group: p.grupo,
                    muted: p.silenciada,
                })
                .collect(),
        };
        if let Err(error) =
            session_store::save(&carpeta().join("sesion-recuperacion.json"), &snapshot)
        {
            eprintln!("No se pudo guardar la sesión de recuperación: {error}");
        }
    }
    let abiertas: Vec<_> = pestanas
        .iter()
        .map(|t| (t.url.clone(), t.titulo.clone()))
        .collect();
    guardar("sesion.txt", &abiertas);
    guardar_favicons_sesion(pestanas);
    if !privado() {
        let fijadas: Vec<_> = pestanas.iter().map(|p| (&p.url, p.fijada)).collect();
        if let Ok(json) = serde_json::to_vec(&fijadas) {
            let _ = fs::write(carpeta().join("fijadas.json"), json);
        }
        let grupos: Vec<_> = pestanas.iter().map(|p| (&p.url, p.grupo)).collect();
        if let Ok(json) = serde_json::to_vec(&grupos) {
            let _ = fs::write(carpeta().join("pestanas-grupos.json"), json);
        }
        let silencios: Vec<_> = pestanas.iter().map(|p| (&p.url, p.silenciada)).collect();
        if let Ok(json) = serde_json::to_vec(&silencios) {
            let _ = fs::write(carpeta().join("silencios.json"), json);
        }
    }
}

fn guardar_al_cerrar(
    pestanas: &[Pestana],
    activa: usize,
    historial: &[(String, String)],
    visitas: &HashMap<String, omnibox::Visita>,
    ruta_visitas: &std::path::Path,
    sesion_pendiente: bool,
    visitas_pendientes: bool,
) {
    if sesion_pendiente {
        guardar_estado_sesion(pestanas, activa);
    }
    if visitas_pendientes && !privado() {
        omnibox::guardar(ruta_visitas, visitas);
        guardar("historial.txt", historial);
    }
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
        Some(
            buscador
                .accion()
                .replace("{searchTerms}", &codificar(texto)),
        )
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
            '<' => salida.push_str("\\u003c"),
            '>' => salida.push_str("\\u003e"),
            '&' => salida.push_str("\\u0026"),
            c if c.is_control() || c == '\u{2028}' || c == '\u{2029}' => {
                salida.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => salida.push(c),
        }
    }
    salida.push('"');
    salida
}

fn punto_en_poligono(x: f32, y: f32, puntos: &[(f32, f32)]) -> bool {
    let mut dentro = false;
    let mut anterior = puntos.len() - 1;
    for actual in 0..puntos.len() {
        let (xi, yi) = puntos[actual];
        let (xj, yj) = puntos[anterior];
        if (yi > y) != (yj > y)
            && x < (xj - xi) * (y - yi) / (yj - yi) + xi
        {
            dentro = !dentro;
        }
        anterior = actual;
    }
    dentro
}

fn icono_ventana() -> Result<Icon, Box<dyn std::error::Error>> {
    const LADO: u32 = 32;
    const FONDO: [u8; 4] = [32, 37, 49, 255];
    const AZUL: [u8; 4] = [131, 183, 255, 255];
    const GRIS: [u8; 4] = [199, 208, 223, 255];
    const CARA: [(f32, f32); 14] = [
        (13.0, 13.0), (19.0, 27.0), (28.0, 33.0), (32.0, 43.0),
        (36.0, 33.0), (45.0, 27.0), (51.0, 13.0), (44.0, 21.0),
        (39.0, 22.0), (35.0, 30.0), (32.0, 33.0), (29.0, 30.0),
        (25.0, 22.0), (20.0, 21.0),
    ];
    const ASTA_IZQUIERDA: [(f32, f32); 5] = [
        (13.0, 13.0), (17.0, 23.0), (11.0, 19.0), (8.0, 12.0), (14.0, 17.0),
    ];
    const ASTA_DERECHA: [(f32, f32); 5] = [
        (51.0, 13.0), (47.0, 23.0), (53.0, 19.0), (56.0, 12.0), (50.0, 17.0),
    ];
    const MEJILLA_IZQUIERDA: [(f32, f32); 4] = [
        (15.0, 29.0), (25.0, 32.0), (29.0, 39.0), (20.0, 36.0),
    ];
    const MEJILLA_DERECHA: [(f32, f32); 4] = [
        (49.0, 29.0), (39.0, 32.0), (35.0, 39.0), (44.0, 36.0),
    ];
    const NARIZ: [(f32, f32); 4] = [(27.0, 38.0), (32.0, 51.0), (37.0, 38.0), (32.0, 43.0)];
    const OJO_IZQUIERDO: [(f32, f32); 3] = [(26.0, 36.0), (30.0, 39.0), (26.0, 38.0)];
    const OJO_DERECHO: [(f32, f32); 3] = [(38.0, 36.0), (34.0, 39.0), (38.0, 38.0)];
    let mut rgba = Vec::with_capacity((LADO * LADO * 4) as usize);
    for y in 0..LADO {
        for x in 0..LADO {
            let x = (x as f32 + 0.5) * 2.0;
            let y = (y as f32 + 0.5) * 2.0;
            let dx = (x - 32.0).abs();
            let dy = (y - 32.0).abs();
            let esquina = (dx - 16.0).max(0.0).powi(2) + (dy - 16.0).max(0.0).powi(2);
            let fondo = dx <= 16.0 && dy <= 16.0 && esquina <= 16.0 * 16.0;
            let cara = punto_en_poligono(x, y, &CARA)
                || punto_en_poligono(x, y, &ASTA_IZQUIERDA)
                || punto_en_poligono(x, y, &ASTA_DERECHA);
            let mejilla = punto_en_poligono(x, y, &MEJILLA_IZQUIERDA)
                || punto_en_poligono(x, y, &MEJILLA_DERECHA);
            let ojo = punto_en_poligono(x, y, &OJO_IZQUIERDO)
                || punto_en_poligono(x, y, &OJO_DERECHO);
            let color = if !fondo {
                [0, 0, 0, 0]
            } else if ojo {
                FONDO
            } else if punto_en_poligono(x, y, &NARIZ) {
                GRIS
            } else if mejilla || cara {
                AZUL
            } else {
                FONDO
            };
            rgba.extend_from_slice(&color);
        }
    }
    Ok(Icon::from_rgba(rgba, LADO, LADO)?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|a| a == "--private") && !privado() {
        abrir_privado()?;
        return Ok(());
    }
    if !privado() && updater::installed_location() {
        match updater::download_latest() {
            Ok(Some(update)) => match updater::launch_silent(&update) {
                Ok(()) => return Ok(()),
                Err(error) => eprintln!("No se pudo iniciar la actualización: {error}"),
            },
            Ok(None) => {}
            Err(error) => eprintln!("No se pudo comprobar la actualización: {error}"),
        }
    }
    let mut perfiles = profiles::load_or_create_default()?;
    let perfil_id = profiles::profile_from_args()
        .filter(|id| perfiles.iter().any(|perfil| &perfil.id == id))
        .unwrap_or_else(|| profiles::DEFAULT_PROFILE_ID.into());
    PERFIL_ACTUAL
        .set(perfil_id.clone())
        .map_err(|_| "No se pudo inicializar el perfil activo")?;
    BLOQUEADOR_ACTIVO.store(cargar_booleano("bloqueador", true), Ordering::Relaxed);
    let event_loop = EventLoopBuilder::<Evento>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Mazatl")
        .with_window_icon(Some(icono_ventana()?))
        .with_inner_size(LogicalSize::new(1100.0, 750.0))
        .with_decorations(false)
        .with_resizable(true)
        .build(&event_loop)?;
    let proxy = event_loop.create_proxy();
    let p = proxy.clone();
    // WebView2's default data directory is not writable when installed in Program Files.
    let app_local_data_dir = profiles::local_profile_dir(&perfil_id);
    fs::create_dir_all(&app_local_data_dir)?;
    let webview_data_dir = app_local_data_dir.join("WebView2");
    fs::create_dir_all(&webview_data_dir)?;
    let mut web_context = WebContext::new(Some(webview_data_dir));
    let mut buscador = cargar_buscador();
    let mut tema = cargar_tema();
    let mut acento = cargar_acento();
    let mut fondo = cargar_fondo_inicio();
    let token_fondo = format!(
        "{:032x}{:032x}",
        rand::random::<u128>(),
        rand::random::<u128>()
    );
    let mut fondo_personalizado = cargar_fondo_personalizado(&token_fondo);
    let html_barra = if privado() {
        render_barra(tema).replace("Mazatl</strong>", "Mazatl privado</strong>")
    } else {
        render_barra(tema)
    };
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
        .with_general_autofill_enabled(cargar_booleano("autofill", true))
        .with_html(html_barra)
        .with_bounds(areas(&window, false).0)
        .with_ipc_handler(move |m| {
            let _ = p.send_event(Evento::Barra(m.body().clone()));
        })
        .build_as_child(&window)?;
    if let Err(error) = configurar_opciones_formularios(
        &barra,
        cargar_booleano("autofill", true),
        cargar_booleano("password_save", false),
    ) {
        eprintln!("No se pudo configurar el guardado de contraseñas: {error}");
    }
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
    let ruta_visitas = carpeta().join("visitas-sugerencias.json");
    let mut visitas = if privado() {
        HashMap::new()
    } else {
        omnibox::cargar(&ruta_visitas)
    };
    if privado() {
        historial.clear();
    }
    for (url, _) in &historial {
        let visita = visitas.entry(url.clone()).or_default();
        if visita.consulta.is_none() {
            visita.consulta = consulta_historial(url, &buscador);
        }
    }
    let mut marcadores = leer("marcadores.txt");
    let mut favicons_marcadores: HashMap<String, String> = serde_json::from_slice(
        &fs::read(carpeta().join("favicons-marcadores.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    favicons_marcadores
        .retain(|url, icono| favicon_guardable(url) && imagen_favicon_guardable(icono));
    let mut fuentes_migracion: Vec<migration::SourceProfile> = Vec::new();
    let iniciar_nueva = cargar_valor_configuracion("inicio")
        .ok()
        .flatten()
        .as_deref()
        == Some("nueva");
    let sesion_guardada = if privado() || iniciar_nueva {
        None
    } else {
        session_store::load(&carpeta().join("sesion-recuperacion.json"))
    };
    let mut sesion = if let Some(snapshot) = &sesion_guardada {
        snapshot
            .tabs
            .iter()
            .map(|p| (p.url.clone(), p.title.clone()))
            .collect()
    } else if privado() {
        Vec::new()
    } else {
        leer("sesion.txt")
    };
    if iniciar_nueva {
        sesion.clear();
    }
    migrar_inicio_antiguo(&mut sesion);
    if sesion.is_empty() {
        sesion.push((INICIO.into(), "Nueva pestaña".into()));
    }
    let mut panel_abierto = false;
    let favicons_sesion = leer_favicons_sesion();
    let fijadas: Vec<(String, bool)> = if let Some(snapshot) = &sesion_guardada {
        snapshot
            .tabs
            .iter()
            .map(|p| (p.url.clone(), p.pinned))
            .collect()
    } else if privado() {
        Vec::new()
    } else {
        fs::read(carpeta().join("fijadas.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    };
    let mut grupos: Vec<GrupoPestanas> = if privado() {
        Vec::new()
    } else {
        fs::read(carpeta().join("grupos-pestanas.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    };
    let membresias: Vec<(String, Option<u64>)> = if let Some(snapshot) = &sesion_guardada {
        snapshot
            .tabs
            .iter()
            .map(|p| (p.url.clone(), p.group))
            .collect()
    } else if privado() {
        Vec::new()
    } else {
        fs::read(carpeta().join("pestanas-grupos.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    };
    let silencios: Vec<(String, bool)> = if let Some(snapshot) = &sesion_guardada {
        snapshot
            .tabs
            .iter()
            .map(|p| (p.url.clone(), p.muted))
            .collect()
    } else if privado() {
        Vec::new()
    } else {
        fs::read(carpeta().join("silencios.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    };
    // Las pestañas restauradas se crean sin WebView; solo la activa se carga al arrancar.
    let mut pestanas: Vec<Pestana> = sesion
        .into_iter()
        .enumerate()
        .map(|(id, (url, titulo))| Pestana {
            id,
            audio: false,
            silenciada: silencios.get(id).is_some_and(|(u, s)| u == &url && *s),
            preview: None,
            fijada: fijadas.get(id).is_some_and(|(u, f)| u == &url && *f),
            grupo: membresias
                .get(id)
                .filter(|(u, _)| u == &url)
                .and_then(|(_, g)| *g)
                .filter(|g| {
                    grupos.iter().any(|grupo| grupo.id == *g)
                        && !fijadas.get(id).is_some_and(|(u, f)| u == &url && *f)
                }),
            vista: None,
            favicon: favicons_sesion.get(&url).cloned(),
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
    let mut descargas: Vec<downloads::Actualizacion> = Vec::new();
    let mut ultima_barra_marcadores = String::new();
    let mut suspensiones_pendientes: HashMap<usize, std::time::Instant> = HashMap::new();
    let mut media_activa: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut recuperaciones: HashMap<usize, (std::time::Instant, u8)> = HashMap::new();
    let mut activa = sesion_guardada.as_ref().map_or(0, |s| s.active);
    let mut cerradas: Vec<PestanaCerrada> = Vec::new();
    let mut barra_visible = true;
    let mut lateral_visible = false;
    let mut popup: Option<(WebView, &'static str)> = None;
    let mut altura_busqueda_pestanas = 150;
    let mut preview_hover: Option<(usize, f64)> = None;
    let mut buscar_en: Option<usize> = None;
    let mut consulta_en_pagina = String::new();
    let mut privado_enlinea = false;
    let mut opciones_popup = String::from("[]");
    let mut consulta_popup = String::new();
    let mut seleccion_popup = 0usize;
    let mut geometria_popup: Option<(u64, u64, usize, u32, u32)> = None;
    let mut sugerencias_visibles = false;
    let mut menu_pestana_opciones: Vec<(String, String)> = Vec::new();
    let mut minimizada = window.is_minimized();
    let mut actualizacion_pendiente = None;
    let mut extension_pendiente: Option<PendingExtension> = None;
    let mut cola_extensiones_migracion: VecDeque<PathBuf> = VecDeque::new();
    asegurar_vista(
        &mut pestanas,
        activa,
        &window,
        &proxy,
        &motor,
        buscador.clone(),
        tema,
        fondo,
        fondo_personalizado.as_ref(),
        &token_fondo,
        &entorno,
        panel_abierto,
    );
    for (i, t) in pestanas.iter_mut().enumerate() {
        if let Some(v) = &t.vista {
            visibilidad_pestana(
                v,
                i == activa && !minimizada,
                &mut t.visible,
                t.id,
                &mut suspensiones_pendientes,
                areas(&window, panel_abierto).1,
            );
        }
    }

    let mut ultima_pestana_visible = pestanas[activa].visible.then_some(pestanas[activa].id);
    let mut ultimo_titulo_ventana = String::new();
    let mut ultimo_render_barra = String::new();
    let mut ultimo_maximizado = None;
    let mut guardado_pendiente: Option<std::time::Instant> = None;
    let mut visitas_pendientes = false;
    event_loop.run(move |event, _, control_flow| {
        let inicio_pestana = match &event {
            Event::UserEvent(Evento::Barra(m)) if m.starts_with("ver:") || m == "nueva" || m == "k:t" => Some(std::time::Instant::now()),
            Event::UserEvent(Evento::Atajo(_, k)) if k == "t" => Some(std::time::Instant::now()),
            _ => None,
        };
        *control_flow = suspensiones_pendientes.values().copied().chain(guardado_pendiente)
            .min().map_or(ControlFlow::Wait, ControlFlow::WaitUntil);
        let mut abrir: Option<String> = None;
        let mut restaurar_cerrada = false;
        let mut enfocar_nueva = false;
        let mut abrir_multiples: Vec<String> = Vec::new();
        let mut cerrar: Option<usize> = None;
        let mut cerrar_lote: Vec<usize> = Vec::new();
        let mut refrescar = false;
        let mut guardar_sesion = false;
        let mut guardar_visitas = false;
        let mut iniciar_actualizacion = false;
        let mut cambiar_areas = false;
        let redimension = matches!(&event, Event::WindowEvent { event: WindowEvent::Resized(_), .. });
        match event {
            Event::NewEvents(_) => {
                let ahora = std::time::Instant::now();
                if !guardado_pendiente.is_some_and(|t| t <= ahora)
                    && !suspensiones_pendientes.values().any(|t| *t <= ahora) { return; }
            }
            Event::UserEvent(Evento::ConsultarSugerenciasInicio(id, q)) => {
                if privado() && !privado_enlinea { return; }
                let motor = buscador.id.clone();
                let proxy = proxy.clone();
                std::thread::spawn(move || {
                    let lista = sugerencias::consultar(&motor, &q);
                    let _ = proxy.send_event(Evento::SugerenciasInicio(id, q, lista));
                });
            }
            Event::UserEvent(Evento::SugerenciasInicio(id, q, lista)) => {
                if privado() && !privado_enlinea { return; }
                if let Some(tab) = pestanas.iter().find(|t| t.id == id && t.url == INICIO)
                    && let Some(vista) = &tab.vista {
                    let json = serde_json::to_string(&lista).unwrap_or_else(|_| "[]".into());
                    let _ = vista.evaluate_script(&format!("sugerenciasInicio({}, {json})", cadena_js(&q)));
                }
            }
            Event::UserEvent(Evento::SugerenciasBusqueda(q, lista)) => {
                if privado() && !privado_enlinea { return; }
                let json = serde_json::to_string(&lista).unwrap_or_else(|_| "[]".into());
                let _ = barra.evaluate_script(&format!("recibirSugerencias({}, {json})", cadena_js(&q)));
            }
            Event::UserEvent(Evento::EntidadBusqueda(q, entidad)) => {
                if privado() && !privado_enlinea { return; }
                let json = serde_json::to_string(&entidad).unwrap_or_else(|_| "null".into());
                let _ = barra.evaluate_script(&format!("recibirEntidad({}, {json})", cadena_js(&q)));
            }
            Event::UserEvent(Evento::Media(id, playing)) => {
                if playing { media_activa.insert(id); } else { media_activa.remove(&id); }
            }
            Event::UserEvent(Evento::Audio(id, audio)) => {
                if let Some(tab) = pestanas.iter_mut().find(|p| p.id == id) {
                    if tab.audio != audio { tab.audio = audio; ultimo_render_barra.clear(); }
                }
            }
            Event::UserEvent(Evento::Preview(id, imagen)) => {
                if let Some(tab) = pestanas.iter_mut().find(|p| p.id == id) {
                    tab.preview = imagen;
                    if tab.preview.is_some() && let Some((hover, x)) = preview_hover && hover == id {
                        let _ = proxy.send_event(Evento::Barra(format!("tab:preview:show:{id}:{x}")));
                    }
                }
                let mut memoria: usize = pestanas.iter().filter_map(|p| p.preview.as_ref()).map(String::len).sum();
                for tab in pestanas.iter_mut().filter(|p| p.id != id) {
                    if memoria <= 16 * 1024 * 1024 { break; }
                    if let Some(imagen) = tab.preview.take() { memoria = memoria.saturating_sub(imagen.len()); }
                }
            }
            Event::UserEvent(Evento::Find(id, actual, total)) => {
                if buscar_en == Some(id) && let Some((vista, "find")) = &popup {
                    let _ = vista.evaluate_script(&format!("actualizarConteo({actual},{total})"));
                }
            }
            Event::UserEvent(Evento::Nueva(u)) => {
                abrir = Some(u);
                refrescar = true;
            }
            Event::UserEvent(Evento::Configuracion(id, mensaje)) => {
                let (guardado, resultado) = if let Some(raw) = mensaje.strip_prefix("toolbar:save:") {
                    match serde_json::from_str::<Vec<String>>(raw) {
                        Ok(orden) if validar_orden_barra(&orden) => match guardar_valor_configuracion("barra_orden", raw) {
                            Ok(()) => {
                                let _ = barra.evaluate_script(&format!("aplicarBarraPersonalizada({raw})"));
                                (true, "Barra de herramientas guardada.".into())
                            }
                            Err(error) => (false, format!("No se pudo guardar la barra: {error}")),
                        },
                        _ => (false, "El orden de la barra no es válido.".into()),
                    }
                } else if let Some(raw)=mensaje.strip_prefix("motor:add:") {
                    match serde_json::from_str::<Vec<String>>(raw) {
                        Ok(data) if data.len()==2 => match agregar_motor(&data[0],&data[1]) {
                            Ok(provider)=>{buscador=provider;match guardar_buscador(&buscador){Ok(())=>(true,format!("{} quedó como motor de búsqueda.",buscador.nombre)),Err(e)=>(false,format!("El motor se agregó, pero no se pudo activar: {e}"))}},
                            Err(error)=>(false,error),
                        },
                        _=>(false,"Datos del motor no válidos.".into()),
                    }
                } else if let Some(id_motor)=mensaje.strip_prefix("motor:remove:") {
                    match quitar_motor(id_motor){Ok(())=>{if buscador.id==id_motor{buscador=Buscador::google();let _=guardar_buscador(&buscador);}(true,"Motor personalizado eliminado.".into())},Err(error)=>(false,error)}
                } else if let Some(nuevo) = mensaje.strip_prefix("motor:").and_then(Buscador::desde_id) {
                    buscador = nuevo;
                    match guardar_buscador(&buscador) { Ok(()) => (true, "Preferencia guardada en este dispositivo.".to_string()), Err(e) => (false, format!("No se pudo guardar la preferencia: {e}")) }
                } else if let Some(mode) = mensaje.strip_prefix("inicio:").filter(|mode| matches!(*mode, "nueva" | "sesion")) {
                    match guardar_valor_configuracion("inicio", mode) { Ok(()) => (true, "Preferencia guardada. Se aplicará al próximo inicio.".into()), Err(e) => (false, format!("No se pudo guardar la preferencia: {e}")) }
                } else if let Some(enabled) = message_bool(&mensaje, "bloqueador") {
                    BLOQUEADOR_ACTIVO.store(enabled, Ordering::Relaxed);
                    match guardar_valor_configuracion("bloqueador", if enabled {"true"} else {"false"}) { Ok(()) => (true, if enabled {"Bloqueo activado.".into()} else {"Bloqueo desactivado.".into()}), Err(e) => (false, format!("No se pudo guardar la preferencia: {e}")) }
                } else if mensaje == "borrar" {
                    if let Some(view)=pestanas.iter().find(|tab|tab.id==id).and_then(|tab|tab.vista.as_ref()){let _=view.clear_all_browsing_data();}
                    historial.clear();visitas.clear();if !privado(){omnibox::guardar(&ruta_visitas,&visitas);}guardar("historial.txt",&historial);borrar_favicons_sesion();
                    (true,"Historial, caché y cookies borrados para este perfil.".into())
                } else if let Some(section)=mensaje.strip_prefix("config:sidebar:").filter(|id|matches!(*id,"appearance"|"data")) {
                    panel_abierto=true;let (bar_bounds,page_bounds)=areas(&window,true);let _=barra.set_bounds(bar_bounds);let _=lateral.set_bounds(lateral_bounds(&window));for tab in &pestanas{if let Some(view)=&tab.vista{let _=view.set_bounds(page_bounds);}}let _=lateral.set_visible(true);let _=barra.evaluate_script("menuExpanded(true)");let _=lateral.evaluate_script(&format!("abrirSeccion('{}')",section));
                    (true,"Se abrió el menú lateral correspondiente.".into())
                } else if let Some((key, enabled)) = ["autofill", "password_save"].into_iter().find_map(|key| message_bool(&mensaje, key).map(|value|(key,value))) {
                    match guardar_valor_configuracion(key, if enabled {"true"} else {"false"}) {
                        Ok(()) => {
                            let autofill=cargar_booleano("autofill",true);let passwords=cargar_booleano("password_save",false);
                            let _=configurar_opciones_formularios(&barra,autofill,passwords);
                            for tab in &pestanas { if let Some(view)=&tab.vista { let _=configurar_opciones_formularios(view,autofill,passwords); } }
                            (true, if key=="password_save" {"Preferencia de contraseñas guardada.".to_string()} else {"Preferencia de autorrelleno guardada.".to_string()})
                        },
                        Err(error)=>(false,format!("No se pudo guardar la preferencia: {error}")),
                    }
                } else { return; };
                if guardado && mensaje.starts_with("motor:") {
                    let list=Buscador::lista();let serialized=serde_json::to_string(&list).unwrap_or_else(|_|"[]".into());
                    if let Some(view)=pestanas.iter().find(|tab|tab.id==id).and_then(|tab|tab.vista.as_ref()){let _=view.evaluate_script(&format!("actualizarProveedores(JSON.parse({}),{})",cadena_js(&serialized),cadena_js(buscador.id())));}
                    for tab in &pestanas { if tab.url==INICIO { if let Some(view)=&tab.vista {let _=view.evaluate_script(&format!("actualizarAccionBusqueda({})",cadena_js(buscador.accion())));} } }
                }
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
                        let _ = lateral.evaluate_script(&format!(
                            "actualizacionEstado('available',{})",
                            cadena_js(&version)
                        ));
                    }
                    Ok(None) => {
                        actualizacion_pendiente = None;
                        let _ = lateral.evaluate_script("actualizacionEstado('current','')");
                    }
                    Err(error) => {
                        actualizacion_pendiente = None;
                        let _ = lateral
                            .evaluate_script(&format!("actualizacionEstado('error',{})", cadena_js(&error)));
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
                                if !cola_extensiones_migracion.is_empty() {
                                    inspeccionar_siguiente_extension(&mut cola_extensiones_migracion, &proxy, &lateral);
                                }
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
                        if !cola_extensiones_migracion.is_empty() {
                            inspeccionar_siguiente_extension(&mut cola_extensiones_migracion, &proxy, &lateral);
                        }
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
                            if !cola_extensiones_migracion.is_empty() {
                                inspeccionar_siguiente_extension(&mut cola_extensiones_migracion, &proxy, &lateral);
                            }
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
                        if !cola_extensiones_migracion.is_empty() {
                            inspeccionar_siguiente_extension(&mut cola_extensiones_migracion, &proxy, &lateral);
                        }
                    }
                }
                return;
            }
            Event::UserEvent(Evento::ExtensionList(resultado)) => {
                if let Some((vista, "extensiones")) = &popup {
                    match &resultado {
                        Ok(items) => if let Ok(json) = serde_json::to_string(items) {
                            let _ = vista.evaluate_script(&format!("listaExtensiones({json})"));
                        },
                        Err(error) => { let _ = vista.evaluate_script(&format!("estado({})", cadena_js(error))); }
                    }
                }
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
                if action == "instalar" && !cola_extensiones_migracion.is_empty() {
                    inspeccionar_siguiente_extension(&mut cola_extensiones_migracion, &proxy, &lateral);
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
                if cargando { media_activa.remove(&id); }
                if let Some(t) = pestanas.iter_mut().find(|t| t.id == id) {
                    t.cargando = cargando;
                    if cargando && url_pestana(&t.url, &u, &token_fondo).is_some() {
                        t.favicon = None;
                        t.preview = None;
                    }
                    if !cargando && t.visible && let Some(vista) = &t.vista { capturar_pestana(vista, &proxy, id); }
                    if let Some(url) = url_pestana(&t.url, &u, &token_fondo) {
                        t.url = url;
                        guardar_sesion = true;
                    }
                    refrescar = true;
                    if !privado() && !cargando && u.starts_with("http") && !es_inicio_interno(&u, &token_fondo) {
                        let visita = visitas.entry(u.clone()).or_default();
                        visita.veces = visita.veces.saturating_add(1);
                        visita.ultima = omnibox::ahora();
                        visita.consulta = consulta_historial(&u, &buscador);
                        if t.favicon.is_some() { visita.icono = t.favicon.clone(); }
                        historial.retain(|h| h.0 != u);
                        historial.insert(0, (u, t.titulo.clone()));
                        historial.truncate(500);
                        visitas.retain(|url, _| historial.iter().any(|(u,_)| u == url));
                        guardar_visitas = true;
                    }
                }
            }
            Event::UserEvent(Evento::Permisos(resultado)) => {
                match resultado {
                    Ok(lista) => if let Ok(json) = serde_json::to_string(&lista) {
                        let _ = lateral.evaluate_script(&format!("mostrarPermisos({json})"));
                    },
                    Err(error) => { let _ = lateral.evaluate_script(&format!("estadoPermisos({})", cadena_js(&error))); }
                }
            }
            Event::UserEvent(Evento::PermisosCambiados(resultado)) => {
                let mensaje = resultado.err().unwrap_or_else(|| "Permiso actualizado.".into());
                let _ = lateral.evaluate_script(&format!("estadoPermisos({})", cadena_js(&mensaje)));
                let _ = permissions::listar(&barra, &proxy);
            }
            Event::UserEvent(Evento::FalloProceso(id, tipo)) => {
                if let Some(tab) = pestanas.iter_mut().find(|t| t.id == id) {
                    let ahora = std::time::Instant::now();
                    let intento = recuperaciones.entry(id).or_insert((ahora, 0));
                    if ahora.duration_since(intento.0) > std::time::Duration::from_secs(30) {
                        *intento = (ahora, 0);
                    }
                    intento.1 = intento.1.saturating_add(1);
                    eprintln!("Fallo de WebView2 en pestaña {id}, tipo {tipo}, intento {}", intento.1);
                    tab.vista = None;
                    tab.visible = false;
                    tab.cargando = false;
                    tab.fallo = intento.1 > 2;
                    if tab.fallo { tab.titulo = "Error de WebView2 · selecciona para reintentar".into(); }
                    refrescar = true;
                }
            }
            Event::UserEvent(Evento::Descarga(actualizacion)) => {
                if let Ok(json) = serde_json::to_string(&(actualizacion.id, actualizacion.estado, &actualizacion.ruta)) {
                    let _ = barra.evaluate_script(&format!("notificarDescarga(...{json})"));
                }
                if let Some(actual) = descargas.iter_mut().find(|d| d.id == actualizacion.id) {
                    *actual = actualizacion;
                } else {
                    descargas.insert(0, actualizacion);
                }
                descargas.truncate(100);
                if let Ok(json) = serde_json::to_string(&descargas) {
                    let _ = lateral.evaluate_script(&format!("mostrarDescargas({json})"));
                    if let Some((vista, "descargas")) = &popup {
                        let _ = vista.evaluate_script(&format!("listaDescargas({json})"));
                    }
                }
            }
            Event::UserEvent(Evento::Favicon(id, favicon)) => {
                if !privado() && let Some(tab) = pestanas.iter().find(|t| t.id == id)
                    && let Some(visita) = visitas.get_mut(&tab.url) && favicon.is_some() {
                    visita.icono = favicon.clone();
                    guardar_visitas = true;
                }
                if let Some(t) = pestanas.iter_mut().find(|t| t.id == id)
                    && t.favicon != favicon
                {
                    t.favicon = favicon;
                    refrescar = true;
                    guardar_sesion = true;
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
                if k.starts_with("shortcut:") {
                    let _ = proxy.send_event(Evento::Barra(k));
                    return;
                }
                match k.as_str() {
                    "t" => abrir = Some(INICIO.into()),
                    "A" => { let _ = proxy.send_event(Evento::Barra("tab:search".into())); }
                    "f" => { let _ = proxy.send_event(Evento::Barra("find:open".into())); }
                    "T" => restaurar_cerrada = true,
                    "w" => cerrar = Some(id),
                    "l" => {
                        let _ = barra.focus();
                        let _ = barra.evaluate_script("enfocar()");
                    }
                    _ => {}
                }
            }
            Event::UserEvent(Evento::Barra(m)) => {
                if !m.starts_with("find:") && !matches!(m.as_str(), "descargas:abrir" | "descargas:panel" | "ext:panel" | "popup:ready" | "tab:search" | "tab:menu:ready" | "tab:preview:hide")
                    && !m.starts_with("tab:search:height:")
                    && !m.starts_with("sug:")
                    && !m.starts_with("ext:toggle:") && !m.starts_with("descargas:mostrar:")
                    && !matches!(m.as_str(), "descargas:carpeta" | "descargas:predeterminada") {
                    popup = None;
                }
                refrescar = true;
                let t = &pestanas[activa];
                // SAFETY (GoBack, GoForward, Stop): mismo hilo que creó el WebView.
                match m.as_str() {
                    s if s.starts_with("shortcut:") => {
                        let accion = &s[9..];
                        if let Some(destino) = destino_atajo(accion, activa, pestanas.len()) {
                            activa = destino;
                            if let Some(grupo) = pestanas[activa].grupo
                                && let Some(g) = grupos.iter_mut().find(|g| g.id == grupo) {
                                if g.contraido { g.contraido = false; guardar_grupos(&grupos); }
                            }
                            guardar_sesion = true;
                        } else if matches!(accion, "atras" | "adelante" | "recargar") {
                            let _ = proxy.send_event(Evento::Barra(accion.to_string()));
                        }
                    }
                    "find:open" => {
                        let id = pestanas[activa].id;
                        if buscar_en == Some(id) && popup.as_ref().is_some_and(|(_,tipo)| *tipo == "find") {
                            if let Some((vista,_)) = &popup { let _ = vista.focus(); }
                        } else {
                            popup = None;
                            buscar_en = Some(id); consulta_en_pagina.clear();
                            let p = proxy.clone();
                            if let Ok(vista) = WebViewBuilder::new().with_environment(entorno.clone())
                                .with_html(include_str!("buscar-pagina.html")).with_bounds(buscar_bounds(&window))
                                .with_ipc_handler(move |msg| { let _ = p.send_event(Evento::Barra(msg.body().clone())); })
                                .build_as_child(&window) { popup = Some((vista, "find")); }
                            else { buscar_en = None; }
                        }
                    }
                    "find:ready" => {
                        if let Some((vista, "find")) = &popup {
                            let _ = vista.evaluate_script(&format!("iniciarBusqueda({})", tema == Tema::Claro));
                            let _ = vista.focus();
                        }
                    }
                    s if s.starts_with("find:query:") => {
                        if let Ok(q) = serde_json::from_str::<String>(&s[11..]) {
                            consulta_en_pagina = q.chars().take(512).collect();
                            if let Some(id) = buscar_en && let Some(vista) = pestanas.iter().find(|p| p.id == id).and_then(|p| p.vista.as_ref()) {
                                let _ = vista.evaluate_script(&format!("window.__navegadorFind?.({},0)", cadena_js(&consulta_en_pagina)));
                            }
                        }
                    }
                    "find:next" | "find:prev" => {
                        if let Some(id) = buscar_en && let Some(vista) = pestanas.iter().find(|p| p.id == id).and_then(|p| p.vista.as_ref()) {
                            let _ = vista.evaluate_script(&format!("window.__navegadorFind?.({},{})", cadena_js(&consulta_en_pagina), if m == "find:next" { 1 } else { -1 }));
                        }
                    }
                    "find:close" => { popup = None; }
                    "tab:preview:hide" => {
                        preview_hover = None;
                        if popup.as_ref().is_some_and(|(_,tipo)| *tipo == "tab-preview") { popup = None; }
                    }
                    s if s.starts_with("tab:preview:show:") => {
                        if let Some((id,x)) = s[17..].split_once(':').and_then(|(id,x)| Some((id.parse::<usize>().ok()?, x.parse::<f64>().ok()?)))
                            && preview_hover.is_some_and(|(h,_)| h == id)
                            && pestanas.iter().any(|p| p.id == id && p.preview.is_some()) {
                            let p = proxy.clone();
                            if let Ok(vista) = WebViewBuilder::new().with_environment(entorno.clone())
                                .with_html(include_str!("menu-pestana.html")).with_bounds(vista_previa_bounds(&window,x))
                                .with_ipc_handler(move |msg| { let _ = p.send_event(Evento::Barra(msg.body().clone())); })
                                .build_as_child(&window) { popup = Some((vista, "tab-preview")); }
                        }
                    }
                    s if s.starts_with("tab:preview:") => {
                        if let Some((id,x)) = s[12..].split_once(':').and_then(|(id,x)| Some((id.parse::<usize>().ok()?, x.parse::<f64>().ok()?)))
                            && let Some(tab) = pestanas.iter().find(|p| p.id == id) {
                            preview_hover = Some((id,x));
                            if tab.preview.is_some() { let _ = proxy.send_event(Evento::Barra(format!("tab:preview:show:{id}:{x}"))); }
                            else if tab.visible && let Some(vista) = &tab.vista { capturar_pestana(vista, &proxy, id); }
                        }
                    }
                    "tab:search" => {
                        if popup.as_ref().is_some_and(|(_,tipo)| *tipo == "tab-search") { popup = None; }
                        else {
                            popup = None;
                            let p = proxy.clone();
                            if let Ok(vista) = WebViewBuilder::new().with_environment(entorno.clone())
                                .with_html(include_str!("menu-pestana.html")).with_bounds(busqueda_pestanas_bounds(&window, 150))
                                .with_ipc_handler(move |msg| { let _ = p.send_event(Evento::Barra(msg.body().clone())); })
                                .build_as_child(&window) { popup = Some((vista, "tab-search")); }
                        }
                    }
                    s if s.starts_with("tab:search:height:") => {
                        if let Some((vista, "tab-search")) = &popup
                            && let Ok(alto) = s[18..].parse::<u32>() {
                            altura_busqueda_pestanas = alto;
                            let _ = vista.set_bounds(busqueda_pestanas_bounds(&window, alto));
                        }
                    }
                    "tab:menu:ready" => {
                        if let Some((vista, "tab-preview")) = &popup
                            && let Some((id,_)) = preview_hover
                            && let Some(tab) = pestanas.iter().find(|p| p.id == id)
                            && let Some(imagen) = &tab.preview {
                            let _ = vista.evaluate_script(&format!("configurarVistaPrevia({},{},{},{})",
                                cadena_js(&tab.titulo), cadena_js(&tab.url), cadena_js(imagen), tema == Tema::Claro));
                        }
                        if let Some((vista, "tab-search")) = &popup {
                            let datos: Vec<_> = pestanas.iter().map(|p| (p.id, &p.titulo, &p.url, &p.favicon)).collect();
                            if let Ok(json) = serde_json::to_string(&datos) {
                                let _ = vista.evaluate_script(&format!("configurarBusqueda({json},{})", tema == Tema::Claro));
                            }
                            let _ = vista.focus();
                            if let Some(pagina) = &pestanas[activa].vista {
                                let _ = pagina.evaluate_script("document.addEventListener('pointerdown',()=>{try{window.ipc.postMessage('popup:dismiss')}catch(_){}},{once:true,capture:true})");
                            }
                        }
                        if let Some((vista, "tab-menu")) = &popup
                            && let Ok(opciones) = serde_json::to_string(&menu_pestana_opciones) {
                            let _ = vista.evaluate_script(&format!("configurarMenu({opciones},{})", tema == Tema::Claro));
                            if let Some(pagina) = &pestanas[activa].vista {
                                let _ = pagina.evaluate_script("document.addEventListener('pointerdown',()=>{try{window.ipc.postMessage('popup:dismiss')}catch(_){}},{once:true,capture:true})");
                            }
                        }
                    }
                    s if s.starts_with("tab:context:") => {
                        if let Some((id, x)) = s[12..].split_once(':').and_then(|(id,x)| Some((id.parse::<usize>().ok()?, x.parse::<f64>().ok()?)))
                            && let Some(tab) = pestanas.iter().find(|p| p.id == id) {
                            menu_pestana_opciones = vec![((if tab.fijada { "Desfijar pestaña" } else { "Fijar pestaña" }).into(), format!("tab:pin:{id}"))];
                            menu_pestana_opciones.push(("Nueva pestaña".into(), "nueva".into()));
                            menu_pestana_opciones.push(("Duplicar pestaña".into(), format!("tab:duplicate:{id}")));
                            menu_pestana_opciones.push(("Recargar pestaña".into(), format!("tab:reload:{id}")));
                            menu_pestana_opciones.push(((if tab.silenciada { "Activar sonido" } else { "Silenciar pestaña" }).into(), format!("tab:mute:{id}")));
                            if !tab.fijada {
                                menu_pestana_opciones.push(("Nuevo grupo…".into(), format!("form:tab:group:create:{id}:")));
                                for grupo in &grupos {
                                    if tab.grupo != Some(grupo.id) {
                                        menu_pestana_opciones.push((format!("Mover a {}", grupo.nombre), format!("tab:group:add:{id}:{}", grupo.id)));
                                    }
                                }
                                if tab.grupo.is_some() { menu_pestana_opciones.push(("Quitar del grupo".into(), format!("tab:group:remove:{id}"))); }
                            }
                            if pestanas.iter().any(|p| p.id != id && !p.fijada) {
                                menu_pestana_opciones.push(("Cerrar las demás".into(), format!("tab:close-others:{id}")));
                            }
                            if let Some(i) = pestanas.iter().position(|p| p.id == id)
                                && pestanas[i+1..].iter().any(|p| !p.fijada) {
                                menu_pestana_opciones.push(("Cerrar a la derecha".into(), format!("tab:close-right:{id}")));
                            }
                            if !cerradas.is_empty() { menu_pestana_opciones.push(("Reabrir última cerrada".into(), "k:T".into())); }
                            menu_pestana_opciones.push(("Cerrar pestaña".into(), format!("cerrar:{id}")));
                            let p = proxy.clone();
                            if let Ok(vista) = WebViewBuilder::new().with_environment(entorno.clone())
                                .with_html(include_str!("menu-pestana.html"))
                                .with_bounds(menu_pestana_bounds(&window, x, menu_pestana_opciones.len()))
                                .with_ipc_handler(move |msg| { let _ = p.send_event(Evento::Barra(msg.body().clone())); })
                                .build_as_child(&window) { popup = Some((vista, "tab-menu")); }
                        }
                    }
                    s if s.starts_with("tab:duplicate:") => {
                        if let Ok(id) = s[14..].parse::<usize>() && let Some(p) = pestanas.iter().find(|p| p.id == id) { abrir = Some(p.url.clone()); }
                    }
                    s if s.starts_with("tab:reload:") => {
                        if let Ok(id) = s[11..].parse::<usize>() && let Some(i) = pestanas.iter().position(|p| p.id == id) {
                            if let Some(v) = &pestanas[i].vista {
                                if pestanas[i].url != INICIO && pestanas[i].url != AJUSTES { let _ = v.load_url(&pestanas[i].url); }
                            } else { activa = i; pestanas[i].fallo = false; }
                        }
                    }
                    s if s.starts_with("tab:close-others:") || s.starts_with("tab:close-right:") => {
                        let otras = s.starts_with("tab:close-others:");
                        let id = s.split(':').last().and_then(|s| s.parse::<usize>().ok());
                        if let Some(i) = id.and_then(|id| pestanas.iter().position(|p| p.id == id)) {
                            cerrar_lote = candidatas_cierre(&pestanas, i, otras);
                            if otras { activa = i; }
                        }
                    }
                    s if s.starts_with("tab:mute:") => {
                        if let Ok(id) = s[9..].parse::<usize>()
                            && let Some(tab) = pestanas.iter_mut().find(|p| p.id == id)
                            && let Some(vista) = &tab.vista
                            && silenciar_vista(vista, !tab.silenciada) {
                            tab.silenciada = !tab.silenciada;
                            guardar_sesion = true;
                            ultimo_render_barra.clear();
                        }
                    }
                    s if s.starts_with("tab:pin:") => {
                        if let Some(id) = s[8..].parse::<usize>().ok()
                            && let Some(i) = pestanas.iter().position(|p| p.id == id) {
                            pestanas[i].fijada = !pestanas[i].fijada;
                            if pestanas[i].fijada { pestanas[i].grupo = None; }
                            let cantidad = pestanas.iter().filter(|p| p.fijada).count();
                            let destino = if pestanas[i].fijada { cantidad.saturating_sub(1) } else { cantidad };
                            reordenar(&mut pestanas, &mut activa, id, destino);
                            guardar_sesion = true;
                            ultimo_render_barra.clear();
                        }
                    }
                    s if s.starts_with("tab:group:menu:") => {
                        if let Some((id,x)) = s.strip_prefix("tab:group:menu:").and_then(|s| s.split_once(':'))
                            .and_then(|(id,x)| Some((id.parse::<u64>().ok()?, x.parse::<f64>().ok()?)))
                            && let Some(grupo) = grupos.iter().find(|g| g.id == id) {
                            menu_pestana_opciones = vec![
                                ((if grupo.contraido { "Expandir grupo" } else { "Contraer grupo" }).into(), format!("tab:group:toggle:{id}")),
                                ("Editar nombre y color…".into(), format!("form:tab:group:update:{id}:")),
                                ("Eliminar grupo".into(), format!("tab:group:delete:{id}")),
                            ];
                            let p = proxy.clone();
                            if let Ok(vista) = WebViewBuilder::new().with_environment(entorno.clone())
                                .with_html(include_str!("menu-pestana.html")).with_bounds(menu_pestana_bounds(&window,x,menu_pestana_opciones.len()))
                                .with_ipc_handler(move |msg| { let _ = p.send_event(Evento::Barra(msg.body().clone())); }).build_as_child(&window) {
                                popup = Some((vista,"tab-menu"));
                            }
                        }
                    }
                    s if s.starts_with("tab:group:create:") || s.starts_with("tab:group:update:") => {
                        let crear = s.starts_with("tab:group:create:");
                        if let Some((id, datos)) = s[17..].split_once(':') && let Ok(id) = id.parse::<u64>()
                            && let Ok(datos) = serde_json::from_str::<HashMap<String,String>>(datos) {
                            let nombre = datos.get("nombre").map(|s| s.trim()).unwrap_or("");
                            let color = datos.get("color").map(String::as_str).unwrap_or("");
                            if !nombre.is_empty() && nombre.chars().count() <= 40 && !nombre.chars().any(char::is_control) && color_grupo_valido(color) {
                                if crear && pestanas.iter().any(|p| p.id as u64 == id && !p.fijada) {
                                    let gid = rand::random::<u64>() & ((1u64 << 53)-1);
                                    if !grupos.iter().any(|g| g.id == gid) {
                                        grupos.push(GrupoPestanas {id:gid,nombre:nombre.into(),color:color.into(),contraido:false});
                                        asignar_grupo(&mut pestanas,&mut activa,id as usize,Some(gid));
                                    }
                                } else if !crear && let Some(g) = grupos.iter_mut().find(|g| g.id == id) {
                                    g.nombre = nombre.into(); g.color = color.into();
                                }
                                guardar_grupos(&grupos); guardar_sesion = true; ultimo_render_barra.clear();
                            }
                        }
                    }
                    s if s.starts_with("tab:group:add:") => {
                        if let Some((id,gid)) = s[14..].split_once(':').and_then(|(a,b)| Some((a.parse::<usize>().ok()?,b.parse::<u64>().ok()?)))
                            && grupos.iter().any(|g| g.id == gid) {
                            asignar_grupo(&mut pestanas,&mut activa,id,Some(gid)); guardar_sesion=true; ultimo_render_barra.clear();
                        }
                    }
                    s if s.starts_with("tab:group:remove:") => {
                        if let Ok(id) = s[17..].parse::<usize>() { asignar_grupo(&mut pestanas,&mut activa,id,None); guardar_sesion=true; ultimo_render_barra.clear(); }
                    }
                    s if s.starts_with("tab:group:toggle:") => {
                        if let Ok(id) = s[17..].parse::<u64>() && let Some(g) = grupos.iter_mut().find(|g| g.id == id) {
                            g.contraido = !g.contraido; guardar_grupos(&grupos); guardar_sesion=true; ultimo_render_barra.clear();
                        }
                    }
                    s if s.starts_with("tab:group:delete:") => {
                        if let Ok(id) = s[17..].parse::<u64>() {
                            grupos.retain(|g| g.id != id); for p in &mut pestanas { if p.grupo == Some(id) { p.grupo = None; } }
                            guardar_grupos(&grupos); guardar_sesion=true; ultimo_render_barra.clear();
                        }
                    }
                    "privado:abrir" => {
                        if let Ok(exe) = std::env::current_exe() {
                            let _ = std::process::Command::new(exe).arg("--private").spawn();
                        }
                    }
                    "privado:enlinea:true" | "privado:enlinea:false" => {
                        if privado() {
                            privado_enlinea = m == "privado:enlinea:true";
                            if !privado_enlinea {
                                popup = None;
                                let _ = barra.evaluate_script("limpiarRemotas()");
                            }
                        }
                    }
                    s if s.starts_with("sug:local:") => {
                        CONSULTA_SUGERENCIAS.fetch_add(1, Ordering::Relaxed);
                        if let Ok(q) = serde_json::from_str::<String>(&s[10..]) {
                            let (busquedas, paginas) = omnibox::locales(&q, &historial, &marcadores,
                                &visitas, &favicons_marcadores, omnibox::ahora());
                            let json = serde_json::to_string(&(busquedas, paginas)).unwrap_or_else(|_| "[[],[]]".into());
                            let _ = barra.evaluate_script(&format!("recibirLocales({}, {json})", cadena_js(&q)));
                        }
                    }
                    s if s.starts_with("sug:query:") => {
                        if (!privado() || privado_enlinea) && let Ok(q) = serde_json::from_str::<String>(&s[10..]) {
                            let motor = buscador.id.clone();
                            let proxy = proxy.clone();
                            let revision = CONSULTA_SUGERENCIAS.load(Ordering::Relaxed);
                            std::thread::spawn(move || {
                                if CONSULTA_SUGERENCIAS.load(Ordering::Relaxed) != revision { return; }
                                let lista = sugerencias::consultar(&motor, &q);
                                if CONSULTA_SUGERENCIAS.load(Ordering::Relaxed) == revision {
                                    let _ = proxy.send_event(Evento::SugerenciasBusqueda(q, lista));
                                }
                            });
                        }
                    }
                    s if s.starts_with("sug:entity:") => {
                        if (!privado() || privado_enlinea) && let Ok(q) = serde_json::from_str::<String>(&s[11..]) {
                            let proxy = proxy.clone();
                            let revision = CONSULTA_SUGERENCIAS.load(Ordering::Relaxed);
                            std::thread::spawn(move || {
                                if CONSULTA_SUGERENCIAS.load(Ordering::Relaxed) != revision { return; }
                                let entidad = sugerencias::entidad(&q);
                                if CONSULTA_SUGERENCIAS.load(Ordering::Relaxed) == revision {
                                    let _ = proxy.send_event(Evento::EntidadBusqueda(q, entidad));
                                }
                            });
                        }
                    }
                    s if s.starts_with("sug:show:") => {
                        if let Ok(data) = serde_json::from_str::<serde_json::Value>(&s[9..]) {
                            let items = &data["items"];
                            let count = items.as_array().map_or(0, Vec::len);
                            if count == 0 {
                                if let Some((vista, "sugerencias")) = &popup {
                                    let _ = vista.set_visible(false);
                                    sugerencias_visibles = false;
                                }
                            } else if let (Some(x), Some(width)) = (data["x"].as_f64(), data["width"].as_f64()) {
                                opciones_popup = items.to_string();
                                consulta_popup = data["q"].as_str().unwrap_or("").to_owned();
                                seleccion_popup = data["sel"].as_u64().unwrap_or(0) as usize;
                                let bounds = sugerencias_bounds(&window, x, width, items);
                                let tamano = window.inner_size();
                                let clave = (x.to_bits(), width.to_bits(),
                                    items.as_array().into_iter().flatten().map(|i| if i["tipo"]=="entidad" {50} else {36}).sum::<usize>()
                                        + if items.as_array().is_some_and(|a| a.iter().any(|i| i["tipo"]=="pagina")) {26} else {0},
                                    tamano.width, tamano.height);
                                if !popup.as_ref().is_some_and(|(_, t)| *t == "sugerencias") {
                                    popup = None;
                                    let p = proxy.clone();
                                    if let Ok(vista) = WebViewBuilder::new()
                                        .with_environment(entorno.clone())
                                        .with_html(include_str!("popups.html"))
                                        .with_bounds(bounds)
                                        .with_ipc_handler(move |msg| { let _ = p.send_event(Evento::Barra(msg.body().clone())); })
                                        .build_as_child(&window) {
                                        popup = Some((vista, "sugerencias"));
                                        geometria_popup = Some(clave);
                                        sugerencias_visibles = true;
                                    }
                                } else if let Some((vista, _)) = &popup {
                                    if geometria_popup != Some(clave) {
                                        let _ = vista.set_bounds(bounds);
                                        geometria_popup = Some(clave);
                                    }
                                    if !sugerencias_visibles {
                                        let _ = vista.set_visible(true);
                                        sugerencias_visibles = true;
                                    }
                                    let _ = vista.evaluate_script(&format!("listaSugerencias({opciones_popup},{seleccion_popup},{},{},{})", cadena_js(&consulta_popup), tema == Tema::Claro, cadena_js(&buscador.nombre)));
                                }
                            }
                        }
                    }
                    s if s.starts_with("sug:select:") => {
                        if let Some((vista, "sugerencias")) = &popup {
                            if let Ok(i) = s[11..].parse::<usize>() {
                                seleccion_popup = i;
                                let _ = vista.evaluate_script(&format!("resaltar({i})"));
                            }
                        }
                    }
                    "sug:close" => {
                        CONSULTA_SUGERENCIAS.fetch_add(1, Ordering::Relaxed);
                        if let Some((vista, "sugerencias")) = &popup {
                            let _ = vista.set_visible(false);
                            sugerencias_visibles = false;
                        }
                    }
                    "permisos:listar" => {
                        if let Err(error) = permissions::listar(&barra, &proxy) {
                            let _ = lateral.evaluate_script(&format!("estadoPermisos({})", cadena_js(&error)));
                        }
                    }
                    "biblioteca:listar" => {
                        if let Ok(json) = serde_json::to_string(&(&marcadores, &historial)) {
                            let _ = lateral.evaluate_script(&format!("mostrarBiblioteca({json})"));
                        }
                    }
                    s if s.starts_with("biblioteca:accion:") => {
                        if let Some((accion, url)) = s.strip_prefix("biblioteca:accion:")
                            .and_then(|json| serde_json::from_str::<(String, String)>(json).ok()) {
                            let existe = marcadores.iter().chain(historial.iter()).any(|(u, _)| u == &url);
                            if existe {
                                match accion.as_str() {
                                    "abrir" if url::Url::parse(&url).is_ok_and(|u| matches!(u.scheme(), "http" | "https")) => {
                                        abrir = Some(url);
                                    }
                                    "marcador" => { marcadores.retain(|(u, _)| u != &url); guardar("marcadores.txt", &marcadores); }
                                    "historial" => { historial.retain(|(u, _)| u != &url); visitas.remove(&url); if !privado(){omnibox::guardar(&ruta_visitas,&visitas);} guardar("historial.txt", &historial); }
                                    _ => {}
                                }
                                if let Ok(json) = serde_json::to_string(&(&marcadores, &historial)) {
                                    let _ = lateral.evaluate_script(&format!("mostrarBiblioteca({json})"));
                                }
                            }
                        }
                    }
                    "permisos:sitio" => {
                        let _ = lateral.evaluate_script(&format!("origenPermisos({})", cadena_js(&t.url)));
                    }
                    s if s.starts_with("permisos:guardar:") => {
                        let resultado = s.strip_prefix("permisos:guardar:")
                            .and_then(|json| serde_json::from_str::<(String, i32, i32)>(json).ok())
                            .ok_or_else(|| "Solicitud de permiso inválida.".to_string())
                            .and_then(|(origen, tipo, estado)| permissions::cambiar(&barra, &proxy, &origen, tipo, estado));
                        if let Err(error) = resultado {
                            let _ = lateral.evaluate_script(&format!("estadoPermisos({})", cadena_js(&error)));
                        }
                    }
                    "descargas:abrir" | "descargas:panel" | "ext:panel" => {
                        let tipo = if m == "ext:panel" { "extensiones" } else { "descargas" };
                        let cerrar = popup.as_ref().is_some_and(|(_, actual)| *actual == tipo);
                        popup = None;
                        if !cerrar {
                            let p = proxy.clone();
                            match WebViewBuilder::new()
                                .with_environment(entorno.clone())
                                .with_html(include_str!("popups.html"))
                                .with_bounds(popup_bounds(&window))
                                .with_ipc_handler(move |msg| { let _ = p.send_event(Evento::Barra(msg.body().clone())); })
                                .build_as_child(&window) {
                                Ok(vista) => { popup = Some((vista, tipo)); }
                                Err(error) => { eprintln!("No se pudo abrir el menú: {error}"); }
                            }
                        }
                    }
                    "popup:ready" => {
                        if let Some((vista, tipo)) = &popup {
                            if *tipo == "sugerencias" {
                                let _ = vista.evaluate_script(&format!("listaSugerencias({opciones_popup},{seleccion_popup},{},{},{})", cadena_js(&consulta_popup), tema == Tema::Claro, cadena_js(&buscador.nombre)));
                                let _ = barra.focus();
                                let _ = barra.evaluate_script("url.focus()");
                            } else {
                            let _ = vista.evaluate_script(&format!("configurar({}, {})", cadena_js(tipo), tema.id() == "claro"));
                            if let Some(v) = &pestanas[activa].vista {
                                let _ = v.evaluate_script("document.addEventListener('pointerdown',()=>{try{window.ipc.postMessage('popup:dismiss')}catch(_){}},{once:true,capture:true})");
                            }
                            if *tipo == "descargas" {
                                let json = serde_json::to_string(&descargas).unwrap_or_else(|_| "[]".into());
                                let _ = vista.evaluate_script(&format!("listaDescargas({json})"));
                            } else if soporte_extensiones {
                                if let Err(error) = solicitar_lista_extensiones(&barra, &proxy, &registro_extensiones) {
                                    let _ = vista.evaluate_script(&format!("estado({})", cadena_js(&error)));
                                }
                            } else {
                                let _ = vista.evaluate_script("estado('Este runtime no permite administrar extensiones.')");
                            }
                            }
                        }
                    }
                    "popup:close" => { popup = None; }
                    "popup:manage" => {
                        popup = None;
                        panel_abierto = true;
                        cambiar_areas = true;
                        let _ = barra.evaluate_script("menuExpanded(true)");
                        let _ = lateral.evaluate_script("abrirSeccion('extensions-section');document.getElementById('extensions-section').scrollIntoView({block:'start'})");
                        let _ = solicitar_lista_extensiones(&barra, &proxy, &registro_extensiones);
                    }
                    s if s.starts_with("descargas:mostrar:") => {
                        if let Some(id) = s.trim_start_matches("descargas:mostrar:").parse::<usize>().ok()
                            && let Some(d) = descargas.iter().find(|d| d.id == id && d.estado == "Completada")
                            && std::path::Path::new(&d.ruta).is_file() {
                            let _ = std::process::Command::new("explorer.exe").arg(format!("/select,{}", d.ruta)).spawn();
                        }
                    }
                    "descargas:carpeta" => {
                        if let Some(carpeta) = rfd::FileDialog::new().pick_folder() {
                            let texto = carpeta.to_string_lossy();
                            if guardar_valor_configuracion("carpeta_descargas", &texto).is_ok() {
                                let _ = lateral.evaluate_script(&format!("carpetaDescargas({})", cadena_js(&texto)));
                            }
                        }
                    }
                    "descargas:predeterminada" => {
                        if guardar_valor_configuracion("carpeta_descargas", "").is_ok() {
                            let _ = lateral.evaluate_script("carpetaDescargas('')");
                        }
                    }
                    "menu:ready" => {
                        let _ = lateral.evaluate_script(&format!("document.getElementById('private-options').hidden={}", !privado()));
                        let perfiles_json =
                            serde_json::to_string(&perfiles).unwrap_or_else(|_| "[]".into());
                        let _ = lateral.evaluate_script(&format!(
                            "actualizarApariencia({},{},{},{},{});configurarExtensiones({},{},{});configurarPerfiles({},{})",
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
                            cadena_js(&acento),
                            soporte_extensiones,
                            cadena_js(&version_extensiones),
                            cadena_js(&error_runtime_extensiones),
                            perfiles_json,
                            cadena_js(&perfil_id)
                        ));
                        let saved_id=gist_sync::load_credentials(&carpeta().join("github-sync.dpapi")).ok().flatten().map(|(id,_)|id).unwrap_or_default();
                        let _=lateral.evaluate_script(&format!("configurarGist({})",cadena_js(&saved_id)));
                    }
                    s if s.starts_with("perfil:abrir:") => {
                        let id = s.strip_prefix("perfil:abrir:").unwrap_or_default();
                        if perfiles.iter().any(|perfil| perfil.id == id)
                            && let Err(error) = abrir_perfil(id)
                        {
                            let _ = lateral.evaluate_script(&format!(
                                "estadoPerfiles({},true)",
                                cadena_js(&error)
                            ));
                        }
                    }
                    s if s.starts_with("perfil:crear:") => {
                        let resultado = s
                            .strip_prefix("perfil:crear:")
                            .and_then(|json| serde_json::from_str::<String>(json).ok())
                            .ok_or_else(|| "No se pudo leer el nombre del perfil.".to_string())
                            .and_then(|nombre| {
                                profiles::create_profile(&nombre, &mut perfiles)
                            });
                        match resultado {
                            Ok(perfil) => {
                                let perfiles_json = serde_json::to_string(&perfiles)
                                    .unwrap_or_else(|_| "[]".into());
                                let _ = lateral.evaluate_script(&format!(
                                    "configurarPerfiles({},{})",
                                    perfiles_json,
                                    cadena_js(&perfil_id)
                                ));
                                match abrir_perfil(&perfil.id) {
                                    Ok(()) => {
                                        let _ = lateral.evaluate_script(&format!(
                                            "estadoPerfiles({},false)",
                                            cadena_js(&format!("Abriendo el perfil {}…", perfil.name))
                                        ));
                                    }
                                    Err(error) => {
                                        let _ = lateral.evaluate_script(&format!(
                                            "estadoPerfiles({},true)",
                                            cadena_js(&error)
                                        ));
                                    }
                                }
                            }
                            Err(error) => {
                                let _ = lateral.evaluate_script(&format!(
                                    "estadoPerfiles({},true)",
                                    cadena_js(&error)
                                ));
                            }
                        }
                    }
                    "migracion:detectar" => {
                        fuentes_migracion = migration::discover();
                        let json = serde_json::to_string(&fuentes_migracion).unwrap_or_else(|_| "[]".into());
                        let _ = lateral.evaluate_script(&format!("mostrarFuentesMigracion({json})"));
                    }
                    s if s.starts_with("migracion:importar:") => {
                        let id=s.strip_prefix("migracion:importar:").unwrap_or_default();
                        let result=fuentes_migracion.iter().find(|source|source.id==id).ok_or_else(||"Vuelve a detectar los navegadores e inténtalo otra vez.".to_string()).and_then(|source|{
                            let mut added_bookmarks=0;let mut added_history=0;
                            if source.bookmarks { for (url,title) in data_transfer::import_bookmarks(&source.bookmarks_path())? {if !marcadores.iter().any(|(current,_)|current==&url){marcadores.push((url,title));added_bookmarks+=1}} }
                            if source.history { for (url,title) in migration::read_history(&source.history_path())? {if !historial.iter().any(|(current,_)|current==&url){historial.insert(0,(url,title));added_history+=1}} }
                            let startup=migration::startup_pages(&source.preferences_path());
                            for url in &startup { if !pestanas.iter().any(|tab|&tab.url==url) && !abrir_multiples.contains(url) { abrir_multiples.push(url.clone()); } }
                            historial.truncate(500);guardar("marcadores.txt",&marcadores);guardar("historial.txt",&historial);
                            if let Some(engine)=migration::search_engine(&source.preferences_path()){guardar_valor_configuracion("motor",engine).map_err(|error|format!("Se importaron datos, pero no se guardó el buscador: {error}"))?;}
                            let mut note=String::new();if source.extensions>0{note=format!(" Se detectaron {} extensiones; hay que revisarlas e instalarlas una por una.",source.extensions)}
                            Ok(format!("Importación de {}: {added_bookmarks} marcadores, {added_history} páginas del historial y {} páginas de inicio abiertas en pestañas.{note} Contraseñas, cookies y ajustes exclusivos del navegador fuente no se copiaron.",source.browser,abrir_multiples.len()))
                        });
                        let status=result.unwrap_or_else(|error|format!("Error: {error}"));let _=lateral.evaluate_script(&format!("estadoMigracion({},true)",cadena_js(&status)));
                    }
                    s if s.starts_with("migracion:extensiones:") => {
                        let id=s.strip_prefix("migracion:extensiones:").unwrap_or_default();
                        cola_extensiones_migracion.clear();
                        if let Some(source)=fuentes_migracion.iter().find(|source|source.id==id) {
                            cola_extensiones_migracion.extend(source.extension_folders());
                            if soporte_extensiones { inspeccionar_siguiente_extension(&mut cola_extensiones_migracion,&proxy,&lateral); }
                            else { let _=lateral.evaluate_script("extensionStatus('Este runtime no permite instalar extensiones. Actualiza WebView2 Runtime.',true)"); }
                        }
                    }
                    "datos:exportar-marcadores" | "datos:exportar-copia" | "datos:importar" => {
                        match m.as_str() {
                            "datos:exportar-marcadores" => if let Some(path) = rfd::FileDialog::new().set_file_name("marcadores.html").add_filter("HTML de marcadores", &["html"]).save_file() {
                                let status = data_transfer::export_bookmarks(&path, &marcadores).map_or_else(|e| format!("Error: {e}"), |_| "Marcadores exportados.".into());
                                let _=lateral.evaluate_script(&format!("$('data-status').textContent={}",cadena_js(&status)));
                            },
                            "datos:exportar-copia" => if let Some(path) = rfd::FileDialog::new().set_file_name("navegador-backup.json").add_filter("Copia JSON", &["json"]).save_file() {
                                let settings=["motor","motores_personalizados","inicio","bloqueador","tema","fondo","acento","autofill","password_save"].into_iter().filter_map(|key|cargar_valor_configuracion(key).ok().flatten().map(|v|(key.to_string(),v))).collect();
                                let status=data_transfer::export_backup(&path,&marcadores,&historial,settings).map_or_else(|e|format!("Error: {e}"),|_|"Copia exportada.".into());
                                let _=lateral.evaluate_script(&format!("$('data-status').textContent={}",cadena_js(&status)));
                            },
                            _ => if let Some(path)=rfd::FileDialog::new().add_filter("Marcadores o copia",&["html","json"]).pick_file(){
                                let status=match data_transfer::import_backup(&path){
                                    Ok(backup)=>{
                                        let mut added=0;for(url,title)in backup.bookmarks{if !marcadores.iter().any(|(u,_)|u==&url){marcadores.push((url,title));added+=1}}
                                        for(url,title)in backup.history{if !historial.iter().any(|(u,_)|u==&url){historial.push((url,title));}}
                                        guardar("marcadores.txt",&marcadores);guardar("historial.txt",&historial);
                                        for (key,value) in &backup.settings { let _=guardar_valor_configuracion(key,value); }
                                        format!("Copia importada: {added} marcadores nuevos. Cierra y abre el navegador para aplicar los ajustes.")
                                    },
                                    Err(_)=>match data_transfer::import_bookmarks(&path){Ok(items)=>{let mut added=0;for(url,title)in items{if !marcadores.iter().any(|(u,_)|u==&url){marcadores.push((url,title));added+=1}}guardar("marcadores.txt",&marcadores);format!("Se importaron {added} marcadores nuevos.")},Err(e)=>format!("Error: {e}")}
                                };
                                let _=lateral.evaluate_script(&format!("$('data-status').textContent={}",cadena_js(&status)));
                            }
                        }
                    }
                    "mod:theme:import" => {
                        if let Some(folder)=rfd::FileDialog::new().pick_folder() {
                            let result=theme_packs::load(&folder).and_then(|pack|{
                                let next_theme=pack.theme.as_deref().and_then(Tema::desde_id).unwrap_or(tema);
                                let next_accent=pack.accent.clone().unwrap_or_else(||acento.clone());
                                let imported=if let Some(relative)=pack.wallpaper.as_deref(){
                                    let path=pack.folder.join(relative);
                                    let kind=match path.extension().and_then(|ext|ext.to_str()).unwrap_or_default().to_ascii_lowercase().as_str(){"mp4"|"webm"=>TipoMediaFondo::Video,"png"|"jpg"|"jpeg"|"webp"|"gif"|"bmp"=>TipoMediaFondo::Imagen,_=>return Err("El fondo debe ser PNG, JPG, WebP, GIF, BMP, MP4 o WebM.".into())};
                                    Some(wallpaper::importar_fondo_local(&path,&carpeta().join("Fondos"),kind,&token_fondo)?)
                                } else { None };
                                let mut settings=vec![("tema",next_theme.id()),("acento",next_accent.as_str())];
                                if let Some(custom)=&imported {settings.push(("fondo_personalizado",custom.configuracion()));}
                                guardar_valores_configuracion(&settings).map_err(|error|format!("No se pudo guardar el paquete visual: {error}"))?;
                                tema=next_theme;acento=next_accent;
                                if let Some(custom)=imported {fondo_personalizado=Some(custom);}
                                actualizar_apariencia_vistas(&barra,&lateral,&pestanas,tema,fondo,fondo_personalizado.as_ref());
                                let message=format!("Paquete visual «{}» aplicado.",pack.name);
                                Ok(message)
                            });
                            let (ok,message)=match result{Ok(message)=>(true,message),Err(error)=>(false,format!("No se pudo aplicar el paquete visual: {error}"))};
                            let _=lateral.evaluate_script(&format!("informarApariencia({},{},{},{},{},{})",ok,cadena_js(&message),cadena_js(tema.id()),cadena_js(fondo.id()),cadena_js(fondo_personalizado.as_ref().map_or("ninguno",FondoPersonalizado::tipo)),cadena_js(&acento)));
                        }
                    }
                    "cred:list" => {
                        let path=carpeta().join("credenciales.dpapi");
                        let result=vault::summaries(&path,&t.url).and_then(|items|serde_json::to_string(&items).map_err(|e|e.to_string()));
                        match result { Ok(json)=>{let _=lateral.evaluate_script(&format!("pintarCredenciales({json})"));}, Err(error)=>{let _=lateral.evaluate_script(&format!("estadoCredencial({},true)",cadena_js(&error)));} }
                    }
                    s if s.starts_with("cred:open:") => {
                        let browser=s.trim_start_matches("cred:open:");
                        let key=format!("ruta_{browser}");
                        let saved=cargar_valor_configuracion(&key).ok().flatten();
                        let result=migration::open_password_export(browser,saved.as_deref());
                        match result { Ok(())=>{let _=lateral.evaluate_script("estadoCredencial('Se abrió el gestor. Exporta el CSV y guárdalo en Descargas.',false)");}, Err(_)=>{let _=lateral.evaluate_script("estadoCredencial('No encontré esta instalación. Pulsa «Buscar aplicación…» una vez para localizarla.',true)");} }
                    }
                    s if s.starts_with("cred:locate:") => {
                        let browser=s.trim_start_matches("cred:locate:");
                        if let Some(path)=rfd::FileDialog::new().add_filter("Aplicación del navegador",&["exe"]).pick_file(){
                            let path_text=path.to_string_lossy().to_string();
                            let key=format!("ruta_{browser}");
                            let result=migration::open_password_export(browser,Some(&path_text)).and_then(|_|guardar_valor_configuracion(&key,&path_text).map_err(|e|e.to_string()));
                            let message:String=result.map_or_else(|_|String::from("No pude abrir esa aplicación. Elige el ejecutable de Opera GX u otro navegador de origen."),|_|String::from("Listo. Exporta el CSV y guárdalo en Descargas. Ya recordaré esta aplicación."));
                            let _=lateral.evaluate_script(&format!("estadoCredencial({},{} )",cadena_js(&message),if message.starts_with("No pude") {"true"}else{"false"}));
                        }
                    }
                    "cred:import" => {
                        let downloads=std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default().join("Downloads");
                        let mut dialog=rfd::FileDialog::new().add_filter("CSV de contraseñas",&["csv"]);
                        if downloads.is_dir(){dialog=dialog.set_directory(downloads);}
                        if let Some(csv_path)=dialog.pick_file(){
                            let result=vault::import_csv(&carpeta().join("credenciales.dpapi"),&csv_path);
                            let message=result.map_or_else(|e|e,|n|format!("Se importaron {n} credenciales nuevas. El archivo CSV original sigue sin cifrar; bórralo de Descargas."));
                            let _=lateral.evaluate_script(&format!("estadoCredencial({},false)",cadena_js(&message)));
                            if let Ok(items)=vault::summaries(&carpeta().join("credenciales.dpapi"),&t.url){let json=serde_json::to_string(&items).unwrap_or_else(|_|"[]".into());let _=lateral.evaluate_script(&format!("pintarCredenciales({json})"));}
                        }
                    }
                    s if s.starts_with("cred:remove:") => {
                        let id=s.trim_start_matches("cred:remove:");
                        let result=vault::remove(&carpeta().join("credenciales.dpapi"),id);
                        let message=result.map_or_else(|e|e,|_|"Credencial eliminada.".into());
                        let _=lateral.evaluate_script(&format!("estadoCredencial({},false)",cadena_js(&message)));
                        if let Ok(items)=vault::summaries(&carpeta().join("credenciales.dpapi"),&t.url){let json=serde_json::to_string(&items).unwrap_or_else(|_|"[]".into());let _=lateral.evaluate_script(&format!("pintarCredenciales({json})"));}
                    }
                    s if s.starts_with("cred:fill:") => {
                        let id=s.trim_start_matches("cred:fill:");
                        match vault::get(&carpeta().join("credenciales.dpapi"),id,&t.url){
                            Ok(Some((username,password)))=>{
                                let payload=serde_json::to_string(&(username,password)).unwrap_or_else(|_|"[\"\",\"\"]".into());
                                if let Some(view)=&t.vista { let script=format!("(()=>{{const [u,p]={payload};const pass=document.querySelector('input[type=password]');if(!pass)return 'missing';const fields=[...document.querySelectorAll('input:not([type=password]):not([type=hidden])')];const user=fields.find(x=>/user|email|login/i.test(x.autocomplete+' '+x.name+' '+x.id))||fields.at(-1);const set=(el,v)=>{{if(!el)return;const d=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value');d.set.call(el,v);el.dispatchEvent(new Event('input',{{bubbles:true}}));el.dispatchEvent(new Event('change',{{bubbles:true}}));}};set(user,u);set(pass,p);return 'ok';}})()");let _=view.evaluate_script(&script);let _=lateral.evaluate_script("estadoCredencial('Formulario completado en el sitio actual; revisa antes de enviar.',false)"); }
                            },
                            Ok(None)=>{let _=lateral.evaluate_script("estadoCredencial('No hay una credencial para el dominio exacto de esta pestaña.',true)");},
                            Err(error)=>{let _=lateral.evaluate_script(&format!("estadoCredencial({},true)",cadena_js(&error)));}
                        }
                    }
                    s if s.starts_with("gist:") => {
                        let mut parts=s.splitn(3,':');let _=parts.next();let action=parts.next().unwrap_or_default();
                        let args:Vec<String>=parts.next().and_then(|j|serde_json::from_str(j).ok()).unwrap_or_default();
                        let saved=gist_sync::load_credentials(&carpeta().join("github-sync.dpapi")).ok().flatten().unwrap_or_default();
                        let token=args.first().filter(|v|!v.is_empty()).cloned().unwrap_or(saved.1);let mut id=args.get(1).filter(|v|!v.is_empty()).cloned().unwrap_or(saved.0);
                        let result:Result<String,String>=if token.is_empty(){Err("Pega un token de GitHub con permiso de escritura en Gists.".into())}else{let settings=["motor","motores_personalizados","inicio","bloqueador","tema","fondo","acento","autofill","password_save"].into_iter().filter_map(|key|cargar_valor_configuracion(key).ok().flatten().map(|v|(key.to_string(),v))).collect();let current=gist_sync::SyncData{bookmarks:marcadores.clone(),history:historial.clone(),settings};match action{
                            "crear"=>gist_sync::create(&token,&current).and_then(|new_id|{id=new_id.clone();gist_sync::save_credentials(&carpeta().join("github-sync.dpapi"),&token,&id)?;Ok(format!("Gist privado creado: {new_id}"))}),
                            "subir" if id.is_empty()=>Err("Crea primero un Gist privado.".into()),
                            "subir"=>gist_sync::upload(&token,&id,&current).and_then(|_|gist_sync::save_credentials(&carpeta().join("github-sync.dpapi"),&token,&id)).map(|_|"Datos subidos al Gist privado.".into()),
                            "bajar" if id.is_empty()=>Err("Crea primero un Gist privado.".into()),
                            "bajar"=>gist_sync::download(&token,&id).and_then(|remote|{let mut added=0;for(url,title)in remote.bookmarks.into_iter().take(10000){if(url.starts_with("https://")||url.starts_with("http://"))&&!marcadores.iter().any(|(u,_)|u==&url){marcadores.push((url,title));added+=1}}for(url,title)in remote.history.into_iter().take(500){if(url.starts_with("https://")||url.starts_with("http://"))&&!historial.iter().any(|(u,_)|u==&url){historial.push((url,title));}}guardar("marcadores.txt",&marcadores);guardar("historial.txt",&historial);for(key,value)in remote.settings{if matches!(key.as_str(),"motor"|"motores_personalizados"|"inicio"|"bloqueador"|"tema"|"fondo"|"acento"|"autofill"|"password_save"){let _=guardar_valor_configuracion(&key,&value);}}gist_sync::save_credentials(&carpeta().join("github-sync.dpapi"),&token,&id)?;Ok(format!("Descarga mezclada: {added} marcadores nuevos. Reinicia para aplicar ajustes."))}),
                            _=>Err("Acción de sincronización desconocida.".into())}};
                        let status=result.unwrap_or_else(|e|format!("Error: {e}"));let _=lateral.evaluate_script(&format!("$('data-status').textContent={};configurarGist({})",cadena_js(&status),cadena_js(&id)));
                    }
                    "menu:toggle" => {
                        panel_abierto = !panel_abierto;
                        cambiar_areas = true;
                        let _ = barra.evaluate_script(&format!("menuExpanded({panel_abierto})"));
                    }
                    "lista" => { ultima_barra_marcadores.clear(); },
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
                        if !cola_extensiones_migracion.is_empty() {
                            inspeccionar_siguiente_extension(&mut cola_extensiones_migracion, &proxy, &lateral);
                        }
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
                    "k:T" => restaurar_cerrada = true,
                    "k:w" => cerrar = Some(t.id),
                    "actualizar" => {
                        let _ = lateral.evaluate_script("actualizacionEstado('checking','')");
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
                        }
                    }
                    "borrar" => {
                        if let Some(v) = &t.vista {
                            let _ = v.clear_all_browsing_data();
                        }
                        historial.clear();
                        visitas.clear();
                        if !privado() { omnibox::guardar(&ruta_visitas, &visitas); }
                        guardar("historial.txt", &historial);
                        borrar_favicons_sesion();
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
                                "informarApariencia({guardado},{},{},{},{},{})",
                                cadena_js(&resultado),
                                cadena_js(tema.id()),
                                cadena_js(fondo.id()),
                                cadena_js(fondo_personalizado.as_ref().map_or("ninguno", FondoPersonalizado::tipo)),
                                cadena_js(&acento)
                            ));
                        } else if let Some(nuevo) = otro.strip_prefix("acento:").filter(|id| acento_valido(id)) {
                            let resultado=guardar_valor_configuracion("acento",nuevo).map_err(|error|format!("No se pudo guardar el color: {error}"));
                            if resultado.is_ok(){acento=nuevo.to_string();actualizar_apariencia_vistas(&barra,&lateral,&pestanas,tema,fondo,fondo_personalizado.as_ref());}
                            let mensaje=resultado.map(|_|"Color del navegador guardado.".to_string()).unwrap_or_else(|error|error);
                            let _=lateral.evaluate_script(&format!("informarApariencia({}, {},{},{},{},{})",mensaje.starts_with("Color"),cadena_js(&mensaje),cadena_js(tema.id()),cadena_js(fondo.id()),cadena_js(fondo_personalizado.as_ref().map_or("ninguno",FondoPersonalizado::tipo)),cadena_js(&acento)));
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
                                "informarApariencia({guardado},{},{},{},{},{})",
                                cadena_js(&resultado),
                                cadena_js(tema.id()),
                                cadena_js(fondo.id()),
                                cadena_js(fondo_personalizado.as_ref().map_or("ninguno", FondoPersonalizado::tipo)),
                                cadena_js(&acento)
                            ));
                        } else if let Some(id) =
                            otro.strip_prefix("cerrar:").and_then(|x| x.parse().ok())
                        {
                            cerrar = Some(id);
                        } else if otro == "configuracion" {
                            if let Some(i) = pestanas.iter().position(|t| t.url == AJUSTES) {
                                activa = i;
                                guardar_sesion = true;
                            } else {
                                abrir = Some(AJUSTES.into());
                            }
                        } else if let Some(id) = otro
                            .strip_prefix("ver:")
                            .and_then(|x| x.parse::<usize>().ok())
                        {
                            if let Some(i) = pestanas.iter().position(|t| t.id == id) {
                                activa = i;
                                guardar_sesion = true;
                                pestanas[i].fallo = false;
                                if let Some(gid) = pestanas[i].grupo && let Some(g) = grupos.iter_mut().find(|g| g.id == gid) && g.contraido {
                                    g.contraido = false;
                                    guardar_grupos(&grupos);
                                }
                            }
                        } else if let Some((id, pos)) =
                            otro.strip_prefix("mover:").and_then(|x| x.split_once(':'))
                        {
                            if let (Ok(id), Ok(pos)) = (id.parse::<usize>(), pos.parse::<usize>()) {
                                reordenar(&mut pestanas, &mut activa, id, pos);
                                ultimo_render_barra.clear();
                                guardar_sesion = true;
                            }
                        } else if let Some(u) = otro
                            .strip_prefix("ir:")
                            .and_then(|texto| completar(texto, buscador.clone()))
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
                            guardar_al_cerrar(&pestanas, activa, &historial, &visitas, &ruta_visitas, guardado_pendiente.is_some(), visitas_pendientes);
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
                        ajustar_pestana(pestana, pagina_bounds);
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
                        ajustar_pestana(t, b);
                    }
                    if let Some((vista, tipo)) = &popup && *tipo != "sugerencias" {
                        let _ = vista.set_bounds(match *tipo {
                            "find" => buscar_bounds(&window),
                            "tab-preview" => vista_previa_bounds(&window, preview_hover.map_or(0.0, |(_,x)| x)),
                            "tab-search" => busqueda_pestanas_bounds(&window, altura_busqueda_pestanas),
                            _ => popup_bounds(&window),
                        });
                    }
                    let _ = barra.evaluate_script("if(document.activeElement===url && consultaActual)mostrarOpciones(consultaActual)");
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                guardar_al_cerrar(&pestanas, activa, &historial, &visitas, &ruta_visitas, guardado_pendiente.is_some(), visitas_pendientes);
                *control_flow = ControlFlow::Exit;
                return;
            }
            _ => return,
        }
        if iniciar_actualizacion {
            if let Some(update) = actualizacion_pendiente.take() {
                match updater::launch_interactive(&update) {
                    Ok(_) => {
                        guardar_al_cerrar(&pestanas, activa, &historial, &visitas, &ruta_visitas, guardado_pendiente.is_some(), visitas_pendientes);
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    Err(error) => {
                        let _ = lateral.evaluate_script(&format!(
                            "actualizacionEstado('error',{})",
                            cadena_js(&format!("No se pudo iniciar el instalador: {error}"))
                        ));
                        return;
                    }
                }
            }
        }
        if let Some(id) = cerrar { cerrar_lote.push(id); }
        for id in cerrar_lote {
          if let Some(i) = pestanas.iter().position(|t| t.id == id) {
            media_activa.remove(&pestanas[i].id);
            suspensiones_pendientes.remove(&pestanas[i].id);
            popup = None;
            cerradas.push(PestanaCerrada::desde(&pestanas[i], i));
            if cerradas.len() > 50 { cerradas.remove(0); }
            pestanas.remove(i);
            if i < activa || activa >= pestanas.len() {
                activa = activa.saturating_sub(1);
            }
            guardar_sesion = true;
          }
        }
        if restaurar_cerrada && let Some(cerrada) = cerradas.pop() {
            activa = cerrada.restaurar(siguiente, &mut pestanas, &grupos);
            siguiente += 1;
            guardar_sesion = true;
        }
        if pestanas.is_empty() && guardar_sesion {
            abrir = Some(INICIO.into());
        }
        if let Some(u) = abrir {
            enfocar_nueva = u == INICIO;
            pestanas.push(Pestana {
                id: siguiente,
                vista: None,
                url: u,
                titulo: "Nueva pestaña".into(),
                favicon: None,
                cargando: false,
                visible: false,
                fallo: false,
                fijada: false,
                grupo: None,
                audio: false,
                silenciada: false,
                preview: None,
            });
            siguiente += 1;
            activa = pestanas.len() - 1;
            guardar_sesion = true;
        }
        let selected_migrated_tab = !abrir_multiples.is_empty();
        for url in abrir_multiples.drain(..) {
            pestanas.push(Pestana { id:siguiente,vista:None,url,titulo:"Nueva pestaña".into(),favicon:None,cargando:false,visible:false,fallo:false,fijada:false,grupo:None,audio:false,silenciada:false,preview:None });
            siguiente+=1;
            guardar_sesion=true;
        }
        if selected_migrated_tab && !pestanas.is_empty() { activa=pestanas.len()-1; }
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
            buscador.clone(),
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
        if let Some(id) = buscar_en
            && (pestanas[activa].id != id || !popup.as_ref().is_some_and(|(_,tipo)| *tipo == "find")) {
            if let Some(vista) = pestanas.iter().find(|p| p.id == id).and_then(|p| p.vista.as_ref()) {
                let _ = vista.evaluate_script("window.__navegadorFind?.('')");
                if pestanas[activa].id == id { let _ = vista.focus(); }
            }
            if popup.as_ref().is_some_and(|(_,tipo)| *tipo == "find") { popup = None; }
            buscar_en = None;
            consulta_en_pagina.clear();
        }
        let destino_visible = (ventana_visible && pestanas[activa].vista.is_some()).then_some(pestanas[activa].id);
        if destino_visible != ultima_pestana_visible || redimension || cambiar_areas {
          if destino_visible != ultima_pestana_visible
              && let Some(id) = ultima_pestana_visible
              && let Some(tab) = pestanas.iter().find(|p| p.id == id && p.visible && p.preview.is_none())
              && let Some(vista) = &tab.vista { capturar_pestana(vista, &proxy, id); }
          let pagina_actual = areas(&window, panel_abierto).1;
          for (i, t) in pestanas.iter_mut().enumerate() {
            if let Some(v) = &t.vista {
                visibilidad_pestana(v, ventana_visible && i == activa, &mut t.visible, t.id, &mut suspensiones_pendientes, pagina_actual);
                if !t.visible && suspensiones_pendientes.contains_key(&t.id) && (redimension || cambiar_areas) {
                    colocar_fuera_de_vista(v, pagina_actual);
                }
            }
          }
          ultima_pestana_visible = destino_visible;
        }
        if let Some(inicio) = inicio_pestana {
            medir_pestanas("respuesta_nativa", inicio, pestanas.len());
        }
        let ahora = std::time::Instant::now();
        let descargas_activas = descargas.iter().any(|d| d.estado == "En curso");
        suspensiones_pendientes.retain(|id, fecha| {
            if *fecha > ahora {
                return true;
            }
            let Some(tab) = pestanas.iter().find(|t| t.id == *id && !t.visible) else {
                return false;
            };
            if !tab.cargando && !media_activa.contains(id) && let Some(vista) = &tab.vista && puede_suspender(vista, descargas_activas) {
                let _ = vista.set_visible(false);
                suspender(vista);
                false
            } else {
                *fecha = ahora + ESPERA_SUSPENSION;
                true
            }
        });
        if guardar_sesion {
            guardado_pendiente.get_or_insert_with(|| ahora + std::time::Duration::from_millis(400));
        }
        if guardar_visitas {
            visitas_pendientes = true;
            guardado_pendiente.get_or_insert_with(|| ahora + std::time::Duration::from_millis(400));
        }
        if guardado_pendiente.is_some_and(|t| t <= ahora) {
            guardar_al_cerrar(&pestanas, activa, &historial, &visitas, &ruta_visitas, true, visitas_pendientes);
            guardado_pendiente = None;
            visitas_pendientes = false;
        }
        if let Some(proxima) = suspensiones_pendientes.values().copied().chain(guardado_pendiente).min() {
            *control_flow = ControlFlow::WaitUntil(proxima);
        }
        if refrescar {
            let maximizada = window.is_maximized();
            if ultimo_maximizado != Some(maximizada) {
                let _ = barra.evaluate_script(&format!("maximizada({maximizada})"));
                ultimo_maximizado = Some(maximizada);
            }
            let t = &pestanas[activa];
            let titulo = format!("{} - Mazatl{}", t.titulo, if privado() { " privado" } else { "" });
            if titulo != ultimo_titulo_ventana {
                window.set_title(&titulo);
                ultimo_titulo_ventana = titulo;
            }
            let lista: Vec<String> = pestanas
                .iter()
                .map(|t| {
                    format!(
                        "[{},{},{},{},{},{},{}]",
                        t.id,
                        cadena_js(&t.titulo),
                        cadena_js(t.favicon.as_deref().unwrap_or("")), t.fijada,
                        serde_json::to_string(&grupos.iter().find(|g| Some(g.id) == t.grupo)).unwrap_or_else(|_| "null".into()), t.audio, t.silenciada
                    )
                })
                .collect();
            let direccion = if t.url == INICIO || t.url == AJUSTES {
                String::new()
            } else {
                t.url.clone()
            };
            let render = format!(
                "pintar([{}],{},{},{},{})",
                lista.join(","),
                t.id,
                cadena_js(&direccion),
                marcadores.iter().any(|x| x.0 == t.url),
                t.cargando
            );
            if render != ultimo_render_barra {
                let _ = barra.evaluate_script(&render);
                ultimo_render_barra = render;
            }
        }
        if enfocar_nueva {
            let _ = barra.focus();
            let _ = barra.evaluate_script("enfocarNueva()");
        }
        if refrescar || guardar_sesion || ultima_barra_marcadores.is_empty() {
        let mut cambio_iconos = false;
        favicons_marcadores.retain(|url, _| {
            let conservar = marcadores.iter().any(|(u, _)| u == url);
            if !conservar { cambio_iconos = true; }
            conservar
        });
        for (url, _) in &marcadores {
            if let Some(icono) = pestanas.iter().find(|p| &p.url == url).and_then(|p| p.favicon.as_ref())
                && favicons_marcadores.get(url) != Some(icono) && imagen_favicon_guardable(icono) {
                favicons_marcadores.insert(url.clone(), icono.clone());
                cambio_iconos = true;
            }
        }
        if cambio_iconos {
            if let Ok(datos) = serde_json::to_vec(&favicons_marcadores) {
                let _ = fs::write(carpeta().join("favicons-marcadores.json"), datos);
            }
        }
        let favoritos: Vec<_> = marcadores.iter().map(|(url, titulo)| {
            let icono = favicons_marcadores.get(url).map(String::as_str).unwrap_or("");
            (url.as_str(), titulo.as_str(), icono)
        }).collect();
        if let Ok(json) = serde_json::to_string(&favoritos) && json != ultima_barra_marcadores {
            let _ = barra.evaluate_script(&format!("pintarMarcadores({json})"));
            ultima_barra_marcadores = json;
        }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atajos_recorridos_y_numeros_respetan_limites() {
        assert_eq!(destino_atajo("siguiente", 2, 3), Some(0));
        assert_eq!(destino_atajo("anterior", 0, 3), Some(2));
        assert_eq!(destino_atajo("numero:2", 0, 3), Some(1));
        assert_eq!(destino_atajo("numero:9", 0, 3), Some(2));
        assert_eq!(destino_atajo("numero:8", 0, 3), None);
        assert_eq!(destino_atajo("siguiente", 0, 0), None);
        assert_eq!(destino_atajo("desconocido", 0, 3), None);
    }

    #[test]
    fn barra_personalizada_rechaza_duplicados_y_conserva_ajustes() {
        let orden = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        assert!(validar_orden_barra(&orden(&["extensiones", "ajustes"])));
        assert!(!validar_orden_barra(&orden(&["favoritos"])));
        assert!(!validar_orden_barra(&orden(&["ajustes", "ajustes"])));
        assert!(!validar_orden_barra(&orden(&["ajustes", "desconocido"])));
    }

    #[test]
    fn restaurar_cerrada_conserva_estado_y_respeta_grupos_eliminados() {
        let mut tabs = Vec::new();
        let cerrada = PestanaCerrada {
            url: "https://example.com/".into(),
            titulo: "Ejemplo".into(),
            favicon: Some("icono".into()),
            fijada: false,
            grupo: Some(42),
            silenciada: true,
            posicion: 10,
        };
        assert_eq!(cerrada.restaurar(7, &mut tabs, &[]), 0);
        assert_eq!(tabs[0].id, 7);
        assert_eq!(tabs[0].titulo, "Ejemplo");
        assert!(tabs[0].silenciada);
        assert_eq!(tabs[0].grupo, None);
        assert_eq!(tabs[0].favicon.as_deref(), Some("icono"));
    }

    #[test]
    fn reordenar_respeta_fijadas_y_conserva_activa() {
        let crear = |id, fijada| Pestana {
            id,
            vista: None,
            url: format!("{id}"),
            titulo: String::new(),
            favicon: None,
            cargando: false,
            visible: false,
            fallo: false,
            fijada,
            grupo: None,
            audio: false,
            silenciada: false,
            preview: None,
        };
        let mut tabs = vec![
            crear(0, true),
            crear(1, true),
            crear(2, false),
            crear(3, false),
        ];
        let mut activa = 2;
        reordenar(&mut tabs, &mut activa, 3, 0);
        assert_eq!(
            tabs.iter().map(|p| p.id).collect::<Vec<_>>(),
            vec![0, 1, 3, 2]
        );
        assert_eq!(tabs[activa].id, 2);
        reordenar(&mut tabs, &mut activa, 0, 99);
        assert_eq!(
            tabs.iter().map(|p| p.id).collect::<Vec<_>>(),
            vec![1, 0, 3, 2]
        );
        assert_eq!(candidatas_cierre(&tabs, 2, true), vec![2]);
        assert_eq!(candidatas_cierre(&tabs, 2, false), vec![2]);
    }

    #[test]
    fn grupos_mueven_pestanas_y_conservan_la_activa() {
        let crear = |id, fijada| Pestana {
            id,
            vista: None,
            url: String::new(),
            titulo: String::new(),
            favicon: None,
            cargando: false,
            visible: false,
            fallo: false,
            fijada,
            grupo: None,
            audio: false,
            silenciada: false,
            preview: None,
        };
        let mut tabs = vec![
            crear(0, true),
            crear(1, false),
            crear(2, false),
            crear(3, false),
        ];
        let mut activa = 2;
        asignar_grupo(&mut tabs, &mut activa, 1, Some(42));
        asignar_grupo(&mut tabs, &mut activa, 3, Some(42));
        assert_eq!(
            tabs.iter().map(|p| p.id).collect::<Vec<_>>(),
            vec![0, 2, 1, 3]
        );
        assert_eq!(tabs[activa].id, 2);
        asignar_grupo(&mut tabs, &mut activa, 0, Some(42));
        assert_eq!(tabs[0].grupo, None);
        asignar_grupo(&mut tabs, &mut activa, 1, None);
        assert_eq!(
            tabs.iter().map(|p| p.id).collect::<Vec<_>>(),
            vec![0, 2, 3, 1]
        );
        assert!(color_grupo_valido("#83b7ff"));
        assert!(!color_grupo_valido("azul"));
    }

    #[test]
    fn pestanas_indican_hover_y_respetan_movimiento_reducido() {
        assert!(BARRA.contains(".t:hover{background:var(--hover)"));
        assert!(BARRA.contains(".t.a:hover{border-color:var(--accent)}"));
        assert!(BARRA.contains("prefers-reduced-motion:reduce"));
    }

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

    fn color_css(value: &str, underlay: [u8; 3]) -> Option<[u8; 3]> {
        if let Some(color) = color_hex(value) {
            return Some(color);
        }
        if let Some(hex) = value.strip_prefix('#').filter(|hex| hex.len() == 8) {
            let alpha = f64::from(u8::from_str_radix(&hex[6..8], 16).ok()?) / 255.0;
            return Some([
                (f64::from(u8::from_str_radix(&hex[0..2], 16).ok()?) * alpha
                    + f64::from(underlay[0]) * (1.0 - alpha)) as u8,
                (f64::from(u8::from_str_radix(&hex[2..4], 16).ok()?) * alpha
                    + f64::from(underlay[1]) * (1.0 - alpha)) as u8,
                (f64::from(u8::from_str_radix(&hex[4..6], 16).ok()?) * alpha
                    + f64::from(underlay[2]) * (1.0 - alpha)) as u8,
            ]);
        }
        let channels: Vec<_> = value
            .strip_prefix("rgba(")?
            .strip_suffix(')')?
            .split(',')
            .map(str::trim)
            .collect();
        if channels.len() != 4 {
            return None;
        }
        let alpha: f64 = channels[3].parse().ok()?;
        Some([
            (channels[0].parse::<f64>().ok()? * alpha + f64::from(underlay[0]) * (1.0 - alpha))
                as u8,
            (channels[1].parse::<f64>().ok()? * alpha + f64::from(underlay[1]) * (1.0 - alpha))
                as u8,
            (channels[2].parse::<f64>().ok()? * alpha + f64::from(underlay[2]) * (1.0 - alpha))
                as u8,
        ])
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
            let canvas =
                color_css(css_variable(css, selector, "--canvas").unwrap(), [255; 3]).unwrap();
            let foregrounds = ["--text", "--muted", "--subtle"];
            let backgrounds = ["--canvas", "--surface", "--surface-alt", "--control-bg"];
            for foreground in foregrounds {
                let Some(value) = css_variable(css, selector, foreground) else {
                    continue;
                };
                let foreground = color_css(value, canvas)
                    .unwrap_or_else(|| panic!("{nombre}: {value} no es un color hexadecimal"));
                for background in backgrounds {
                    let Some(value) = css_variable(css, selector, background) else {
                        continue;
                    };
                    let background = color_css(value, canvas)
                        .unwrap_or_else(|| panic!("{nombre}: {value} no es un color hexadecimal"));
                    assert!(
                        contrast(foreground, background) >= 4.5,
                        "{nombre}: contraste insuficiente entre {value} y {background:?}"
                    );
                }
            }

            let background =
                color_css(css_variable(css, selector, "--control-bg").unwrap(), canvas)
                    .expect("el fondo de control debe ser un hexadecimal");
            for variable in ["--border", "--accent", "--focus"] {
                let value = css_variable(css, selector, variable)
                    .unwrap_or_else(|| panic!("{nombre}: falta {variable}"));
                let color = color_css(value, background)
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
        assert!(render_barra(Tema::Claro).contains("data-theme=\"claro\""));
        assert!(render_lateral(Tema::Claro, FondoInicio::Aurora).contains("data-theme=\"claro\""));
        assert!(render_barra(Tema::Oscuro).contains("data-theme=\"oscuro\""));
        assert!(
            render_lateral(Tema::Oscuro, FondoInicio::Aurora).contains("data-theme=\"oscuro\"")
        );
    }

    #[test]
    fn nueva_pestana_muestra_accesos_solicitados_y_busca_con_google() {
        let html = pagina_inicio(Buscador::google(), Tema::Oscuro, FondoInicio::Aurora, None);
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
        assert!(!PAGINA_INICIO.contains("wallpaper-overlay"));
        assert!(!PAGINA_INICIO.contains("wallpaper-tint"));
        assert!(PAGINA_INICIO.contains("se conserva el tema elegido"));
    }

    #[test]
    fn pagina_inicio_inicializa_un_fondo_personalizado_validado() {
        let custom = wallpaper::crear_fondo_wallhaven(
            "https://w.wallhaven.cc/full/ab/wallhaven-ab12cd.webp",
        )
        .unwrap();
        let html = pagina_inicio(
            Buscador::google(),
            Tema::Claro,
            FondoInicio::Lavanda,
            Some(&custom),
        );
        assert!(html.contains(
            "actualizarApariencia(document.body.dataset.theme,document.body.dataset.fondo,\"imagen-wallhaven\",\"https://w.wallhaven.cc/full/ab/wallhaven-ab12cd.webp\",document.body.dataset.accent)"
        ));
        assert!(PAGINA_INICIO.contains("#wallpaper-image{z-index:0"));
        assert!(PAGINA_INICIO.contains("imagenFondo.style.backgroundImage='url('"));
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
            completar("hola mundo", Buscador::google()).as_deref(),
            Some("https://www.google.com/search?q=hola%20mundo")
        );
        assert_eq!(
            completar("hola mundo", Buscador::duckduckgo()).as_deref(),
            Some("https://duckduckgo.com/?q=hola%20mundo")
        );
        assert_eq!(
            completar("ejemplo.com", Buscador::duckduckgo()).as_deref(),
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
            pagina_configuracion(Buscador::google(), Tema::Oscuro)
                .contains("$('search-engine').value='google'")
        );
        assert!(
            pagina_configuracion(Buscador::duckduckgo(), Tema::Claro)
                .contains("$('search-engine').value='duckduckgo'")
        );
        assert!(CONFIGURACION_HTML.contains("value=\"duckduckgo\">DuckDuckGo"));
    }

    #[test]
    fn temas_y_fondos_se_aplican_a_pestana_nueva_y_configuracion() {
        let inicio = pagina_inicio(Buscador::google(), Tema::Claro, FondoInicio::Bosque, None);
        assert!(inicio.contains("data-theme=\"claro\" data-fondo=\"bosque\""));
        assert!(!inicio.contains("__THEME__"));
        assert!(!inicio.contains("__BACKGROUND__"));
        assert!(inicio.contains("data-fondo=\"oceano\""));
        assert!(inicio.contains("data-fondo=\"coral\""));
        assert!(inicio.contains("wallpaper-video"));
        assert!(inicio.contains("actualizarApariencia(document.body.dataset.theme"));
        assert!(
            pagina_configuracion(Buscador::google(), Tema::Claro).contains("data-theme=\"claro\"")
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
        assert_eq!(alto_barra(750, 1.0), 125);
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
        assert!(BARRA.contains("favicon.startsWith('data:image/png;base64,')"));
        assert!(BARRA.contains("image.onerror=()=>image.replaceWith(fallback)"));
        assert!(BARRA.contains("([id,t,favicon,fijada,grupo,audio,silenciada])"));
        assert!(BARRA.contains("overflow-x:auto"));
    }

    #[test]
    fn favicons_de_sesion_aceptan_solo_urls_web_sin_credenciales() {
        assert!(favicon_guardable("https://example.com/icon.png"));
        assert!(favicon_guardable("http://example.com/favicon.ico"));
        assert!(!favicon_guardable("file:///C:/icon.ico"));
        assert!(!favicon_guardable("javascript:alert(1)"));
        assert!(!favicon_guardable(
            "https://usuario:clave@example.com/icon.png"
        ));
        assert!(!favicon_guardable(&"a".repeat(4097)));
        assert!(imagen_favicon_guardable(
            "data:image/png;base64,iVBORw0KGgo="
        ));
        assert!(!imagen_favicon_guardable(
            "data:image/svg+xml;base64,PHN2Zz4="
        ));
        assert!(!imagen_favicon_guardable("data:image/png;base64,invalid"));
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
