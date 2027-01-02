pub const HTML: &str = r#"<!doctype html><meta charset="utf-8">
<style>
:root{color-scheme:dark;--text:#e8edf6;--muted:#aebbd0;--control-text:#c7d0df;--accent:#83b7ff;--focus:#78a9ff;--canvas:#171b25;--surface:#202531;--surface-alt:#263244;--control-bg:#151d29;--hover:#252d3a;--border:#46566d;--line:#ffffff18;--input:var(--control-bg);--input-text:#f3f6fc;--warning-text:#f1d18b;--warning-bg:#c18b2014;--warning-border:#d6a94c55;--error:#ff9a9a}
body[data-theme="claro"]{color-scheme:light;--text:#172033;--muted:#4b596f;--control-text:#40516a;--accent:#275d95;--focus:#1d5fa8;--canvas:#f1f4f8;--surface:#e8edf5;--surface-alt:#eef2f7;--control-bg:#fff;--hover:#dce3ee;--border:#748397;--line:#8794a5;--input:var(--control-bg);--input-text:#172033;--warning-text:#684b00;--warning-bg:#fff4d1;--warning-border:#ab7f22;--error:#a12626}
*{box-sizing:border-box;margin:0;font:13px 'Segoe UI',sans-serif}
[hidden]{display:none!important}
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
summary::after{content:'⌄';margin-left:auto;color:var(--muted);font-size:16px;transform:rotate(0);transition:transform .24s ease}
details[open] summary::after{content:'⌄';transform:rotate(180deg)}
summary:hover{background:var(--hover)}
#appearance-section>.appearance-content{display:grid;grid-template-rows:0fr;opacity:0;transform:translateY(-6px);overflow:hidden;pointer-events:none;transition:grid-template-rows .3s cubic-bezier(.2,.7,.2,1),opacity .2s ease,transform .3s cubic-bezier(.2,.7,.2,1)}
#appearance-section[open]>.appearance-content{grid-template-rows:1fr;opacity:1;transform:translateY(0);pointer-events:auto}
.appearance-inner{min-height:0;overflow:hidden}
.side-items{display:grid;gap:3px;padding:3px 0 2px 10px}
.side-link{width:100%;min-height:38px;gap:10px;padding:0 10px;text-align:left;font-size:12px}
.side-link svg{width:17px;height:17px;color:var(--accent)}
.side-link span{min-width:0;flex:1}
.appearance-field{display:grid;gap:6px;margin:10px 8px}
.appearance-field label{font-size:11px;color:var(--muted)}
.appearance-field select{width:100%;height:34px;padding:0 9px;border:1px solid var(--border);border-radius:8px;background:var(--input);color:var(--input-text);font:12px 'Segoe UI',sans-serif}
.appearance-field input{width:100%;height:34px;padding:0 9px;border:1px solid var(--border);border-radius:8px;background:var(--input);color:var(--input-text);font:11px 'Segoe UI',sans-serif}
#profile-list .side-link[aria-current="true"]{background:var(--hover);color:var(--text)}
#profile-status{min-height:16px;margin:8px;color:var(--muted);font-size:11px;line-height:1.5}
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
.extension-compact{display:flex;align-items:center;gap:9px;padding:9px 0;border-bottom:1px solid var(--line)}
.extension-compact img,.extension-placeholder{width:24px;height:24px;object-fit:contain;flex:none}
.extension-name{flex:1;min-width:0;font-size:13px;overflow-wrap:anywhere}
.extension-switch{appearance:none;width:34px;height:20px;border-radius:20px;background:#687387;position:relative;cursor:pointer;flex:none}
.extension-switch:checked{background:#4b87e5}
.extension-switch:before{content:"";position:absolute;left:3px;top:3px;width:14px;height:14px;border-radius:50%;background:white;transition:transform .15s}
.extension-switch:checked:before{transform:translateX(14px)}
#update-panel{margin:8px 0 14px;padding:12px;border:1px solid var(--line);border-radius:12px;background:var(--surface-alt)}
#update-panel[hidden]{display:none}
#update-panel h3{font-size:14px;margin:0 0 6px}
#update-panel p{font-size:12px;line-height:1.5;color:var(--muted);overflow-wrap:anywhere;margin:0 0 9px}
#update-panel button{border:1px solid var(--line);border-radius:8px;padding:7px 10px;background:var(--surface-alt);color:var(--text);cursor:pointer}
#update-install{background:#346ac4!important;color:white!important}
.extension-actions{display:grid;grid-template-columns:1fr 1fr;gap:5px;margin-top:7px}
.extension-actions .side-link{justify-content:center;padding:4px 6px;border:1px solid var(--line);background:var(--surface-alt);font-size:10px}
.extension-state{margin:8px 0;padding:8px;border:1px solid var(--warning-border);border-radius:8px;background:var(--warning-bg);color:var(--warning-text);font-size:10px;line-height:1.5}
#credential-status{min-height:16px;margin:7px 8px;color:var(--muted);font-size:11px;line-height:1.4;overflow-wrap:anywhere}#credential-status.error{color:var(--error)}.credential-guide{margin:4px 8px 9px;color:var(--muted);font-size:11px;line-height:1.4}.credential-buttons{display:grid;gap:5px;margin:8px}.credential-buttons button{justify-content:center;min-height:34px;padding:5px 8px;border:1px solid var(--border);background:var(--surface-alt);font-size:11px}.credential-buttons .primary{border-color:var(--accent);color:var(--text)}
@media(prefers-reduced-motion:reduce){summary::after,#appearance-section>.appearance-content{transition:none}}
</style><body data-theme="__THEME__" style="--accent:__ACCENT__;--focus:__ACCENT__">
<main id="sidebar">
 <header>
  <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M4.5 8h8l4 7-4.5 5M19.5 8l-7 4-8-1"/></svg>
  <strong>Menú principal</strong>
  <button id="collapse-menu" title="Contraer menú" aria-label="Contraer menú"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5 8 12l7 7"/></svg></button>
 </header>
 <div id="menu-scroll">
  <button class="side-link" type="button" onclick="send('privado:abrir')">Nueva ventana privada</button>
  <label id="private-options" hidden><input id="private-online" type="checkbox" onchange="send('privado:enlinea:'+this.checked)"> Permitir enviar lo escrito al buscador, Wikipedia y Wikidata para sugerencias durante esta ventana privada</label>
  <button id="update-check" class="side-link" type="button" onclick="actualizacionEstado('checking','');send('actualizar')"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 7v5h-5M4 17v-5h5M5.5 9a7 7 0 0 1 11.8-2L20 12M4 12l2.7 5a7 7 0 0 0 11.8-2"/></svg>Buscar actualizaciones</button>
  <section id="update-panel" hidden aria-live="polite">
   <h3 id="update-title"></h3><p id="update-message"></p>
   <button id="update-install" type="button" hidden onclick="actualizacionEstado('installing','');send('instalar')">Instalar actualización</button>
   <button id="update-close" type="button" onclick="$('update-panel').hidden=true">Cerrar</button>
  </section>
  <details id="library-section">
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 4h11v16l-5.5-3L5 20zM19 7v12"/></svg>Historial y marcadores</summary>
   <div class="side-items">
    <div class="appearance-field"><label for="library-search">Buscar</label><input id="library-search" placeholder="Título o dirección"></div>
    <div class="appearance-field"><label for="library-kind">Colección</label><select id="library-kind"><option value="marcador">Marcadores</option><option value="historial">Historial</option></select></div>
    <div id="library-list"></div><button id="library-more" class="side-link" type="button" hidden>Mostrar más</button>
   </div>
  </details>
  <details id="downloads-section" open>
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v12m0 0 5-5m-5 5-5-5M4 17v4h16v-4"/></svg>Descargas</summary>
   <div class="side-items">
    <p id="download-folder">Carpeta predeterminada de WebView2</p>
    <button class="side-link" type="button" onclick="send('descargas:carpeta')">Elegir carpeta…</button>
    <button class="side-link" type="button" onclick="send('descargas:predeterminada')">Restaurar carpeta predeterminada</button>
    <div id="download-list" aria-live="polite">No hay descargas en esta sesión.</div>
   </div>
  </details>
  <details id="permissions-section">
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3 4 6v6c0 5 4 8 8 10 4-2 8-5 8-10V6z"/><path d="m9 12 2 2 4-5"/></svg>Permisos de sitios</summary>
   <div class="side-items">
    <div class="appearance-field"><label for="permission-origin">Origen del sitio</label><input id="permission-origin" placeholder="https://ejemplo.com"></div>
    <button class="side-link" type="button" onclick="send('permisos:sitio')">Usar sitio activo</button>
    <div class="appearance-field"><label for="permission-kind">Permiso</label><select id="permission-kind"><option value="2">Cámara</option><option value="1">Micrófono</option><option value="3">Ubicación</option><option value="4">Notificaciones</option></select></div>
    <div class="appearance-field"><label for="permission-state">Decisión</label><select id="permission-state"><option value="0">Preguntar de nuevo</option><option value="1">Permitir</option><option value="2">Bloquear</option></select></div>
    <button class="side-link" type="button" onclick="guardarPermiso()">Guardar permiso</button>
    <p id="permission-status" role="status"></p><div id="permission-list"></div>
   </div>
  </details>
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
  <details id="profiles-section">
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="9" cy="8" r="3"/><path d="M3.5 19a5.5 5.5 0 0 1 11 0M16 5a3 3 0 0 1 0 6m1 2a5.5 5.5 0 0 1 3.5 5"/></svg>Perfiles</summary>
   <div id="profile-list" class="side-items"></div>
   <div class="appearance-field"><label for="profile-name">Crear perfil</label><input id="profile-name" type="text" maxlength="40" autocomplete="off" placeholder="Trabajo, estudio…"><button class="side-link" type="button" onclick="crearPerfil()">Crear y abrir</button></div>
   <p id="profile-status" role="status" aria-live="polite"></p>
  </details>
  <details id="data-section">
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v12m0 0 4-4m-4 4-4-4M4 17v3h16v-3"/></svg>Datos y sincronización</summary>
   <p class="extension-note">Busca perfiles locales de Chrome, Edge, Opera y Opera GX. La importación mezcla marcadores e historial y copia el buscador cuando se puede reconocer.</p>
   <div class="side-items"><button class="side-link" type="button" onclick="send('migracion:detectar')">Detectar navegadores instalados</button></div>
   <div id="migration-sources"></div>
   <p id="migration-status" role="status" aria-live="polite"></p>
   <p class="extension-note">Importa marcadores de Chrome o Edge, o crea una copia de este perfil.</p>
   <div class="side-items">
    <button class="side-link" type="button" onclick="send('datos:importar')">Importar marcadores o copia…</button>
    <button class="side-link" type="button" onclick="send('datos:exportar-marcadores')">Exportar marcadores…</button>
    <button class="side-link" type="button" onclick="send('datos:exportar-copia')">Exportar copia del perfil…</button>
   </div>
   <details id="gist-section"><summary>Sincronización opcional con GitHub</summary>
    <p class="extension-note">Requiere crear un token de GitHub. Un Gist secreto no es privado: quien tenga el enlace puede leerlo. El token se cifra en este Windows.</p>
    <div class="appearance-field"><label for="gist-token">Token GitHub con permiso gist</label><input id="gist-token" type="password" autocomplete="off" placeholder="Token personal"><label for="gist-id">ID del Gist (vacío para crear)</label><input id="gist-id" type="text" maxlength="64" autocomplete="off" placeholder="Se completa al crear"></div>
    <div class="side-items"><button class="side-link" type="button" onclick="send('gist:crear')">Crear Gist secreto</button><button class="side-link" type="button" onclick="send('gist:subir')">Subir datos</button><button class="side-link" type="button" onclick="if(confirm('¿Mezclar los datos descargados con este perfil?'))send('gist:bajar')">Descargar y mezclar</button></div>
    <p id="data-status" role="status" aria-live="polite"></p>
   </details>
  </details>
  <details id="credentials-section">
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="10" width="16" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3m-4 5v2"/></svg>Contraseñas importadas</summary>
   <p class="credential-guide">Exporta una vez desde tu navegador y guarda el CSV en Descargas. Luego impórtalo aquí. El navegador puede pedirte confirmar con Windows Hello.</p>
   <div class="appearance-field"><label for="password-source">Importar desde</label><select id="password-source"><option value="chrome">Google Chrome</option><option value="edge">Microsoft Edge</option><option value="opera">Opera</option><option value="opera-gx">Opera GX</option><option value="firefox">Firefox</option></select></div>
   <div class="credential-buttons"><button id="open-password-source" class="primary" type="button">Abrir Opera GX</button><button id="locate-password-source" type="button">Buscar aplicación…</button><button id="import-password-csv" type="button">Elegir CSV en Descargas…</button></div>
   <div id="credential-list"></div><p id="credential-status" role="status" aria-live="polite"></p>
  </details>
  <details id="appearance-section">
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3a9 9 0 1 0 0 18h1.2a2 2 0 0 0 1.4-3.4 1.7 1.7 0 0 1 1.2-2.9H18a3 3 0 0 0 3-3c0-4.8-4-8.7-9-8.7Z"/><circle cx="7.5" cy="11" r="1"/><circle cx="10" cy="7.5" r="1"/><circle cx="15" cy="8" r="1"/></svg>Personalización</summary>
   <div class="appearance-content"><div class="appearance-inner">
   <div class="appearance-field"><label for="theme-select">Tema</label><select id="theme-select"><option value="oscuro">Oscuro</option><option value="claro">Claro</option></select></div>
   <div class="appearance-field"><label for="accent-color">Color del navegador</label><input id="accent-color" type="color" value="__ACCENT__" aria-label="Color de acento del navegador"></div>
   <div class="appearance-field"><label>Mods visuales locales</label><button class="side-link" type="button" onclick="send('mod:theme:import')">Importar paquete visual…</button><p class="wallpaper-help">Paquete desempaquetado con theme.json; solo cambia tema, color y fondo. No ejecuta código.</p></div>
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
   </div></div>
  </details>
  <details id="extensions-section">
   <summary><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 4h3v3a2 2 0 1 0 4 0V4h3a1 1 0 0 1 1 1v4h-2a2 2 0 1 0 0 4h2v6a1 1 0 0 1-1 1h-6v-2a2 2 0 1 0-4 0v2H5a1 1 0 0 1-1-1v-6h2a2 2 0 1 0 0-4H4V5a1 1 0 0 1 1-1h4Z"/></svg>Extensiones</summary>
   <div id="extension-list"></div>
   <details id="extension-management"><summary>Administrar extensiones</summary>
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
    <strong style="font-size:10px">Notas de compatibilidad</strong>
    <ul id="extension-preview-warnings" class="extension-permissions"></ul>
    <p class="extension-state">Este código local se ejecutará con los permisos indicados. Confirma solo si confías en su origen.</p>
    <div class="extension-actions">
     <button id="extension-install" class="side-link" disabled>Confirmar e instalar</button>
     <button id="extension-cancel" class="side-link">Cancelar</button>
    </div>
   </div>
   <div id="extension-status" role="status" aria-live="polite"></div>
   </details>
  </details>
 </div>
</main>
<script>
const $=id=>document.getElementById(id),send=m=>window.ipc.postMessage(m);
function abrirSeccion(id){const section=$(id);if(section)section.open=true}
function actualizacionEstado(estado,valor){
 const panel=$('update-panel'),titulo=$('update-title'),mensaje=$('update-message');
 const textos={
  checking:['Buscando actualizaciones','Comprobando la versión disponible…'],
  current:['Navegador está actualizado','Ya tienes la versión más reciente.'],
  available:['Actualización disponible','La versión '+valor+' está lista para instalarse. Se cerrará el navegador durante la instalación.'],
  installing:['Preparando instalación','Windows puede solicitar permiso para instalar la actualización.'],
  error:['No se pudo actualizar',valor]
 };
 const [t,m]=textos[estado]||textos.error;
 panel.hidden=false;titulo.textContent=t;mensaje.textContent=m;
 $('update-install').hidden=estado!=='available';
 $('update-check').disabled=estado==='checking'||estado==='installing';
 $('update-close').disabled=estado==='checking'||estado==='installing';
}
let biblioteca=[[],[]],limiteBiblioteca=50;
function mostrarBiblioteca(datos){biblioteca=datos;renderBiblioteca()}
function renderBiblioteca(){
 const host=$('library-list'),tipo=$('library-kind').value,consulta=$('library-search').value.toLocaleLowerCase();
 const datos=biblioteca[tipo==='marcador'?0:1].filter(([url,titulo])=>(url+' '+titulo).toLocaleLowerCase().includes(consulta));
 host.replaceChildren();
 if(!datos.length)host.textContent='No hay resultados.';
 for(const [url,titulo] of datos.slice(0,limiteBiblioteca)){
  const row=document.createElement('article');row.className='extension-row';
  const abrir=document.createElement('button');abrir.className='side-link';abrir.textContent=titulo||url;abrir.title=url;
  abrir.onclick=()=>send('biblioteca:accion:'+JSON.stringify(['abrir',url]));row.append(abrir);
  const direccion=document.createElement('p');direccion.textContent=url;direccion.style.overflowWrap='anywhere';row.append(direccion);
  const quitar=document.createElement('button');quitar.className='side-link';quitar.textContent='Quitar';
  quitar.onclick=()=>{if(confirm('¿Quitar esta entrada?'))send('biblioteca:accion:'+JSON.stringify([tipo,url]))};row.append(quitar);host.append(row)
 }
 $('library-more').hidden=datos.length<=limiteBiblioteca;
}
$('library-section').addEventListener('toggle',e=>{if(e.target.open)send('biblioteca:listar')});
for(const id of ['library-search','library-kind'])$(id).addEventListener('input',()=>{limiteBiblioteca=50;renderBiblioteca()});
$('library-more').onclick=()=>{limiteBiblioteca+=50;renderBiblioteca()};
function estadoPermisos(mensaje){$('permission-status').textContent=mensaje}
function origenPermisos(url){try{const u=new URL(url);if(u.protocol==='http:'||u.protocol==='https:'){$('permission-origin').value=u.origin;return}}catch(_){}estadoPermisos('La pestaña activa no tiene un origen web.')}
function guardarPermiso(){send('permisos:guardar:'+JSON.stringify([$('permission-origin').value.trim(),Number($('permission-kind').value),Number($('permission-state').value)]))}
function mostrarPermisos(items){
 const host=$('permission-list');host.replaceChildren();
 if(!items.length){host.textContent='No hay decisiones guardadas para estos permisos.';return}
 const nombres={1:'Micrófono',2:'Cámara',3:'Ubicación',4:'Notificaciones'},estados={0:'Preguntar',1:'Permitido',2:'Bloqueado'};
 for(const item of items){const row=document.createElement('article');row.className='extension-row';
  const title=document.createElement('h3');title.textContent=item.origen;row.append(title);
  const info=document.createElement('p');info.textContent=(nombres[item.tipo]||'Permiso')+' · '+(estados[item.estado]||'');row.append(info);
  const reset=document.createElement('button');reset.className='side-link';reset.textContent='Preguntar de nuevo';reset.onclick=()=>send('permisos:guardar:'+JSON.stringify([item.origen,item.tipo,0]));row.append(reset);host.append(row)
 }
}
$('permissions-section').addEventListener('toggle',e=>{if(e.target.open)send('permisos:listar')});
function carpetaDescargas(carpeta){$('download-folder').textContent=carpeta||'Carpeta predeterminada de WebView2'}
function mostrarDescargas(items){
 const host=$('download-list');host.replaceChildren();
 if(!items.length){host.textContent='No hay descargas en esta sesión.';return}
 for(const item of items){
  const row=document.createElement('article');row.className='extension-row';
  const title=document.createElement('h3');title.textContent=item.ruta.split(/[\\\\/]/).pop()||'Archivo';row.append(title);
  const status=document.createElement('p');status.textContent=item.estado+' · '+(item.recibidos/1048576).toFixed(1)+' MB';row.append(status);
  if(item.estado==='Completada'){const reveal=document.createElement('button');reveal.className='side-link';reveal.textContent='Mostrar en carpeta';reveal.onclick=()=>send('descargas:mostrar:'+item.id);row.append(reveal)}
  if(item.estado==='En curso'&&item.total>0){const progress=document.createElement('progress');progress.max=item.total;progress.value=Math.min(item.recibidos,item.total);progress.style.width='100%';row.append(progress)}
  host.append(row)
 }
}
let extensionPreviewActual=null,extensionsAvailable=false;
function pintarCredenciales(items){
 const host=$('credential-list');host.replaceChildren();
 if(!items.length){host.textContent='No hay credenciales guardadas para este dominio.';return}
 for(const item of items){const row=document.createElement('article');row.className='extension-row';const title=document.createElement('h3');title.textContent=item.name||item.origin;row.append(title);const user=document.createElement('p');user.textContent=item.username||'(sin usuario)';row.append(user);const actions=document.createElement('div');actions.className='extension-actions';const use=document.createElement('button');use.className='side-link';use.textContent='Usar';use.onclick=()=>send('cred:fill:'+item.id);const remove=document.createElement('button');remove.className='side-link';remove.textContent='Quitar';remove.onclick=()=>{if(confirm('¿Quitar esta credencial guardada?'))send('cred:remove:'+item.id)};actions.append(use,remove);row.append(actions);host.append(row)}
}
function estadoCredencial(message,error=false){const node=$('credential-status');node.textContent=message;node.className=error?'error':''}
const passwordSourceNames={chrome:'Chrome',edge:'Edge',opera:'Opera',"opera-gx":'Opera GX',firefox:'Firefox'};
$('password-source').onchange=()=>{$('open-password-source').textContent='Abrir '+passwordSourceNames[$('password-source').value]};
$('open-password-source').onclick=()=>{estadoCredencial('Abriendo el gestor…');send('cred:open:'+ $('password-source').value)};
$('locate-password-source').onclick=()=>{const browser=$('password-source').value;estadoCredencial('Selecciona el ejecutable de '+passwordSourceNames[browser]+'…');send('cred:locate:'+browser)};
$('import-password-csv').onclick=()=>{estadoCredencial('Selecciona el CSV exportado…');send('cred:import')};
function configurarExtensiones(disponible,version,mensaje){
 extensionsAvailable=disponible;
 $('extension-runtime-status').textContent=disponible
  ?'WebView2 '+version+': extensiones locales disponibles.'
  :'WebView2 '+version+' no ofrece la API requerida (mínimo 120.0.2210.55). '+(mensaje||'');
 $('extension-choose').disabled=!disponible;
 $('extension-install').disabled=!disponible||!extensionPreviewActual;
}
function configurarPerfiles(perfiles,actual){
 const lista=$('profile-list');lista.replaceChildren(...perfiles.map(perfil=>{
  const boton=document.createElement('button');boton.className='side-link';boton.type='button';
  boton.textContent=perfil.name+(perfil.id===actual?' · actual':'');boton.setAttribute('aria-current',perfil.id===actual?'true':'false');
  boton.disabled=perfil.id===actual;boton.onclick=()=>send('perfil:abrir:'+perfil.id);return boton;
 }));
}
function estadoPerfiles(m,error=false){const estado=$('profile-status');estado.textContent=m;estado.style.color=error?'var(--error)':'var(--muted)'}
function crearPerfil(){const nombre=$('profile-name').value.trim();if(!nombre)return estadoPerfiles('Escribe un nombre para el perfil.',true);send('perfil:crear:'+JSON.stringify(nombre));$('profile-name').value=''}
function configurarGist(id){$('gist-id').value=id||''}
function mostrarFuentesMigracion(items){
 const host=$('migration-sources');host.replaceChildren();
 if(!items.length){host.textContent='No encontré perfiles locales compatibles.';return}
 for(const source of items){
  const card=document.createElement('article');card.className='extension-row';
  const title=document.createElement('h3');title.textContent=source.browser+' · '+source.name;card.append(title);
  const details=document.createElement('p');details.textContent=[source.bookmarks?'Marcadores':'',source.history?'Historial':'',source.startup_pages?source.startup_pages+' páginas de inicio':'',source.extensions?source.extensions+' carpetas de extensiones':''].filter(Boolean).join(' · ')||'Perfil detectado';card.append(details);
  const button=document.createElement('button');button.className='side-link';button.textContent='Importar datos compatibles';button.onclick=()=>{button.disabled=true;estadoMigracion('Importando desde '+source.browser+'…');send('migracion:importar:'+source.id)};card.append(button);host.append(card)
  if(source.extensions){const review=document.createElement('button');review.className='side-link';review.textContent='Revisar '+source.extensions+' extensiones detectadas';review.onclick=()=>send('migracion:extensiones:'+source.id);card.append(review)}
 }
}
function estadoMigracion(message,done=false){$('migration-status').textContent=message;if(done)$('migration-sources').querySelectorAll('button').forEach(button=>button.disabled=false)}
function actualizarApariencia(tema,fondo,tipo='ninguno',fuente='',acento){
 document.body.dataset.theme=tema;
 if(acento&&/^#[0-9a-fA-F]{6}$/.test(acento)){document.body.style.setProperty('--accent',acento);document.body.style.setProperty('--focus',acento)}
 $('theme-select').value=tema;
 $('accent-color').value=acento||getComputedStyle(document.body).getPropertyValue('--accent').trim()||'#83b7ff';
 $('background-select').value=tipo==='ninguno'?fondo:'personalizado';
 if(tipo!=='ninguno')$('wallpaper-status').textContent='Fondo activo: '+(tipo==='video-local'?'vídeo local':tipo==='imagen-wallhaven'?'Wallhaven':'imagen local')+'.';
}
function informarApariencia(ok,mensaje,tema,fondo,tipo='ninguno',acento){
 const estado=$('appearance-status');estado.textContent=mensaje;estado.className=ok?'':'error';
 actualizarApariencia(tema,fondo,tipo,'',acento);
}
function informarFondo(ok,mensaje,tema,fondo,tipo,acento){
 const estado=$('wallpaper-status');estado.textContent=mensaje;estado.className=ok?'':'error';
 actualizarApariencia(tema,fondo,tipo,'',acento);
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
 const warnings=$('extension-preview-warnings');warnings.replaceChildren(...(data.compatibility_warnings||[]).map(item=>{const li=document.createElement('li');li.textContent=item;return li}));
 $('extension-install').disabled=!extensionsAvailable;
}
function pintarExtensiones(items){
 const lista=$('extension-list');lista.replaceChildren();
 if(!items.length){lista.textContent='No hay extensiones instaladas en este perfil.';return}
 for(const extension of items){
  const fila=document.createElement('article');fila.className='extension-row';
  const compacta=document.createElement('div');compacta.className='extension-compact';
  const icono=document.createElement(extension.icon?'img':'span');
  if(extension.icon){icono.src=extension.icon;icono.alt=''}else{icono.className='extension-placeholder';icono.textContent='🧩'}
  const titulo=document.createElement('span');titulo.className='extension-name';titulo.textContent=extension.name;
  const activar=document.createElement('input');activar.type='checkbox';activar.className='extension-switch';activar.checked=extension.enabled;
  activar.setAttribute('aria-label','Activar '+extension.name);
  activar.onchange=()=>{activar.disabled=true;send('ext:toggle:'+extension.id+':'+activar.checked)};
  compacta.append(icono,titulo,activar);fila.append(compacta);
  const detalle=document.createElement('details'),resumen=document.createElement('summary');resumen.textContent='Detalles';detalle.append(resumen);fila.append(detalle);
  const id=document.createElement('p');id.textContent='ID: '+extension.id;detalle.append(id);
  const origen=document.createElement('p');origen.textContent='Origen local: '+(extension.source||'no registrado por Navegador');detalle.append(origen);
  if(extension.version){const version=document.createElement('p');version.textContent='Versión '+extension.version;detalle.append(version)}
  if(extension.sha256){const hash=document.createElement('p');hash.textContent='SHA-256: '+extension.sha256;detalle.append(hash)}
  if(extension.permissions&&extension.permissions.length){
   const perms=document.createElement('ul');perms.className='extension-permissions';
   perms.replaceChildren(...extension.permissions.map(item=>{const li=document.createElement('li');li.textContent=item;return li}));detalle.append(perms)
  }
  const acciones=document.createElement('div');acciones.className='extension-actions';
  const quitar=document.createElement('button');quitar.className='side-link';quitar.textContent='Quitar';
  quitar.onclick=()=>{if(confirm('¿Quitar '+extension.name+' de este perfil?')){quitar.disabled=true;send('ext:remove:'+extension.id)}};
  acciones.append(quitar);detalle.append(acciones);lista.append(fila)
 }
}
$('collapse-menu').onclick=()=>send('panel:cerrar');
$('theme-select').onchange=()=>{$('appearance-status').textContent='Guardando…';send('tema:'+$('theme-select').value)};
$('accent-color').onchange=()=>{$('appearance-status').textContent='Guardando…';send('acento:'+$('accent-color').value)};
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
$('credentials-section').addEventListener('toggle',e=>{if(e.target.open)send('cred:list')});
$('data-section').addEventListener('toggle',e=>{if(e.target.open&&!$('migration-sources').children.length)send('migracion:detectar')});
for(const action of ['crear','subir','bajar'])document.querySelector(`[onclick*="gist:${action}"]`).onclick=()=>{if(action==='bajar'&&!confirm('¿Mezclar los datos descargados con este perfil?'))return;send(`gist:${action}:`+JSON.stringify([$('gist-token').value.trim(),$('gist-id').value.trim()]))};
send('menu:ready');
</script>"#;
