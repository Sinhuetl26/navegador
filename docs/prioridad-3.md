# Prioridad 3 · Estabilidad y rendimiento

- [x] Guardar una instantánea completa de las pestañas y la pestaña activa mediante reemplazo del archivo. Recuperar los archivos anteriores si falta una instantánea válida.
- [ ] Validar cierre inesperado y restauración en una instalación de prueba.
- [ ] Comprobar descargas y ventanas emergentes con páginas locales de prueba.
- [ ] Comprobar reproducción simultánea y suspensión de pestañas con video real.
- [ ] Comparar RAM, CPU y latencia con Firefox en escenarios repetidos.
- [ ] Validar visualmente los controles de las prioridades 1 y 2.
- [ ] Verificar el funcionamiento y la persistencia de extensiones con aplicaciones de prueba.

La restauración recupera direcciones y preferencias de pestañas. Los formularios y el estado interno de las páginas dependen del sitio y pueden perderse. El modo privado no guarda la instantánea.

## Escenarios locales

Ejecuta `tests/servidor-navegacion.ps1` y abre `http://127.0.0.1:18765/escenarios`. El panel reúne dos páginas de sesión, una ventana emergente, una descarga de 1 MiB y dos videos locales. Abre las páginas, fija y agrupa pestañas, reinicia y comprueba la pestaña activa. Inicia ambos videos y cambia de pestaña para observar la reproducción.

`tests/probar-escenarios-locales.ps1` inicia un servidor temporal, comprueba las respuestas y el tamaño de la descarga, y lo cierra. Esta prueba verifica los recursos de prueba. La ventana emergente, la reproducción y la restauración dentro del navegador requieren comprobación visual.

## Comparación reproducible

En Windows, usa perfiles de prueba separados y las mismas páginas, resolución y estado de reproducción. Cierra otras instancias de cada navegador. Espera 15 segundos después de cargar y registra cinco corridas de 60 segundos por escenario. Repite con una pestaña, diez pestañas, diez pestañas tras un minuto de inactividad y dos videos reproduciéndose.

Para cada corrida, ejecuta `scripts/medir-recursos.ps1` con el PID raíz y una etiqueta que identifique navegador y escenario. Conserva cada CSV por separado. Después ejecuta `scripts/resumir-mediciones.ps1 -Archivos <rutas>` para obtener las medianas y el percentil 95 de memoria privada por corrida. La primera muestra de CPU se omite porque carece de intervalo previo.

El árbol de procesos puede excluir procesos WebView2 compartidos o iniciados fuera del árbol. La memoria residente puede contar páginas compartidas varias veces. Comprueba el alcance en el Administrador de tareas antes de interpretar los resultados. La comparación con Firefox sigue pendiente hasta completar las corridas equivalentes y medir por separado la latencia de cambio y reactivación.
