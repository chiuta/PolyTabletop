// Test headless pentru docs/play/scene3d.js: context canvas fals + cadru de probă. Rulare: node tools/site/test_scene3d.mjs
import assert from 'node:assert/strict';
import { drawFrame, createStage3 } from '../../docs/play/scene3d.js';

function fakeCtx() {
  const calls = [];
  const c = new Proxy({}, {
    get(t, k) {
      if (k === 'calls') return calls;
      if (k === 'createLinearGradient') return () => ({ addColorStop() {} });
      if (k in t) return t[k];
      return (...a) => { calls.push([k, ...a]); };
    },
    set(t, k, v) { t[k] = v; calls.push(['=' + String(k), v]); return true; },
  });
  return c;
}
const frame = {
  w: 400, h: 300, bg: [[10, 20, 30, 255], [40, 50, 60, 255]],
  ops: [
    ['s', [10, 10, 60, 10, 60, 60, 10, 60], 90, 6],
    ['p', [0, 0, 50, 0, 50, 50], [200, 10, 10, 255], [[0, 0, 0, 255], 1.5]],
    ['p', [0, 0, 1, 1], [1, 1, 1, 255], 0],
    ['e', 100, 100, 20, 10, 0.3, [10, 200, 10, 255], 0],
    ['e', 100, 100, 0, 10, 0, [10, 200, 10, 255], 0],
    ['t', 50, 50, 'Ab', 14, [255, 255, 255, 255], 1, 1, 0.2, 0.1, 1],
  ],
};
const ctx = fakeCtx();
const n = drawFrame(ctx, frame, 2);
const names = ctx.calls.map((c) => c[0]);
assert.equal(n, 4, 'poligon + elipsa + text + umbra desenate, degeneratele omise');
for (const k of ['fillRect', 'ellipse', 'fillText', 'rotate', 'transform', 'stroke', 'fill', 'translate']) assert.ok(names.includes(k), k);
assert.equal(ctx.calls.find((c) => c[0] === 'fillText')[1], 'Ab');
assert.ok(ctx.calls.some((c) => c[0] === '=shadowBlur' && c[1] === 12), 'shadowBlur scalat cu dpr');
assert.deepEqual(ctx.calls.find((c) => c[0] === 'transform').slice(1), [1, 0, 0.1, 1, 0, 0]);

// scena interactivă cu un Match fals
const listeners = {};
const cv = {
  width: 0, height: 0, style: {}, parentElement: { clientWidth: 500 },
  getContext: () => ctx,
  getBoundingClientRect: () => ({ left: 0, top: 0, width: 500, height: 375 }),
  addEventListener: (t, f) => { listeners[t] = f; },
  setPointerCapture() {},
};
let cam = { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 };
const log = [];
const M = {
  scene3d_json: (w, h, yaw, pitch, dist) => { log.push(['json', w, h]); return JSON.stringify({ ...frame, w, h }); },
  scene3d_click: (x, y) => { log.push(['click', x, y]); return '{"a":"pick"}'; },
  cam3_orbit: (dx, dy) => { cam = { ...cam, yaw: cam.yaw - dx * 0.008, pitch: cam.pitch + dy * 0.008 }; return JSON.stringify(cam); },
  cam3_zoom: (f) => { cam = { ...cam, dist: cam.dist * f }; return JSON.stringify(cam); },
  cam3_pan: () => JSON.stringify(cam),
  cam3_reset: () => { cam = { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 }; return JSON.stringify(cam); },
  cam3_preset: (top) => { cam = { ...cam, pitch: top ? 1.5708 : -1.5708 }; return JSON.stringify(cam); },
  cam3_json: () => JSON.stringify(cam),
};
const queue = [];
let t = 0;
const results = [];
const stage = createStage3(cv, {
  getMatch: () => M, getDark: () => true, getAnim: () => false, onResult: (r) => results.push(r),
  raf: (f) => { queue.push(f); return queue.length; }, caf: () => {}, now: () => t,
});
const flush = () => { while (queue.length) { t += 16; queue.shift()(); } };
stage.render(); flush();
assert.equal(cv.width, 500); assert.equal(cv.height, Math.max(240, 375));
assert.ok(log.some((l) => l[0] === 'json' && l[1] === 500));
const ev = (o) => ({ pointerId: 1, pointerType: 'mouse', button: 0, clientX: 0, clientY: 0, timeStamp: t, preventDefault() {}, ...o });
// orbită
listeners.pointerdown(ev({ clientX: 100, clientY: 100 }));
listeners.pointermove(ev({ clientX: 140, clientY: 120, timeStamp: t + 8 }));
assert.ok(Math.abs(cam.yaw + 40 * 0.008) < 1e-9, 'yaw din drag');
listeners.pointerup(ev({ clientX: 140, clientY: 120, type: 'pointerup' }));
flush();
// zoom cu rotița
const d0 = cam.dist; listeners.wheel({ deltaY: -100, deltaMode: 0, preventDefault() {} }); flush();
assert.ok(cam.dist < d0, 'wheel apropie');
// tastatură
listeners.keydown({ key: 't', preventDefault() {} }); flush();
assert.ok(Math.abs(cam.pitch - 1.5708) < 1e-6, 'T = vedere de sus');
listeners.keydown({ key: '0', preventDefault() {} }); flush();
assert.equal(cam.pitch, 0.95);
// click fără drag -> scene3d_click (după fereastra dublu-click)
log.length = 0;
listeners.pointerdown(ev({ clientX: 250, clientY: 187 })); listeners.pointerup(ev({ clientX: 250, clientY: 187, type: 'pointerup' }));
await new Promise((r) => setTimeout(r, 300)); flush();
assert.ok(log.some((l) => l[0] === 'click' && l[1] === 250 && l[2] === 187), 'click -> scene3d_click');
assert.deepEqual(results[0], { a: 'pick' });
// dublu-click = reset fără click
log.length = 0; cam.pitch = 0.2;
listeners.dblclick({ preventDefault() {} }); flush();
assert.equal(cam.pitch, 0.95);
assert.ok(!log.some((l) => l[0] === 'click'));
console.log('scene3d: OK (' + stage.st.draws + ' cadre)');
process.exit(0);
