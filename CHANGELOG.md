# Notas de versión

## 0.1.10

- El instalador de Inno Setup utiliza Mazatl como carpeta predeterminada del menú Inicio.

## 0.1.9

- Corregida la comprobación de actualizaciones después de renombrar el repositorio a Mazatl. El navegador consulta el repositorio actual y acepta los enlaces de descarga que GitHub publica para esa ruta.

## 0.1.8

- Corregido el icono de la ventana y de la barra de tareas para que muestre el venado de Mazatl en lugar del símbolo anterior.

## 0.1.7

- La aplicación adopta el nombre Mazatl, un símbolo original de venado y la frase «Una web ligera, a tu manera».
- El ejecutable de Windows y los instaladores presentan la marca Mazatl. Se conservan las rutas, el identificador de instalación y los nombres de paquetes para mantener la actualización desde versiones anteriores.
- Nueva portada, guía de identidad y textos del repositorio con la filosofía de fluidez, control, personalización y claridad.

## 0.1.6

- Pestañas fijadas y grupos con persistencia, menú contextual ampliado y recuperación de pestañas cerradas.
- Búsqueda de pestañas abiertas con favicons y panel de tamaño adaptable.
- Vista previa de pestañas, indicador de audio y control de silencio por pestaña.
- Búsqueda de texto en la página, atajos de navegación y barra de herramientas configurable.
- Control de imagen en imagen cuando la página y WebView2 lo permiten.
- Instantánea de sesión con recuperación de la pestaña activa y respaldo de lectura de sesiones anteriores.
- Escenarios locales y herramientas para medir y resumir el consumo de recursos.

La comparación controlada con Firefox y la recuperación tras un cierre inesperado real siguen pendientes de validación. Las ventanas emergentes solicitadas por las páginas se abren actualmente como pestañas.

## 0.1.5

- Barra de marcadores bajo la navegación con favicons persistentes.
- Accesos a extensiones y descargas en la barra, con interruptores de extensión y aviso de descargas nuevas.
- Panel integrado para la comprobación manual de actualizaciones.
- Comprobación al iniciar una instalación administrada de Windows y ejecución del instalador verificado cuando hay una versión posterior.
- Sugerencias de la barra con búsquedas anteriores, resultados del motor, historial y marcadores. Las filas enriquecidas requieren una imagen y descripción disponibles.
- Selección inicial estable al escribir, navegación con flechas y cierre con Escape. Las sugerencias en línea de la ventana privada requieren activación expresa.
- Resaltado de pestañas al pasar el mouse, menos actualizaciones repetidas y suspensión de pestañas inactivas después de 20 segundos cuando corresponde.
- Agrupación de guardados de sesión e historial y diagnóstico local opcional de tiempos de pestañas.
- Menús independientes de descargas y extensiones, con estado de descargas y controles de activación de extensiones.

## 0.1.4

- Migración local desde perfiles de Chrome, Edge, Opera y Opera GX para marcadores, historial, motor compatible, páginas de inicio y extensiones revisadas.
- Importación y exportación de marcadores y copias del perfil; importación guiada de contraseñas CSV cifradas con DPAPI y relleno manual limitado al origen exacto.
- Perfiles locales separados, preferencias de inicio y bloqueo configurables, motores de búsqueda personalizados validados por perfil.
- Pantalla de configuración organizada por categorías con búsqueda, temas y paquetes visuales locales.
- Mejoras de compatibilidad de extensiones WebView2, con avisos sobre permisos y funciones de interfaz que el runtime no expone.
- Sincronización manual opcional de marcadores, historial y ajustes mediante Gist secreto de GitHub.

## 0.1.3

- Personalización de nueva pestaña con diez fondos, imágenes y vídeos locales y wallpapers compatibles con validación segura.
- Corregido el tema claro en las vistas del navegador y en la página de nueva pestaña.
- Favicons visibles en las pestañas y menú lateral para navegación y extensiones.
- Gestor local de extensiones WebView2 con revisión de permisos, validación SHA-256 y confirmación antes de instalar.
- Mejoras de privacidad y compatibilidad para la carga y reproducción de fondos.

## 0.1.2

- Nueva pestaña local tipo speed-dial con buscador y accesos directos a Google, YouTube, TikTok, Gmail, GitHub y LinkedIn.
- Búsqueda configurable entre Google y DuckDuckGo desde la pantalla de configuración.
- Barra de pestañas y navegación renovada con iconos SVG, y controles de ventana integrados en Windows.
- Los instaladores incluyen Inno Setup, WiX MSI y bundle WiX con comprobación del WebView2 Runtime.

## 0.1.1

- Se corrigió el fallo de inicio al instalar en `Program Files`: WebView2 ahora guarda su perfil en `%LOCALAPPDATA%\Navegador\WebView2`.

## 0.1.0

- Navegación por pestañas con historial, marcadores y restauración de sesión local.
- Bloqueador de anuncios y rastreadores basado en EasyList y EasyPrivacy, con filtros adicionales desde el perfil del usuario.
- Reducción del consumo de memoria al suspender pestañas inactivas.
- Aplicación para Windows basada en Microsoft Edge WebView2.
- Distribución prevista mediante instaladores Inno Setup y WiX; el instalador comprueba e instala WebView2 Runtime si hace falta.
- Actualizaciones manuales desde GitHub Releases con validación SHA-256 antes de iniciar el instalador.
