// The stage: runs the real engine inline in 2D (canvas) and 3D (orbit / zoom), with floating controls, AI opponent, undo, hint.
import { el, LS, toast, announce } from './dom.js';
import { icon } from './icons.js';
import * as E from './engine.js';
import * as D from './data.js';
import { t, getLang, applyI18n } from './i18n.js';
import { drawScene, hitAt } from '../../play/scene.js';
import { createStage, hitNear, prefersReducedMotion } from '../../play/scene_fx.js';
import { createStage3 } from '../../play/scene3d.js';

const pref = (k, d) => { const v = LS.get(k); return v === '1' ? true : v === '0' ? false : d; };
const clamp = (x, a, b) => Math.max(a, Math.min(b, x));

export class Player {
  constructor(app, insp) {
    this.app = app; this.insp = insp; this.G = null; this.id = null; this.S = null; this.hov = -1; this.busy = false; this.token = 0; this.aiTimer = 0;
    this.mode = +(LS.get('ptt_a_mode') || 0); this.level = +(LS.get('ptt_a_lvl') || 1);
    this.anim = pref('ptt_anim', !prefersReducedMotion()); this.hc = pref('ptt_hc', matchMedia('(prefers-contrast: more)').matches);
    this.v3 = LS.get('ptt_3d') === '1'; this.revealed = true; this.hidden = new Map(); this.hist = []; this.drawn = false;
    insp.onPlay = (m) => this.doMove(m);
    this.build();
  }
  fb(name, key, fn, id) { return el('button', { type: 'button', class: 'fb', id, 'data-ia': key, onclick: fn }, icon(name)); }
  build() {
    this.cv = el('canvas', { id: 'cv', role: 'application', tabindex: '0', 'aria-describedby': 'kbdhint' });
    this.cv3 = el('canvas', { id: 'cv3', role: 'application', tabindex: '0', 'aria-describedby': 'kbdhint3' });
    this.c2 = el('div', { class: 'c2' }, this.cv);
    this.c3 = el('div', { class: 'c3', hidden: true }, this.cv3);
    this.kh = el('p', { id: 'kbdhint', class: 'sr' }); this.kh3 = el('p', { id: 'kbdhint3', class: 'sr' });
    this.cover = el('div', { class: 'cover', hidden: true }, el('p', { class: 'cp' }), el('button', { type: 'button', class: 'pill brass', 'data-i': 'show', onclick: () => this.reveal() }));
    this.board = el('div', { class: 'board' }, this.c2, this.c3, this.cover, this.kh, this.kh3);
    this.prev = el('button', { type: 'button', class: 'fb nav', 'data-ia': 'prev', onclick: () => this.app.step(-1) }, icon('prev', 'flip'));
    this.next = el('button', { type: 'button', class: 'fb nav', 'data-ia': 'next', onclick: () => this.app.step(1) }, icon('next', 'flip'));
    this.h1 = el('h1', { id: 'gtitle' }); this.sub = el('span', { class: 'sub' });
    this.head = el('header', { class: 'title glass' }, this.prev, el('div', { class: 'ttl' }, this.sub, this.h1), this.next);
    this.status = el('div', { id: 'status', class: 'status glass', role: 'status' });
    this.choose = el('div', { id: 'choose', class: 'choose', hidden: true });
    this.b3 = this.fb('square', 'd3', () => this.setView(!this.v3), 'b3');
    this.btop = this.fb('top', 't3', () => this.stage3.top(), 'btop'); this.brst = this.fb('reset', 'r3', () => this.stage3.reset(), 'brst');
    this.v3pill = el('div', { class: 'pillbar glass v3', hidden: true }, this.btop, this.brst);
    this.bundo = this.fb('undo', 'undo', () => this.undo(), 'bundo'); this.bhint = this.fb('hint', 'hint', () => this.hint(), 'bhint');
    this.bnew = this.fb('reset', 'restart', () => this.restart(), 'bnew');
    this.brules = this.fb('rules', 'rules', () => this.insp.toggleTab('rules'), 'brules'); this.bset = this.fb('gear', 'settings', () => this.toggleSettings(), 'bset');
    this.pill = el('div', { class: 'pillbar glass main', role: 'toolbar' }, this.b3, this.bundo, this.bhint, this.bnew, this.brules, this.bset);
    const sel = (id, n, f) => el('select', { id, autocomplete: 'off', onchange: f }, ...Array.from({ length: n }, (_, i) => el('option', { value: String(i) })));
    this.selMode = sel('mode', 3, () => { this.mode = +this.selMode.value; LS.set('ptt_a_mode', this.mode); this.restart(); });
    this.selLevel = sel('level', 4, () => { this.level = +this.selLevel.value; LS.set('ptt_a_lvl', this.level); this.restart(); });
    const chk = (id, key, on, f) => el('label', { class: 'chk' }, el('input', { type: 'checkbox', id, checked: on, onchange: f }), el('span', { 'data-i': key }));
    this.settings = el('div', { class: 'settings glass', id: 'settings', role: 'group', hidden: true },
      el('label', null, el('span', { 'data-i': 'mode' }), this.selMode), el('label', null, el('span', { 'data-i': 'level' }), this.selLevel),
      chk('o_anim', 'anim', this.anim, (e) => { this.anim = e.target.checked; LS.set('ptt_anim', this.anim ? '1' : '0'); }),
      chk('o_hc', 'hc', this.hc, (e) => { this.hc = e.target.checked; LS.set('ptt_hc', this.hc ? '1' : '0'); document.body.classList.toggle('hc', this.hc); this.repaint(); }),
      el('button', { type: 'button', class: 'pill', onclick: () => this.app.showKeys() }, icon('kbd'), el('span', { 'data-i': 'shortcuts' })));
    this.selMode.value = String(this.mode); this.selLevel.value = String(this.level);
    this.root = el('section', { id: 'stage', class: 'stage', tabindex: '-1' }, this.board, this.head, this.choose, this.status, this.v3pill, this.pill, this.settings);
    document.body.classList.toggle('hc', this.hc);

    this.stage2 = createStage(this.cv, { getAnim: () => this.anim, getHc: () => this.hc, onActivate: (i) => this.activate(i), onFocus: (i, h) => announce(h.l || h.t || '') });
    this.stage3 = createStage3(this.cv3, { getMatch: () => this.G, getDark: () => this.app.dark(), getAnim: () => this.anim, canClick: () => !!this.G && !this.busy && this.revealed,
      onResult: (r) => this.result(r, -1), getHeight: () => Math.max(260, this.board.clientHeight) });
    const lpos = (e) => { const r = this.cv.getBoundingClientRect(); return [(e.clientX - r.left) * (this.S.w / r.width), (e.clientY - r.top) * (this.S.h / r.height)]; };
    this.lpos = lpos;
    this.cv.addEventListener('pointermove', (e) => { if (!this.S) return; const h = hitAt(this.S, ...lpos(e)); if (h !== this.hov) { this.hov = h; this.cv.style.cursor = h >= 0 ? 'pointer' : 'default'; this.redraw(); } });
    this.cv.addEventListener('pointerleave', () => { this.hov = -1; this.redraw(); });
    this.cv.addEventListener('pointerdown', (e) => {
      if (!this.S || !this.G || this.busy || !this.revealed) return;
      const h = hitNear(this.S, ...lpos(e), e.pointerType === 'touch' ? 18 : 0);
      this.stage2.pressed = h; this.stage2.render();
      this.activate(h);
    });
    const unpress = () => { if (this.stage2.pressed >= 0) { this.stage2.pressed = -1; this.stage2.render(); } };
    this.cv.addEventListener('pointerup', unpress); this.cv.addEventListener('pointercancel', unpress);
    let rz = 0;
    new ResizeObserver(() => { clearTimeout(rz); rz = setTimeout(() => { if (this.G) this.paint(); }, 120); }).observe(this.board);
    if (LS.get('ptt_debug') === '1') window.__PTA = { scene: () => this.S, game: () => this.G, stage3: () => this.stage3, hist: () => this.hist, player: this };
  }
  hotseatHidden() { return this.mode === 2 && !!this.hidden.get(this.id); }
  async open(id) {
    this.id = id; const tok = ++this.token;
    this.dispose(); this.setStatus(t('load')); this.root.classList.add('loading');
    if (this.down) { this.down.remove(); this.down = null; }
    if (!E.ready()) {
      try { await E.load(); await E.ensureLang(getLang()); this.hidden = new Map(E.games('en').map((g) => [g.id, !!g.hidden])); } catch (e) { console.error(e); this.engineDown(id); return; }
    }
    if (tok !== this.token) return;
    this.root.classList.remove('loading');
    if (this.v3 && !E.has3d()) this.v3 = false;
    this.b3.hidden = !E.has3d();
    this.insp.setGame(id);
    this.start();
  }
  /** The engine did not load: translated message + Retry button, and a new attempt when the network / the tab comes back. */
  async engineDown(id) {
    this.setStatus(t('err'), 'bad'); this.root.classList.remove('loading');
    try {
      const R = await import('../../play/engine_retry.js');
      if (!this.down) this.down = R.notice(this.root, () => this.open(this.id), getLang());
      if (!this.watch) this.watch = true, E.onRecover(async () => { if (E.ready()) return true; await this.open(this.id); return E.ready(); });
    } catch (e) { /* the status line is all there is */ }
  }
  dispose() { clearTimeout(this.aiTimer); this.aiTimer = 0; if (this.G) { this.G.free(); this.G = null; } this.S = null; this.busy = false; this.stage2.reset(); this.stage3.stop(); this.choose.hidden = true; }
  start() {
    this.dispose();
    E.setAi(this.level, 400);
    this.seed = Math.floor(Math.random() * 9007199254740991);
    try { this.G = E.newGame(this.id, this.mode, this.seed); } catch (e) { console.error(e); this.setStatus(t('err'), 'bad'); return; }
    this.hist = [{ r: this.G.render() }]; this.insp.logBox.textContent = ''; this.revealed = !this.hotseatHidden();
    this.replay = this.probeReplayable();
    this.setView(this.v3, true); this.refresh();
  }
  /** Undo and hint replay the move list into a fresh Match: only valid when a new Match with the same arguments starts from the same position
   *  (not true for games that shuffle with an unseeded RNG; for those both buttons stay disabled instead of lying). */
  probeReplayable() {
    let P = null;
    try { P = E.newGame(this.id, this.mode, this.seed); return P.render() === this.G.render(); } catch (e) { return false; } finally { if (P) P.free(); }
  }
  restart() { if (this.G || this.id) { this.start(); } }
  log(s) { this.insp.pushLog(s); announce(s.startsWith('AI: ') ? t('last') + ' ' + s : s.replace('› ', t('last') + ' ')); }
  setStatus(s, cls) { this.status.textContent = s; this.status.className = 'status glass' + (cls ? ' ' + cls : ''); }
  statusNow() {
    const G = this.G; if (!G) return;
    const out = G.outcome();
    if (out) {
      if (out === 'd') return this.setStatus(t('draw'));
      if (this.mode === 2) return this.setStatus(t('wp') + ' ' + out, 'ok');
      const me = this.mode === 0 ? '1' : '2';
      return this.setStatus(out === me ? t('win') : t('lose'), out === me ? 'ok' : 'bad');
    }
    if (G.aiTurn()) return this.setStatus(t('ai'));
    this.setStatus(this.mode === 2 ? t('p') + ' ' + G.toMove() : t('your'));
  }
  refresh() {
    const G = this.G; if (!G) return;
    const out = G.outcome(), aiT = G.aiTurn();
    const covered = !this.revealed && !out;
    this.root.classList.toggle('covered', covered); this.cover.hidden = !covered;
    if (covered) this.cover.firstChild.textContent = t('pass', { n: G.toMove() });
    this.insp.setMoves(out || aiT || covered ? [] : G.moves(), !(out || aiT || covered));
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
  reveal() { this.revealed = true; this.refresh(); this.focusStage(); }
  paint() { if (!this.G) return; if (this.v3) this.paint3(); else this.paint2(); }
  repaint() { this.paint(); }
  redraw() { if (!this.S) return; this.stage2.hover = this.hov; this.stage2.render(); }
  paint2() {
    this.c2.hidden = false; this.c3.hidden = true; this.stage3.stop();
    const cv = this.cv, G = this.G, title = '';   // the shell already shows the game title
    const bw = this.board.clientWidth || 360, bh = this.board.clientHeight || 600;
    const mt = this.app.padTop(), mb = this.app.padBottom();
    const availW = Math.max(300, bw - 16), availH = Math.max(200, bh - mt - mb);
    let w = clamp(Math.floor(availW), 300, 1100), S;
    try {
      S = G.scene(w, this.app.dark(), title);
      if (S.h > availH) { const w2 = clamp(Math.floor((w * availH) / S.h), 300, w); if (w2 < w) S = G.scene(w2, this.app.dark(), title); }
    } catch (e) { console.error(e); return; }
    this.S = S;
    this.c2.style.paddingTop = mt + 'px'; this.c2.style.paddingBottom = mb + 'px';
    const dpr = window.devicePixelRatio || 1;
    cv.width = Math.round(S.w * dpr); cv.height = Math.round(S.h * dpr); cv.style.width = S.w + 'px'; cv.style.height = S.h + 'px';
    cv.setAttribute('aria-label', t('cvl') + ': ' + G.render().split('\n')[0]);
    this.kh.textContent = t('kbd');
    this.stage2.setScene(S);
  }
  paint3() {
    this.c2.hidden = true; this.c3.hidden = false; this.kh3.textContent = t('k3');
    this.cv3.setAttribute('aria-label', t('c3') + ': ' + this.G.render().split('\n')[0]);
    this.stage3.sync(); this.stage3.render();
  }
  setView(on, silent) {
    if (on && !E.has3d()) on = false;
    this.v3 = on; if (!silent) LS.set('ptt_3d', on ? '1' : '0');
    this.root.dataset.view = on ? '3d' : '2d'; this.v3pill.hidden = !on;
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
      this.choose.replaceChildren(...r.c.map((m) => el('button', { type: 'button', class: 'pill brass', text: m, onclick: () => { this.G.resetPick(); this.choose.hidden = true; this.doMove(m); } })));
      this.choose.hidden = false; announce(t('sel') + ' ' + r.c.join(', ')); this.paint();
    } else { announce(t('sc') + (this.S && this.S.hits[h] ? ' ' + (this.S.hits[h].l || '') : '')); this.paint(); }
  }
  doMove(m) {
    if (this.busy || !this.G || !this.revealed) return;
    const r = this.G.play(m);
    if (!r.ok) { this.setStatus(r.err, 'bad'); return; }
    this.hist.push({ m: r.text, by: 'me', r: this.G.render() }); this.log('› ' + r.text);
    this.insp.mvInput.value = '';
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
    this.G.free(); this.G = G2; this.hist = target; this.insp.logBox.textContent = '';
    for (const h of target) if (h.m) this.insp.pushLog((h.by === 'ai' ? 'AI: ' : '› ') + h.m);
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
  relabel() {
    applyI18n(this.root);
    const lv = [0, 1, 2, 3].map((i) => t('lv' + i)); [...this.selLevel.options].forEach((o, i) => { o.textContent = lv[i]; });
    [...this.selMode.options].forEach((o, i) => { o.textContent = t('m' + i); });
    this.labelView();
    if (this.id) { this.h1.textContent = D.title(this.id); const g = D.D.byId.get(this.id); this.sub.textContent = g ? t('cat_' + g.cat) : ''; }
    if (this.G) { this.insp.rulesText(); this.refresh(); } else if (this.status.textContent === '') this.setStatus('');
  }
  focusStage() { (this.v3 ? this.cv3 : this.cv).focus({ preventScroll: true }); }
  /** may a sideways swipe starting at this pointerdown change the game? never over a board hit target or in the 3D orbit area */
  acceptSwipe(e) {
    const r = this.root.getBoundingClientRect();
    if (e.target.closest('button,a,input,select,.settings,.choose')) return false;
    if (e.clientY - r.top < 76 || r.bottom - e.clientY < 20) return true;
    if (this.v3) return e.clientX - r.left < 22 || r.right - e.clientX < 22;
    if (e.target === this.cv && this.S) return hitAt(this.S, ...this.lpos(e)) < 0;
    return true;
  }
}
