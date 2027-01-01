# Notas de versión

## 0.1.1

- Se corrigió el fallo de inicio al instalar en `Program Files`: WebView2 ahora guarda su perfil en `%LOCALAPPDATA%\Navegador\WebView2`.

## 0.1.0

- Navegación por pestañas con historial, marcadores y restauración de sesión local.
- Bloqueador de anuncios y rastreadores basado en EasyList y EasyPrivacy, con filtros adicionales desde el perfil del usuario.
- Reducción del consumo de memoria al suspender pestañas inactivas.
- Aplicación para Windows basada en Microsoft Edge WebView2.
- Distribución prevista mediante instaladores Inno Setup y WiX; el instalador comprueba e instala WebView2 Runtime si hace falta.
- Actualizaciones manuales desde GitHub Releases con validación SHA-256 antes de iniciar el instalador.
