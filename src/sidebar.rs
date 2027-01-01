pub const HTML: &str = r#"<!doctype html><meta charset="utf-8">
<style>
:root{color-scheme:dark;--text:#e8edf6;--muted:#aebbd0;--control-text:#c7d0df;--accent:#83b7ff;--focus:#78a9ff;--canvas:#171b25;--surface:#202531;--surface-alt:#263244;--control-bg:#151d29;--hover:#252d3a;--border:#46566d;--line:#ffffff18;--input:var(--control-bg);--input-text:#f3f6fc;--warning-text:#f1d18b;--warning-bg:#c18b2014;--warning-border:#d6a94c55;--error:#ff9a9a}
body[data-theme="claro"]{color-scheme:light;--text:#172033;--muted:#4b596f;--control-text:#40516a;--accent:#275d95;--focus:#1d5fa8;--canvas:#f1f4f8;--surface:#e8edf5;--surface-alt:#eef2f7;--control-bg:#fff;--hover:#dce3ee;--border:#748397;--line:#8794a5;--input:var(--control-bg);--input-text:#172033;--warning-text:#684b00;--warning-bg:#fff4d1;--warning-border:#ab7f22;--error:#a12626}
*{box-sizing:border-box;margin:0;font:13px 'Segoe UI',sans-serif}
html,body{width:100%;height:100%;overflow:hidden}
body{color:var(--text);background:var(--canvas);user-select:none}
button{display:flex;align-items:center;border:0;background:transparent;border-radius:9px;min-width:0;cursor:pointer;color:var(--control-text)}
button:hover{background:var(--hover);color:var(--text)}
button:focus-visible,select:focus-visible,input:focus-visible{outline:2px solid var(--focus);outline-offset:1px}
button:disabled{opacity:.55;cursor:default}
svg{width:19px;height:19px;flex:0 0 auto;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
#sidebar{display:flex;flex-direction:column;width:100%;height:100%;background:var(--canvas)}
header{display:flex;align-items:center;gap:10px;height:58px;flex:0 0 auto;padding:0 14px;border-bottom:1px solid var(--line);background:var(--surface)}
header svg{color:var(--accent)}
header strong{flex:1;font-size:14px;font-weight:600}
header button{width:34px;height:34px;justify-content:center}
#menu-scroll{flex:1;min-height:0;overflow:auto;padding:10px 10px 18px}
details{margin:0 0 8px;padding:4px 4px 8px;border-bottom:1px solid var(--line)}
summary{display:flex;align-items:center;gap:11px;height:42px;padding:0 9px;border-radius:9px;cursor:pointer;list-style:none;font-weight:600}
summary::-webkit-details-marker{display:none}
summary::after{content:'⌄';margin-left:auto;color:var(--muted);font-size:16px}
details[open] summary::after{content:'⌃'}
summary:hover{background:var(--hover)}
.side-items{display:grid;gap:3px;padding:3px 0 2px 10px}
.side-link{width:100%;min-height:38px;gap:10px;padding:0 10px;text-align:left;font-size:12px}
.side-link svg{width:17px;height:17px;color:var(--accent)}
.side-link span{min-width:0;flex:1}
.appearance-field{display:grid;gap:6px;margin:10px 8px}
.appearance-field label{font-size:11px;color:var(--muted)}
.appearance-field select{width:100%;height:34px;padding:0 9px;border:1px solid var(--border);border-radius:8px;background:var(--input);color:var(--input-text);font:12px 'Segoe UI',sans-serif}
.appearance-field input{width:100%;height:34px;padding:0 9px;border:1px solid var(--border);border-radius:8px;background:var(--input);color:var(--input-text);font:11px 'Segoe UI',sans-serif}
.wallpaper-actions{display:grid;grid-template-columns:1fr 1fr;gap:6px;margin:8px}
.wallpaper-actions button{justify-content:center;min-height:36px;padding:5px;border:1px solid var(--border);background:var(--surface-alt);font-size:11px}
.wallpaper-help{margin:2px 8px;color:var(--muted);font-size:10px;line-height:1.5}
#wallpaper-status{min-height:16px;margin:8px;color:var(--muted);font-size:11px;line-height:1.5;overflow-wrap:anywhere}
#wallpaper-status.error{color:var(--error)}
#appearance-status,#extension-status{min-height:16px;margin:8px;color:var(--muted);font-size:11px;line-height:1.5;overflow-wrap:anywhere}
#appearance-status.error,#extension-status.error{color:var(--error)}
.extension-note{margin:6px 8px;padding:9px;border:1px solid var(--warning-border);border-radius:9px;background:var(--warning-bg);color:var(--warning-text);font-size:11px;line-height:1.5}
#extension-runtime-status{margin:8px;padding:9px;border:1px solid var(--warning-border);border-radius:9px;background:var(--warning-bg);color:var(--warning-text);font-size:11px;line-height:1.5}
#extension-preview,#extension-list{margin:9px 8px;padding-top:9px;border-top:1px solid var(--line)}
#extension-preview[hidden]{display:none}
#extension-preview h3,.extension-row h3{margin:0 0 5px;font-size:12px}
.extension-meta,.extension-row p{margin:5px 0;color:var(--muted);font-size:10px;line-height:1.5;overflow-wrap:anywhere}
.extension-permissions{margin:5px 0;padding-left:18px;color:var(--muted);font-size:10px;line-height:1.5}
.extension-row{margin-top:8px;padding:9px;border:1px solid var(--line);border-radius:9px;background:var(--surface-alt)}
.extension-actions{display:grid;grid-template-columns:1fr 1fr;gap:5px;margin-top:7px}
.extension-actions .side-link{justify-content:center;padding:4px 6px;border:1px solid var(--line);background:var(--surface-alt);font-size:10px}
.extension-state{margin:8px 0;padding:8px;border:1px solid var(--warning-border);border-radius:8px;background:var(--warning-bg);color:var(--warning-text);font-size:10px;line-height:1.5}
</style><body data-theme="__THEME__">
<main id="sidebar">
 <header>
  <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M4.5 8h8l4 7-4.5 5M19.5 8l-7 4-8-1"/></svg>
  <strong>Menú principal</strong>
  <button id="collapse-menu" title="Contraer menú" aria-label="Contraer menú"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5 8 12l7 7"/></svg></button>
 </header>
 <div id="menu-scroll">
  <details open>
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="4" width="6" height="6" rx="1"/><rect x="14" y="4" width="6" height="6" rx="1"/><rect x="4" y="14" width="6" height="6" rx="1"/><rect x="14" y="14" width="6" height="6" rx="1"/></svg>Funciones</summary>
   <div class="side-items">
    <button class="side-link" data-command="nueva"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg><span>Nueva pestaña</span></button>
    <button class="side-link" data-command="configuracion"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="M19 13.5v-3l-2-.5-.7-1.7 1-1.8-2.1-2.1-1.8 1L12 4.7l-.5-2h-3l-.5 2-1.7.7-1.8-1-2.1 2.1 1 1.8L2.7 10l-2 .5v3l2 .5.7 1.7-1 1.8 2.1 2.1 1.8-1 1.7.7.5 2h3l.5-2 1.7-.7 1.8 1 2.1-2.1-1-1.8.7-1.7z" transform="translate(2 1) scale(.82)"/></svg><span>Configuración</span></button>
    <button class="side-link" data-command="marcar"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 4.5h10a1 1 0 0 1 1 1V20l-6-3.5L6 20V5.5a1 1 0 0 1 1-1z"/></svg><span>Guardar marcador</span></button>
    <button class="side-link" data-command="actualizar"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.5 9a7 7 0 0 1 11.8-2L20 12M4 12l2.7 5a7 7 0 0 0 11.8-2"/></svg><span>Buscar actualizaciones</span></button>
    <button class="side-link" data-command="borrar"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M10 11v6m4-6v6M6 7l1 13h10l1-13M9 7V4h6v3"/></svg><span>Borrar datos de navegación</span></button>
   </div>
  </details>
  <details>
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3a9 9 0 1 0 0 18h1.2a2 2 0 0 0 1.4-3.4 1.7 1.7 0 0 1 1.2-2.9H18a3 3 0 0 0 3-3c0-4.8-4-8.7-9-8.7Z"/><circle cx="7.5" cy="11" r="1"/><circle cx="10" cy="7.5" r="1"/><circle cx="15" cy="8" r="1"/></svg>Personalización</summary>
   <div class="appearance-field"><label for="theme-select">Tema</label><select id="theme-select"><option value="oscuro">Oscuro</option><option value="claro">Claro</option></select></div>
   <div class="appearance-field"><label for="background-select">Fondo de nueva pestaña</label><select id="background-select">__BACKGROUND_OPTIONS__<option value="personalizado" disabled hidden>Fondo personalizado</option></select></div>
   <div class="wallpaper-actions">
    <button id="wallpaper-image" type="button">Subir imagen…</button>
    <button id="wallpaper-video" type="button">Subir vídeo…</button>
   </div>
   <div class="appearance-field">
    <label for="wallpaper-url">Fondo directo de Wallhaven</label>
    <button id="wallpaper-site" class="side-link" type="button">Explorar Wallhaven externamente</button>
    <input id="wallpaper-url" type="url" maxlength="2048" autocomplete="off" placeholder="https://w.wallhaven.cc/full/…">
    <button id="wallpaper-apply-url" class="side-link" type="button">Aplicar enlace de imagen</button>
    <p class="wallpaper-help">Pega el enlace directo JPG, PNG o WebP de w.wallhaven.cc. No se descargan páginas ni se ejecuta contenido del catálogo.</p>
   </div>
   <p id="wallpaper-status" role="status" aria-live="polite"></p>
   <p id="appearance-status" role="status" aria-live="polite">Preferencias guardadas en este dispositivo.</p>
  </details>
  <details id="extensions-section">
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 4h3v3a2 2 0 1 0 4 0V4h3a1 1 0 0 1 1 1v4h-2a2 2 0 1 0 0 4h2v6a1 1 0 0 1-1 1h-6v-2a2 2 0 1 0-4 0v2H5a1 1 0 0 1-1-1v-6h2a2 2 0 1 0 0-4H4V5a1 1 0 0 1 1-1h4Z"/></svg>Extensiones</summary>
   <p id="extension-runtime-status" role="status">Comprobando compatibilidad con WebView2…</p>
   <p class="extension-note">El catálogo se abre externamente y no instala extensiones aquí. Solo se admiten carpetas desempaquetadas locales.</p>
   <p class="extension-note">En esta ventana, WebView2 no muestra iconos, badges ni popups de extensiones.</p>
   <div class="side-items">
    <button id="extension-catalog" class="side-link"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14 4h6v6M20 4l-9 9"/><path d="M18 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5"/></svg><span>Abrir catálogo externo</span></button>
    <button id="extension-choose" class="side-link"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6a2 2 0 0 1 2-2h5l2 2h7a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg><span>Elegir carpeta local…</span></button>
   </div>
   <div id="extension-preview" hidden>
    <h3 id="extension-preview-name"></h3>
    <p id="extension-preview-version" class="extension-meta"></p>
    <p id="extension-preview-source" class="extension-meta"></p>
    <p id="extension-preview-hash" class="extension-meta"></p>
    <strong style="font-size:10px">Permisos solicitados</strong>
    <ul id="extension-preview-permissions" class="extension-permissions"></ul>
    <p class="extension-state">Este código local se ejecutará con los permisos indicados. Confirma solo si confías en su origen.</p>
    <div class="extension-actions">
     <button id="extension-install" class="side-link" disabled>Confirmar e instalar</button>
     <button id="extension-cancel" class="side-link">Cancelar</button>
    </div>
   </div>
   <div id="extension-status" role="status" aria-live="polite"></div>
   <div id="extension-list"></div>
  </details>
 </div>
</main>
<script>
const $=id=>document.getElementById(id),send=m=>window.ipc.postMessage(m);
let extensionPreviewActual=null,extensionsAvailable=false;
function configurarExtensiones(disponible,version,mensaje){
 extensionsAvailable=disponible;
 $('extension-runtime-status').textContent=disponible
  ?'WebView2 '+version+': extensiones locales disponibles.'
  :'WebView2 '+version+' no ofrece la API requerida (mínimo 120.0.2210.55). '+(mensaje||'');
 $('extension-choose').disabled=!disponible;
 $('extension-install').disabled=!disponible||!extensionPreviewActual;
}
function actualizarApariencia(tema,fondo,tipo='ninguno'){
 document.body.dataset.theme=tema;
 $('theme-select').value=tema;
 $('background-select').value=tipo==='ninguno'?fondo:'personalizado';
 if(tipo!=='ninguno')$('wallpaper-status').textContent='Fondo activo: '+(tipo==='video-local'?'vídeo local':tipo==='imagen-wallhaven'?'Wallhaven':'imagen local')+'.';
}
function informarApariencia(ok,mensaje,tema,fondo,tipo='ninguno'){
 const estado=$('appearance-status');estado.textContent=mensaje;estado.className=ok?'':'error';
 actualizarApariencia(tema,fondo,tipo);
}
function informarFondo(ok,mensaje,tema,fondo,tipo){
 const estado=$('wallpaper-status');estado.textContent=mensaje;estado.className=ok?'':'error';
 actualizarApariencia(tema,fondo,tipo);
}
function extensionStatus(m,error=false){const s=$('extension-status');s.textContent=m;s.className=error?'error':''}
function mostrarRevisionExtension(data){
 extensionPreviewActual=data;
 const panel=$('extension-preview');
 if(!data){panel.hidden=true;$('extension-install').disabled=true;return}
 panel.hidden=false;
 $('extension-preview-name').textContent=data.name;
 $('extension-preview-version').textContent='Versión '+data.version+' · Manifest v'+data.manifest_version;
 $('extension-preview-source').textContent='Origen local: '+data.source;
 $('extension-preview-hash').textContent='SHA-256: '+data.sha256;
 const permisos=$('extension-preview-permissions');
 permisos.replaceChildren(...data.permissions.map(item=>{const li=document.createElement('li');li.textContent=item;return li}));
 $('extension-install').disabled=!extensionsAvailable;
}
function pintarExtensiones(items){
 const lista=$('extension-list');lista.replaceChildren();
 if(!items.length){lista.textContent='No hay extensiones instaladas en este perfil.';return}
 for(const extension of items){
  const fila=document.createElement('article');fila.className='extension-row';
  const titulo=document.createElement('h3');titulo.textContent=extension.name;fila.append(titulo);
  const id=document.createElement('p');id.textContent='ID: '+extension.id;fila.append(id);
  const estado=document.createElement('p');estado.textContent=extension.enabled?'Habilitada':'Deshabilitada';fila.append(estado);
  const origen=document.createElement('p');origen.textContent='Origen local: '+(extension.source||'no registrado por Navegador');fila.append(origen);
  if(extension.version){const version=document.createElement('p');version.textContent='Versión '+extension.version;fila.append(version)}
  if(extension.sha256){const hash=document.createElement('p');hash.textContent='SHA-256: '+extension.sha256;fila.append(hash)}
  if(extension.permissions&&extension.permissions.length){
   const perms=document.createElement('ul');perms.className='extension-permissions';
   perms.replaceChildren(...extension.permissions.map(item=>{const li=document.createElement('li');li.textContent=item;return li}));fila.append(perms)
  }
  const acciones=document.createElement('div');acciones.className='extension-actions';
  const activar=document.createElement('button');activar.className='side-link';activar.textContent=extension.enabled?'Deshabilitar':'Habilitar';
  activar.onclick=()=>{activar.disabled=true;send('ext:toggle:'+extension.id+':'+(!extension.enabled))};
  const quitar=document.createElement('button');quitar.className='side-link';quitar.textContent='Quitar';
  quitar.onclick=()=>{if(confirm('¿Quitar '+extension.name+' de este perfil?')){quitar.disabled=true;send('ext:remove:'+extension.id)}};
  acciones.append(activar,quitar);fila.append(acciones);lista.append(fila)
 }
}
$('collapse-menu').onclick=()=>send('panel:cerrar');
$('theme-select').onchange=()=>{$('appearance-status').textContent='Guardando…';send('tema:'+$('theme-select').value)};
$('background-select').onchange=()=>{$('appearance-status').textContent='Guardando…';send('fondo:'+$('background-select').value)};
$('wallpaper-image').onclick=()=>{wallpaperStatus('Selecciona una imagen local…');send('wallpaper:choose:image')};
$('wallpaper-video').onclick=()=>{wallpaperStatus('Selecciona un vídeo local…');send('wallpaper:choose:video')};
$('wallpaper-site').onclick=()=>send('wallpaper:site');
$('wallpaper-apply-url').onclick=()=>{
 const url=$('wallpaper-url').value.trim();
 if(!url){wallpaperStatus('Pega primero el enlace directo de una imagen.',true);return}
 wallpaperStatus('Validando enlace…');send('wallpaper:url:'+url)
};
function wallpaperStatus(message,error=false){const status=$('wallpaper-status');status.textContent=message;status.className=error?'error':''}
$('extension-catalog').onclick=()=>send('ext:catalog');
$('extension-choose').onclick=()=>{extensionStatus('Selecciona una carpeta de extensión desempaquetada…');send('ext:choose')};
$('extension-install').onclick=()=>{
 if(!extensionPreviewActual)return;
 const p=extensionPreviewActual;
 if(confirm('¿Instalar "'+p.name+'" versión '+p.version+'?\n\nSHA-256: '+p.sha256+'\n\nEsta extensión ejecutará código local con los permisos mostrados.')){
  $('extension-install').disabled=true;extensionStatus('Validando y copiando la extensión…');send('ext:install')
 }
};
$('extension-cancel').onclick=()=>{mostrarRevisionExtension(null);extensionStatus('');send('ext:cancel')};
document.querySelectorAll('[data-command]').forEach(b=>b.onclick=()=>{
 const comando=b.dataset.command;
 if(comando==='borrar'&&!confirm('¿Borrar el historial, la caché y las cookies?'))return;
 send(comando)
});
$('extensions-section').addEventListener('toggle',e=>{if(e.target.open)send('ext:list')});
send('menu:ready');
</script>"#;
