// Bloqueo de anuncios de YouTube dentro de la propia pagina (sin IPC con la app).
// 1) Pide a YouTube un contexto de reproduccion sin anuncios (params "eAFgAQ" y, si el servidor
//    lo rechaza, "8AUB") para que no asigne los anuncios que luego habria que quitar: quitarlos
//    despues provoca la espera de SABR y el aviso "El video se interrumpe?".
// 2) Quita los anuncios de las respuestas del reproductor como respaldo.
// 3) Oculta los huecos publicitarios y acelera cualquier anuncio que aun asi se cuele.
(() => {
  const host = location.hostname;
  if (!/(^|\.)youtube\.com$/.test(host) && !/(^|\.)youtube-nocookie\.com$/.test(host)) return;
  if (window.__navegadorYoutube) return;
  try {
    Object.defineProperty(window, '__navegadorYoutube', { value: true });
  } catch (_) {
    return;
  }

  const nParse = JSON.parse;
  const nStringify = JSON.stringify;
  const nSetTimeout = window.setTimeout.bind(window);
  const nClearTimeout = window.clearTimeout.bind(window);
  const nRaf = typeof window.requestAnimationFrame === 'function'
    ? window.requestAnimationFrame.bind(window)
    : (fn) => nSetTimeout(fn, 50);

  // Claves de la primera version del script (pudieron quedar en "none" por error al suspenderse
  // la pestana). Se limpian para empezar de nuevo con el primer lever.
  try {
    const viejas = [];
    for (let i = 0; i < sessionStorage.length; i++) {
      const k = sessionStorage.key(i);
      if (k && k.indexOf('navegadorYtLever:') === 0) viejas.push(k);
    }
    for (const k of viejas) sessionStorage.removeItem(k);
    sessionStorage.removeItem('navegadorYtLeverIds');
  } catch (_) {}

  // --- Estado por video y levers ---
  const LEVERS = ['eAFgAQ', '8AUB', 'none'];
  const OWN = new Set(['eAFgAQ', '8AUB']);
  const CLAVE = 'navegadorYtLever2:';      // sessionStorage, por video: indice en LEVERS
  const FALLOS = 'navegadorYtFallo2:';     // sessionStorage, por lever: fallos seguidos
  const IDS = 'navegadorYtLever2Ids';      // sessionStorage: videos con CLAVE, del mas viejo al mas nuevo
  const LIMITE_FALLOS = 3;
  const MAX_IDS = 30;
  const STALL_MS = 6000;
  const CHECK_MS = [1500, 3000, 5000, 6500, 9000];
  const LOOP_N = 4;                        // peticiones seguidas del mismo arranque = lever rechazado
  const NET_GRACE = 8000;
  const NET_WAITS = 40;
  const DIRECT_WAIT = 30000;
  const MOTIVO_INTERRUPCION = /interrupt|interrump|불편/i;

  let store = null;
  try { store = window.sessionStorage; } catch (_) {}
  const sGet = (k) => { try { return store ? store.getItem(k) : null; } catch (_) { return null; } };
  const sSet = (k, v) => { try { if (store) store.setItem(k, String(v)); } catch (_) {} };
  const sDel = (k) => { try { if (store) store.removeItem(k); } catch (_) {} };

  const idsGuardados = () => {
    try {
      const a = nParse(sGet(IDS) || '[]');
      return Array.isArray(a) ? a.filter(x => typeof x === 'string') : [];
    } catch (_) { return []; }
  };
  const guardarLever = (vid, idx) => {
    const ids = idsGuardados().filter(x => x !== vid);
    ids.push(vid);
    while (ids.length > MAX_IDS) sDel(CLAVE + ids.shift());
    sSet(IDS, nStringify(ids));
    sSet(CLAVE + vid, idx);
  };
  const borrarLever = (vid) => {
    if (sGet(CLAVE + vid) === null) return;
    sDel(CLAVE + vid);
    sSet(IDS, nStringify(idsGuardados().filter(x => x !== vid)));
  };
  const fallos = (lever) => parseInt(sGet(FALLOS + lever), 10) || 0;
  const indiceInicial = () => {
    let i = 0;
    while (i < LEVERS.length - 1 && fallos(LEVERS[i]) >= LIMITE_FALLOS) i++;
    return i;
  };

  const vids = new Map();
  const pararChecks = (s) => {
    for (const t of s.timers) nClearTimeout(t);
    s.timers = [];
    s.pending = 0;
  };
  const estadoVid = (vid) => {
    let s = vids.get(vid);
    if (s) {
      vids.delete(vid);
      // Se pidio antes (precarga) pero nunca sono: no volver a probar un lever ya descartado.
      if (!s.ok) s.idx = Math.max(s.idx, indiceInicial());
    } else {
      const guardado = parseInt(sGet(CLAVE + vid), 10) || 0;
      s = {
        idx: Math.min(Math.max(guardado, indiceInicial(), 0), LEVERS.length - 1),
        lever: '', at: 0, n: 0, req: 0, timers: [], pending: 0, netWaits: 0, netSeen: false,
        ok: false, hid: false, t0: null, oldSnack: '', levered: false, last: 0,
      };
    }
    vids.set(vid, s);
    while (vids.size > MAX_IDS) {
      const primero = vids.keys().next().value;
      pararChecks(vids.get(primero));
      vids.delete(primero);
      borrarLever(primero);
    }
    return s;
  };

  const esPremium = () => {
    try {
      const c = window.ytcfg;
      const conectado = c ? (typeof c.get === 'function' ? c.get('LOGGED_IN') : (c.data_ && c.data_.LOGGED_IN)) : undefined;
      if (conectado === false) return false;
    } catch (_) {}
    try {
      const logo = window.ytInitialData && window.ytInitialData.topbar &&
        window.ytInitialData.topbar.desktopTopbarRenderer &&
        window.ytInitialData.topbar.desktopTopbarRenderer.logo;
      if (logo && nStringify(logo).includes('YOUTUBE_PREMIUM_LOGO')) return true;
    } catch (_) {}
    try {
      const el = document.querySelector('ytd-topbar-logo-renderer');
      if (el && /premium/i.test((el.getAttribute('title') || '') + ' ' + (el.textContent || ''))) return true;
    } catch (_) {}
    return false;
  };

  const esShort = (ctxs) => {
    for (const c of ctxs) {
      const u = c.contentPlaybackContext && c.contentPlaybackContext.currentUrl;
      if (typeof u === 'string' && u) return /^(https?:\/\/[^/]+)?\/shorts\//.test(u);
    }
    return location.pathname.startsWith('/shorts/');
  };

  // --- Limpieza de anuncios en respuestas y datos iniciales ---
  const CLAVES = new Set(['adPlacements', 'adSlots', 'playerAds', 'adSlotRenderer']);
  const RE_CLAVES = /"(?:adPlacements|adSlots|playerAds|adSlotRenderer|adClientParams)"/;

  function esEntradaDeAnuncio(v) {
    if (!v || typeof v !== 'object' || Array.isArray(v)) return false;
    if (Object.prototype.hasOwnProperty.call(v, 'adSlotRenderer')) return true;
    const c = v.command;
    const r = c && c.reelWatchEndpoint;
    return !!(r && r.adClientParams && r.adClientParams.isAd);
  }

  function limpiar(v, profundidad, vistos) {
    if (!v || typeof v !== 'object' || profundidad > 40 || vistos.has(v)) return v;
    vistos.add(v);
    if (Array.isArray(v)) {
      for (let i = v.length - 1; i >= 0; i--) {
        if (esEntradaDeAnuncio(v[i])) v.splice(i, 1);
        else limpiar(v[i], profundidad + 1, vistos);
      }
      return v;
    }
    for (const k of CLAVES) {
      if (Object.prototype.hasOwnProperty.call(v, k)) {
        try { delete v[k]; } catch (_) {}
      }
    }
    for (const k in v) {
      try { limpiar(v[k], profundidad + 1, vistos); } catch (_) {}
    }
    return v;
  }

  function limpiarObjeto(v) {
    return v && typeof v === 'object' ? limpiar(v, 0, new WeakSet()) : v;
  }

  // El contexto sin anuncios es el de las vistas previas silenciadas: quita muteOnStart solo en
  // los videos a los que se les cambio la peticion, para que el video suene normal.
  function quitarMuteoRec(v, profundidad, vistos) {
    if (!v || typeof v !== 'object' || profundidad > 40 || vistos.has(v)) return;
    vistos.add(v);
    if (Array.isArray(v)) {
      for (const x of v) quitarMuteoRec(x, profundidad + 1, vistos);
      return;
    }
    try {
      const ac = v.playerConfig && v.playerConfig.audioConfig;
      const id = v.videoDetails && v.videoDetails.videoId;
      if (id && ac && ac.muteOnStart === true) {
        const s = vids.get(id);
        if (s && s.levered) delete ac.muteOnStart;
      }
    } catch (_) {}
    for (const k in v) {
      try { quitarMuteoRec(v[k], profundidad + 1, vistos); } catch (_) {}
    }
  }

  function quitarMuteo(v) {
    if (vids.size && v && typeof v === 'object') quitarMuteoRec(v, 0, new WeakSet());
    return v;
  }

  function limpiarTexto(texto) {
    if (typeof texto !== 'string') return texto;
    const conClaves = RE_CLAVES.test(texto);
    const conMuteo = vids.size > 0 && texto.includes('"muteOnStart"');
    if (!conClaves && !conMuteo) return texto;
    try {
      const m = /^\)\]\}'\s*/.exec(texto);
      const pre = m ? m[0] : '';
      const o = nParse.call(JSON, texto.slice(pre.length));
      if (!o || typeof o !== 'object') return texto;
      if (conClaves) limpiar(o, 0, new WeakSet());
      if (conMuteo) quitarMuteo(o);
      return pre + nStringify(o);
    } catch (_) {
      return texto;
    }
  }

  JSON.parse = function (texto, reviver) {
    const r = nParse.call(this, texto, reviver);
    if (typeof texto === 'string' && r && typeof r === 'object') {
      if (RE_CLAVES.test(texto)) limpiar(r, 0, new WeakSet());
      if (vids.size && texto.includes('"muteOnStart"')) quitarMuteo(r);
    }
    return r;
  };

  const esUrlPlayer = (u) => typeof u === 'string' && /\/youtubei\/v1\/(player|get_watch)\b/.test(u);

  if (typeof Response === 'function') {
    const json = Response.prototype.json;
    Response.prototype.json = function () {
      const url = this && typeof this.url === 'string' ? this.url : '';
      return json.apply(this, arguments).then(v => {
        if (!v || typeof v !== 'object') return v;
        limpiarObjeto(v);
        if (vids.size && esUrlPlayer(url)) quitarMuteo(v);
        return v;
      });
    };
    const texto = Response.prototype.text;
    Response.prototype.text = function () {
      return texto.apply(this, arguments).then(limpiarTexto);
    };
  }

  if (typeof XMLHttpRequest === 'function') {
    const proto = XMLHttpRequest.prototype;
    const dTexto = Object.getOwnPropertyDescriptor(proto, 'responseText');
    const dResp = Object.getOwnPropertyDescriptor(proto, 'response');
    const cache = new WeakMap();
    function textoXhr(xhr) {
      const raw = dTexto.get.call(xhr);
      if (xhr.readyState !== 4) return raw;
      const c = cache.get(xhr);
      if (c && c.raw === raw) return c.salida;
      const salida = limpiarTexto(raw);
      cache.set(xhr, { raw, salida });
      return salida;
    }
    try {
      if (dTexto && dTexto.configurable) {
        Object.defineProperty(proto, 'responseText', {
          configurable: true,
          enumerable: dTexto.enumerable,
          get() { return textoXhr(this); },
        });
      }
      if (dResp && dResp.configurable) {
        Object.defineProperty(proto, 'response', {
          configurable: true,
          enumerable: dResp.enumerable,
          get() {
            const raw = dResp.get.call(this);
            if (this.readyState !== 4) return raw;
            if (this.responseType === 'json') {
              if (!raw || typeof raw !== 'object') return raw;
              limpiarObjeto(raw);
              if (vids.size && esUrlPlayer(this.responseURL || '')) quitarMuteo(raw);
              return raw;
            }
            if (this.responseType === '' || this.responseType === 'text') return textoXhr(this);
            return raw;
          },
        });
      }
    } catch (_) {}
  }

  // --- Seguimiento de red y peticiones de video (para no confundir una pestana suspendida o una
  // conexion lenta con un lever que YouTube rechazo) ---
  const mediaOpen = new Map();
  try {
    new window.PerformanceObserver((list) => {
      if (!mediaOpen.size) return;
      for (const en of list.getEntries()) mediaOpen.delete(en.name);
    }).observe({ type: 'resource' });
  } catch (_) {}

  let lastNetErr = 0;
  const netDown = (since) => {
    try {
      if (window.navigator && window.navigator.onLine === false) return 'sin conexion';
    } catch (_) {}
    if (lastNetErr && lastNetErr >= (since || 0) && Date.now() - lastNetErr < NET_GRACE) {
      return 'error de red hace ' + (Date.now() - lastNetErr) + ' ms';
    }
    return '';
  };

  const trackMedia = (input, p) => {
    try {
      const u = typeof input === 'string' ? input : (input && input.url);
      if (typeof u !== 'string') return;
      const media = u.indexOf('/videoplayback') !== -1;
      if (!media && !esUrlPlayer(u)) return;
      let url = '';
      if (media) {
        url = new URL(u, location.href).href;
        mediaOpen.set(url, Date.now());
        if (mediaOpen.size > 40) mediaOpen.delete(mediaOpen.keys().next().value);
      }
      if (p && typeof p.then === 'function') {
        p.then(null, (err) => {
          if (url) mediaOpen.delete(url);
          if (!(err && err.name === 'AbortError')) lastNetErr = Date.now();
        });
      }
    } catch (_) {}
  };
  const mediaOpenMs = (since) => {
    let oldest = 0;
    const now = Date.now();
    for (const [u, t0] of mediaOpen) {
      if (now - t0 > 20000) mediaOpen.delete(u);
      else if (t0 >= (since || 0) && now - t0 > oldest) oldest = now - t0;
    }
    return oldest;
  };

  // --- Modificacion de peticiones: pedir el contexto sin anuncios ---
  const editar = (body) => {
    const client = body && body.context && body.context.client;
    if (!client || client.clientName !== 'WEB') return false;
    const pr = body.playerRequest && typeof body.playerRequest === 'object' ? body.playerRequest : null;
    const vid = body.videoId || (pr && pr.videoId);
    if (!vid || typeof vid !== 'string') return false;
    if (esPremium()) return false;
    const ctxs = [body.playbackContext, pr && pr.playbackContext].filter(o => o && typeof o === 'object');
    const holders = [body, pr].concat(ctxs).filter(Boolean);
    // Peticiones de vistas previas u otros parametros: se dejan tal cual.
    if (holders.some(o => typeof o.params === 'string' && o.params && !OWN.has(o.params))) return false;
    if (esShort(ctxs)) return false;

    const s = estadoVid(vid);
    let lever = LEVERS[s.idx];
    const now = Date.now();
    const repetida = now - (s.last || 0) < 50;
    if (!repetida) s.last = now;
    // Si el servidor rechaza el lever, el reproductor repite la peticion en bucle.
    if (lever !== 'none' && !s.ok && s.lever === lever && now - s.at < 5000 &&
        !repetida && !netDown(s.req) && !estaReproduciendo(vid) && ++s.n >= LOOP_N) {
      fallarLever(vid, s, 'rechazado (' + (s.n + 1) + ' peticiones para un arranque)');
      lever = LEVERS[s.idx];
    }

    let quitado = false;
    for (const o of holders) {
      if (typeof o.params === 'string' && OWN.has(o.params)) {
        delete o.params;
        quitado = true;
      }
    }
    if (lever === 'none') {
      s.lever = 'none';
      s.levered = false;
      pararChecks(s);
      return quitado;
    }

    const valor = lever;
    body.params = valor;
    if (pr) pr.params = valor;
    for (const pbc of ctxs) pbc.params = valor;
    try { delete client.configInfo.appInstallData; } catch (_) {}

    s.levered = true;
    if (s.lever !== lever || (!s.timers.length && now - s.at > 10000)) {
      s.lever = lever;
      s.at = now;
      s.req = now;
      s.n = 0;
      s.ok = false;
      s.hid = false;
      s.netWaits = 0;
      s.netSeen = false;
      s.oldSnack = snackTexto();
      programarChecks(vid, s);
    }
    return true;
  };

  const transformar = (texto) => {
    if (typeof texto !== 'string' || texto.length < 40 || texto.charCodeAt(0) !== 123 ||
        texto.indexOf('"contentPlaybackContext"') === -1) return texto;
    let body;
    try {
      body = nParse(texto);
    } catch (_) {
      return texto;
    }
    try {
      return editar(body) ? nStringify(body) : texto;
    } catch (_) {
      return texto;
    }
  };

  const arreglarInit = (init) => {
    if (!init || typeof init !== 'object' || typeof init.body !== 'string') return init;
    const n = transformar(init.body);
    return n === init.body ? init : Object.assign({}, init, { body: n });
  };

  const TE = window.TextEncoder && window.TextEncoder.prototype;
  if (TE && TE.encode) {
    TE.encode = new Proxy(TE.encode, {
      apply(target, thisArg, args) {
        if (args.length && typeof args[0] === 'string') {
          const n = transformar(args[0]);
          if (n !== args[0]) args = [n].concat(Array.prototype.slice.call(args, 1));
        }
        return Reflect.apply(target, thisArg, args);
      },
    });
  }

  const XHR = window.XMLHttpRequest && window.XMLHttpRequest.prototype;
  if (XHR && XHR.send) {
    XHR.send = new Proxy(XHR.send, {
      apply(target, thisArg, args) {
        if (args.length && typeof args[0] === 'string') {
          const n = transformar(args[0]);
          if (n !== args[0]) args = [n];
        }
        return Reflect.apply(target, thisArg, args);
      },
    });
  }

  if (typeof window.Request === 'function') {
    window.Request = new Proxy(window.Request, {
      construct(target, args, newTarget) {
        if (args.length > 1) args = [args[0], arreglarInit(args[1])].concat(Array.prototype.slice.call(args, 2));
        return Reflect.construct(target, args, newTarget);
      },
    });
  }

  if (typeof window.fetch === 'function') {
    window.fetch = new Proxy(window.fetch, {
      apply(target, thisArg, args) {
        let nuevos = args;
        if (args.length > 1) nuevos = [args[0], arreglarInit(args[1])].concat(Array.prototype.slice.call(args, 2));
        const p = Reflect.apply(target, thisArg, nuevos);
        trackMedia(args[0], p);
        return p;
      },
    });
  }

  // --- Datos incrustados en el HTML inicial ---
  let directo = null;
  const intentarDirecto = () => {
    const d = directo;
    if (!d) return;
    const parar = () => { directo = null; };
    const now = Date.now();
    d.waited += Math.min(Math.max(now - d.seen, 0), 1000);
    d.seen = now;
    const otraVez = () => { if (d.waited > DIRECT_WAIT) parar(); else siguienteCuadro(); };
    if (location.pathname !== '/watch' || new URLSearchParams(location.search).get('v') !== d.vid) { parar(); return; }
    if (vids.has(d.vid)) { parar(); return; }
    const p = document.getElementById('movie_player');
    const vd = p && typeof p.loadVideoById === 'function' && typeof p.getVideoData === 'function' ? p.getVideoData() : null;
    if (!vd || vd.video_id !== d.vid) { otraVez(); return; }
    if (esPremium()) { parar(); return; }
    const guardado = parseInt(sGet(CLAVE + d.vid), 10) || 0;
    if (LEVERS[Math.min(Math.max(guardado, indiceInicial()), LEVERS.length - 1)] === 'none') { parar(); return; }
    let state = null, t = 0;
    try { state = p.getPlayerState(); } catch (_) {}
    try { t = p.getCurrentTime() || 0; } catch (_) {}
    if (state === 1 || t > d.start + 0.2 || mediaInfo(p, t, 0).buf > 0.05) { parar(); return; }
    parar();
    try {
      if (d.start > 0) p.loadVideoById(d.vid, d.start);
      else p.loadVideoById(d.vid);
    } catch (_) {}
  };
  const siguienteCuadro = () => nRaf(() => {
    try { intentarDirecto(); } catch (_) { directo = null; }
  });
  const verInicial = (r) => {
    if (!r || typeof r !== 'object' || location.pathname !== '/watch') return;
    const lleno = x => Array.isArray(x) ? x.length > 0 : !!x;
    if (!lleno(r.adSlots) && !lleno(r.playerAds)) return;
    const vid = r.videoDetails && r.videoDetails.videoId;
    if (!vid) return;
    const sc = r.playerConfig && r.playerConfig.playbackStartConfig;
    directo = { vid, start: (sc && +sc.startSeconds) || 0, seen: Date.now(), waited: 0 };
    siguienteCuadro();
  };

  for (const nombre of ['ytInitialPlayerResponse', 'ytInitialData', 'ytInitialReelWatchSequenceResponse']) {
    let valor;
    try {
      Object.defineProperty(window, nombre, {
        configurable: true,
        enumerable: true,
        get() { return valor; },
        set(v) {
          if (nombre === 'ytInitialPlayerResponse') {
            try { verInicial(v); } catch (_) {}
          }
          valor = limpiarObjeto(v);
          if (vids.size) quitarMuteo(valor);
        },
      });
    } catch (_) {}
  }

  // --- Comprobacion de que el lever funciona y respaldo ---
  const SKIP = new Set([
    'OK', 'LOGIN_REQUIRED', 'CONTENT_CHECK_REQUIRED', 'AGE_CHECK_REQUIRED',
    'AGE_VERIFICATION_REQUIRED', 'LIVE_STREAM_OFFLINE',
  ]);

  function estaReproduciendo(vid) {
    try {
      const p = document.getElementById('movie_player');
      return p && p.getVideoData().video_id === vid && p.getPlayerState() === 1 && p.getCurrentTime() > 0.2;
    } catch (_) {
      return false;
    }
  }

  function snackTexto() {
    try {
      let c = document.querySelector('.ytSnackbarContainerOpened');
      if (!c) c = document.querySelector('ytd-snackbar');
      if (!c) return '';
      const t = String(c.innerText || c.textContent || '').replace(/\s+/g, ' ').trim();
      return t ? t.slice(0, 200) : '';
    } catch (_) {
      return '';
    }
  }

  function mediaInfo(player, t, since) {
    let v = null, buf = 0, frac = 0;
    try { v = (player.querySelector && player.querySelector('video')) || document.querySelector('#movie_player video'); } catch (_) {}
    try {
      const b = v && v.buffered;
      if (b && b.length) buf = Math.max(0, b.end(b.length - 1) - t);
    } catch (_) {}
    try { frac = typeof player.getVideoLoadedFraction === 'function' ? (+player.getVideoLoadedFraction() || 0) : 0; } catch (_) {}
    const open = mediaOpenMs(since);
    const data = buf > 0.05 || frac > 0;
    return { v, buf, frac, open, data, none: !data && open < 1000 };
  }

  function fallarLever(vid, s, motivo) {
    const fallido = LEVERS[s.idx];
    s.idx = Math.min(s.idx + 1, LEVERS.length - 1);
    guardarLever(vid, s.idx);
    sSet(FALLOS + fallido, fallos(fallido) + 1);
    s.lever = '';
    pararChecks(s);
  }

  function siguienteLever(player, vid, s, motivo) {
    if (s.idx >= LEVERS.length - 1) return;
    fallarLever(vid, s, motivo);
    let t = 0;
    try { t = Math.floor(player.getCurrentTime()) || 0; } catch (_) {}
    try { player.loadVideoById(vid, t); } catch (_) {}
  }

  const addCheck = (vid, s, ms) => {
    s.pending += 1;
    s.timers.push(nSetTimeout(() => {
      s.pending -= 1;
      try { comprobar(vid); } catch (_) {}
      if (s.pending <= 0) {
        s.pending = 0;
        s.timers = [];
      }
    }, ms));
  };
  function mas(vid, s) {
    if (s.pending > 0 || s.netWaits >= NET_WAITS) return;
    if (!s.netSeen && !netDown(s.req)) return;
    s.netWaits += 1;
    addCheck(vid, s, 3000);
  }
  const programarChecks = (vid, s) => {
    pararChecks(s);
    s.t0 = null;
    for (const ms of CHECK_MS) addCheck(vid, s, ms);
  };
  const recheck = (vid, s) => {
    s.at = Date.now();
    s.oldSnack = snackTexto();
    s.n = 0;
    s.netWaits = 0;
    s.netSeen = false;
    s.hid = false;
    programarChecks(vid, s);
  };

  function comprobar(want) {
    const s = vids.get(want);
    if (!s || !s.lever || s.lever === 'none') return;
    const player = document.getElementById('movie_player');
    if (!player || typeof player.getPlayerResponse !== 'function') return;
    const vd = typeof player.getVideoData === 'function' ? player.getVideoData() : null;
    const vid = (vd && vd.video_id) || new URLSearchParams(location.search).get('v');
    if (vid !== want) return;
    let state = null, t = 0;
    try { state = player.getPlayerState(); } catch (_) {}
    try { t = player.getCurrentTime() || 0; } catch (_) {}

    const m = mediaInfo(player, t, s.req);
    const first = s.t0 === null;
    if (!m.data && (first || state !== 1)) s.t0 = t;
    else if (first) s.t0 = 0;

    if (state === 1 && t > 0.2 && (m.data || t > s.t0 + 0.2)) {
      sSet(FALLOS + s.lever, 0);
      s.ok = true;
      pararChecks(s);
      return;
    }

    const net = netDown(s.req);
    if (net) {
      s.netSeen = true;
      s.at = Date.now();
      s.oldSnack = snackTexto();
      mas(want, s);
      return;
    }

    const resp = player.getPlayerResponse();
    const status = resp && resp.playabilityStatus && resp.playabilityStatus.status;
    const errored = (status && !SKIP.has(status)) || (vd && vd.errorCode != null && !SKIP.has(status));
    if (errored) {
      siguienteLever(player, want, s, 'error ' + (status || (vd && vd.errorCode)));
      return;
    }

    let ad = false;
    try { ad = !!(player.classList && player.classList.contains('ad-showing')); } catch (_) {}
    const visible = document.visibilityState === undefined || document.visibilityState === 'visible';
    if (!visible && !s.hid) s.hid = true;
    if (visible && s.hid) { recheck(want, s); return; }
    if (!visible) return;

    const starting = state === 3 || (state === -1 && !!m.v && !m.v.paused);
    if (!starting || t >= s.t0 + 0.5 || ad) { mas(want, s); return; }

    const sn = snackTexto();
    if (!sn) s.oldSnack = '';
    if (sn && sn !== s.oldSnack) {
      if (MOTIVO_INTERRUPCION.test(sn)) {
        siguienteLever(player, want, s, 'no sirvio (aviso de interrupcion)');
        return;
      }
      if (m.none) {
        siguienteLever(player, want, s, 'no sirvio (aviso y sin datos de video)');
        return;
      }
      s.oldSnack = sn;
    }

    const waited = Date.now() - s.at;
    if (waited < STALL_MS) { mas(want, s); return; }
    if (m.none) siguienteLever(player, want, s, 'no sirvio (sin datos tras ' + waited + ' ms)');
    else mas(want, s);
  }

  function pestanaVisible() {
    try {
      const p = document.getElementById('movie_player');
      let v = null;
      try { v = p && typeof p.getVideoData === 'function' ? p.getVideoData().video_id : null; } catch (_) {}
      const s = v ? vids.get(v) : null;
      if (!s || !s.lever || s.lever === 'none' || s.ok || !s.hid) return;
      recheck(v, s);
    } catch (_) {}
  }
  try {
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'visible') pestanaVisible();
    });
  } catch (_) {}
  try {
    window.addEventListener('online', () => {
      lastNetErr = 0;
      const p = document.getElementById('movie_player');
      let v = null;
      try { v = p && typeof p.getVideoData === 'function' ? p.getVideoData().video_id : null; } catch (_) {}
      const s = v ? vids.get(v) : null;
      if (!s || !s.lever || s.lever === 'none' || s.ok) return;
      recheck(v, s);
    });
  } catch (_) {}

  // --- Ocultar huecos publicitarios ---
  const CSS = `
#masthead-ad, ytd-ad-slot-renderer, ytd-in-feed-ad-layout-renderer, ytd-banner-promo-renderer,
ytd-statement-banner-renderer, ytd-promoted-sparkles-web-renderer, ytd-promoted-video-renderer,
ytd-compact-promoted-video-renderer, ytd-display-ad-renderer, ytd-action-companion-ad-renderer,
ytd-companion-slot-renderer, ytd-player-legacy-desktop-watch-ads-renderer, ytd-search-pyv-renderer,
ytd-video-masthead-ad-v3-renderer, ytd-primetime-promo-renderer, ytd-merch-shelf-renderer,
ytd-engagement-panel-section-list-renderer[target-id="engagement-panel-ads"],
ytd-rich-item-renderer:has(> #content > ytd-ad-slot-renderer),
ytm-promoted-sparkles-web-renderer, ytm-promoted-video-renderer, ytm-companion-ad-renderer, ad-slot-renderer,
.ytp-ad-overlay-slot, .ytp-ad-overlay-container, .ytp-ad-image-overlay, .ytp-ad-text-overlay,
.ytp-suggested-action > .ytp-suggested-action-badge,
ytd-enforcement-message-view-model, tp-yt-paper-dialog:has(> ytd-enforcement-message-view-model) {
  display: none !important;
}`;
  const ponerEstilo = () => {
    try {
      if (document.getElementById('navegador-yt-ads')) return;
      const s = document.createElement('style');
      s.id = 'navegador-yt-ads';
      s.textContent = CSS;
      (document.head || document.documentElement).appendChild(s);
    } catch (_) {}
  };
  ponerEstilo();
  document.addEventListener('DOMContentLoaded', ponerEstilo, { once: true });

  // uBlock acorta la espera de 17 s que YouTube hace cuando no encuentra el anuncio.
  const setTimeoutOriginal = window.setTimeout;
  if (typeof setTimeoutOriginal === 'function' && typeof Proxy === 'function') {
    window.setTimeout = new Proxy(setTimeoutOriginal, {
      apply(f, self, args) {
        if (args.length >= 2 && args[1] === 17000 && typeof args[0] === 'function') {
          try {
            if (Function.prototype.toString.call(args[0]).includes('[native code]')) args[1] = 17;
          } catch (_) {}
        }
        return Reflect.apply(f, self, args);
      },
    });
  }

  // Respaldo: si aun asi empieza un anuncio, se silencia y se acelera hasta que termine.
  let respaldo = null;
  window.setInterval(() => {
    try {
      const p = document.querySelector('.html5-video-player');
      const v = p && p.querySelector('video');
      if (!p || !v) return;
      if (p.classList.contains('ad-showing') || p.classList.contains('ad-interrupting')) {
        if (!respaldo) respaldo = { silencio: v.muted, velocidad: v.playbackRate };
        v.muted = true;
        try { if (v.playbackRate !== 16) v.playbackRate = 16; } catch (_) {}
        const saltar = p.querySelector('.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-ad-skip-button-container button');
        if (saltar) saltar.click();
      } else if (respaldo) {
        v.muted = respaldo.silencio;
        if (v.playbackRate === 16) {
          try { v.playbackRate = respaldo.velocidad || 1; } catch (_) {}
        }
        respaldo = null;
      }
    } catch (_) {}
  }, 250);
})();
