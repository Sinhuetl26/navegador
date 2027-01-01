# Privacidad

Navegador no incluye telemetría ni analítica. La navegación y los datos de los sitios se procesan en Microsoft Edge WebView2 en este equipo. La sincronización es manual y opcional mediante un Gist secreto de GitHub; GitHub no ofrece Gists privados y cualquier persona con el enlace puede leer el contenido.

## Datos guardados localmente

El navegador guarda historial, marcadores y pestañas abiertas en `%APPDATA%\Navegador` (`historial.txt`, `marcadores.txt` y `sesion.txt`). Las listas de filtros personalizadas también se leen de `%APPDATA%\Navegador\filtros`. Las cookies, la caché y el almacenamiento de los sitios los administra WebView2 en `%LOCALAPPDATA%\Navegador\WebView2`. El botón de borrar solicita a WebView2 que elimine los datos de navegación y borra el historial guardado por la aplicación; no elimina los marcadores ni las pestañas de la sesión.

## Conexiones de red

Las páginas reciben las solicitudes que requiere su contenido. Las búsquedas se envían al motor configurado (Google por defecto, DuckDuckGo o una plantilla HTTPS personalizada que el usuario agregue). Los proveedores personalizados se guardan en el archivo de configuración del perfil y sus plantillas deben tener un único marcador `{searchTerms}`. El bloqueo de anuncios y rastreadores usa las listas locales y se puede desactivar en Configuración. Al elegir «Buscar actualizaciones», la aplicación consulta la API pública de GitHub Releases de `Sinhuetl26/navegador`, descarga el instalador y su archivo SHA-256, y compara el hash antes de ofrecer ejecutarlo. Al pulsar las acciones de Gist, se envían a GitHub marcadores, historial y preferencias básicas del perfil activo. El token se guarda localmente cifrado con DPAPI de Windows.

Los instaladores incluyen el bootstrapper oficial de Microsoft WebView2 Runtime. Inno Setup lo ejecuta si no detecta el runtime; el bundle WiX lo ejecuta en modo silencioso para que el propio bootstrapper compruebe e instale o actualice el runtime cuando corresponda. Microsoft y los servicios externos que el usuario visita pueden recibir la dirección IP y los datos de conexión habituales de una solicitud web.

## Retención y controles

Los archivos locales permanecen en el perfil de Windows hasta que se borran manualmente. El botón de borrar elimina el historial de la aplicación y solicita a WebView2 que borre los datos de navegación; los marcadores y la sesión se conservan. La preferencia «Abrir nueva pestaña» omite la restauración de la sesión al iniciar, pero no elimina la sesión guardada. Desinstalar Navegador no elimina esos archivos.

## Migración local

Al usar «Detectar navegadores instalados», Navegador busca perfiles locales de Chrome, Edge, Opera y Opera GX. Solo lee los archivos de marcadores, historial, preferencias y carpetas de extensiones necesarios para importar marcadores, historial, páginas de inicio y un motor de búsqueda reconocido. La migración no envía esos datos por la red. Cada extensión requiere revisión y confirmación antes de instalarse. No se copian contraseñas cifradas, cookies ni sesiones de pestañas desde esos perfiles. Para contraseñas, el usuario puede importar un CSV exportado por su navegador. Navegador cifra el almacén con DPAPI para la cuenta de Windows actual; los metadatos visibles en el panel no contienen las contraseñas. El relleno requiere pulsar «Usar» y se limita al origen web exacto. El CSV de exportación sigue siendo texto legible en la ubicación elegida por el usuario, así que debe borrarse después. En Configuración se puede activar el autorrelleno y el guardado de contraseñas nuevas de WebView2.

## Extensiones locales

El administrador solo permite seleccionar carpetas locales desempaquetadas. Antes de instalar muestra los campos del manifiesto, los permisos declarados, el origen y un hash SHA-256 calculado localmente; requiere confirmación y vuelve a verificar el contenido antes de copiarlo a `%LOCALAPPDATA%\Navegador\Extensiones`. WebView2 ejecuta el código de una extensión con los permisos que esta solicite. El registro del gestor se guarda en `%LOCALAPPDATA%\Navegador\extensiones.json`. Quitar una extensión la elimina del perfil WebView2 y borra su copia administrada. Microsoft Edge Add-ons se abre en el navegador externo: explorar su catálogo no instala extensiones en Navegador, y la aplicación no descarga paquetes desde ese sitio. Se requiere WebView2 Runtime 120.0.2210.55 o posterior; WebView2 no expone en la ventana de Navegador los iconos, badges ni ventanas emergentes propias de las extensiones.
