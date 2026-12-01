// Headless tests (fake canvas context): (1) the 2D view is a FLAT board (scene.flat: no shadows / gradients, solid symbols) and
// differs from the 3D renderer; (2) the 3D stage re-fits the default camera on game start and on resize until the user touches the view,
// and "reset" goes back to the fitted camera. Run: node tools/site/test_scene_flat.mjs   (also in CI, job web)
import assert from 'node:assert/strict';
import { drawScene, pixelRatio } from '../../docs/play/scene.js';
import { touchTol, hitNear } from '../../docs/play/scene_fx.js';
import { createStage3 } from '../../docs/play/scene3d.js';

function fakeCtx() {
  const calls = [];
  const grad = { addColorStop() {} };
  const c = new Proxy({}, {
    get(t, k) {
      if (k === 'calls') return calls;
      if (k === 'createLinearGradient' || k === 'createRadialGradient') return (...a) => { calls.push([k, ...a]); return grad; };
      if (k in t) return t[k];
      return (...a) => { calls.push([k, ...a]); };
    },
    set(t, k, v) { t[k] = v; calls.push(['=' + String(k), v]); return true; },
  });
  return c;
}
const mk = ['#2e9e6a', '#e8b43a', '#c8832a', '#231c12', '#7a6b52'];
const mkScene = (flat) => ({
  w: 300, h: 200, bg: flat ? '#fbf8f1' : ['v', '#f3ecde', '#e9dfc9'], flat, mk,
  items: [
    ['rect', 10, 10, 280, 180, 12, ['v', '#fbf6ea', '#e9dfc9'], ['#cdbf9f', 1], flat ? 0 : 6],
    ['token', 60, 60, 20, 'disc', '#f4efe4', '', 'h'],
    ['token', 120, 60, 20, 'piece', '#2a2118', 'K', 'n'],
    ['token', 180, 60, 20, 'hex', '#b3261e', '3', 's'],
    ['card', 20, 100, 44, 62, { k: 'std', r: 'K', s: 'H', d: 'fr' }, 'n'],
    ['card', 80, 100, 44, 62, { k: 'back' }, 'n'],
    ['die', 140, 100, 40, 5, 'n', '#ffffff'],
    ['domino', 200, 100, 24, 48, 3, 6, 'l'],
    ['gauge', 20, 175, 120, 10, 3, 5, '#1f6f5c', 'HP'],
    ['panel', 150, 20, 130, 30, 'Panel', ['v', '#fbf6ea', '#e9dfc9']],
  ],
  hits: [],
});
const draw = (flat) => { const c = fakeCtx(); drawScene(c, mkScene(flat), { scale: 1 }); return c.calls; };
const names = (calls) => calls.map((x) => x[0]);
const flat = draw(true), skeu = draw(false);
// flat: nothing is shaded
assert.ok(!names(flat).includes('createRadialGradient'), 'flat: no radial gradient (token gloss / coin)');
assert.ok(!flat.some((x) => x[0] === '=shadowBlur' && x[1] > 0), 'flat: no drop shadows');
// the skeuomorphic scene does use them (so 2D flat really differs)
assert.ok(names(skeu).includes('createRadialGradient'), 'skeuomorphic: token gloss');
assert.ok(skeu.some((x) => x[0] === '=shadowBlur' && x[1] > 0), 'skeuomorphic: shadows');
// flat draws the same item kinds (glyph, rank text, pips) with solid fills
assert.ok(flat.some((x) => x[0] === 'fillText' && x[1] === 'K'), 'flat token glyph');
assert.ok(flat.some((x) => x[0] === 'fillText' && x[1] === 'K'), 'flat card rank');
assert.ok(names(flat).filter((n) => n === 'arc').length >= 6, 'flat: discs + pips');
assert.notDeepEqual(names(flat), names(skeu));

