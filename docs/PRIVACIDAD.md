# Privacidad

Navegador no incluye telemetría, analítica ni sincronización de cuentas. La navegación y los datos de los sitios se procesan en Microsoft Edge WebView2 en este equipo.

## Datos guardados localmente

El navegador guarda historial, marcadores y pestañas abiertas en `%APPDATA%\Navegador` (`historial.txt`, `marcadores.txt` y `sesion.txt`). Las listas de filtros personalizadas también se leen de `%APPDATA%\Navegador\filtros`. Las cookies, la caché y el almacenamiento de los sitios los administra WebView2 en `%LOCALAPPDATA%\Navegador\WebView2`. El botón de borrar solicita a WebView2 que elimine los datos de navegación y borra el historial guardado por la aplicación; no elimina los marcadores ni las pestañas de la sesión.

## Conexiones de red

Las páginas reciben las solicitudes que requiere su contenido. Las búsquedas se envían al motor configurado (Google por defecto; DuckDuckGo también está disponible). Al elegir «Buscar actualizaciones», la aplicación consulta la API pública de GitHub Releases de `Sinhuetl26/navegador`, descarga el instalador y su archivo SHA-256, y compara el hash antes de ofrecer ejecutarlo. No se envían el historial, las cookies, los marcadores ni las direcciones visitadas a GitHub.

Los instaladores incluyen el bootstrapper oficial de Microsoft WebView2 Runtime. Inno Setup lo ejecuta si no detecta el runtime; el bundle WiX lo ejecuta en modo silencioso para que el propio bootstrapper compruebe e instale o actualice el runtime cuando corresponda. Microsoft y los servicios externos que el usuario visita pueden recibir la dirección IP y los datos de conexión habituales de una solicitud web.

## Retención y controles

Los archivos locales permanecen en el perfil de Windows hasta que se borran manualmente. El botón de borrar elimina el historial de la aplicación y solicita a WebView2 que borre los datos de navegación; los marcadores y la sesión se conservan. Desinstalar Navegador no elimina esos archivos.

## Extensiones locales

El administrador solo permite seleccionar carpetas locales desempaquetadas. Antes de instalar muestra los campos del manifiesto, los permisos declarados, el origen y un hash SHA-256 calculado localmente; requiere confirmación y vuelve a verificar el contenido antes de copiarlo a `%LOCALAPPDATA%\Navegador\Extensiones`. WebView2 ejecuta el código de una extensión con los permisos que esta solicite. El registro del gestor se guarda en `%LOCALAPPDATA%\Navegador\extensiones.json`. Quitar una extensión la elimina del perfil WebView2 y borra su copia administrada. Microsoft Edge Add-ons se abre en el navegador externo: explorar su catálogo no instala extensiones en Navegador, y la aplicación no descarga paquetes desde ese sitio. Se requiere WebView2 Runtime 120.0.2210.55 o posterior; WebView2 no expone en la ventana de Navegador los iconos, badges ni ventanas emergentes propias de las extensiones.
