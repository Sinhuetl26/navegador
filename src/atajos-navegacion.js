(() => {
  addEventListener('keydown', e => {
    if (!e.isTrusted || e.metaKey) return;
    const tecla = e.key.toLowerCase();
    let accion;
    if (e.ctrlKey && !e.altKey) {
      if (tecla === 'tab') accion = e.shiftKey ? 'anterior' : 'siguiente';
      else if (!e.shiftKey && tecla === 'pageup') accion = 'anterior';
      else if (!e.shiftKey && tecla === 'pagedown') accion = 'siguiente';
      else if (!e.shiftKey && tecla >= '1' && tecla <= '9' && tecla.length === 1) accion = 'numero:' + tecla;
      else if (!e.shiftKey && tecla === 'r') accion = 'recargar';
    } else if (e.altKey && !e.ctrlKey && !e.shiftKey) {
      if (tecla === 'arrowleft') accion = 'atras';
      else if (tecla === 'arrowright') accion = 'adelante';
    }
    if (!accion) return;
    e.preventDefault();
    window.ipc.postMessage('shortcut:' + accion);
  }, true);
})();
