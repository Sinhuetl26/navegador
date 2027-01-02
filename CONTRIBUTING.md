# Contribuir a Navegador

## Preparar el entorno

Instala Rust estable y WebView2 Runtime en Windows. Desde la raíz del proyecto ejecuta `cargo test` y `cargo run` para comprobar los cambios.

## Proponer cambios

1. Describe el problema o la función en un issue si el cambio necesita discusión.
2. Crea una rama para el cambio y conserva los comportamientos existentes cuando sea posible.
3. Ejecuta las pruebas y documenta qué comprobaste manualmente.
4. Abre un pull request con el alcance, las pruebas y las limitaciones conocidas.

## Estilo

Mantén las funciones pequeñas y los mensajes de interfaz claros en español. Usa la paleta y los recursos descritos en [Identidad visual](docs/identidad.md). Para cambios de experiencia de uso, incluye una captura cuando ayude a explicar el resultado.

Evita incluir perfiles de navegación, datos personales o archivos generados en los commits. Consulta [Validación y rendimiento](docs/validacion-y-rendimiento.md) para los procedimientos disponibles.
