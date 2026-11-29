// Extra 3D gestures on top of scene3d.js (which already does drag-orbit, wheel/pinch zoom, two-finger pan, double-tap/dblclick reset):
// two-finger twist = orbit, shake = reset view.
export function enhance3D(cv, st3, opt = {}) {
  const P = new Map();
  let a0 = null, shakeT = 0, motion = false;
  const ang = () => { const [p, q] = [...P.values()]; return Math.atan2(q.y - p.y, q.x - p.x); };
  const reset = () => { clearTimeout(st3.st.pending); st3.st.pending = null; st3.st.lastClick = null; st3.reset(); navigator.vibrate?.(10); opt.onReset && opt.onReset(); };
  cv.addEventListener('pointerdown', (e) => {
    P.set(e.pointerId, { x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, t: performance.now() });
    a0 = P.size === 2 ? ang() : null;
  });
  cv.addEventListener('pointermove', (e) => {
    const p = P.get(e.pointerId); if (!p) return;
    p.x = e.clientX; p.y = e.clientY;
    if (P.size === 2 && a0 != null) {
      const a = ang(); let d = a - a0; if (d > Math.PI) d -= 2 * Math.PI; if (d < -Math.PI) d += 2 * Math.PI;
      if (Math.abs(d) > 0.01) { st3.orbit(d * 150, 0); a0 = a; }
    }
  });
  const up = (e) => { P.delete(e.pointerId); a0 = null; };
  cv.addEventListener('pointerup', up); cv.addEventListener('pointercancel', up);
  // (double-tap / double-click = reset view is already handled inside scene3d.js)
  // shake: two strong accelerations within 700 ms
  const onMotion = (e) => {
    const a = e.accelerationIncludingGravity; if (!a) return;
    const m = Math.hypot(a.x || 0, a.y || 0, a.z || 0);
    if (m > 27) { const n = performance.now(); if (n - shakeT < 700 && n - shakeT > 120) { shakeT = 0; reset(); } else shakeT = n; }
  };
  return {
    // call from a user gesture: iOS asks permission for motion events
    async enableShake() {
      if (motion || typeof DeviceMotionEvent === 'undefined') return;
      try { if (typeof DeviceMotionEvent.requestPermission === 'function' && (await DeviceMotionEvent.requestPermission()) !== 'granted') return; } catch (e) { return; }
      addEventListener('devicemotion', onMotion); motion = true;
    },
    disableShake() { if (motion) { removeEventListener('devicemotion', onMotion); motion = false; } },
  };
}
