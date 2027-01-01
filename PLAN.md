# Navegador

Objetivo: navegador para Windows, rápido y ligero, en Rust con wry y tao.



## Pendiente (en orden)

- [x] Ventana que cargue una página
- [x] Barra de direcciones
- [x] Pestañas, historial, marcadores y sesión
- [x] Bloqueador de anuncios
- [x] Reordenar pestañas arrastrándolas
- [x] Optimización de RAM y velocidad: entorno WebView2 compartido, pestañas ocultas y ventana minimizada en bajo consumo/suspendidas, renderizado y guardado de sesión solo cuando cambia algo, bloqueador sin analizar URLs no web
- [x] Carga diferida de pestañas al restaurar la sesión (el WebView se crea al activar cada pestaña)
- [x] Listas base del bloqueador incluidas (EasyList y EasyPrivacy) si no hay listas propias en %APPDATA%\Navegador\filtros
- [x] Bloqueo de anuncios de YouTube en la propia página: pide a YouTube un contexto sin anuncios para evitar el aviso de interrupción, quita anuncios de las respuestas como respaldo, oculta huecos publicitarios y acelera los que se cuelen
- [x] Tienda de extensiones en una pestaña real (about:tienda): catálogo con búsqueda por nombre/descripción, filtros (Todas / Instaladas / Disponibles / Actualizaciones), barra de progreso de descarga y página de detalles por extensión (permisos, capturas, enlaces). Botón 🧩 abre la carpeta de extensiones (%APPDATA%\Navegador\extensiones), botón 🛍 abre la tienda.
- [ ] Vista para consultar y borrar historial y marcadores
- [ ] Descargas con progreso y carpeta elegible
- [ ] Modo privado que no guarde historial, sesión, cookies ni caché
- [x] Suspender las pestañas inactivas para ahorrar RAM (incluido en la optimización anterior)
- [ ] Indicador de HTTPS y avisos claros de error
- [ ] Control de permisos de cámara, micrófono y ubicación
- [ ] Icono, ajustes, modo claro u oscuro e instalador
