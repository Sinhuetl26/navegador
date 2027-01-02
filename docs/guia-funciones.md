# Guía de funciones de Mazatl

Consulta [Validación y rendimiento](validacion-y-rendimiento.md) para las pruebas locales, las mediciones de procesos y las limitaciones actuales de favicons y extensiones.

Mazatl es un navegador de escritorio para Windows, escrito en Rust y basado en Microsoft Edge WebView2.

## Descargar

Mazatl **0.1.7** se distribuye desde [GitHub Releases](https://github.com/Sinhuetl26/navegador/releases/tag/v0.1.7). El instalador mantiene el nombre de archivo Navegador para conservar el canal de actualizaciones. Cada instalador incluye un archivo `.sha256` para verificarlo.

## Funciones

- Pestañas fijadas y agrupadas, búsqueda de pestañas abiertas y recuperación de pestañas cerradas.
- Vista previa, controles de audio, búsqueda en la página y atajos de navegación.
- Barra de herramientas configurable y recuperación de sesiones mediante instantáneas.
- Filosofía, símbolo y colores descritos en [Identidad visual](identidad.md).
- Pruebas locales de estabilidad y medición de recursos descritas en [Prioridad 3](prioridad-3.md).

- Pestañas que se pueden crear, cerrar y reordenar arrastrándolas.
- Resaltado de pestañas al pasar el mouse y actualizaciones de la barra agrupadas para reducir trabajo repetido.
- Sugerencias de dirección con búsquedas anteriores, resultados del motor, historial y marcadores. Las filas enriquecidas aparecen cuando hay imagen y descripción disponibles.
- Menús independientes de descargas y extensiones. Las sugerencias en línea de la ventana privada se habilitan expresamente desde su menú.
- Página local de nueva pestaña con buscador y accesos directos a sitios frecuentes.
- Búsqueda desde la barra y nuevas pestañas con Google, DuckDuckGo o motores personalizados.
- Barra de pestañas y navegación con iconos, controles de ventana y configuración integrados.
- Configuración organizada por tareas: búsqueda, inicio de sesión, apariencia, privacidad y datos, con filtro de opciones.
- Motores de búsqueda personalizados por perfil mediante plantillas HTTPS con `{searchTerms}`; se validan y se pueden quitar desde Configuración.
- Inicio configurable entre nueva pestaña y restauración de sesión, además de interruptores reales para bloqueo, autorrelleno y guardado de contraseñas WebView2.
- Historial y marcadores locales, con opción de restaurar la sesión o empezar con una pestaña nueva.
- Detección de perfiles locales de Chrome, Edge, Opera y Opera GX; importa marcadores, historial y páginas de inicio, y reconoce el buscador compatible.
- Bloqueo de anuncios y rastreadores con EasyList y EasyPrivacy.
- Suspensión de pestañas inactivas para reducir el uso de memoria.
- Acción para borrar el historial, la caché y las cookies.
- Comprobación manual de actualizaciones desde GitHub Releases con validación SHA-256.
- Gestor de extensiones locales desempaquetadas de WebView2; Edge Add-ons se abre externamente y no instala complementos desde su catálogo.
- Fondos de nueva pestaña con diez temas, imágenes y vídeos locales, y wallpapers compatibles validados.
- Tema claro corregido, colores de acento, favicons por pestaña y menú lateral para navegación, personalización y extensiones.

Puedes importar un paquete visual local desde una carpeta con `theme.json`. El archivo acepta `name`, `theme` (`claro` o `oscuro`), `accent` (`#RRGGBB`) y `wallpaper` (ruta relativa a una imagen o vídeo del paquete). No admite ni ejecuta CSS o JavaScript externos.

La migración se ejecuta al elegir un perfil detectado y mezcla marcadores e historial, además de abrir las páginas de inicio configuradas en pestañas. Las extensiones se revisan individualmente antes de instalarlas. Chrome protege credenciales con cifrado vinculado a la aplicación en Windows, y WebView2 no ofrece una API general para importar perfiles de otros navegadores; por eso no se copian bases de contraseñas, cookies ni sesiones. Para trasladar contraseñas, exporta un CSV desde el navegador de origen y usa «Contraseñas importadas». Navegador cifra su almacén con DPAPI para tu cuenta de Windows, muestra entradas solo para el origen exacto y rellena únicamente al pulsar «Usar». El CSV exportado sigue siendo texto legible y debes borrarlo después. En Configuración puedes activar el autorrelleno y el guardado de nuevas contraseñas de WebView2.