// ---- 3D stage: auto-fit
const listeners = {};
const ctx = fakeCtx();
const cv = {
  width: 0, height: 0, style: {}, parentElement: { clientWidth: 500 },
  getContext: () => ctx, getBoundingClientRect: () => ({ left: 0, top: 0, width: 500, height: 375 }),
  addEventListener: (t, f) => { listeners[t] = f; }, setPointerCapture() {},
};
let cam = { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 };
let aspect = 1.0;   // pretend home pitch depends on the viewport aspect: portrait -> higher
const homeFor = (w, h) => ({ yaw: 0, pitch: 0.8 + Math.min(0.4, Math.max(0, (h / w - 0.6) * 0.5)), dist: 1, px: 0, py: 3 });
const fits = [];
const frame = { w: 400, h: 300, bg: [[1, 2, 3, 255], [4, 5, 6, 255]], ops: [['p', [0, 0, 50, 0, 50, 50], [200, 10, 10, 255], 0]] };
const mkMatch = () => ({
  scene3d_json: (w, h) => JSON.stringify({ ...frame, w, h }), scene3d_click: () => '{"a":"pick"}',
  cam3_orbit: (dx, dy) => { cam = { ...cam, yaw: cam.yaw - dx * 0.008, pitch: cam.pitch + dy * 0.008 }; return JSON.stringify(cam); },
  cam3_zoom: (f) => { cam = { ...cam, dist: cam.dist * f }; return JSON.stringify(cam); },
  cam3_pan: () => JSON.stringify(cam),
  cam3_home: (w, h) => JSON.stringify(homeFor(w, h)),
  cam3_fit: (w, h) => { fits.push([w, h]); cam = homeFor(w, h); return JSON.stringify(cam); },
  cam3_reset: () => { cam = homeFor(500, st.h); return JSON.stringify(cam); },
  cam3_preset: (top) => { cam = { ...cam, pitch: top ? 1.5708 : -1.5708 }; return JSON.stringify(cam); },
  cam3_json: () => JSON.stringify(cam),
});
let M = mkMatch(), H = 375;
const queue = []; let t = 0;
const stage = createStage3(cv, { getMatch: () => M, getDark: () => false, getAnim: () => false, onResult() {}, getHeight: () => H, raf: (f) => { queue.push(f); return queue.length; }, caf() {}, now: () => t });
const st = stage.st;
const flush = () => { let i = 0; while (queue.length && i++ < 200) { t += 16; queue.shift()(); } };
stage.render(); flush();
assert.equal(fits.length, 1, 'fit on the first frame');
assert.ok(Math.abs(cam.pitch - homeFor(500, 375).pitch) < 1e-9);
stage.render(); flush();
assert.equal(fits.length, 1, 'no refit when nothing changed');
// resize (new viewport height) -> refit
H = 700; stage.render(); flush();
assert.equal(fits.length, 2, 'refit on resize');
assert.ok(cam.pitch > homeFor(500, 375).pitch, 'portrait viewport -> higher pitch');
// the user zooms: the camera is left alone (no refit), even after a resize
stage.zoom(0.8); flush();
const keep = { ...cam };
H = 500; stage.render(); flush();
assert.equal(fits.length, 2, 'no refit after user zoom');
assert.deepEqual(cam, keep);
// reset: back to the fitted camera and fitting resumes
stage.reset(); flush(); flush();
assert.equal(st.user, false);
assert.ok(Math.abs(cam.pitch - homeFor(500, 500).pitch) < 1e-9 && cam.dist === 1);
H = 300; stage.render(); flush();
assert.equal(fits.length, 3, 'refit after reset');
// a new game (new Match object) -> the camera is fitted again, even after the user had moved it
stage.orbit(30, 10); flush(); assert.equal(st.user, true);
M = mkMatch(); stage.render(); flush();
assert.equal(st.user, false); assert.equal(fits.length, 4, 'refit on game start');

// ---- pixel ratio: devicePixelRatio capped and limited by a pixel budget (low-end phones), never below 1
globalThis.window = { devicePixelRatio: 3 };
assert.equal(pixelRatio(300, 300), 2.5, 'cap 2.5');
assert.ok(pixelRatio(1920, 1080) * pixelRatio(1920, 1080) * 1920 * 1080 <= 3.3e6, 'pixel budget (full HD canvas at dpr 3)');
assert.equal(pixelRatio(4000, 4000), 1, 'never below 1');
assert.ok(pixelRatio(300, 300, { q: 0.5 }) < 1.3, 'adaptive quality lowers it');
window.devicePixelRatio = 1; assert.equal(pixelRatio(500, 500), 1);
delete globalThis.window;
// ---- touch tolerance: 24 CSS px converted to scene units; the nearest zone within it wins, a far tap hits nothing
assert.equal(touchTol({ w: 600 }, 300, 24), 48); assert.equal(touchTol({ w: 600 }, 0, 24), 24);
const dense = { hits: [{ s: ['c', 100, 100, 8] }, { s: ['c', 118, 100, 8] }, { s: ['c', 136, 100, 8] }] };

assert.equal(hitNear(dense, 122, 104, 20), 1, 'finger between dense points -> the closest one');
assert.equal(hitNear(dense, 300, 300, 20), -1, 'far tap hits nothing');

// ---- adaptive quality of the 3D stage: slow frames while dragging lower the resolution factor (never below 0.5), fast ones do not
{
  const L = {}; let tt = 0, slowMs = 30;
  const cv2 = { width: 0, height: 0, style: {}, parentElement: { clientWidth: 500 }, getContext: () => fakeCtx(), getBoundingClientRect: () => ({ left: 0, top: 0, width: 500, height: 375 }), addEventListener: (t, f) => { L[t] = f; }, setPointerCapture() {} };
  const q2 = []; const stg = createStage3(cv2, { getMatch: () => mkMatch(), getDark: () => false, getAnim: () => true, onResult() {}, getHeight: () => 375, raf: (f) => { q2.push(f); return q2.length; }, caf() {}, now: () => (tt += slowMs) });
  L.pointerdown({ pointerId: 1, pointerType: 'touch', button: 0, clientX: 10, clientY: 10 });
  for (let i = 0; i < 60; i++) { stg.render(); let n = 0; while (q2.length && n++ < 3) q2.shift()(); }
  assert.ok(stg.st.q < 1 && stg.st.q >= 0.5, 'slow frames lower the quality: ' + stg.st.q);
  slowMs = 1; const q0 = stg.st.q; for (let i = 0; i < 60; i++) { stg.render(); let n = 0; while (q2.length && n++ < 3) q2.shift()(); }
  assert.equal(stg.st.q, q0, 'fast frames keep it');
}
console.log('test_scene_flat ok');