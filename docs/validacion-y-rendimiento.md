# Validación y rendimiento

## Barra de direcciones

El primer resultado usa la consulta escrita y el buscador configurado. Las búsquedas anteriores se reconocen a partir de las direcciones de búsqueda visitadas. El archivo `visitas-sugerencias.json` conserva la cantidad de visitas, la última fecha y los iconos disponibles. La puntuación reduce el peso de las visitas antiguas. Los datos anteriores a esta función no tienen un contador histórico y se ordenan con la información disponible.

Las entidades se consultan en la [API de Wikipedia en español](https://www.mediawiki.org/wiki/API:Main_page) y las descripciones de [Wikidata](https://www.wikidata.org/wiki/Wikidata:Data_access). La fila aparece cuando el título coincide y hay miniatura y descripción. Las sugerencias del buscador proceden de Google o DuckDuckGo. Los motores personalizados conservan las sugerencias locales.

La opción Nueva ventana privada abre un perfil temporal independiente. No registra visitas ni guarda la sesión de navegación de Navegador. Las sugerencias en línea permanecen desactivadas hasta que se habilitan expresamente en el menú de esa ventana. La navegación y las búsquedas que el usuario confirma siguen conectándose a los sitios elegidos. Al cerrar se intenta eliminar la carpeta temporal. Si Windows mantiene archivos abiertos, puede quedar una carpeta `Navegador-privado-*` en la carpeta temporal del usuario.

## Cookies, identificadores y actualizaciones

La prueba local creó una cookie HTTP con `HttpOnly` y confirmó que WebView2 la envió al servidor en la siguiente navegación. Cada perfil usa su propia carpeta WebView2. Queda pendiente verificar aislamiento entre perfiles y borrado tras reiniciar.

La columna `handles` de la medición suma los identificadores de recursos abiertos por los procesos accesibles del árbol. Para investigar posibles fugas, repite ciclos de abrir y cerrar pestañas y comprueba si el conteo se estabiliza.

La instalación en la ruta predeterminada de Program Files comprueba GitHub Releases al arrancar. Si hay una versión posterior, descarga el instalador y su SHA-256, verifica el archivo y solicita a Windows iniciar la instalación. Windows puede mostrar UAC. Si la consulta falla, el navegador continúa abriendo. Las compilaciones portables y de desarrollo conservan la comprobación manual.

El instalador Inno debe incluir la acción de apertura al finalizar. Hace falta publicar una release con `Navegador-Setup-<versión>.exe` y su archivo `.sha256` para probar el ciclo completo. El SHA-256 verifica integridad frente al archivo publicado. Todavía no se exige una firma Authenticode del editor.

## Medición en Windows

Desde PowerShell, ejecuta `scripts/medir-recursos.ps1` con el PID del proceso principal del navegador. El script incluye sus descendientes y guarda muestras CSV.

```powershell
.\scripts\medir-recursos.ps1 -ProcesoRaiz 1234 -Etiqueta Navegador -DuracionSegundos 60 -IntervaloSegundos 2
.\scripts\medir-recursos.ps1 -ProcesoRaiz 5678 -Etiqueta Firefox -DuracionSegundos 60 -IntervaloSegundos 2
```

Sustituye los PID por los de cada ejecución. Usa perfiles de prueba separados, la misma versión de Windows, la misma página y el mismo número de pestañas. Cierra otras instancias de cada navegador antes de medir. Espera 15 segundos tras cargar las páginas y registra al menos cinco repeticiones por escenario. Prueba una pestaña, diez pestañas y diez pestañas tras 60 segundos de inactividad. Registra por separado el tiempo hasta que la página sea interactiva y el tiempo de reactivación.

`privada_MiB` suma los bytes privados de los procesos. `residente_MiB` suma conjuntos de trabajo y puede contar páginas compartidas más de una vez. `cpu_sistema_pct` normaliza el tiempo de CPU por los procesadores lógicos. La primera muestra no tiene intervalo previo de CPU. Verifica en el Administrador de tareas que los procesos WebView2 pertenecen al árbol medido. Los procesos compartidos o iniciados fuera del árbol pueden quedar excluidos. No compares estas cifras directamente con la columna de memoria de otra herramienta.

## Pruebas locales

Ejecuta `cargo test --locked` y `cargo build --release --locked` en Windows con WebView2 Runtime y el compilador C requerido por las dependencias. Para probar descargas y favicons, inicia `tests/servidor-navegacion.ps1` y abre `http://127.0.0.1:18765/`. La página ofrece un icono local y una descarga de 1 MiB. Detén el servidor con Ctrl+C.

## Estado de las funciones

La barra conserva el favicon PNG que entrega WebView2. Las pestañas restauradas sin una imagen previamente guardada muestran el icono genérico hasta que se cargan. Las descargas muestran progreso cuando el servidor comunica el tamaño total. Su lista se mantiene durante la ejecución actual.

Los permisos se guardan en el perfil WebView2 por origen. La interfaz permite administrar cámara, micrófono, ubicación y notificaciones. La recuperación automática recrea vistas tras fallos del proceso principal o del renderizador y limita los reintentos repetidos. Los fallos inducidos del runtime requieren pruebas adicionales.

WebView2 permite instalar extensiones desempaquetadas mediante su API de perfil. La compatibilidad depende de las APIs disponibles en el runtime y de la extensión. La instalación correcta no garantiza que todas sus funciones funcionen. Consulta [la referencia de Microsoft](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2profile7) y [las instrucciones de uBlock Origin](https://github.com/gorhill/uBlock/blob/master/dist/README.md).

## Validación manual en Windows

Con WebView2 159.0.4402.78 se instalaron uBlock Origin 1.78.2 y Bitwarden 2026.11.3 en un perfil de prueba. WebView2 informó ambas extensiones como habilitadas. Para Bitwarden se usó una copia de prueba sin archivos `.map`. Se conserva el límite de importación de 256 MiB y 10 000 archivos. No se verificó el bloqueo efectivo de uBlock ni el inicio de sesión o autorrelleno de Bitwarden. La ventana de WebView2 no presenta los botones, insignias ni ventanas emergentes de las extensiones.

Se comprobó visualmente el favicon en pestañas abiertas y una descarga local de 1 MiB completada. También se verificó la edición de un permiso de cámara para un origen local. Quedan pendientes las pruebas de recuperación ante un fallo inducido y el ciclo completo de cierre y restauración de sesión.

Las pestañas ocultas esperan 20 segundos antes de solicitar suspensión. Se aplaza la solicitud si la página está cargando, reproduce audio, hay una descarga activa o el runtime no permite consultar el audio. WebView2 puede rechazar la suspensión. Falta validar este comportamiento con videollamadas, reproducción en segundo plano y mediciones prolongadas.

## Medición local de pestañas

Para habilitar las mediciones en una sesión normal de PowerShell, establece `$env:NAVEGADOR_MEDIR_PESTANAS = '1'` antes de iniciar Navegador. Al terminar, elimina la variable con `Remove-Item Env:NAVEGADOR_MEDIR_PESTANAS`. El navegador escribe `rendimiento-pestanas.csv` en la carpeta del perfil activo. Cada línea contiene la operación, la duración en microsegundos y la cantidad de pestañas. `crear_vista` mide la creación del controlador y la solicitud inicial de navegación. `respuesta_nativa` mide el tiempo desde que el bucle recibe la acción hasta que termina de colocar las vistas. Ninguna medida incluye el primer fotograma visible ni la carga completa de la página. No se registran direcciones y la medición permanece desactivada en modo privado.

Para comparar versiones, abre el mismo conjunto de páginas, alterna entre pestañas al menos 30 veces y compara mediana y percentil 95 por operación. Mide también el conjunto de procesos de WebView2 y Navegador con el mismo contenido y tiempo de espera. El historial y la sesión agrupan escrituras en ventanas de 400 ms y se guardan al cerrar normalmente. Un cierre forzado dentro de esa ventana puede perder los cambios más recientes.

Las pestañas en segundo plano se mantienen fuera del área visible mientras reproducen medios. La aplicación observa eventos de reproducción y consulta el audio del documento antes de solicitar suspensión. La página local `tests/media-local.html`, disponible en el servidor de pruebas mediante `/media`, permite ensayar dos reproducciones. La reproducción simultánea en dos pestañas reales de YouTube sigue pendiente de validación.

Descargas y Extensiones abren menús independientes desde sus iconos de la barra. El menú de descargas muestra el estado de la sesión y permite localizar archivos completados. El menú de extensiones muestra los interruptores del perfil y ofrece acceso a la administración completa.

## Trabajo pendiente

- Validar persistencia de favicons tras cerrar y reabrir el navegador, incluyendo sitios con iconos dinámicos.
- Probar bloqueo real y funciones de gestores de contraseñas con cuentas de prueba, además de desactivar, quitar y restaurar extensiones tras reiniciar.
- Verificar recuperación, permisos y ventanas emergentes con pruebas de integración y casos de fallo.
- Evaluar controles configurables de la barra, atajos completos y Picture-in-Picture.
- Ejecutar las comparaciones repetidas con Firefox y medir latencia de reactivación antes de afirmar una mejora de consumo.
- Validar instalador y actualización de esta revisión en una instalación aislada antes de publicar.
