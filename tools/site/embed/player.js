// The inline player of a game page: the real wasm engine in 2D (canvas) and 3D (orbit / zoom), AI opponent, undo, hint, hot-seat cover for
// hidden-information games. Taken from redesign A (tools/site/redesign_A/player.js) and made standalone: no app shell, no inspector.
// Hidden information: the engine itself hides the other seat's cards (Match.set_viewer, HOTSEAT_SAFE games only); in hot-seat the board is
// covered between turns; the AI is the engine's own and only sees its own seat; hint replays the game for the mover's seat only.
import { el, LS, toast, announce } from './dom.js';
import { icon } from './icons.js';
import * as E from './engine.js';
import { t, applyI18n } from './lang.js';
import { hitAt, pixelRatio } from '../../play/scene.js';
import { createStage, hitNear, touchTol, prefersReducedMotion } from '../../play/scene_fx.js';
import { createStage3 } from '../../play/scene3d.js';

const pref = (k, d) => { const v = LS.get(k); return v === '1' ? true : v === '0' ? false : d; };
const clamp = (x, a, b) => Math.max(a, Math.min(b, x));

export class Player {
  /** env: { dark(): boolean, onRules(): void } */
  constructor(env) {
    this.env = env; this.G = null; this.id = null; this.S = null; this.hov = -1; this.busy = false; this.token = 0; this.aiTimer = 0;
    this.z = 1; this.az = 1; this.side = false; this.baseH = 0; this.grab = LS.get('ptt_grab') === '1'; this.ptr = new Map();
    this.mode = +(LS.get('ptt_a_mode') || 0); this.level = +(LS.get('ptt_a_lvl') || 1);
    this.anim = pref('ptt_anim', !prefersReducedMotion()); this.hc = pref('ptt_hc', matchMedia('(prefers-contrast: more)').matches);
    this.v3 = LS.get('ptt_3d') === '1'; this.revealed = true; this.hidden = new Map(); this.hist = [];
    this.build();
  }
  fb(name, key, fn, id, cls = '') { return el('button', { type: 'button', class: 'gp-fb' + (cls ? ' ' + cls : ''), id, 'data-ia': key, onclick: fn }, icon(name)); }
  build() {
    this.cv = el('canvas', { id: 'gp-cv', role: 'application', tabindex: '0', 'aria-describedby': 'gp-kh' });
    this.cv3 = el('canvas', { id: 'gp-cv3', role: 'application', tabindex: '0', 'aria-describedby': 'gp-kh3' });
    this.c2 = el('div', { class: 'gp-c2' }, this.cv);
    this.c3 = el('div', { class: 'gp-c3', hidden: true }, this.cv3);
    this.kh = el('p', { id: 'gp-kh', class: 'gp-sr' }); this.kh3 = el('p', { id: 'gp-kh3', class: 'gp-sr' });
    this.cover = el('div', { class: 'gp-cover', hidden: true }, el('p', { class: 'gp-cp' }), el('button', { type: 'button', class: 'gp-pill pri', 'data-i': 'show', onclick: () => this.reveal() }));
    this.bzin = this.fb('plus', 'zin', () => this.zoomBy(1.25), 'gp-bzin', 'gp-cb'); this.bzout = this.fb('minus', 'zout', () => this.zoomBy(0.8), 'gp-bzout', 'gp-cb');
    this.brst = this.fb('reset', 'r3', () => this.autoNow(), 'gp-brst', 'gp-cb');
    this.bauto = window.PTX && window.PTX.autoButton ? window.PTX.autoButton('gp-fb gp-cb') : null; if (this.bauto) this.bauto.id = 'gp-bauto';
    this.btop = this.fb('top', 't3', () => this.stage3.top(), 'gp-btop', 'gp-cb');
    this.bgrab = this.fb('hand', 'grab3', () => this.setGrab(!this.grab), 'gp-bgrab', 'gp-cb'); this.bgrab.setAttribute('aria-pressed', String(this.grab));
    this.bfs = this.fb('fs', 'fs', () => this.toggleFs(), 'gp-bfs', 'gp-cb'); this.bfs.setAttribute('aria-pressed', 'false');   // always offered: without the Fullscreen API (iPhone Safari) it is a fixed overlay (pseudo fullscreen)
    this.btop.hidden = this.bgrab.hidden = true;
    this.cam = el('div', { class: 'gp-cam', role: 'toolbar' }, ...(this.bauto ? [this.bauto] : []), this.bzin, this.bzout, this.brst, this.btop, this.bgrab, this.bfs);
    this.board = el('div', { class: 'gp-board' }, this.c2, this.c3, this.cover, this.cam, this.kh, this.kh3);
    this.status = el('div', { id: 'gp-status', class: 'gp-status', role: 'status' });
    this.choose = el('div', { class: 'gp-choose', hidden: true });
    this.endBox = el('div', { class: 'gp-end', hidden: true }); if (window.PTX && window.PTX.shareButton) this.endBox.append(window.PTX.shareButton('gp-pill', true));
    this.b3 = this.fb('square', 'd3', () => this.setView(!this.v3), 'gp-b3');
    this.bundo = this.fb('undo', 'undo', () => this.undo(), 'gp-bundo'); this.bhint = this.fb('hint', 'hint', () => this.hint(), 'gp-bhint');
    this.bnew = this.fb('reset', 'restart', () => this.restart(), 'gp-bnew');
    this.brules = this.fb('rules', 'rules', () => { if (this.isFs()) this.exitFs(); this.env.onRules(); }, 'gp-brules');   // the rules live outside the player: leave fullscreen first
    this.bset = this.fb('gear', 'settings', () => this.toggleSettings(), 'gp-bset');
    this.bar = el('div', { class: 'gp-bar', role: 'toolbar' }, this.b3, this.bundo, this.bhint, this.bnew, this.brules, this.bset);
    const sel = (id, n, f) => el('select', { id, autocomplete: 'off', onchange: f }, ...Array.from({ length: n }, (_, i) => el('option', { value: String(i) })));
    this.selMode = sel('gp-mode', 3, () => { this.mode = +this.selMode.value; LS.set('ptt_a_mode', this.mode); this.restart(); });
    this.selLevel = sel('gp-level', 4, () => { this.level = +this.selLevel.value; LS.set('ptt_a_lvl', this.level); this.restart(); });
    const chk = (id, key, on, f) => el('label', { class: 'gp-chk' }, el('input', { type: 'checkbox', id, checked: on, onchange: f }), el('span', { 'data-i': key }));
    this.settings = el('div', { class: 'gp-set', id: 'gp-set', role: 'group', hidden: true },
      el('label', null, el('span', { 'data-i': 'mode' }), this.selMode), el('label', null, el('span', { 'data-i': 'level' }), this.selLevel),
      chk('gp-anim', 'anim', this.anim, (e) => { this.anim = e.target.checked; LS.set('ptt_anim', this.anim ? '1' : '0'); }),
      chk('gp-hc', 'hc', this.hc, (e) => { this.hc = e.target.checked; LS.set('ptt_hc', this.hc ? '1' : '0'); this.root.classList.toggle('hc', this.hc); this.repaint(); }));
    this.settings.append(el('button', { type: 'button', class: 'gp-pill gp-sclose', 'data-i': 'close', onclick: () => { this.toggleSettings(false); this.bset.focus(); } }));
    this.selMode.value = String(this.mode); this.selLevel.value = String(this.level);
    // legal moves as buttons + a text field (the way to play text-only games and to play without a pointer)
    this.movesBox = el('div', { class: 'gp-mvl' });
    this.mvInput = el('input', { type: 'text', id: 'gp-mv', list: 'gp-mvd', autocomplete: 'off', autocapitalize: 'off', spellcheck: 'false', 'data-ip': 'ph', 'data-ia': 'ph', onkeydown: (e) => { if (e.key === 'Enter') this.submit(); } });
    this.dl = el('datalist', { id: 'gp-mvd' });
    this.mvGo = el('button', { type: 'button', class: 'gp-pill pri', 'data-i': 'go', onclick: () => this.submit() });
    this.lastEl = el('p', { class: 'gp-last' });
    this.mv = el('details', { class: 'gp-mv' }, el('summary', { 'data-i': 'moves' }), this.movesBox, el('div', { class: 'gp-mvin' }, this.mvInput, this.dl, this.mvGo), this.lastEl);
    this.toastHost = el('div', { id: 'gp-toast', class: 'gp-toast' }); this.live = el('div', { id: 'gp-live', class: 'gp-sr', 'aria-live': 'polite' });
    this.root = el('div', { class: 'gp', 'data-view': '2d' }, this.board, this.status, this.endBox, this.choose, this.bar, this.settings, this.mv, this.toastHost, this.live);
    this.root.classList.toggle('hc', this.hc);

    this.stage2 = createStage(this.cv, { getAnim: () => this.anim && !prefersReducedMotion(), getHc: () => this.hc, onActivate: (i) => this.activate(i), onFocus: (i, h) => announce(h.l || h.t || '') });
    this.stage3 = createStage3(this.cv3, { getMatch: () => this.G, getDark: () => this.env.dark(), getAnim: () => this.anim && !prefersReducedMotion(), canClick: () => !!this.G && !this.busy && this.revealed,
      onResult: (r) => this.result(r, -1), getHeight: () => Math.max(260, this.board.clientHeight) });
    const lpos = (e) => { const r = this.cv.getBoundingClientRect(); return [(e.clientX - r.left) * (this.S.w / r.width), (e.clientY - r.top) * (this.S.h / r.height)]; };
    this.cv.addEventListener('pointermove', (e) => { if (!this.S || e.pointerType !== 'mouse') return; const h = hitAt(this.S, ...lpos(e)); if (h !== this.hov) { this.hov = h; this.cv.style.cursor = h >= 0 ? 'pointer' : 'default'; this.redraw(); } });
    this.cv.addEventListener('pointerleave', () => { this.hov = -1; this.redraw(); });
    // Mouse: the press plays (as before). Touch / pen: the LIFT plays, and only if the finger did not move (a drag scrolls the page / pans the zoomed
    // board, two fingers pinch-zoom), so the page can be scrolled with a finger resting on the board. Fingers get a generous snapping radius.
    const slop = 10;
    const hitFor = (e) => { const r = this.cv.getBoundingClientRect(); return hitNear(this.S, ...lpos(e), e.pointerType === 'mouse' ? 0 : touchTol(this.S, r.width, 24)); };
    this.cv.addEventListener('pointerdown', (e) => {
      if (!this.S || !this.G) return;
      this.ptr.set(e.pointerId, { x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, btn: e.button, t: performance.now(), moved: false, type: e.pointerType });
      if (this.ptr.size === 2) { const [a, b] = [...this.ptr.values()]; this.pinch = { d: Math.hypot(a.x - b.x, a.y - b.y) || 1, z: this.z }; for (const q of this.ptr.values()) q.moved = true; this.unpress(); return; }
      if (e.pointerType === 'mouse') {
        if (e.button === 1 || e.button === 2) { e.preventDefault(); return; }   // pan with the middle / right button
        if (this.busy || !this.revealed) return;
        const h = hitFor(e); this.stage2.pressed = h; this.stage2.render(); this.activate(h);
      } else if (!this.busy && this.revealed) { const h = hitFor(e); this.stage2.pressed = h; this.stage2.render(); }
    });
    this.cv.addEventListener('pointermove', (e) => {
      const p = this.ptr.get(e.pointerId); if (!p) return;
      const dx = e.clientX - p.x, dy = e.clientY - p.y; p.x = e.clientX; p.y = e.clientY;
      if (this.pinch && this.ptr.size >= 2) {
        const [a, b] = [...this.ptr.values()], d = Math.hypot(a.x - b.x, a.y - b.y) || 1;
        this.pinchTo(this.pinch.z * d / this.pinch.d, (a.x + b.x) / 2, (a.y + b.y) / 2); e.preventDefault(); return;
      }
      if (!p.moved && Math.hypot(e.clientX - p.sx, e.clientY - p.sy) > slop) { p.moved = true; this.unpress(); }
      if (p.moved && this.z * this.az > 1 && (p.type !== 'mouse' || p.btn === 1 || p.btn === 2)) { this.c2.scrollLeft -= dx; this.c2.scrollTop -= dy; e.preventDefault(); }
    });
    const lift = (e) => {
      const p = this.ptr.get(e.pointerId); if (!p) return;
      this.ptr.delete(e.pointerId); if (this.ptr.size < 2) this.pinch = null;
      this.unpress();
      if (e.type !== 'pointerup' || p.type === 'mouse' || p.moved || p.btn !== 0 || performance.now() - p.t > 800 || !this.S || !this.G || this.busy || !this.revealed) return;
      this.activate(hitFor(e));
    };
    this.cv.addEventListener('pointerup', lift); this.cv.addEventListener('pointercancel', lift);
    this.cv.addEventListener('contextmenu', (e) => { if (this.z * this.az > 1) e.preventDefault(); });
    // desktop: Ctrl/Cmd + wheel (and a trackpad pinch) zoom the board; a plain wheel zooms too once the board is zoomed in (otherwise it scrolls the page)
    this.cv.addEventListener('wheel', (e) => {
      if (!(e.ctrlKey || e.metaKey || this.z * this.az > 1)) return;
      e.preventDefault(); const k = e.deltaMode === 1 ? 16 : 1, dy = clamp((e.deltaY || 0) * k, -300, 300);
      this.pinchTo(this.z * Math.exp(-dy * (e.ctrlKey ? 0.01 : 0.002)), e.clientX, e.clientY);
    }, { passive: false });
    this.root.addEventListener('keydown', (e) => this.keys(e));
    this.root.addEventListener('keydown', (e) => { if (e.key === 'Escape' && this.root.classList.contains('pfs') && !e.defaultPrevented && !(this.settings.hidden === false && getComputedStyle(this.settings).position === 'fixed')) { e.preventDefault(); this.exitFs(); } });   // native fullscreen leaves on Escape by itself
    this.root.addEventListener('keydown', (e) => { if (e.key === 'Escape' && !this.settings.hidden && getComputedStyle(this.settings).position === 'fixed') { this.toggleSettings(false); this.bset.focus(); } });
    // size: window resize / rotation / mobile browser bars (visualViewport) / board box; coalesced into one repaint per frame-ish
    let rz = 0, lw = 0, lh = 0;
    const relayout = (o = {}) => { clearTimeout(rz); rz = setTimeout(() => { this.layout(o); const w = this.board.clientWidth, h = this.board.clientHeight; if (this.G && w && (w !== lw || h !== lh)) { lw = w; lh = h; this.paint(); } }, o.now ? 0 : 90); };
    new ResizeObserver(() => relayout()).observe(this.board);
    addEventListener('resize', () => relayout());
    addEventListener('orientationchange', () => relayout({ rotated: true }));
    if (window.visualViewport) window.visualViewport.addEventListener('resize', () => relayout());
    const fsChanged = () => { const on = this.isFs(); this.root.classList.toggle('fs', on); this.bfs.setAttribute('aria-pressed', String(on)); if (!on) { try { screen.orientation && screen.orientation.unlock && screen.orientation.unlock(); } catch (e) { /* never locked by us; ignore */ } } relayout({ now: true }); setTimeout(() => relayout({ now: true }), 250); };   // re-fit board + camera now and once more after the browser bars settle
    document.addEventListener('fullscreenchange', fsChanged);
    document.addEventListener('webkitfullscreenchange', fsChanged);
    this.fsChanged = fsChanged;
    // shared widgets (docs/ptx): Auto zoom back on, accessibility changes (patterns / contrast / motion), the position the Share dialog can put in the link
    this.onPtx = (e) => { const d = e.detail || {}; if ((d.k === 'auto' && d.v) || d.k === '*') this.refit(); else if (this.G && ['cb', 'hc', 'rm', 'size', 'dys', 'ls'].includes(d.k)) this.paint(); };
    addEventListener('ptx', this.onPtx);
    if (window.PTX && window.PTX.provide) window.PTX.provide(() => ({ title: (document.querySelector('h1') || {}).textContent || document.title, game: (document.querySelector('h1') || {}).textContent || '', tab: 'play', pos: this.G && this.replay && !this.hotseatHidden() ? { g: this.id, s: this.seed, m: this.mode, l: this.level, mv: this.hist.slice(1).map((x) => x.m) } : null }));   // no position link for private-hand games in hot-seat (SHARE_LINKS.md, section 7)
    this.layout();
    if (LS.get('ptt_debug') === '1') window.__PTA = { scene: () => this.S, game: () => this.G, stage3: () => this.stage3, hist: () => this.hist, player: this };
  }
  nativeFs() { return document.fullscreenElement || document.webkitFullscreenElement || null; }
  isFs() { return this.nativeFs() === this.root || this.root.classList.contains('pfs'); }
  /** Fullscreen = the whole player root (board, toolbar, settings / move-list sheets, toasts), so every popup stays inside it. Without the Fullscreen API (iPhone Safari) or when it refuses: fixed overlay (.pfs). */
  enterFs() {
    const f = this.root.requestFullscreen || this.root.webkitRequestFullscreen;
    const pseudo = () => { this.root.classList.add('pfs'); document.documentElement.classList.add('gp-nosc'); this.fsChanged && this.fsChanged(); };
    if (!f) return pseudo();
    try { const r = f.call(this.root, { navigationUI: 'hide' }); if (r && r.then) r.then(null, pseudo); } catch (e) { pseudo(); }
  }
  exitFs() {
    if (this.root.classList.contains('pfs')) { this.root.classList.remove('pfs'); document.documentElement.classList.remove('gp-nosc'); this.fsChanged && this.fsChanged(); return; }
    if (this.nativeFs()) { try { const r = (document.exitFullscreen || document.webkitExitFullscreen).call(document); if (r && r.catch) r.catch(() => {}); } catch (e) { /* already out */ } }
  }
  toggleFs() { if (this.isFs()) this.exitFs(); else this.enterFs(); }
  /** Adaptive layout: phones / portrait tablets stack (board, status, sticky toolbar, panels as bottom sheets); wide windows and landscape phones put the
   *  controls in a side column next to a tall board. `--gp-h` = height of the board (visual viewport: follows the mobile URL bar). */
  layout(o = {}) {
    const vv = window.visualViewport, vw = Math.round((vv && vv.width) || innerWidth), vh = Math.round((vv && vv.height) || innerHeight);
    if (document.activeElement && /^(INPUT|SELECT|TEXTAREA)$/.test(document.activeElement.tagName) && this.baseH) return;   // on-screen keyboard: keep the board size
    const fs = this.isFs(), land = vw > vh;
    const side = fs ? land && vw >= 560 : vw >= 1000 || (land && vh <= 520 && vw >= 600);
    // side layout in the page: the board starts below the page header / tabs, so it gets what is left of the window (it fits without scrolling)
    const top = !fs && side && this.root.offsetParent ? this.root.getBoundingClientRect().top + (window.scrollY || 0) : 130;
    const H = fs ? (side ? vh - 16 : vh - 190) : side ? (vh <= 520 ? vh - 16 : clamp(vh - top - 12, 420, 1100)) : clamp(vh - 190, 300, 1000);
    this.side = side; this.baseH = Math.max(220, Math.round(H));
    this.root.classList.toggle('side', side); this.root.classList.toggle('fs', fs);
    this.root.classList.toggle('grabbed', this.grab || side);
    this.root.style.setProperty('--gp-h', this.baseH + 'px');
    if (o.rotated && side && vh <= 520) setTimeout(() => this.board.scrollIntoView({ block: 'start' }), 250);
  }
  unpress() { if (this.stage2.pressed >= 0) { this.stage2.pressed = -1; this.stage2.render(); } }
  setGrab(on) { this.grab = on; LS.set('ptt_grab', on ? '1' : '0'); this.bgrab.setAttribute('aria-pressed', String(on)); this.layout(); }
  /** 2D zoom: the scene is regenerated at a larger width (crisp), the board scrolls. (cx, cy) = the client point that stays under the fingers. */
  pinchTo(z, cx, cy, auto) {
    z = clamp(Math.round(z * 100) / 100, 1, 4); if (z === this.z || !this.G || this.v3) return;
    if (!auto && window.PTX) { window.PTX.set('z', z, true); if (z !== 1 || this.az > 1) window.PTX.set('auto', false); }   // zooming by hand turns Auto zoom off (remembered per user)
    cancelAnimationFrame(this.zraf);
    const r = this.cv.getBoundingClientRect(), fx = (cx - r.left) / (r.width || 1), fy = (cy - r.top) / (r.height || 1);
    this.z = z; this.root.classList.toggle('zoomed', z * this.az > 1); this.paint();
    const r2 = this.cv.getBoundingClientRect();
    this.c2.scrollLeft += fx * r2.width + r2.left - cx; this.c2.scrollTop += fy * r2.height + r2.top - cy;
    if (z === 1) { this.c2.scrollLeft = 0; this.c2.scrollTop = 0; }
  }
  zoomBy(f) {
    if (this.v3) return this.stage3.zoom(1 / f);
    const r = this.c2.getBoundingClientRect(); this.pinchTo(this.z * f, r.left + r.width / 2, r.top + r.height / 2);
  }
  zoomReset() { this.pinchTo(1, 0, 0, true); }
  autoOn() { return !window.PTX || !!window.PTX.get('auto'); }
  /** Back to the automatic fit: 2D zoom 1 (the auto factor is recomputed), 3D camera refit. */
  refit() {
    this.z = 1; this.az = 1; this.root.classList.remove('zoomed'); this.c2.scrollLeft = 0; this.c2.scrollTop = 0;
    if (this.G) { this.paint(); if (this.v3) this.stage3.refit(); }
  }
  autoNow() { if (window.PTX) window.PTX.set('auto', true, true); this.refit(); if (window.PTX) window.PTX.set('z', 1, true); }
  keys(e) {
    if (e.altKey || /^(INPUT|SELECT|TEXTAREA)$/.test(e.target.tagName)) return;
    const k = e.key; let h = true;
    if ((e.ctrlKey || e.metaKey) && k.toLowerCase() === 'z') this.undo();
    else if (e.ctrlKey || e.metaKey) return;
    else if (k === 'u') this.undo();
    else if (k === 'h' || k === '?') this.hint();
    else if (k === 'f') this.toggleFs();
    else if (k === '3' || k === 'v') this.setView(!this.v3);
    else if (!this.v3 && (k === '+' || k === '=')) this.zoomBy(1.25);
    else if (!this.v3 && (k === '-' || k === '_')) this.zoomBy(0.8);
    else if (!this.v3 && k === '0') this.autoNow();
    else h = false;
    if (h) e.preventDefault();
  }
  hotseatHidden() { return this.mode === 2 && !!this.hidden.get(this.id); }
  /** Loads the engine (once) and starts game `id`; resolves true, or false when the engine is unavailable. */
  async open(id, restore) {
    this.id = id; const tok = ++this.token;
    this.dispose(); this.setStatus(t('load')); this.root.classList.add('loading');
    try {
      if (!E.ready()) await E.load();
      if (!this.hidden.size) this.hidden = new Map(E.games('en').map((g) => [g.id, !!g.hidden]));   // hidden-information games: hot-seat covers the board between turns
    } catch (e) { console.error(e); this.root.classList.remove('loading'); return false; }
    if (tok !== this.token) return true;
    this.root.classList.remove('loading');
    if (this.v3 && !E.has3d()) this.v3 = false;
    this.b3.hidden = !E.has3d();
    return this.start(restore);
  }
  dispose() { clearTimeout(this.aiTimer); this.aiTimer = 0; if (this.G) { this.G.free(); this.G = null; } this.S = null; this.busy = false; this.stage2.reset(); this.stage3.stop(); this.choose.hidden = true; }
  /** `res` = a shared position { s: seed, m: mode, l: level, mv: [moves] } (the link of the Share dialog): the same deal and the same moves are replayed. */
  start(res) {
    this.dispose();
    let err = res && res.error ? res.error : '';   // an unreadable / altered link: a fresh game and a message
    if (err) res = null;
    if (res && res.m === 2 && this.hidden.get(this.id)) { res = null; err = 'bad'; }   // private hands are never restored for two players on one screen
    if (res) { this.mode = res.m; this.level = res.l; this.selMode.value = String(this.mode); this.selLevel.value = String(this.level); }
    E.setAi(this.level, 400);
    this.seed = res ? res.s : Math.floor(Math.random() * 9007199254740991);
    try { this.G = E.newGame(this.id, this.mode, this.seed); } catch (e) { console.error(e); this.setStatus(t('err'), 'bad'); return false; }
    this.z = this.autoOn() ? 1 : clamp(window.PTX ? window.PTX.get('z') : 1, 1, 4); this.az = 1; this.root.classList.toggle('zoomed', this.z > 1); this.hist = [{ r: this.G.render() }]; this.lastEl.textContent = ''; this.revealed = !this.hotseatHidden();
    this.replay = this.probeReplayable();
    if (res) {
      let ok = this.replay && this.replayMoves(res.mv);
      if (!ok) { this.start({ error: 'bad' }); return true; }
      setTimeout(() => window.PTX && window.PTX.load().then(() => window.PTX.ui()).then((m) => m.toast(window.PTX.t('n_restored'))).catch(() => {}), 300);
    }
    if (err) setTimeout(() => window.PTX && window.PTX.ui && window.PTX.load().then(() => window.PTX.ui()).then((m) => m.toast(window.PTX.t(err === 'tamper' ? 'n_tamper' : 'n_bad'))).catch(() => {}), 300);
    this.setView(this.v3, true); this.refresh();
    return true;
  }
  /** Undo and hint replay the move list into a fresh Match: only valid when a new Match with the same arguments starts from the same position
   *  (not true for games that shuffle with an unseeded RNG; for those both buttons stay disabled instead of lying). */
  probeReplayable() {
    let P = null;
    try { P = E.newGame(this.id, this.mode, this.seed); return P.render() === this.G.render(); } catch (e) { return false; } finally { if (P) P.free(); }
  }
  restart() { if (this.G || this.id) { this.start(); } }
  log(s) { const m = s.replace(/^› /, ''); this.lastEl.textContent = t('last') + ' ' + m; announce(t('last') + ' ' + m); }
  setStatus(s, cls) { this.status.textContent = s; this.status.className = 'gp-status' + (cls ? ' ' + cls : ''); }
  statusNow() {
    const G = this.G; if (!G) return;
    const out = G.outcome();
    this.endBox.hidden = !out;
    if (out) {
      if (out === 'd') return this.setStatus(t('draw'));
      if (this.mode === 2) return this.setStatus(t('wp') + ' ' + out, 'ok');
      const me = this.mode === 0 ? '1' : '2';
      return this.setStatus(out === me ? t('win') : t('lose'), out === me ? 'ok' : 'bad');
    }
    if (G.aiTurn()) return this.setStatus(t('ai'));
    this.setStatus(this.mode === 2 ? t('p') + ' ' + G.toMove() : t('your'));
  }
  setMoves(list, enabled) {
    this.movesBox.textContent = ''; this.dl.textContent = '';
    this.mv.classList.toggle('off', !enabled);
    if (!enabled) return;
    for (const m of list) this.dl.append(el('option', { value: m }));
    if (list.length <= 80) for (const m of list) this.movesBox.append(el('button', { type: 'button', class: 'gp-mb', text: m, onclick: () => this.doMove(m) }));
  }
  submit() { const v = this.mvInput.value.trim(); if (v) { this.mvInput.value = ''; this.doMove(v); } }
  refresh() {
    const G = this.G; if (!G) return;
    const out = G.outcome(), aiT = G.aiTurn();
    const covered = !this.revealed && !out;
    this.root.classList.toggle('covered', covered); this.cover.hidden = !covered;
    if (covered) this.cover.firstChild.textContent = t('pass', { n: G.toMove() });
    this.setMoves(out || aiT || covered ? [] : G.moves(), !(out || aiT || covered));
    this.choose.hidden = true;
    this.paint(); this.statusNow();
    this.bundo.disabled = !this.replay || this.busy || this.undoLen() < 1; this.bhint.disabled = !this.replay || !!out || this.hotseatHidden();
    if (out || !aiT) return;
    this.busy = true;
    if (this.aiTimer) return;   // refresh() can run again while the AI move is pending (language switch, undo...): never schedule a second step
    this.aiTimer = setTimeout(() => {
      this.aiTimer = 0;
      if (this.G !== G) return;
      const m = G.aiStep();
      this.busy = false;
      if (!m) { this.setStatus(t('err'), 'bad'); this.paint(); return; }   // the engine has no move for the AI: stop instead of polling forever
      this.hist.push({ m, by: 'ai', r: G.render() }); this.log('AI: ' + m);
      this.refresh();
    }, 40);
  }
  /** Replays the moves of a shared position into the fresh Match (same checks as undo); false = the link does not fit this game. */
  replayMoves(list) {
    try {
      for (const m of list) {
        const by = this.mode < 2 && String(this.G.toMove()) !== (this.mode === 0 ? '1' : '2') ? 'ai' : 'me';
        const r = this.G.play(m); if (!r.ok) return false;
        this.hist.push({ m: r.text, by, r: this.G.render() });
      }
      this.revealed = !this.hotseatHidden();
      return true;
    } catch (e) { return false; }
  }
  reveal() { this.revealed = true; this.refresh(); this.focusStage(); }
  paint() { if (!this.G) return; if (this.v3) this.paint3(); else this.paint2(); }
  repaint() { this.paint(); }
  redraw() { if (!this.S) return; this.stage2.hover = this.hov; this.stage2.render(); }
  /** Auto zoom for dense boards on phones: the smallest comfortable target stays about 26 CSS px wide (zoom factor >= 1, at most 2; the board then scrolls). */
  minZoom(S, availW, availH) {
    if (this.side || !(matchMedia('(pointer:coarse)').matches || innerWidth < 700)) return 1;
    const sz = S.hits.map((h) => (h.s[0] === 'r' ? Math.min(h.s[3], h.s[4]) : h.s[3] * 2)).filter((x) => x > 2).sort((a, b) => a - b);
    if (sz.length < 6) return 1;
    const px = sz[sz.length >> 1] * Math.min(availW / S.w, availH / S.h);
    return px >= 26 ? 1 : clamp(Math.round((26 / px) * 100) / 100, 1, 2);
  }
  paint2() {
    this.c2.hidden = false; this.c3.hidden = true; this.stage3.stop();
    const cv = this.cv, G = this.G, title = '', z = this.z;   // the page already shows the game title
    const baseH = this.baseH || this.board.clientHeight || 420, bw = this.c2.clientWidth || this.board.clientWidth || 360;
    const availW = Math.max(240, bw - 8 - (this.side ? 52 : 0)), availH = Math.max(200, baseH - 8);
    const dark = this.env.dark(), auto = this.autoOn(), az0 = this.az;
    if (auto) this.az = 1;   // Auto zoom: the fit (and the comfortable minimum size) is recomputed on every layout change: resize, rotation, fullscreen, language, new game
    let w = clamp(Math.floor(availW * z * this.az), 240, 2600), S, grow = 0;
    try {
      S = G.scene(w, dark, title);
      if (auto && z === 1) {
        const az = this.minZoom(S, availW, availH);
        if (az > 1) { this.az = az; w = clamp(Math.floor(availW * az), 240, 2600); S = G.scene(w, dark, title); }
      }
      const ze = z * this.az;
      if (ze === 1 && S.h > availH) {
        // fit the height by shrinking, but never below 72% of the width (cards / pieces stay legible): taller scenes (big hands) grow the board instead
        const w2 = clamp(Math.floor((w * availH) / S.h), this.side ? 240 : Math.max(240, Math.floor(w * 0.72)), w);
        if (w2 < w) S = G.scene(w2, dark, title);
        if (S.h > availH && !this.side) grow = Math.min(3200, S.h + 8);
      }
    } catch (e) { console.error(e); return; }
    const ze = z * this.az;
    this.root.classList.toggle('zoomed', ze > 1);
    this.board.style.height = grow ? grow + 'px' : '';
    this.S = S;
    // the scene is vector: when the engine's scene is narrower than the board (it caps its own width) the canvas is drawn larger, not left small
    const f = grow ? 1 : clamp(ze === 1 ? Math.min(availW / S.w, availH / S.h) : (availW * ze) / S.w, ze === 1 && this.side ? 0.75 : 1, 2.5);
    const cw = Math.round(S.w * f), ch = Math.round(S.h * f), dpr = pixelRatio(cw, ch);
    cv.width = Math.round(cw * dpr); cv.height = Math.round(ch * dpr); cv.style.width = cw + 'px'; cv.style.height = ch + 'px';
    cv.setAttribute('aria-label', t('cvl') + ': ' + G.render().split('\n')[0]);
    this.kh.textContent = t('kbd');
    this.stage2.setScene(S);
    if (this.az > 1 && az0 !== this.az) { this.c2.scrollLeft = Math.max(0, (this.c2.scrollWidth - this.c2.clientWidth) / 2); this.c2.scrollTop = 0; }   // the zoomed board opens centred
  }
  paint3() {
    this.c2.hidden = true; this.c3.hidden = false; this.kh3.textContent = t('k3');
    this.cv3.setAttribute('aria-label', t('c3') + ': ' + this.G.render().split('\n')[0]);
    this.stage3.sync(); this.stage3.render();
  }
  setView(on, silent) {
    if (on && !E.has3d()) on = false;
    if (on) this.board.style.height = '';
    this.v3 = on; if (!silent) LS.set('ptt_3d', on ? '1' : '0');
    this.root.dataset.view = on ? '3d' : '2d'; this.btop.hidden = !on; this.bgrab.hidden = !on || !matchMedia('(pointer:coarse)').matches;
    this.labelView();
    if (this.G && !silent) this.paint();
    if (!on) this.stage3.stop();
  }
  labelView() {
    const s = t(this.v3 ? 'd2' : 'd3');
    this.b3.setAttribute('aria-label', s); this.b3.title = s; this.b3.setAttribute('aria-pressed', String(this.v3));
    this.b3.replaceChildren(icon(this.v3 ? 'square' : 'cube'));
  }
  activate(h) {
    if (!this.S || !this.G || this.busy || !this.revealed) return;
    if (h < 0 || !this.S.hits[h]) { this.G.resetPick(); this.choose.hidden = true; this.paint(); return; }
    this.result(this.G.click(h), h);
  }
  result(r, h) {
    this.choose.hidden = true;
    if (r.a === 'play') this.doMove(r.m);
    else if (r.a === 'choose') {
      this.choose.replaceChildren(...r.c.map((m) => el('button', { type: 'button', class: 'gp-pill pri', text: m, onclick: () => { this.G.resetPick(); this.choose.hidden = true; this.doMove(m); } })));
      this.choose.hidden = false; announce(t('sel') + ' ' + r.c.join(', ')); this.paint();
    } else { announce(t('sc') + (this.S && this.S.hits[h] ? ' ' + (this.S.hits[h].l || '') : '')); this.paint(); }
  }
  doMove(m) {
    if (this.busy || !this.G || !this.revealed) return;
    const r = this.G.play(m);
    if (!r.ok) { this.setStatus(r.err, 'bad'); return; }
    this.hist.push({ m: r.text, by: 'me', r: this.G.render() }); this.log('› ' + r.text); if (window.PTX) window.PTX.buzz(12);
    this.mvInput.value = '';
    if (this.mv.open && matchMedia('(max-width:699px)').matches) this.mv.open = false;   // bottom sheet on phones: back to the board after a move
    if (this.hotseatHidden()) this.revealed = false;
    this.refresh();
  }
  /** How many history entries stay after an undo (0 = nothing to undo). Against the AI it takes back the trailing AI moves and the player's last
   *  move (so it is the player's turn again, however many moves the AI made in a row); in hot-seat it takes back one move. */
  undoLen() {
    let n = this.hist.length;
    if (this.mode < 2) while (n > 1 && this.hist[n - 1].by === 'ai') n--;
    return n > 1 && this.hist[n - 1].by === 'me' ? n - 1 : 0;
  }
  /** Undo = replay the recorded moves into a fresh Match (the engine has no undo); verified against the recorded board text. */
  undo() {
    if (this.busy || !this.G) return;
    const keep = this.undoLen(); if (keep < 1) return;
    const target = this.hist.slice(0, keep);
    let G2 = null;
    try {
      if (!this.replay) throw new Error('not replayable');
      G2 = E.newGame(this.id, this.mode, this.seed);
      for (let i = 1; i < target.length; i++) { const r = G2.play(target[i].m); if (!r.ok) throw new Error(r.err); }
      if (G2.render() !== target[target.length - 1].r) throw new Error('replay diverged');
    } catch (e) { if (G2) G2.free(); toast(t('noundo')); return; }
    this.G.free(); this.G = G2; this.hist = target; this.lastEl.textContent = '';
    this.revealed = !this.hotseatHidden(); this.stage2.reset(); this.refresh();
  }
  /** Hint = ask the engine's own AI to play the mover's seat in a throw-away replay of the game (it only uses that seat's information). */
  hint() {
    if (this.busy || !this.G || this.G.outcome() || this.G.aiTurn() || this.hotseatHidden() || !this.revealed) return;
    const who = this.G.toMove(); let S2 = null;
    try {
      E.setAi(this.level, 400);
      S2 = E.newGame(this.id, who === 2 ? 0 : 1, this.seed);   // same seed = same deal (a 32-bit `^` here used to truncate it)
      for (let i = 1; i < this.hist.length; i++) { const r = S2.play(this.hist[i].m); if (!r.ok) throw new Error(r.err); }
      const m = S2.aiTurn() ? S2.aiStep() : '';
      S2.free(); S2 = null;
      if (m && this.G.moves().includes(m)) { toast(t('hint') + ': ' + m, { label: t('go'), fn: () => this.doMove(m) }, 5000); return; }
    } catch (e) { if (S2) S2.free(); }
    toast(t('nohint'));
  }
  toggleSettings(on) { const open = on ?? this.settings.hidden; this.settings.hidden = !open; this.bset.setAttribute('aria-expanded', String(open)); }
  /** Re-label after a language change (strings of the player; the page translates everything else). */
  relabel() {
    applyI18n(this.root);
    const lv = [0, 1, 2, 3].map((i) => t('lv' + i)); [...this.selLevel.options].forEach((o, i) => { o.textContent = lv[i]; });
    [...this.selMode.options].forEach((o, i) => { o.textContent = t('m' + i); });
    this.labelView();
    if (this.G) this.refresh(); else if (this.status.textContent === '') this.setStatus('');
  }
  focusStage() { (this.v3 ? this.cv3 : this.cv).focus({ preventScroll: true }); }
  destroy() { removeEventListener('ptx', this.onPtx); this.dispose(); this.stage3.stop(); }
}

