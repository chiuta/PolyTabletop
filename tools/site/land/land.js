/* PolyTabletop first page behaviour: lazy 3D stage, play links, OS detection, counters, carousel, reveal. No dependencies, no network except games.json on "Random game". */
(function () {
'use strict';
var d = document, root = d.documentElement, $ = function (s, r) { return (r || d).querySelector(s); }, $$ = function (s, r) { return Array.prototype.slice.call((r || d).querySelectorAll(s)); };
var LS = { get: function (k) { try { return localStorage.getItem(k); } catch (e) { return null; } }, set: function (k, v) { try { localStorage.setItem(k, v); } catch (e) {} } };
var mq = matchMedia('(prefers-reduced-motion: reduce)'), hero = $('#top.lp-hero'); if (!hero) return;
var me = d.currentScript && d.currentScript.src, base = me ? me.replace(/land\.js(\?.*)?$/, '') : '/assets/';
var lang = function () { return root.lang || hero.dataset.lang || 'en'; };
root.classList.add('lp-js');
var userMotion = LS.get('ptt_motion'), calm = userMotion === 'off' || (userMotion === null && (window.PTX && window.PTX.get ? !!window.PTX.get('rm') : mq.matches));
if (calm) root.classList.add('lp-nomo');
function T(k, fb) { return (window.PT_L && window.PT_L[k]) || fb; }
// ---- play links
var PLAY = hero.dataset.play, last = LS.get('ptt_last');
if (last && !/^[a-z0-9_]{1,40}$/.test(last)) last = null;
function href(id) { return PLAY + '?g=' + encodeURIComponent(id) + '&lang=' + encodeURIComponent(lang()); }
function wirePlay() {
  var p = $('#lp-play'), c = $('#lp-cont'), ch = $('#lp-chess');
  if (p) p.href = href(last || 'chess');
  if (ch) ch.href = href('chess');
  if (c) { c.href = href(last || 'chess'); c.hidden = !last || last === 'chess'; }
}
wirePlay();
['#lp-play', '#lp-chess', '#lp-cont'].forEach(function (s) {
  var a = $(s); if (a) a.addEventListener('click', function () { var m = /[?&]g=([^&]+)/.exec(a.getAttribute('href')); if (m) LS.set('ptt_last', decodeURIComponent(m[1])); });
});
var rnd = $('#lp-rand');
if (rnd) rnd.addEventListener('click', function (e) {
  e.preventDefault();
  fetch(hero.dataset.games).then(function (r) { return r.json(); }).then(function (g) { var id = g[Math.floor(Math.random() * g.length)][0]; LS.set('ptt_last', id); location.href = href(id); }, function () { location.href = href('chess'); });
});
// ---- OS detection: highlight the right download card
(function () {
  var ua = (navigator.userAgentData && navigator.userAgentData.platform || navigator.platform || '') + ' ' + (navigator.userAgent || ''),
    os = /android|iphone|ipad|ipod/i.test(ua) ? '' : /win/i.test(ua) ? 'win' : /mac/i.test(ua) ? 'mac' : /linux|x11|cros/i.test(ua) ? 'linux' : '';
  var card = os && $('.lp-os[data-os="' + os + '"]'); if (!card) return;
  card.classList.add('is-rec'); var b = $('.lp-badge', card); if (b) b.hidden = false;
  var dl = $('#lp-dl'), a = $('a.lp-btn', card); if (dl && a) dl.href = a.href;
})();
// ---- reveal on scroll + counters
var io = 'IntersectionObserver' in window ? new IntersectionObserver(function (es) {
  es.forEach(function (e) { if (!e.isIntersecting) return; var t = e.target; t.classList.add('lp-in'); io.unobserve(t); if (t.matches('.lp-stats ul')) count(t); });
}, { rootMargin: '0px 0px -8% 0px' }) : null;
$$('.lp-sec>.lp-wrap,.lp-track,.lp-stats ul').forEach(function (e) { if (io) io.observe(e); else e.classList.add('lp-in'); });
function count(ul) {
  if (calm) return;
  $$('b[data-n]', ul).forEach(function (b) {
    var to = +b.dataset.n, t0 = performance.now(), dur = 1400; if (!to) return;
    (function step(now) { var k = Math.min(1, (now - t0) / dur), e = 1 - Math.pow(1 - k, 3); b.textContent = Math.round(to * e); if (k < 1) requestAnimationFrame(step); })(t0);
  });
}
// ---- horizontal strips (categories carousel + language ribbon): native touch / trackpad scrolling is never intercepted (touch-action pan-x pan-y in CSS, no touch handlers),
// plus mouse drag, arrow keys, prev / next buttons and a gentle seamless auto-scroll over cloned items (3 identical sets: the position is kept inside the middle one).
// Auto-scroll runs only while: motion is on, the strip is on screen, the tab is visible, no pointer is down or hovering, no keyboard focus is inside and ~4 s passed since the last interaction.
var strips = [], carBtn = $('.lp-carctl [data-car=play]'), carOn = !calm, IDLE = 4000;
function carLabel() {
  if (!carBtn) return;
  var l = carOn ? T('lp_pause', carBtn.dataset.off) : T('lp_resume', carBtn.dataset.on);
  carBtn.setAttribute('aria-label', l); carBtn.title = l; carBtn.classList.toggle('is-paused', !carOn);
}
function makeStrip(ul, speed, rowsMin) {
  var kids = Array.prototype.slice.call(ul.children), n = kids.length; if (n < 2) return null;
  var S = { ul: ul }, D = 1, P = 0, ok = false, down = false, hover = false, focus = false, vis = false, idleAt = 0, pos = 0, synced = false, ours = null, raf = 0, prevT = 0, kT = 0, wT = 0, drag = null, hushClick = false;
  function clone(li) {
    var c = li.cloneNode(true); c.setAttribute('data-clone', ''); c.setAttribute('aria-hidden', 'true'); c.removeAttribute('id');
    $$('a,button,[tabindex]', c).forEach(function (a) { a.tabIndex = -1; if (a.dataset.lpLang) { a.dataset.cloneLang = a.dataset.lpLang; a.removeAttribute('data-lp-lang'); } });
    return c;
  }
  // clones exist ONLY while the real items need more than one row of width (single-row horizontal scroller that loops); when everything fits (wide screens) there are no clones, no auto-scroll, each item shows once
  var cloned = false, copies = [];
  function setClones(on) {
    if (on === cloned) return; cloned = on;
    if (on) { kids.forEach(function (li) { var c = clone(li); copies.push(c); ul.insertBefore(c, kids[0]); }); kids.forEach(function (li) { var c = clone(li); copies.push(c); ul.appendChild(c); }); }
    else { copies.forEach(function (c) { if (c.parentNode) c.parentNode.removeChild(c); }); copies = []; }
  }
  function dirOf() { return getComputedStyle(ul).direction === 'rtl' ? -1 : 1; }
  function measure() {
    D = dirOf();
    if (rowsMin && window.matchMedia('(min-width:' + rowsMin + 'px)').matches) {   // wide screen: plain wrapped rows, every item exactly once (no clones, no scroller)
      setClones(false); ok = false; ul.classList.add('lp-rows'); ul.classList.remove('lp-loop', 'lp-fit'); ul.scrollLeft = 0; return;
    }
    ul.classList.remove('lp-rows');
    var cs = getComputedStyle(ul), gap = parseFloat(cs.columnGap) || 0, r0 = kids[0].getBoundingClientRect(), r1 = kids[n - 1].getBoundingClientRect();
    if (!r0.width) return;   // hidden / not laid out
    P = Math.max(r0.right, r1.right) - Math.min(r0.left, r1.left) + gap;
    var want = P >= ul.clientWidth + 8; ok = want;
    if (want !== cloned) { var vp = D * ul.scrollLeft; setClones(want); if (want) write(P + (vp > 0 ? vp % P : 0)); else write(0); }
    ul.classList.toggle('lp-loop', cloned); ul.classList.toggle('lp-fit', !cloned && ul.scrollWidth <= ul.clientWidth + 1);
    if (S.onmeasure) S.onmeasure(cloned);
    // keep the visual position when the geometry changes: land in the middle set
    var p = D * ul.scrollLeft; if (ok && (p < P || p >= 2 * P)) { var q = ((p % P) + P) % P; write(P + q); }
  }
  function write(p) { synced = false; ul.scrollLeft = D * p; ours = ul.scrollLeft; }
  function wrap() { if (!ok) return; var p = D * ul.scrollLeft; if (p >= 2 * P) write(p - P); else if (p < P) write(p + P); }
  function touchIdle(ms) { idleAt = performance.now() + (ms || IDLE); clearTimeout(kT); kT = setTimeout(kick, (ms || IDLE) + 60); }
  function can() { return carOn && ok && vis && !d.hidden && !down && !hover && !focus && performance.now() >= idleAt; }
  function kick() { if (!raf && can()) { prevT = 0; raf = requestAnimationFrame(tick); } }
  function tick(t) {
    raf = 0; if (!can()) { synced = false; return; }
    var dt = Math.min(64, t - (prevT || t)); prevT = t;
    if (!synced) { pos = D * ul.scrollLeft; synced = true; }
    pos += speed * dt / 1000; if (pos >= 2 * P) pos -= P;
    ul.scrollLeft = D * pos; ours = ul.scrollLeft;
    raf = requestAnimationFrame(tick);
  }
  S.kick = kick;
  S.step = function () { var a = kids[0].getBoundingClientRect(), b = kids[1].getBoundingClientRect(); return Math.abs(b.left - a.left) || 200; };
  S.by = function (k, page) { // k: +1 = visually right, -1 = visually left
    var st = S.step(), amt = page ? Math.max(st, Math.round(ul.clientWidth * 0.8 / st) * st) : st;
    touchIdle(); ul.scrollBy({ left: k * amt, behavior: calm ? 'auto' : 'smooth' });
  };
  S.prev = function () { S.by(-D, true); }; S.next = function () { S.by(D, true); };
  // user activity (touch fling, wheel, scrollbar, keyboard, buttons) = any scroll we did not write ourselves
  ul.addEventListener('scroll', function () {
    if (ours === null || Math.abs(ul.scrollLeft - ours) > 1.5) { ours = null; synced = false; touchIdle(); clearTimeout(wT); wT = setTimeout(function () { if (!down) wrap(); }, 160); }
  }, { passive: true });
  ul.addEventListener('wheel', function () { touchIdle(); }, { passive: true });
  ul.addEventListener('pointerdown', function (e) {
    down = true; touchIdle();
    if (e.pointerType === 'mouse' && e.button === 0) drag = { x: e.clientX, s: ul.scrollLeft, id: e.pointerId, moved: false };
  });
  ul.addEventListener('pointermove', function (e) {
    if (!drag || e.pointerId !== drag.id) return; var dx = e.clientX - drag.x;
    if (!drag.moved && Math.abs(dx) > 5) { drag.moved = true; ul.classList.add('lp-drag'); try { ul.setPointerCapture(e.pointerId); } catch (x) {} }
    if (drag.moved) { ul.scrollLeft = drag.s - dx; e.preventDefault(); }
  });
  function up() { down = false; if (drag && drag.moved) { hushClick = true; setTimeout(function () { hushClick = false; }, 80); } drag = null; ul.classList.remove('lp-drag'); touchIdle(); }
  ul.addEventListener('pointerup', up); ul.addEventListener('pointercancel', up); ul.addEventListener('lostpointercapture', function () { if (drag) up(); });
  ul.addEventListener('click', function (e) { if (hushClick) { e.preventDefault(); e.stopPropagation(); } }, true);
  ul.addEventListener('dragstart', function (e) { e.preventDefault(); });
  ul.addEventListener('pointerenter', function (e) { if (e.pointerType === 'mouse') hover = true; });
  ul.addEventListener('pointerleave', function (e) { if (e.pointerType === 'mouse') { hover = false; touchIdle(1000); } });
  ul.addEventListener('focusin', function (e) { try { if (e.target.matches(':focus-visible')) focus = true; } catch (x) { focus = true; } });
  ul.addEventListener('focusout', function () { focus = false; touchIdle(1000); });
  ul.addEventListener('keydown', function (e) {
    if (ul.contains(d.activeElement)) focus = true;   // a key press inside the strip = keyboard user: keep the motion still
    if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return; var k = e.key, h = true;
    if (k === 'ArrowRight') S.by(1); else if (k === 'ArrowLeft') S.by(-1);
    else if (k === 'Home' && e.target === ul) { touchIdle(); ul.scrollTo({ left: D * P, behavior: 'auto' }); }
    else if (k === 'End' && e.target === ul) { touchIdle(); ul.scrollTo({ left: D * (P + (n - 1) * S.step() - ul.clientWidth + S.step()), behavior: 'auto' }); }
    else h = false;
    if (h) e.preventDefault();
  });
  if ('IntersectionObserver' in window) new IntersectionObserver(function (es) { vis = es[es.length - 1].isIntersecting; if (vis) kick(); }).observe(ul); else vis = true;
  if ('ResizeObserver' in window) new ResizeObserver(function () { measure(); kick(); }).observe(ul);
  d.addEventListener('visibilitychange', function () { if (!d.hidden) { touchIdle(1000); } });
  d.addEventListener('ptlang', function () { setTimeout(function () { measure(); kick(); }, 60); });
  measure();
  if (d.fonts && d.fonts.ready) d.fonts.ready.then(function () { measure(); kick(); });
  window.addEventListener('load', function () { measure(); kick(); }); window.addEventListener('orientationchange', function () { setTimeout(function () { measure(); kick(); }, 120); }); window.addEventListener('resize', function () { measure(); kick(); });
  strips.push(S); return S;
}
var carTrack = $('#lp-track'), carS = carTrack && makeStrip(carTrack, 36), ribS = null;
if (carS) { var cc = $('.lp-carctl'); carS.onmeasure = function (loop) { if (cc) cc.hidden = !loop; }; carS.onmeasure(carS.ul.classList.contains('lp-loop')); }
(function () { var u = $('.lp-ribbon ul'); if (u) ribS = makeStrip(u, 26, 900); })();
if (carBtn) {
  carLabel(); carBtn.addEventListener('click', function () { carOn = !carOn; carLabel(); strips.forEach(function (s) { s.kick(); }); });
  var pb = $('.lp-carctl [data-car=prev]'), nb = $('.lp-carctl [data-car=next]');
  if (pb && carS) pb.addEventListener('click', carS.prev); if (nb && carS) nb.addEventListener('click', carS.next);
}
window.addEventListener('ptcalm', function () { carOn = !calm; carLabel(); strips.forEach(function (s) { s.kick(); }); });
d.addEventListener('ptlang', carLabel);
// ---- 3D stage (lazy)
var stage1, stage2, motBtn = $('#lp-mot');
function loadStage(cb) {
  if (window.PTStage) return cb();
  var s = d.createElement('script'); s.src = base + 'stage.js'; s.onload = cb; d.head.appendChild(s);
}
function motLabel() {
  if (!motBtn) return;
  motBtn.setAttribute('aria-pressed', calm ? 'true' : 'false');
  $('.lp-mot-t', motBtn).textContent = calm ? T('lp_resume', motBtn.dataset.on) : T('lp_pause', motBtn.dataset.off);
}
function setCalm(v, persist) {
  calm = v; root.classList.toggle('lp-nomo', calm); if (persist) LS.set('ptt_motion', calm ? 'off' : 'on');
  [stage1, stage2].forEach(function (s) { if (s) s.setReduced(calm); }); motLabel(); window.dispatchEvent(new Event('ptcalm'));
}
if (motBtn) { motBtn.hidden = false; motLabel(); motBtn.addEventListener('click', function () { setCalm(!calm, true); }); }
window.addEventListener('ptx', function (e) { var d = e.detail || {}; if ((d.k === 'rm' || d.k === '*') && window.PTX) setCalm(!!window.PTX.get('rm'), d.k === 'rm'); });   // accessibility panel: Reduce motion (also stops the auto-scrolling carousels and the 3D idle spin)
if (mq.addEventListener) mq.addEventListener('change', function () { if (LS.get('ptt_motion') === null) setCalm(mq.matches, false); });
function start1() { var c = $('#lp-canvas'); if (c && !stage1) loadStage(function () { stage1 = PTStage.create(c, { kind: 'hero', reduced: calm }); }); }
if ('requestIdleCallback' in window) requestIdleCallback(start1, { timeout: 1200 }); else setTimeout(start1, 300);
(function () {
  var c = $('#lp-canvas2'); if (!c) return;
  var go = function () {
    if (stage2) return;
    loadStage(function () {
      stage2 = PTStage.create(c, { kind: 'board', reduced: calm });
      var b2 = $('#lp-2d'), b3 = $('#lp-3d');
      var sel = function (is3) { b2.setAttribute('aria-pressed', is3 ? 'false' : 'true'); b3.setAttribute('aria-pressed', is3 ? 'true' : 'false'); if (is3) stage2.go3d(); else stage2.go2d(); };
      b2.addEventListener('click', function () { sel(false); }); b3.addEventListener('click', function () { sel(true); });
    });
  };
  if ('IntersectionObserver' in window) { var o = new IntersectionObserver(function (es) { if (es[0].isIntersecting) { o.disconnect(); go(); } }, { rootMargin: '300px' }); o.observe(c); } else go();
})();
// the focusable stage wrapper forwards arrow keys to its canvas
$$('.lp-stage').forEach(function (s) {
  s.addEventListener('keydown', function (e) {
    var c = $('canvas', s); if (!c || e.target !== s) return;
    var ev = new KeyboardEvent('keydown', { key: e.key, bubbles: false, cancelable: true }); c.dispatchEvent(ev); if (ev.defaultPrevented) e.preventDefault();
  });
});
// ---- language links: on the app page they switch in place (the select drives the app); on static landings they are plain links
function centre() {
  var cur = $('.lp-ribbon li:not([data-clone]) a[aria-current]'); if (!cur) return;
  var ul = cur.parentNode.parentNode, a = cur.getBoundingClientRect(), b = ul.getBoundingClientRect();
  ul.scrollLeft += (a.left + a.width / 2) - (b.left + b.width / 2);
}
var sel = $('#lang');
if (sel) {
  d.addEventListener('click', function (e) { var a = e.target.closest && e.target.closest('[data-lp-lang],[data-clone-lang]'); if (!a || e.ctrlKey || e.metaKey || e.shiftKey || e.button || e.defaultPrevented) return; e.preventDefault(); sel.value = a.dataset.lpLang || a.dataset.cloneLang; sel.dispatchEvent(new Event('change')); });
  d.addEventListener('ptlang', function (e) {
    var l = e.detail; $$('[data-lp-lang],[data-clone-lang]').forEach(function (a) { if ((a.dataset.lpLang || a.dataset.cloneLang) === l) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); });
    wirePlay(); motLabel(); centre();
  });
}
centre();
})();
