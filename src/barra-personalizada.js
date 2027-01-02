function aplicarBarraPersonalizada(orden) {
  const nav = document.getElementById('nav');
  const botones = {
    favoritos: document.getElementById('star'),
    ajustes: nav.querySelector('[data-m="configuracion"]'),
    descargas: document.getElementById('downloads-nav'),
    extensiones: nav.querySelector('[data-m="ext:panel"]')
  };
  for (const [id, boton] of Object.entries(botones)) {
    if (!boton) continue;
    boton.hidden = !orden.includes(id);
    boton.style.display = boton.hidden ? 'none' : '';
  }
  for (const id of orden) if (botones[id]) nav.append(botones[id]);
}
