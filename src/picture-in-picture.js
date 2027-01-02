(() => {
  function aviso(texto) {
    if (!document.body) return;
    const el = document.createElement('div');
    el.setAttribute('role', 'status');
    el.textContent = texto;
    el.style.cssText = 'position:fixed;bottom:24px;left:50%;transform:translateX(-50%);z-index:2147483647;background:#202735;color:#edf3ff;padding:10px 16px;border-radius:10px;font:14px Segoe UI,sans-serif;box-shadow:0 4px 18px #0005;pointer-events:none';
    document.body.append(el);
    setTimeout(() => el.remove(), 3500);
  }
  addEventListener('keydown', e => {
    if (!e.isTrusted || !e.altKey || e.ctrlKey || e.shiftKey || e.key.toLowerCase() !== 'p') return;
    e.preventDefault();
    if (!document.pictureInPictureEnabled) { aviso('Picture-in-Picture no está disponible en esta página.'); return; }
    if (document.pictureInPictureElement) {
      document.exitPictureInPicture().catch(() => aviso('No se pudo cerrar la ventana flotante.'));
      return;
    }
    const videos = [...document.querySelectorAll('video')].filter(v => {
      const r = v.getBoundingClientRect();
      return !v.disablePictureInPicture && v.readyState >= 2 && r.width > 0 && r.height > 0;
    });
    videos.sort((a,b) => Number(a.paused) - Number(b.paused) ||
      b.clientWidth * b.clientHeight - a.clientWidth * a.clientHeight);
    if (!videos.length) { aviso('No hay un video compatible en este documento.'); return; }
    videos[0].requestPictureInPicture().catch(() => aviso('La página o el motor no permitió abrir la ventana flotante.'));
  }, true);
})();
