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
  // port fidel al `Camera::orbit` din Rust (plafon per eveniment, orizont, valori nefinite ignorate)
  cam3_orbit: (dx, dy) => {
    const cl = (v) => (Number.isNaN(v) ? 0 : Math.min(90, Math.max(-90, v)));
    dx = cl(dx); dy = cl(dy);
    const old = cam.pitch; let p = old + dy * 0.008;
    if (old > 0.03 && p < 0.03) p = 0.03;
    cam = { ...cam, yaw: cam.yaw - dx * 0.008, pitch: Math.min(Math.PI / 2, Math.max(-Math.PI / 2, p)) };
    return JSON.stringify(cam);
  },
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

// ---------- teste adverse ----------
const flushN = (n = 400) => { let i = 0; while (queue.length && i++ < n) { t += 16; queue.shift()(); } assert.ok(i < n, 'bucla de animație trebuie să se oprească'); };
const finiteCam = () => assert.ok(['yaw', 'pitch', 'dist'].every((k) => Number.isFinite(cam[k])), JSON.stringify(cam));
// 1) salt uriaș singur de drag: nu ajunge sub masă
for (const [jx, jy] of [[0, -1e9], [0, -5000], [1e12, -1e12], [-1e9, -300]]) {
  cam = { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 };
  listeners.pointerdown(ev({ pointerId: 7, clientX: 300, clientY: 300 }));
  listeners.pointermove(ev({ pointerId: 7, clientX: 300 + jx, clientY: 300 + jy, timeStamp: t + 1 }));
  listeners.pointerup(ev({ pointerId: 7, clientX: 300 + jx, clientY: 300 + jy, type: 'pointerup' }));
  flushN();
  assert.ok(cam.pitch > 0, `salt (${jx},${jy}) -> pitch ${cam.pitch}`);
  finiteCam();
}
// 2) inerție după o aruncare rapidă în sus: se oprește la masă, nu sub ea
cam = { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 };
listeners.pointerdown(ev({ pointerId: 1, clientX: 300, clientY: 400 }));
for (let i = 1; i <= 4; i++) { t += 4; listeners.pointermove(ev({ pointerId: 1, clientX: 300, clientY: 400 - i * 30, timeStamp: t })); }
listeners.pointerup(ev({ pointerId: 1, clientX: 300, clientY: 280, type: 'pointerup', timeStamp: t }));
flushN();
assert.ok(cam.pitch > 0, 'inerția nu trece sub masă: ' + cam.pitch);
// 3) pointercancel în mijlocul drag-ului
listeners.pointerdown(ev({ pointerId: 3, clientX: 10, clientY: 10 }));
listeners.pointermove(ev({ pointerId: 3, clientX: 90, clientY: 50, timeStamp: t + 8 }));
listeners.pointercancel(ev({ pointerId: 3, type: 'pointercancel' }));
assert.equal(stage.st.drag, false); assert.deepEqual(stage.st.vel, [0, 0]);
const y0 = cam.yaw; listeners.pointermove(ev({ pointerId: 3, clientX: 500, clientY: 500 })); assert.equal(cam.yaw, y0, 'pointer anulat nu mai mișcă camera');
flushN();
// 4) două degete apoi unul; al treilea deget; up fără down; captură pierdută
listeners.pointerdown(ev({ pointerId: 11, pointerType: 'touch', clientX: 100, clientY: 100 }));
listeners.pointerdown(ev({ pointerId: 12, pointerType: 'touch', clientX: 200, clientY: 100 }));
listeners.pointermove(ev({ pointerId: 12, pointerType: 'touch', clientX: 260, clientY: 100 }));
listeners.pointermove(ev({ pointerId: 11, pointerType: 'touch', clientX: 60, clientY: 90 }));
listeners.pointerup(ev({ pointerId: 12, pointerType: 'touch', type: 'pointerup' }));
listeners.pointermove(ev({ pointerId: 11, pointerType: 'touch', clientX: 80, clientY: 95 }));
listeners.pointerdown(ev({ pointerId: 13, pointerType: 'touch', clientX: 5, clientY: 5 }));
listeners.pointerup(ev({ pointerId: 99, type: 'pointerup' }));
listeners.lostpointercapture({ pointerId: 13 });
listeners.pointerup(ev({ pointerId: 11, pointerType: 'touch', type: 'pointerup' }));
assert.equal(stage.st.drag, false, 'după ridicarea tuturor degetelor nu rămâne drag');
flushN(); finiteCam();
// 5) rotiță ostilă
for (const d of [1e12, -1e12, NaN, Infinity, -Infinity, 0, undefined, 5]) for (const m of [0, 1, 2, 7]) listeners.wheel({ deltaY: d, deltaMode: m, preventDefault() {} });
flushN(); finiteCam();
assert.ok(cam.dist > 0 && Number.isFinite(cam.dist));
// 6) pointer cu coordonate nefinite
listeners.pointerdown(ev({ pointerId: 20, clientX: NaN, clientY: 3 }));
listeners.pointerdown(ev({ pointerId: 21, clientX: 1, clientY: 1 }));
listeners.pointermove(ev({ pointerId: 21, clientX: Infinity, clientY: NaN, timeStamp: NaN }));
listeners.pointermove(ev({ pointerId: 21, clientX: 50, clientY: 50, timeStamp: NaN }));
listeners.pointerup(ev({ pointerId: 21, type: 'pointerup', clientX: NaN }));
flushN(); finiteCam();
// 7) redimensionare la 0x0 / valori ostile
for (const [cw, rw, gh] of [[0, 0, NaN], [0, 0, 0], [1e9, 1e9, 1e9], [-5, -5, -5], [NaN, NaN, NaN]]) {
  cv.parentElement.clientWidth = cw; cv.getBoundingClientRect = () => ({ left: 0, top: 0, width: rw, height: rw });
  stage.render(); flushN();
  assert.ok(cv.width >= 1 && cv.width <= 4096 * 3 && cv.height >= 1 && cv.height <= 4096 * 3 && Number.isFinite(cv.width + cv.height), `canvas ${cv.width}x${cv.height}`);
  listeners.pointerdown(ev({ pointerId: 30, clientX: 5, clientY: 5 })); listeners.pointerup(ev({ pointerId: 30, clientX: 5, clientY: 5, type: 'pointerup' }));
}
cv.parentElement.clientWidth = 500; cv.getBoundingClientRect = () => ({ left: 0, top: 0, width: 500, height: 375 });
// 8) spam de tastatură (inclusiv taste necunoscute) — camera rămâne finită și deasupra mesei cu săgețile
cam = { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 };
const keys = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', '+', '-', '=', '_', '0', 'Escape', 'x', undefined, ''];
for (let i = 0; i < 3000; i++) listeners.keydown({ key: keys[i % keys.length], shiftKey: i % 7 === 0, preventDefault() {} });
flushN(); finiteCam();
cam = { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 };
for (let i = 0; i < 200; i++) listeners.keydown({ key: 'ArrowUp', preventDefault() {} });
assert.ok(cam.pitch > 0, 'săgeata în sus nu trece sub masă: ' + cam.pitch);
flushN();
// 8b) click amânat + stop() (3D ascuns în 2D): clickul nu mai poate juca o mutare după ascundere
log.length = 0; results.length = 0;
listeners.pointerdown(ev({ pointerId: 40, clientX: 111, clientY: 99 })); listeners.pointerup(ev({ pointerId: 40, clientX: 111, clientY: 99, type: 'pointerup' }));
stage.stop();
await new Promise((r) => setTimeout(r, 320)); flush();
assert.ok(!log.some((l) => l[0] === 'click') && results.length === 0, 'click amânat anulat de stop()');
// 8c) deget rămas apăsat + stop(): după stop nu rămâne deget fantomă (drag/pinch)
listeners.pointerdown(ev({ pointerId: 41, pointerType: 'touch', clientX: 10, clientY: 10 }));
stage.stop();
assert.equal(stage.st.drag, false);
const yy = cam.yaw; listeners.pointermove(ev({ pointerId: 41, pointerType: 'touch', clientX: 200, clientY: 10 })); assert.equal(cam.yaw, yy, 'pointer anulat de stop() nu mai mișcă camera');
// canvasul funcționează din nou după stop()
listeners.pointerdown(ev({ pointerId: 42, clientX: 50, clientY: 50 })); listeners.pointermove(ev({ pointerId: 42, clientX: 90, clientY: 50, timeStamp: t + 8 }));
assert.notEqual(cam.yaw, yy, 'orbita revine după stop()');
listeners.pointerup(ev({ pointerId: 42, clientX: 90, clientY: 50, type: 'pointerup' }));
flushN(); finiteCam();
// 9) fără Match: nimic nu crapă
const stage2 = createStage3({ ...cv, addEventListener() {} }, { getMatch: () => null, onResult() {}, raf: () => 1, caf() {}, now: () => 0 });
stage2.render(); stage2.orbit(1, 1); stage2.zoom(2); stage2.pan(1, 1); stage2.reset(); stage2.draw();
console.log('scene3d: OK (' + stage.st.draws + ' cadre)');
process.exit(0);
