# Prioridad 1 · Experiencia de pestañas

Cada función se verifica y se guarda en un commit independiente.

- [x] Pestañas fijadas, compactas y persistentes.
- [x] Grupos de pestañas con nombre, color y opción de contraer.
- [x] Menú contextual de pestañas con apertura, duplicación, recarga, cierre múltiple y acciones de grupos.
- [x] Indicador de reproducción y control de silencio por pestaña, con preferencia persistente.
- [x] Búsqueda de pestañas abiertas por título y dirección, con teclado y acceso Ctrl+Mayús+A.
- [x] Previsualizaciones al mantener el puntero sobre una pestaña, con capturas de WebView2 en memoria y límite de caché de 16 MiB. Las pestañas sin captura disponible no muestran imagen.
- [x] Recuperación de hasta 50 pestañas cerradas con dirección, título, icono, posición, fijación, grupo y silencio. El contenido se vuelve a cargar y los formularios sin guardar no se recuperan.
- [x] Búsqueda dentro de la página con Ctrl+F, resaltado, contador y navegación anterior/siguiente. Busca texto del documento principal, hasta 3,000 coincidencias y 50,000 nodos de texto. No incluye documentos de iframes ni texto de campos editables.
