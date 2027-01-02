# Prioridad 2 · Personalización y controles

Esta lista parte de los pendientes de experiencia de uso de [validación y rendimiento](validacion-y-rendimiento.md).

- [x] Personalizar el orden y la visibilidad de los botones de la barra. Configuración permanece visible y las preferencias se guardan por perfil.
- [x] Atajos de navegación. Ctrl+Tab y Ctrl+Mayús+Tab recorren pestañas, Ctrl+RePág y Ctrl+AvPág también cambian de pestaña, Ctrl+1 a Ctrl+8 seleccionan por posición, Ctrl+9 selecciona la última, Ctrl+R recarga y Alt+Izquierda o Alt+Derecha navegan por el historial. La entrega de algunas combinaciones depende de WebView2 y Windows.
- [x] Integrar Picture-in-Picture mediante la API de video del documento. Alt+P solicita o cierra la ventana flotante en la página enfocada. Se informa cuando el motor o la página no lo permiten.

Picture-in-Picture requiere que el runtime exponga la API, que exista un video compatible y que la página permita la operación. El atajo actúa en el documento o marco enfocado. Algunos videos protegidos y sitios pueden impedirlo. La reproducción flotante real requiere validación visual en Windows con cada sitio.

Cada cambio se guarda en un commit independiente y se comprueba con las pruebas locales.
