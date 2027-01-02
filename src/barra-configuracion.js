(() => {
  const nombres = {favoritos:'Marcadores', ajustes:'Configuración', descargas:'Descargas', extensiones:'Extensiones'};
  const inicial = __TOOLBAR_JSON__;
  const orden = [...inicial, ...Object.keys(nombres).filter(id => !inicial.includes(id))];
  const visibles = new Set(inicial);
  const lista = document.getElementById('toolbar-options');
  function dibujar() {
    lista.replaceChildren();
    orden.forEach((id, i) => {
      const fila = document.createElement('div');
      fila.style.cssText = 'display:flex;align-items:center;gap:6px;margin:5px 0';
      const etiqueta = document.createElement('label');
      etiqueta.style.cssText = 'display:flex;align-items:center;gap:8px;flex:1';
      const check = document.createElement('input');
      check.type = 'checkbox'; check.checked = visibles.has(id); check.disabled = id === 'ajustes';
      check.onchange = () => check.checked ? visibles.add(id) : visibles.delete(id);
      etiqueta.append(check, document.createTextNode(nombres[id]));
      fila.append(etiqueta);
      for (const [delta, texto] of [[-1,'↑'], [1,'↓']]) {
        const boton = document.createElement('button');
        boton.className = 'quick-link'; boton.textContent = texto;
        boton.disabled = i + delta < 0 || i + delta >= orden.length;
        boton.setAttribute('aria-label', (delta < 0 ? 'Subir ' : 'Bajar ') + nombres[id]);
        boton.onclick = () => { [orden[i], orden[i+delta]] = [orden[i+delta], orden[i]]; dibujar(); };
        fila.append(boton);
      }
      lista.append(fila);
    });
  }
  document.getElementById('toolbar-save').onclick = () =>
    window.ipc.postMessage('toolbar:save:' + JSON.stringify(orden.filter(id => visibles.has(id))));
  dibujar();
})();
