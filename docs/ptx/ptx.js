/* PolyTabletop shared widgets: accessibility settings, share, auto zoom state. One small classic script, loaded by every page type
   (landing, game pages, /play, redesigns); the heavy parts (dialogs, QR code, translations) are loaded only when a button is used.
   No tracking, no third-party code, no network use of its own (plain same-origin files). Edit tools/site/ptx/, never docs/ptx/. */
(function () {
  'use strict';
  var D = document, R = D.documentElement, W = window, KEY = 'ptx_v1', BASE = '';
  try { BASE = new URL('./', D.currentScript.src).href; } catch (e) { BASE = '/ptx/'; }
  var mq = function (q) { try { return W.matchMedia(q).matches; } catch (e) { return false; } };
  var store = { get: function (k) { try { return localStorage.getItem(k); } catch (e) { return null; } }, set: function (k, v) { try { localStorage.setItem(k, v); } catch (e) { /* private mode */ } }, del: function (k) { try { localStorage.removeItem(k); } catch (e) { /* private mode */ } } };
  // defaults follow the system (prefers-contrast / reduced-motion / color-scheme) until the user chooses
  var DEF = function () { return { size: 100, hc: mq('(prefers-contrast: more)'), theme: 'auto', dys: false, ls: 0, rm: mq('(prefers-reduced-motion: reduce)'), cb: 0, ptr: false, ul: false, fo: false, al: false, hap: true, auto: true, z: 1 }; };
  var saved = {}; try { saved = JSON.parse(store.get(KEY) || '{}') || {}; } catch (e) { saved = {}; }
  if (typeof saved !== 'object' || Array.isArray(saved)) saved = {};
  var P = W.PTX = { base: BASE, S: {}, str: {}, lang: 'en', stages: 0 };
  P.get = function (k) { var d = DEF(); return Object.prototype.hasOwnProperty.call(saved, k) && typeof saved[k] === typeof d[k] ? saved[k] : d[k]; };
  P.set = function (k, v, quiet) {
    if (saved[k] === v && P.get(k) === v) return;
    saved[k] = v; store.set(KEY, JSON.stringify(saved));
    if (k === 'theme') { if (v === 'auto') { R.removeAttribute('data-theme'); store.del('pt-theme'); } else { R.setAttribute('data-theme', v); store.set('pt-theme', v); } }
    apply(); relabel(); if (!quiet) { try { W.dispatchEvent(new CustomEvent('ptx', { detail: { k: k, v: v } })); } catch (e) { /* old browser */ } }
  };
  P.reset = function () { saved = {}; store.del(KEY); store.del('pt-theme'); R.removeAttribute('data-theme'); apply(); W.dispatchEvent(new CustomEvent('ptx', { detail: { k: '*', v: null } })); };
  P.reduced = function () { return P.get('rm'); };
  P.isDark = function () { var t = R.getAttribute('data-theme'); return t ? t === 'dark' : mq('(prefers-color-scheme: dark)'); };
  P.buzz = function (ms) { try { if (P.get('hap') && navigator.vibrate) navigator.vibrate(ms || 12); } catch (e) { /* unsupported */ } };
  // the header slot of the buttons keeps its size from the first paint (no layout shift when the buttons appear)
  try { var s0 = D.createElement('style'); s0.setAttribute('data-ptx', ''); s0.textContent = '[data-ptx-slot]{display:inline-block;min-width:92px;min-height:44px}'; (D.head || R).appendChild(s0); } catch (e) { /* no head yet */ }
  var cssLoaded = false;
  function css() { if (cssLoaded) return; cssLoaded = true; var l = D.createElement('link'); l.rel = 'stylesheet'; l.href = BASE + 'ptx.css'; l.setAttribute('data-ptx', ''); D.head.appendChild(l); }
  P.css = css;
  function apply() {
    var c = R.classList, on = function (n, v) { c.toggle('ptx-' + n, !!v); };
    var size = P.get('size'), th = P.get('theme');
    on('hc', P.get('hc')); on('dys', P.get('dys')); on('rm', P.get('rm')); on('ptr', P.get('ptr')); on('ul', P.get('ul')); on('fo', P.get('fo'));
    R.style.fontSize = size === 100 ? '' : size + '%';
    if (th === 'light' || th === 'dark') R.setAttribute('data-theme', th);
    var ls = P.get('ls'), cb = P.get('cb');
    if (ls) R.setAttribute('data-ptx-ls', ls); else R.removeAttribute('data-ptx-ls');
    if (cb) R.setAttribute('data-ptx-cb', cb); else R.removeAttribute('data-ptx-cb');
    R.setAttribute('data-ptx-dark', P.isDark() ? '1' : '0');
    if (P.get('hc') || P.get('dys') || P.get('rm') || P.get('ptr') || P.get('ul') || P.get('fo') || ls || size !== 100) css();
    speech();
  }
  // ---- read aloud: spoken updates of the live regions (game status, announced moves) while the setting is on
  var mo = null, lastSay = '', sayT = 0;
  P.say = function (text) {
    try { if (!W.speechSynthesis || !text) return; var u = new SpeechSynthesisUtterance(String(text)); u.lang = R.lang || 'en'; W.speechSynthesis.cancel(); W.speechSynthesis.speak(u); } catch (e) { /* no speech */ }
  };
  P.status = function () { var e = D.querySelector('#gp-status, #status, [role=status]:not(#gp-live):not(#live)'); return e ? (e.textContent || '').trim() : ''; };
  function speech() {
    if (!P.get('al')) { if (mo) { mo.disconnect(); mo = null; } return; }
    if (mo || !W.MutationObserver || !D.body) return;
    mo = new MutationObserver(function (ms) {
      for (var i = 0; i < ms.length; i++) {
        var n = ms[i].target; n = n.nodeType === 3 ? n.parentElement : n; if (!n || !n.closest || !n.closest('[aria-live],[role=status],[role=alert]') || n.closest('.ptx-dlg')) continue;
        clearTimeout(sayT); sayT = setTimeout(function (el) { var t = (el.textContent || '').trim(); if (t && t !== lastSay) { lastSay = t; P.say(t); } }.bind(null, n.closest('[aria-live],[role=status],[role=alert]')), 120); return;
      }
    });
    mo.observe(D.body, { childList: true, characterData: true, subtree: true });
  }
  // ---- strings: English built in for the three dock buttons, everything else from ptx/i18n/<lang>.json
  var EN = { a11y: 'Accessibility', share: 'Share', auto: 'Auto zoom', auto_h: 'Fits the board to the screen automatically (turns off when you zoom by hand)', upd_t: 'Update', upd_msg: 'A new version is available.', upd_btn: 'Update', upd_later: 'Later' };
  P.t = function (k, o) { var s = P.str[k] != null ? P.str[k] : EN[k] != null ? EN[k] : k; if (o) for (var n in o) s = s.split('{' + n + '}').join(o[n]); return s; };
  var loading = {};
  P.load = function (lang) {
    lang = (lang || R.lang || 'en').toLowerCase().split('-')[0];
    var get = function (l) { return loading[l] || (loading[l] = fetch(BASE + 'i18n/' + l + '.json').then(function (r) { if (!r.ok) throw 0; return r.json(); }).catch(function () { delete loading[l]; return {}; })); };
    return Promise.all([get('en'), lang === 'en' ? {} : get(lang)]).then(function (a) { P.str = Object.assign({}, a[0], a[1]); P.lang = lang; relabel(); try { W.dispatchEvent(new Event('ptxlang')); } catch (e) { /* old browser */ } return P.str; });
  };
  // ---- UI parts (dialogs, share, QR): loaded on first use
  var ui = null;
  P.ui = function () { return ui || (ui = import(BASE + 'ptx-ui.js').then(function (m) { css(); return m; }, function (e) { ui = null; throw e; })); };
  P.open = function (what, opener) { return Promise.all([P.ui(), P.load()]).then(function (a) { return a[0].open(what, opener || D.activeElement); }); };
  P.share = function (o) { return P.open('share', o && o.opener); };
  // pages describe the current game / position: PTX.provide(function () { return { title, text?, url?, pos: { g: <game id>, s: <seed>, m: <mode 0|1|2>, l: <level>, mv: [...] } } })
  var provider = null;
  P.provide = function (fn) { provider = fn; };
  P.info = function () { var o = {}; try { o = (provider && provider()) || {}; } catch (e) { o = {}; } return o; };
  // position links (SHARE_LINKS.md): the codec is ptl.js (an ES module, loaded when a link is read or made)
  var ptl = null;
  P.ptl = function () { return ptl || (ptl = import(BASE + 'ptl.js').catch(function (e) { ptl = null; throw e; })); };
  // the position the address asks for: Promise of null (none) | { error: 'bad' | 'tamper' } | { g, s, m, l, mv, lang }  (g '' = an older link: the page's own game)
  P.readPos = function (href) {
    var u = String(href == null ? location.href : href);
    if (!/[#?&](?:s|seed)=\d/.test(u)) return Promise.resolve(null);
    return P.ptl().then(function (L) {
      return L.parseFull(u).then(function (r) { var p = r.pos; return r.ok ? { g: p.g, s: p.s, m: L.modeOf(p.h), l: p.l, mv: p.mv, lang: p.lang } : { error: r.error }; });
    }).catch(function () { return { error: 'bad' }; });
  };
  // ---- Auto zoom: boards register here; the button is shared by every page type
  P.stage = function () { P.stages++; place(); };
  P.autoButton = function (cls) {
    var b = D.createElement('button'); b.type = 'button'; b.className = cls || 'ptx-btn'; b.setAttribute('data-ptx-auto', ''); b.innerHTML = ICON.auto;
    b.addEventListener('click', function () { P.set('auto', !P.get('auto')); });
    autoBtns.push(b); relabel(); return b;
  };
  var autoBtns = [], shareBtns = [];
  P.shareButton = function (cls, text) {
    var b = D.createElement('button'); b.type = 'button'; b.className = cls || 'ptx-btn'; b.setAttribute('data-ptx-share', text ? 'text' : ''); b.innerHTML = ICON.share + (text ? '<span></span>' : '');
    b.addEventListener('click', function () { P.share({ opener: b }); }); shareBtns.push(b); relabel(); return b;
  };
  // ---- dock (buttons)
  var ICON = {
    a11y: '<svg width="24" height="24" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><circle cx="12" cy="12" r="10" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="12" cy="7.2" r="1.7" fill="currentColor"/><path d="M6.5 9.6c3.6 1 7.4 1 11 0M12 10v4.2m0 0-2.6 4.6m2.6-4.6 2.6 4.6" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/></svg>',
    share: '<svg width="24" height="24" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><circle cx="18" cy="5" r="2.6" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="6" cy="12" r="2.6" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="18" cy="19" r="2.6" fill="none" stroke="currentColor" stroke-width="2"/><path d="m8.3 10.8 7.4-4.4M8.3 13.2l7.4 4.4" stroke="currentColor" stroke-width="2"/></svg>',
    auto: '<svg width="24" height="24" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12" cy="12" r="3" fill="currentColor"/></svg>'
  };
  P.icon = ICON;
  var dock = null, bShare = null, bA11y = null, bAuto = null, styled = false;
  function style() {
    if (styled) return; styled = true; var s = D.createElement('style'); s.setAttribute('data-ptx', '');
    s.textContent = '.ptx-dock{display:inline-flex;gap:4px;align-items:center;vertical-align:middle}.ptx-btn{display:inline-flex;align-items:center;justify-content:center;box-sizing:border-box;width:44px;height:44px;min-width:44px;padding:0;margin:0;border:1px solid var(--line,var(--lp-line,var(--bd,rgba(128,128,128,.45))));border-radius:12px;background:var(--surf,var(--pn,var(--panel,var(--lp-glass,#fff))));color:var(--tx,var(--fg,var(--ink,var(--lp-ink,#111))));cursor:pointer;font:inherit;line-height:1}.ptx-btn:focus-visible{outline:3px solid var(--focus,var(--lp-focus,#1b6fe0));outline-offset:2px}.ptx-btn[aria-pressed=true]{box-shadow:inset 0 0 0 2px currentColor}.ptx-float{position:fixed;z-index:60;flex-direction:column;inset-block-end:calc(max(8px,env(safe-area-inset-bottom)) + var(--ptx-lift,0px));inset-inline-start:max(6px,env(safe-area-inset-left));background:color-mix(in srgb,var(--surf,var(--bg,#fff)) 88%,transparent);padding:4px;border-radius:16px;box-shadow:0 2px 10px rgba(0,0,0,.25)}body.a .ptx-float{--ptx-lift:84px}body[data-page] .ptx-float{--ptx-lift:64px}.ptx-skip{position:absolute;inset-inline-start:8px;inset-block-start:-100px;z-index:100;padding:.7rem 1rem;background:#fff;color:#000;border:2px solid #000;border-radius:8px;text-decoration:none;font:600 1rem system-ui,sans-serif}.ptx-skip:focus{inset-block-start:8px}';
    D.head.appendChild(s);
  }
  function mk(name, fn) { var b = D.createElement('button'); b.type = 'button'; b.className = 'ptx-btn'; b.id = 'ptx-' + name; b.innerHTML = ICON[name]; b.addEventListener('click', fn); return b; }
  function build() {
    if (dock || !D.body) return;
    style();
    dock = D.createElement('div'); dock.className = 'ptx-dock'; dock.setAttribute('role', 'group');
    bShare = mk('share', function () { P.share({ opener: bShare }); });
    bA11y = mk('a11y', function () { P.open('a11y', bA11y); }); bA11y.setAttribute('aria-haspopup', 'dialog'); bShare.setAttribute('aria-haspopup', 'dialog');
    dock.append(bShare, bA11y);
    place(); relabel();
  }
  function place() {
    if (!dock) return;
    var slot = D.querySelector('[data-ptx-slot]');
    if (slot) { if (dock.parentNode !== slot) { slot.appendChild(dock); dock.classList.remove('ptx-float'); } }
    else if (!dock.parentNode) { dock.classList.add('ptx-float'); D.body.appendChild(dock); }
    // pages without a board of their own toolbar: the Auto button joins the dock (a board registered itself and no inline Auto button exists)
    var inline = D.querySelector('.gp-cam [data-ptx-auto]');
    if (P.stages && !inline && !bAuto && (!slot || slot.style.minWidth)) {   // (a header slot keeps its width: the button joins it only where the page reserved room for three)
      bAuto = P.autoButton('ptx-btn'); bAuto.id = 'ptx-auto'; dock.insertBefore(bAuto, dock.firstChild); relabel(); }
    if (inline && bAuto) { bAuto.remove(); autoBtns = autoBtns.filter(function (b) { return b !== bAuto; }); bAuto = null; }
  }
  function relabel() {
    if (bShare) { bShare.setAttribute('aria-label', P.t('share')); bShare.title = P.t('share'); }
    if (bA11y) { bA11y.setAttribute('aria-label', P.t('a11y')); bA11y.title = P.t('a11y'); }
    if (dock) dock.setAttribute('aria-label', P.t('a11y') + ' / ' + P.t('share'));
    shareBtns.forEach(function (b) { var sp = b.querySelector('span'); if (sp) { sp.textContent = ' ' + P.t('share'); sp.style.marginInlineStart = '.4rem'; } else { b.setAttribute('aria-label', P.t('share')); b.title = P.t('share'); } });
    autoBtns.forEach(function (b) { var on = P.get('auto'); b.setAttribute('aria-pressed', String(on)); b.setAttribute('aria-label', P.t('auto')); b.title = P.t('auto') + ': ' + P.t('auto_h'); b.classList.toggle('on', on); });
  }
  // ---- skip links (the page has its own "skip to content"; the board link is added)
  function skips() {
    var board = D.querySelector('#gp-host, #cv, .gp-board, #lp-canvas, canvas');
    if (!board || D.querySelector('.ptx-skip')) return;
    if (!board.id) board.id = 'ptx-board';
    var a = D.createElement('a'); a.className = 'ptx-skip'; a.href = '#' + board.id; a.textContent = P.t('sk_board'); a.setAttribute('data-i18n-ptx', 'sk_board');
    a.addEventListener('click', function (e) { e.preventDefault(); var t = D.querySelector('#gp-cv, #gp-cv3, #cv, #cv3') || board; if (t.offsetParent === null) t = D.querySelector('.gp canvas, canvas') || t; t.setAttribute('tabindex', t.getAttribute('tabindex') || '0'); try { t.focus(); t.scrollIntoView({ block: 'center' }); } catch (x) { /* ignore */ } });
    D.body.insertBefore(a, D.body.firstChild);
  }
  function skipLabel() { var a = D.querySelector('.ptx-skip'); if (a) a.textContent = P.t('sk_board'); }
  // ---- keys: ? = shortcuts, R = read the status aloud (outside text fields)
  D.addEventListener('keydown', function (e) {
    if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey || /^(INPUT|SELECT|TEXTAREA)$/.test((e.target || {}).tagName || '') || (e.target && e.target.isContentEditable)) return;
    if (e.key === '?') { e.preventDefault(); P.open('keys', D.activeElement); }
    else if ((e.key === 'r' || e.key === 'R') && !(e.target && e.target.closest && e.target.closest('.ptx-dlg'))) { var s = P.status(); if (s) { e.preventDefault(); P.say(s); } }
  });
  // ---- new version of the site: the worker of a new deploy waits (sw.js has no skipWaiting); this bar offers "Update" and the page reloads
  // only after that click. Checked when the page opens and when the tab returns. "Later" hides it in this tab until a still newer version.
  (function () {
    var s = navigator.serviceWorker;
    if (!s || !/^https?:$/.test(location.protocol)) return;
    var had = !!s.controller, asked = false, done = false, busy = false, bar = null, reg = null, KEY_LATER = 'pt-upd-later';
    function snoozed(v) { try { if (v === undefined) return !!sessionStorage.getItem(KEY_LATER); if (v) sessionStorage.setItem(KEY_LATER, '1'); else sessionStorage.removeItem(KEY_LATER); } catch (e) { /* private mode */ } return false; }
    function go() { if (!done) { done = true; location.reload(); } }
    function later() { snoozed(true); if (bar) { bar.remove(); bar = null; } }
    function update() {
      var w = reg && reg.waiting; asked = true;
      if (!w) { go(); return; }
      w.addEventListener('statechange', function () { if (w.state === 'activated') go(); });
      w.postMessage({ type: 'SKIP_WAITING' });
    }
    function words() {
      if (!bar) return;
      bar.lang = P.str.upd_msg ? P.lang : 'en'; bar.setAttribute('aria-label', P.t('upd_t'));
      bar.children[1].textContent = P.t('upd_btn'); bar.children[2].textContent = P.t('upd_later');
      if (bar.firstChild.textContent) bar.firstChild.textContent = P.t('upd_msg');
    }
    function make() {
      busy = false;
      if (bar || done) return;
      bar = D.createElement('div'); bar.id = 'fff-upd-bar'; bar.setAttribute('role', 'region');
      bar.style.cssText = 'position:fixed;left:8px;right:8px;bottom:8px;margin:0 auto;max-width:28em;z-index:2147483647;display:flex;flex-wrap:wrap;gap:8px;align-items:center;justify-content:center;padding:10px 12px;background:#111;color:#fff;border:2px solid #fff;border-radius:8px;font:16px/1.4 system-ui,sans-serif;text-align:start';
      var msg = D.createElement('span'); msg.setAttribute('role', 'status'); bar.appendChild(msg);
      [update, later].forEach(function (fn) {
        var b = D.createElement('button'); b.type = 'button'; b.addEventListener('click', fn); bar.appendChild(b);
        b.style.cssText = 'font:inherit;min-height:44px;min-width:44px;margin:0;padding:6px 14px;background:#fff;color:#000;border:2px solid #fff;border-radius:6px;cursor:pointer';
      });
      bar.addEventListener('keydown', function (e) { e.stopPropagation(); if (e.key === 'Escape') later(); });   // board shortcuts must not take Enter / Space
      D.body.appendChild(bar); words();
      setTimeout(function () { msg.textContent = P.t('upd_msg'); }, 50);   // filled after insertion, so screen readers announce it
    }
    function show() {
      if (bar || done || busy) return;
      if (!D.body) { D.addEventListener('DOMContentLoaded', show, { once: true }); return; }
      var m = null; try { m = D.querySelector('dialog:modal'); } catch (e) { /* old browser */ }
      if (m) { m.addEventListener('close', function () { setTimeout(show, 0); }, { once: true }); return; }
      busy = true; P.load().then(make, make);
    }
    function watch(w) {
      if (!w || !reg.active) return;
      function c() { if (w.state === 'installed') { snoozed(false); show(); } }
      w.addEventListener('statechange', c); c();
    }
    W.addEventListener('ptxlang', words);
    s.addEventListener('controllerchange', function () { if (asked) go(); else if (had) show(); had = true; });
    D.addEventListener('visibilitychange', function () { if (!D.hidden && reg) reg.update().catch(function () { /* offline */ }); });
    s.ready.then(function (r) {
      reg = r;
      r.addEventListener('updatefound', function () { watch(r.installing); });
      if (r.waiting && r.active) { if (!snoozed()) show(); } else watch(r.installing);
    }).catch(function () { /* no worker */ });
  })();
  // ---- start
  function sysChange() { R.setAttribute('data-ptx-dark', P.isDark() ? '1' : '0'); if (!Object.prototype.hasOwnProperty.call(saved, 'rm') || !Object.prototype.hasOwnProperty.call(saved, 'hc')) apply(); }
  try { ['(prefers-color-scheme: dark)', '(prefers-reduced-motion: reduce)', '(prefers-contrast: more)'].forEach(function (q) { var m = W.matchMedia(q); (m.addEventListener ? m.addEventListener('change', sysChange) : m.addListener && m.addListener(sysChange)); }); } catch (e) { /* old browser */ }
  apply();
  W.addEventListener('ptx', function (e) { if (e.detail && (e.detail.k === 'auto' || e.detail.k === '*')) relabel(); });
  function ready() {
    build(); skips(); apply();
    new MutationObserver(function () { var l = (R.lang || 'en').toLowerCase().split('-')[0]; R.setAttribute('data-ptx-dark', P.isDark() ? '1' : '0'); if (l !== P.lang) { P.lang = l; if (l === 'en' && !Object.keys(P.str).length) { relabel(); skipLabel(); } else P.load(l).then(function () { skipLabel(); }); } }).observe(R, { attributes: true, attributeFilter: ['lang', 'data-theme'] });
    var l0 = (R.lang || 'en').toLowerCase().split('-')[0];
    if (l0 !== 'en') (W.requestIdleCallback || setTimeout)(function () { P.load(l0).then(skipLabel); });
    // late boards (the player builds its toolbar after the page): re-place the dock
    var q = 0, po = new MutationObserver(function () { if (!q) q = setTimeout(function () { q = 0; place(); }, 250); });
    po.observe(D.body, { childList: true, subtree: true }); setTimeout(function () { po.disconnect(); }, 30000);
  }
  if (D.readyState === 'loading') D.addEventListener('DOMContentLoaded', ready); else ready();
})();
