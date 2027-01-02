(() => {
  if (window.top !== window) return;
  let consulta = '', rangos = [], actual = -1, estilo;
  function limpiar() {
    if (window.CSS?.highlights) {
      CSS.highlights.delete('nav-find');
      CSS.highlights.delete('nav-find-current');
    }
    consulta = ''; rangos = []; actual = -1;
  }
  window.__navegadorFind = (texto, direccion = 0) => {
    if (!texto) { limpiar(); informar(); return; }
    if (texto !== consulta) {
      limpiar(); consulta = texto;
      if (!document.body || !window.CSS?.highlights || !window.Highlight) { informar(); return; }
      if (!estilo?.isConnected) {
        estilo = document.createElement('style');
        estilo.textContent = '::highlight(nav-find){background:#f4c64f;color:#151515}::highlight(nav-find-current){background:#ff8536;color:#151515}';
        (document.head || document.documentElement).append(estilo);
      }
      const literal = Array.from(texto, c => '.*+?^\${}()|[]'.includes(c) || c.charCodeAt(0) === 92 ? String.fromCharCode(92) + c : c).join('');
      const patron = new RegExp(literal, 'giu');
      const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      let nodo, examinados = 0;
      while ((nodo = walker.nextNode()) && examinados++ < 50000 && rangos.length < 3000) {
        if (!nodo.parentElement || nodo.parentElement.closest('script,style,noscript,textarea,input,[contenteditable], [hidden]')) continue;
        patron.lastIndex = 0;
        let m;
        while ((m = patron.exec(nodo.data)) && rangos.length < 3000) {
          const rango = document.createRange();
          rango.setStart(nodo, m.index); rango.setEnd(nodo, m.index + m[0].length);
          if (rango.getClientRects().length) rangos.push(rango);
        }
      }
      CSS.highlights.set('nav-find', new Highlight(...rangos));
      actual = rangos.length ? 0 : -1;
    } else if (rangos.length && direccion) {
      actual = (actual + direccion + rangos.length) % rangos.length;
    }
    if (actual >= 0 && window.CSS?.highlights) {
      CSS.highlights.set('nav-find-current', new Highlight(rangos[actual]));
      const rango = rangos[actual], rect = rango.getBoundingClientRect();
      if (rect.top < 0 || rect.bottom > innerHeight || rect.left < 0 || rect.right > innerWidth)
        rango.startContainer.parentElement?.scrollIntoView({block:'center', inline:'nearest'});
    }
    informar();
  };
  function informar() {
    try { window.ipc.postMessage('find:result:' + JSON.stringify([actual + 1, rangos.length])); } catch (_) {}
  }
})();
