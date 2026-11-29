// The board stage: 2D canvas (scene.js + scene_fx.js) and 3D canvas (scene3d.js) of the site, same wiring as docs/play/index.html,
// but fitted to the available box (the stage fills the screen) and with the extra 3D gestures.
import { drawScene, hitAt } from '../../../play/scene.js';
import { createStage, hitNear, prefersReducedMotion } from '../../../play/scene_fx.js';
import { createStage3 } from '../../../play/scene3d.js';
import { enhance3D } from './gestures.js';

export function makeStage(host, cv, cv3, o) {
  let S = null, hov = -1, v3 = false, k = 1, building = false;
  const st2 = createStage(cv, { getAnim: o.getAnim, getHc: o.getHc, onActivate: (i) => activate(i), onFocus: (i, h) => o.onFocus && o.onFocus(h.l || h.t || '') });
  const st3 = createStage3(cv3, { getMatch: () => (o.getGame() ? o.getGame().raw : null), getDark: o.getDark, getAnim: o.getAnim, canClick: () => !!o.getGame() && !o.busy(), onResult: (r) => o.onResult(r, -1), getHeight: () => Math.max(240, host.clientHeight) });
  const gx = enhance3D(cv3, st3, { onReset: o.onReset });
  const size = () => [Math.max(200, host.clientWidth), Math.max(200, host.clientHeight)];
  function paint2() {
    const g = o.getGame(); if (!g) return;
    cv.hidden = false; cv3.hidden = true; st3.stop();
    const [W, H] = size();
    let w = Math.max(260, Math.min(1100, W));
    try {
      S = g.scene(w, o.getDark(), o.title());
      if (S.h > H) { w = Math.max(240, Math.floor(w * H / S.h)); S = g.scene(w, o.getDark(), o.title()); }
    } catch (e) { console.error(e); S = null; o.onFail && o.onFail(e); return; }
    k = Math.min(1, W / S.w, H / S.h);
    const dpr = window.devicePixelRatio || 1;
    cv.width = Math.round(S.w * dpr); cv.height = Math.round(S.h * dpr);
    cv.style.width = Math.floor(S.w * k) + 'px'; cv.style.height = Math.floor(S.h * k) + 'px';
    cv.setAttribute('aria-label', o.label2());
    cv.__S = S; cv.__k = k;   // read by tools/site/test_redesign_B.mjs to click real hit zones
    st2.setScene(S);
  }
  function paint3() { cv.hidden = true; cv3.hidden = false; cv3.setAttribute('aria-label', o.label3()); st3.sync(); st3.render(); }
  function blank() { for (const c of [cv, cv3]) { const x = c.getContext('2d'); if (x) x.clearRect(0, 0, c.width, c.height); } }
  function paint() { if (!o.getGame()) return; if (o.curtained && o.curtained()) { st3.stop(); S = null; blank(); return; } if (v3) paint3(); else paint2(); }
  function redraw() { if (!S || v3) return; st2.hover = hov; st2.render(); }
  function lpos(e) { const r = cv.getBoundingClientRect(); return [(e.clientX - r.left) * (S.w / r.width), (e.clientY - r.top) * (S.h / r.height)]; }
  function activate(h) {
    if (!S || !o.getGame() || o.busy()) return;
    if (h < 0 || !S.hits[h]) { o.getGame().reset(); o.onClear(); paint(); return; }
    o.onResult(o.getGame().click(h), h);
  }
  cv.addEventListener('pointermove', (e) => { if (!S) return; const [x, y] = lpos(e); const h = hitAt(S, x, y); if (h !== hov) { hov = h; cv.style.cursor = h >= 0 ? 'pointer' : 'default'; redraw(); } });
  cv.addEventListener('pointerleave', () => { hov = -1; redraw(); });
  cv.addEventListener('pointerdown', (e) => {
    if (!S || !o.getGame() || o.busy()) return;
    const [x, y] = lpos(e); const tol = (e.pointerType === 'touch' ? 18 : 0) / k;
    const h = hitNear(S, x, y, tol); st2.pressed = h; st2.render();
    activate(h < 0 ? -1 : h);
  });
  const unpress = () => { if (st2.pressed >= 0) { st2.pressed = -1; st2.render(); } };
  cv.addEventListener('pointerup', unpress); cv.addEventListener('pointercancel', unpress);
  let rz = 0; new ResizeObserver(() => { clearTimeout(rz); rz = setTimeout(paint, 100); }).observe(host);
  return {
    paint, st2, st3, scene: () => S, is3: () => v3,
    set3(on) { v3 = on; if (on) gx.enableShake(); else { gx.disableShake(); st3.stop(); } paint(); },
    reset() { st2.reset(); S = null; },
    reset3: () => st3.reset(), top3: () => st3.top(),
    focus() { (v3 ? cv3 : cv).focus({ preventScroll: true }); },
  };
}
