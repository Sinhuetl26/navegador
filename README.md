<div align="center">
  <img src="assets/brand/mazatl-portada.svg" alt="Mazatl, navegador de escritorio para Windows" width="900">
  <p>
    <a href="https://github.com/Sinhuetl26/navegador/releases/latest"><strong>Descargar para Windows</strong></a>
    · <a href="docs/guia-funciones.md">Guía de funciones</a>
    · <a href="docs/prioridad-3.md">Estado del proyecto</a>
    · <a href="LICENSE">Licencia</a>
  </p>
  <p>
    <a href="https://github.com/Sinhuetl26/navegador/actions/workflows/ci.yml"><img src="https://github.com/Sinhuetl26/navegador/actions/workflows/ci.yml/badge.svg" alt="Pruebas de Windows"></a>
    <a href="https://github.com/Sinhuetl26/navegador/releases/latest"><img src="https://img.shields.io/github/v/release/Sinhuetl26/navegador?label=Release" alt="Última versión"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-GPL--3.0--or--later-83b7ff" alt="GPL 3.0 o posterior"></a>
  </p>
</div>

**Mazatl** es un navegador de escritorio para Windows desarrollado en Rust sobre Microsoft Edge WebView2. Su nombre se inspira en *mazatl*, palabra náhuatl para venado. El símbolo representa la agilidad y la atención con que queremos diseñar la navegación.

## Filosofía

**Una web ligera, a tu manera.** Mazatl busca que cada interacción se sienta rápida, clara y personal.

- **Fluidez** — cuidar la respuesta de las pestañas y medir el consumo de recursos.
- **Control** — ofrecer herramientas visibles para organizar la navegación y los datos del perfil.
- **Personalización** — adaptar la barra, los colores y la página de nueva pestaña a cada persona.
- **Claridad** — comunicar las capacidades y los límites de WebView2 con transparencia.

## Descargar

La versión **0.1.7** presenta la marca Mazatl. Los instaladores conservan sus nombres de paquete para que la actualización desde Navegador 0.1.6 continúe usando el canal existente. Descarga desde [GitHub Releases](https://github.com/Sinhuetl26/navegador/releases/latest).

| Paquete | Uso |
| --- | --- |
| `Navegador-Setup-0.1.7.exe` | Instalación recomendada con Inno Setup |
| `Navegador-WiX-Setup-0.1.7.exe` | Instalador alternativo con WiX |
| `Navegador-0.1.7.msi` | Paquete MSI para instalación directa |

Los archivos `.sha256` se publican junto a los instaladores. WebView2 Runtime es necesario para ejecutar la aplicación.

## Qué puedes hacer

- Organizar pestañas con grupos, fijación, vistas previas y búsqueda por título o dirección.
- Buscar desde la barra con sugerencias, historial y marcadores.
- Recuperar pestañas cerradas y restaurar sesiones.
- Personalizar la barra, los colores y la página de nueva pestaña.
- Gestionar descargas y extensiones locales compatibles con WebView2.
- Usar atajos, buscar texto en una página y controlar el audio por pestaña.

La compatibilidad de extensiones y de imagen en imagen depende de WebView2 y de cada sitio. Consulta la [guía de funciones](docs/guia-funciones.md) para conocer los controles y las limitaciones.

## Compilar desde el código

Se necesita Windows, Rust estable con Cargo y WebView2 Runtime. Desde la raíz del proyecto

```powershell
cargo test
cargo run
```

Para generar la compilación optimizada

```powershell
cargo build --release
```

La integración continua ejecuta las pruebas y compila en Windows. La publicación de instaladores se realiza mediante el [flujo de release](.github/workflows/release.yml).

## Documentación

| Documento | Contenido |
| --- | --- |
| [Guía de funciones](docs/guia-funciones.md) | Uso, personalización y límites actuales |
| [Identidad visual](docs/identidad.md) | Símbolo de Mazatl, colores y recursos del proyecto |
| [Validación y rendimiento](docs/validacion-y-rendimiento.md) | Procedimientos de prueba y medición |
| [Prioridad 1](docs/prioridad-1.md) · [2](docs/prioridad-2.md) · [3](docs/prioridad-3.md) | Avances y validaciones pendientes |
| [Privacidad](docs/PRIVACIDAD.md) | Datos locales y conexiones de la aplicación |
| [Cambios](CHANGELOG.md) | Notas de cada versión |

## Contribuir

Consulta [CONTRIBUTING.md](CONTRIBUTING.md) para preparar cambios y reportar problemas. Las propuestas y los errores se pueden registrar en [Issues](https://github.com/Sinhuetl26/navegador/issues).

## Licencia

Distribuido bajo [GPL-3.0-or-later](LICENSE).
