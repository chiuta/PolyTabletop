/* PolyTabletop first page behaviour: lazy 3D stage, play links, OS detection, counters, carousel, reveal. No dependencies, no network except games.json on "Random game". */
(function () {
'use strict';
var d = document, root = d.documentElement, $ = function (s, r) { return (r || d).querySelector(s); }, $$ = function (s, r) { return Array.prototype.slice.call((r || d).querySelectorAll(s)); };
var LS = { get: function (k) { try { return localStorage.getItem(k); } catch (e) { return null; } }, set: function (k, v) { try { localStorage.setItem(k, v); } catch (e) {} } };
var mq = matchMedia('(prefers-reduced-motion: reduce)'), hero = $('#top.lp-hero'); if (!hero) return;
var me = d.currentScript && d.currentScript.src, base = me ? me.replace(/land\.js(\?.*)?$/, '') : '/assets/';
var lang = function () { return root.lang || hero.dataset.lang || 'en'; };
root.classList.add('lp-js');
var userMotion = LS.get('ptt_motion'), calm = userMotion === 'off' || (userMotion === null && mq.matches);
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
// ---- category carousel: slow auto-scroll; pauses on hover / focus / touch / calm mode
(function () {
  var tr = $('#lp-track'); if (!tr) return;
  var hold = false, run = false, dir = getComputedStyle(tr).direction === 'rtl' ? -1 : 1, wait = 0, acc = 0, prev = 0, vis = false;
  ['pointerenter', 'focusin', 'touchstart', 'pointerdown'].forEach(function (n) { tr.addEventListener(n, function () { hold = true; }, { passive: true }); });
  ['pointerleave', 'focusout'].forEach(function (n) { tr.addEventListener(n, function () { hold = false; }); });
  tr.addEventListener('touchend', function () { setTimeout(function () { hold = false; }, 2500); });
  function kick() { if (!run) { run = true; requestAnimationFrame(tick); } }
  if ('IntersectionObserver' in window) new IntersectionObserver(function (es) { vis = es[0].isIntersecting; if (vis) kick(); }).observe(tr);
  function tick(now) {
    run = false; if (!vis || document.hidden || calm) { prev = 0; return; }
    var max = tr.scrollWidth - tr.clientWidth, pos = Math.abs(tr.scrollLeft), dt = Math.min(50, now - (prev || now)); prev = now;
    if (!hold && max > 4) {
      if (wait > 0) { wait -= dt; if (wait <= 0) { tr.scrollTo({ left: 0, behavior: 'smooth' }); wait = -1; } }
      else if (wait === -1) { if (pos < 4) wait = 0; }
      else if (pos >= max - 2) { wait = 1400; }
      else { acc += dt * 0.035; if (acc >= 1) { var s = Math.floor(acc); acc -= s; tr.scrollLeft += dir * s; } }
    }
    run = true; requestAnimationFrame(tick);
  }
  window.addEventListener('ptcalm', kick);
})();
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
function centre() { var cur = $('.lp-ribbon a[aria-current]'); if (cur) { var ul = cur.parentNode.parentNode; ul.scrollLeft = (cur.offsetLeft - ul.offsetLeft) * (getComputedStyle(ul).direction === 'rtl' ? -1 : 1) - ul.clientWidth / 2 + cur.clientWidth / 2; } }
var sel = $('#lang');
if (sel) {
  $$('[data-lp-lang]').forEach(function (a) { a.addEventListener('click', function (e) { if (e.ctrlKey || e.metaKey || e.shiftKey || e.button) return; e.preventDefault(); sel.value = a.dataset.lpLang; sel.dispatchEvent(new Event('change')); }); });
  d.addEventListener('ptlang', function (e) {
    var l = e.detail; $$('[data-lp-lang]').forEach(function (a) { if (a.dataset.lpLang === l) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); });
    wirePlay(); motLabel(); centre();
  });
}
centre();
})();
