// Pointer gestures without any library: draggable bottom sheets (swipe down to close) and sideways swipe between games.
import { reduced } from './dom.js';

/** Drag `sheet` down by its `handle`; release past 25 % of the height or with a fast flick closes it. The transition itself is CSS (spring). */
export function dragSheet(sheet, handle, onClose) {
  let y0 = 0, id = null, h = 1, t0 = 0, dy = 0;
  handle.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    id = e.pointerId; y0 = e.clientY; t0 = e.timeStamp; dy = 0; h = sheet.getBoundingClientRect().height || 1;
    handle.setPointerCapture(id); sheet.classList.add('dragging');
  });
  handle.addEventListener('pointermove', (e) => {
    if (e.pointerId !== id) return;
    dy = Math.max(0, e.clientY - y0);
    sheet.style.transform = `translateY(${dy}px)`;
  });
  const end = (e) => {
    if (e.pointerId !== id) return;
    id = null; sheet.classList.remove('dragging'); sheet.style.transform = '';
    const v = dy / Math.max(1, e.timeStamp - t0);
    if (dy > h * 0.25 || (dy > 24 && v > 0.6)) onClose();
  };
  handle.addEventListener('pointerup', end);
  handle.addEventListener('pointercancel', end);
}

/** Swipe up from a thin zone opens the game sheet. */
export function swipeUp(zone, onUp) {
  let y0 = 0, x0 = 0, id = null;
  zone.addEventListener('pointerdown', (e) => { id = e.pointerId; y0 = e.clientY; x0 = e.clientX; });
  zone.addEventListener('pointerup', (e) => {
    if (e.pointerId !== id) return; id = null;
    if (y0 - e.clientY > 36 && Math.abs(e.clientX - x0) < 80) onUp();
  });
  zone.addEventListener('pointercancel', () => { id = null; });
}

/**
 * Horizontal swipe on `surface`. `accept(e)` decides, on pointerdown, whether a swipe may start here (so that board taps and 3D orbit
 * are never hijacked). cb(dir): dir = +1 for "next" (swipe toward the inline-start side, i.e. left in LTR, right in RTL).
 */
export function swipeSides(surface, accept, cb) {
  let s = null;
  surface.addEventListener('pointerdown', (e) => {
    s = (e.pointerType === 'touch' || e.pointerType === 'pen') && accept(e) ? { id: e.pointerId, x: e.clientX, y: e.clientY, t: e.timeStamp } : null;
  });
  surface.addEventListener('pointerup', (e) => {
    if (!s || e.pointerId !== s.id) return;
    const dx = e.clientX - s.x, dy = e.clientY - s.y, dt = e.timeStamp - s.t; s = null;
    if (Math.abs(dx) > 72 && Math.abs(dx) > 2 * Math.abs(dy) && dt < 700) {
      const rtl = document.documentElement.dir === 'rtl';
      cb((dx < 0) !== rtl ? 1 : -1);
    }
  });
  surface.addEventListener('pointercancel', () => { s = null; });
}

/** Spring-ish focus helper used when panels open (respects reduced motion). */
export const focusSoon = (n) => { if (n) setTimeout(() => n.focus({ preventScroll: true }), reduced() ? 0 : 60); };
