// PolyTabletop "Table": the game stage that lives inside every game page. It runs the REAL engine (via engine.js) in the page:
// 2D canvas (docs/play/scene.js + scene_fx.js) or 3D table (docs/play/scene3d.js, orbit/zoom), click-to-move, AI opponent,
// hot-seat cover for hidden-information games, rules / ELI5-ELI10 / moves drawer. No framework; strings come from c.t(key).
import { drawScene, hitAt } from '../../play/scene.js';
import { createStage, hitNear, prefersReducedMotion } from '../../play/scene_fx.js';
import { createStage3 } from '../../play/scene3d.js';

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
const LS = { get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } }, set(k, v) { try { localStorage.setItem(k, v); } catch (e) { /* private mode */ } } };
const MAXCHIPS = 400;
const TD = {};
async function tj(url) { if (!TD[url]) { try { const r = await fetch(url); TD[url] = r.ok ? await r.json() : {}; } catch (e) { TD[url] = {}; } } return TD[url]; }

/** c: {engine, id, title, hidden, lang, t(key), playBase:URL, mediaBase:URL, isDark(), onNeighbor(d), onBack(), hasTut} */
export function mountGame(host, c) {
  const t = (k) => c.t(k) || '';
  host.innerHTML = `
<div class="g-main">
  <div class="g-stage" id="gs">
    <div class="g-cvs" id="gcvs"><canvas id="cv" role="application" tabindex="0" aria-describedby="kbd2"></canvas><canvas id="cv3" role="application" tabindex="0" aria-describedby="kbd3" hidden></canvas>
      <div class="g-cover" id="cover" hidden><p id="coverp"></p><button type="button" class="btn pri" id="coverb"></button></div>
      <div class="g-load" id="gload" role="status"></div></div>
    <div class="g-float g-tl"><div class="seg" role="group" id="vseg"><button type="button" id="b2d" aria-pressed="true">2D</button><button type="button" id="b3d" aria-pressed="false">3D</button></div></div>
    <div class="g-float g-tr" id="d3c" hidden><button type="button" class="btn" id="v3reset"></button><button type="button" class="btn" id="v3top"></button></div>
    <span id="kbd2" class="sr"></span><span id="kbd3" class="sr"></span>
    <div id="live" class="sr" role="status" aria-live="polite" aria-atomic="true"></div>
  </div>
  <div class="g-bar" role="toolbar">
    <button type="button" class="btn ico" id="prev"></button><button type="button" class="btn ico" id="next"></button>
    <span class="g-status" id="status" role="status"></span>
    <label class="fld"><span id="l_mode"></span><select id="mode" autocomplete="off"></select></label>
    <label class="fld"><span id="l_level"></span><select id="level" autocomplete="off"></select></label>
    <button type="button" class="btn pri" id="restart"></button>
    <button type="button" class="btn" id="dtgl" aria-expanded="false" aria-controls="drawer"></button>
  </div>
</div>
<aside class="g-drawer" id="drawer" data-open="0" aria-label="">
  <div class="tabs" role="tablist" id="tabs"><button type="button" role="tab" id="tab-rules" aria-controls="p-rules" aria-selected="true"></button><button type="button" role="tab" id="tab-tut" aria-controls="p-tut" aria-selected="false" hidden></button><button type="button" role="tab" id="tab-moves" aria-controls="p-moves" aria-selected="false"></button><button type="button" class="btn ico" id="dclose"></button></div>
  <div class="panel" id="p-rules" role="tabpanel" aria-labelledby="tab-rules"><pre id="rules"></pre></div>
  <div class="panel" id="p-tut" role="tabpanel" aria-labelledby="tab-tut" hidden><div class="seg" id="tutt" role="group"><button type="button" id="tut5" data-lv="eli5" aria-pressed="true"></button><button type="button" id="tut10" data-lv="eli10" aria-pressed="false"></button></div><ol id="tutl" class="tutl"></ol></div>
  <div class="panel" id="p-moves" role="tabpanel" aria-labelledby="tab-moves" hidden>
    <div id="choose" class="chips" hidden></div><div id="moves" class="chips"></div>
    <div class="row"><input id="mv" list="mvl" autocomplete="off" autocapitalize="off" spellcheck="false"><datalist id="mvl"></datalist><button type="button" class="btn" id="go"></button></div>
    <pre id="board" class="board"></pre><div id="log" class="log"></div>
    <div class="opts"><label><input type="checkbox" id="o_anim"><span id="l_anim"></span></label><label><input type="checkbox" id="o_hc"><span id="l_hc"></span></label></div>
  </div>
</aside>`;
  const $ = (s) => host.querySelector('#' + s);
  const cv = $('cv'), cv3 = $('cv3'), cvs = $('gcvs');
  let aiPending = false, M = null, S = null, hov = -1, busy = false, v3 = false, gfx = true, covered = false, alive = true, started = false, tlv = 'eli5', TUI = null;
  const pref = (k, d) => { const v = LS.get(k); return v === '1' ? true : v === '0' ? false : d; };
  let animOn = pref('ptt_anim', !prefersReducedMotion()), hcOn = pref('ptt_hc', matchMedia('(prefers-contrast: more)').matches);
  const announce = (s) => { const l = $('live'); l.textContent = ''; setTimeout(() => { if (alive) l.textContent = s; }, 30); };

  function labels() {
    $('l_mode').textContent = t('mode'); $('l_level').textContent = t('level'); $('restart').textContent = t('restart'); $('go').textContent = t('go'); $('mv').placeholder = t('ph');
    const m = +($('mode').value || 0), lv = +($('level').value || 1);
    $('mode').innerHTML = [0, 1, 2].map((i) => `<option value="${i}">${esc(t('m' + i))}</option>`).join(''); $('mode').value = String(m);
    $('level').innerHTML = [0, 1, 2, 3].map((i) => `<option value="${i}">${esc(t('lv' + i))}</option>`).join(''); $('level').value = String(lv);
    $('prev').textContent = '‹'; $('next').textContent = '›'; $('prev').setAttribute('aria-label', t('pg_prev')); $('next').setAttribute('aria-label', t('pg_next'));
    $('prev').title = t('pg_prev') + ' ['; $('next').title = t('pg_next') + ' ]';
    $('dtgl').textContent = t('rules') + ' · ' + (t('tu_btn') || ''); $('dclose').textContent = '✕'; $('dclose').setAttribute('aria-label', t('tu_close') || 'Close');
    $('tab-rules').textContent = t('rules'); $('tab-tut').textContent = t('tu_btn'); $('tab-moves').textContent = t('go') + '…';
    $('drawer').setAttribute('aria-label', t('rules'));
    $('tut5').textContent = t('tu_eli5'); $('tut10').textContent = t('tu_eli10'); $('tutt').setAttribute('aria-label', t('tu_tabs'));
    $('l_anim').textContent = t('anim'); $('l_hc').textContent = t('hc'); $('kbd2').textContent = t('kbd'); $('kbd3').textContent = t('k3');
    $('v3reset').textContent = t('r3'); $('v3top').textContent = t('t3');
    $('b2d').setAttribute('aria-label', t('d2')); $('b3d').setAttribute('aria-label', t('d3')); $('vseg').setAttribute('aria-label', t('d3') + ' / ' + t('d2'));
    $('gload').textContent = M ? '' : t('load');
    $('coverp').textContent = t('pass'); $('coverb').textContent = t('show');
    $('rules').textContent = c.engine.rules(c.id, c.lang) || '—';
    $('rules').dir = 'auto';
    tutUi();
    if (M) { cv.setAttribute('aria-label', t('cvl')); paint(); }
  }

  // ---------- 2D / 3D painting
  const stage = createStage(cv, { getAnim: () => animOn, getHc: () => hcOn, onActivate: (i) => activate(i), onFocus: (i, h) => announce(h.l || h.t || '') });
  const stage3 = createStage3(cv3, { getMatch: () => M, getDark: () => c.isDark(), getAnim: () => animOn, canClick: () => !!M && !busy && !covered, onResult: (r) => result(r, -1), getHeight: () => Math.max(240, cvs.clientHeight) });
  const can3 = () => c.engine.can3();
  function paint3() { cv.hidden = true; cv3.hidden = false; cv3.setAttribute('aria-label', t('c3') + ': ' + M.render().split('\n')[0]); stage3.sync(); stage3.render(); }
  function paint() {
    if (!M || covered) return;
    if (v3) { paint3(); return; }
    cv.hidden = false; cv3.hidden = true; stage3.stop();
    const availW = Math.max(240, cvs.clientWidth), availH = Math.max(240, cvs.clientHeight);
    const build = (w) => JSON.parse(M.scene_json(Math.max(280, Math.min(1100, Math.floor(w))), c.isDark(), c.title));
    try {
      S = build(availW);
      if (S.h > availH) S = build(Math.max(280, Math.floor(S.w * availH / S.h)));
    } catch (e) { console.error(e); S = null; return; }
    const dp = window.devicePixelRatio || 1; cv.width = Math.round(S.w * dp); cv.height = Math.round(S.h * dp);
    const k = Math.min(1, availW / S.w, availH / S.h); cv.style.width = Math.floor(S.w * k) + 'px'; cv.style.height = Math.floor(S.h * k) + 'px';
    cv.setAttribute('aria-label', t('cvl') + ': ' + M.render().split('\n')[0]); stage.setScene(S);
  }
  function setV3(on) {
    if (on && !can3()) on = false; v3 = on; LS.set('ptt_3d', on ? '1' : '0');
    $('b2d').setAttribute('aria-pressed', String(!on)); $('b3d').setAttribute('aria-pressed', String(on)); $('d3c').hidden = !on;
    if (!on) { cv3.hidden = true; cv.hidden = false; stage3.stop(); }
    if (M) paint();
  }
  $('b2d').onclick = () => setV3(false); $('b3d').onclick = () => setV3(true);
  $('v3reset').onclick = () => stage3.reset(); $('v3top').onclick = () => stage3.top();
  const lpos = (e) => { const r = cv.getBoundingClientRect(); return [(e.clientX - r.left) * (S.w / r.width), (e.clientY - r.top) * (S.h / r.height)]; };
  cv.onpointermove = (e) => { if (!S) return; const [x, y] = lpos(e); const h = hitAt(S, x, y); if (h !== hov) { hov = h; cv.style.cursor = h >= 0 ? 'pointer' : 'default'; stage.hover = hov; stage.render(); } };
  cv.onpointerleave = () => { hov = -1; stage.hover = -1; stage.render(); };
  cv.onpointerdown = (e) => { if (!S || !M || busy || covered) return; const [x, y] = lpos(e); const h = hitNear(S, x, y, e.pointerType === 'touch' ? 18 : 0); stage.pressed = h; stage.render(); if (h < 0) { activate(-1); return; } activate(h); };
  const unpress = () => { if (stage.pressed >= 0) { stage.pressed = -1; stage.render(); } };
  cv.onpointerup = cv.onpointercancel = unpress;
  function activate(h) { if (!S || !M || busy || covered) return; if (h < 0 || !S.hits[h]) { M.scene_reset(); $('choose').hidden = true; paint(); return; } result(JSON.parse(M.scene_click(h)), h); }
  function result(r, h) {
    $('choose').hidden = true;
    if (r.a === 'play') doMove(r.m);
    else if (r.a === 'choose') { $('choose').innerHTML = r.c.map((m) => `<button type="button" class="chip" data-m="${esc(m)}">${esc(m)}</button>`).join(''); $('choose').hidden = false; openDrawer('moves'); announce(t('sel') + ' ' + r.c.join(', ')); paint(); }
    else { announce(t('sc') + (S && S.hits[h] ? ' ' + (S.hits[h].l || '') : '')); paint(); }
  }
  $('choose').onclick = (e) => { const b = e.target.closest('button'); if (b) { M.scene_reset(); $('choose').hidden = true; doMove(b.dataset.m); } };

  // ---------- match flow
  function start() {
    stage.reset(); gen++; aiPending = false; busy = false; stall = 0; const mode = +$('mode').value;
    c.engine.setAi(+$('level').value, 400);
    M = c.engine.match(c.id, mode, Math.floor(Math.random() * 9007199254740991));
    $('gload').textContent = ''; $('log').textContent = ''; covered = !!c.hidden && mode === 2; refresh();
  }
  // the AI answers on its own timer; `gen` ties the timer to the match it was scheduled for (a restart / mode change in between must not run it
  // on the new match nor start a second chain), and a step that plays nothing or throws never leaves the board locked
  let gen = 0, stall = 0;
  function aiTurn() {
    if (aiPending) return;
    aiPending = true; busy = true; const mine = gen;
    setTimeout(() => {
      if (mine !== gen) return;
      aiPending = false;
      if (!alive || !M) return;
      let m = '';
      try { m = M.ai_step(); } catch (e) { console.error(e); busy = false; $('status').textContent = t('err'); return; }
      if (m) { stall = 0; log('AI: ' + m); } else if (++stall > 3) { busy = false; stall = 0; $('status').textContent = t('err'); return; }
      busy = false; refresh();
    }, animOn ? 300 : 40);
  }
  function refresh() {
    if (!M || !alive) return;
    const out = M.outcome(), mode = +$('mode').value, st = $('status');
    cvs.classList.toggle('covered', covered); $('cover').hidden = !covered;
    if (covered) { st.textContent = t('p') + ' ' + M.to_move(); $('moves').innerHTML = ''; $('board').textContent = ''; $('mvl').innerHTML = ''; return; }
    $('board').textContent = M.render();
    const mv = JSON.parse(M.moves());
    $('mvl').innerHTML = mv.map((m) => `<option value="${esc(m)}">`).join('');
    // every legal move is offered as a chip (hex 11x11 has 121 first moves); only a pathological list is cut, the datalist/typed input still has all of them
    $('moves').innerHTML = out || M.ai_turn() ? '' : mv.slice(0, MAXCHIPS).map((m) => `<button type="button" class="chip" data-m="${esc(m)}">${esc(m)}</button>`).join('');
    $('choose').hidden = true; paint();
    st.className = 'g-status';
    if (out) {
      if (out === 'd') st.textContent = t('draw');
      else if (mode === 2) st.textContent = t('wp') + ' ' + out;
      else { const me = mode === 0 ? '1' : '2'; st.textContent = out === me ? t('win') : t('lose'); st.classList.add(out === me ? 'win' : 'lose'); }
      announce(st.textContent); return;
    }
    if (M.ai_turn()) { st.textContent = t('ai'); aiTurn(); }
    else st.textContent = mode === 2 ? t('p') + ' ' + M.to_move() : t('your');
  }
  function log(s) { $('log').innerHTML = esc(s) + '<br>' + $('log').innerHTML; announce(s.startsWith('AI: ') ? t('last') + ' ' + s : s.replace('› ', t('last') + ' ')); }
  function doMove(m) {
    if (busy || !M || covered) return; const r = M.play(m);
    if (r.startsWith('!')) { $('status').textContent = r.slice(1); return; }
    log('› ' + r); $('mv').value = '';
    if (c.hidden && +$('mode').value === 2 && !M.outcome()) covered = true;
    refresh();
  }
  $('moves').onclick = (e) => { const b = e.target.closest('button'); if (b) doMove(b.dataset.m); };
  $('go').onclick = () => doMove($('mv').value); $('mv').onkeydown = (e) => { if (e.key === 'Enter') doMove($('mv').value); };
  $('restart').onclick = () => { if (M) start(); }; $('mode').onchange = $('level').onchange = () => { if (M) start(); };
  $('coverb').onclick = () => { try { M.show_mover(); } catch (e) { /* older engine */ } covered = false; refresh(); $('cv' + (v3 ? '3' : '')).focus(); };
  $('o_anim').checked = animOn; $('o_hc').checked = hcOn; host.classList.toggle('hc', hcOn);
  $('o_anim').onchange = (e) => { animOn = e.target.checked; LS.set('ptt_anim', animOn ? '1' : '0'); };
  $('o_hc').onchange = (e) => { hcOn = e.target.checked; LS.set('ptt_hc', hcOn ? '1' : '0'); host.classList.toggle('hc', hcOn); stage.render(); };
  $('prev').onclick = () => c.onNeighbor(-1); $('next').onclick = () => c.onNeighbor(1);

  // ---------- drawer (rules / how to play / moves)
  function openDrawer(tab) {
    const d = $('drawer'); d.dataset.open = '1'; $('dtgl').setAttribute('aria-expanded', 'true'); if (tab) selTab(tab);
  }
  function closeDrawer() { $('drawer').dataset.open = '0'; $('dtgl').setAttribute('aria-expanded', 'false'); }
  function selTab(name) {
    for (const n of ['rules', 'tut', 'moves']) { const on = n === name; $('tab-' + n).setAttribute('aria-selected', String(on)); $('p-' + n).hidden = !on; }
    if (name === 'tut') tutRender();
  }
  $('dtgl').onclick = () => { if ($('drawer').dataset.open === '1') closeDrawer(); else openDrawer(); };
  $('dclose').onclick = () => { closeDrawer(); $('dtgl').focus(); };
  for (const n of ['rules', 'tut', 'moves']) $('tab-' + n).onclick = () => selTab(n);
  $('tabs').onkeydown = (e) => { if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return; const b = [...host.querySelectorAll('[role=tab]:not([hidden])')], i = b.indexOf(document.activeElement); if (i < 0) return; const rtl = document.documentElement.dir === 'rtl', n = b[(i + ((e.key === 'ArrowRight') !== rtl ? 1 : -1) + b.length) % b.length]; n.focus(); n.click(); e.preventDefault(); };
  function tutUi() { $('tab-tut').hidden = !c.hasTut; if (!c.hasTut && $('tab-tut').getAttribute('aria-selected') === 'true') selTab('rules'); else if (!$('p-tut').hidden) tutRender(); }
  async function tutRender() {
    const id = c.id, lv = tlv, lg = c.lang, ol = $('tutl');
    $('tut5').setAttribute('aria-pressed', String(lv === 'eli5')); $('tut10').setAttribute('aria-pressed', String(lv === 'eli10'));
    ol.textContent = t('tu_loading');
    const en = await tj(new URL('tut_en.json', c.playBase).href), lo = lg === 'en' ? en : await tj(new URL('tut_' + lg + '.json', c.playBase).href);
    if (!alive || tlv !== lv || c.lang !== lg) return;
    const a = (en[id] || {})[lv] || [], b = (lo[id] || {})[lv] || [];
    if (!a.length) { ol.textContent = t('tu_none'); return; }
    ol.textContent = '';
    a.forEach((r, i) => {
      const li = document.createElement('li'); li.dataset.n = i + 1; const im = document.createElement('img');
      im.src = new URL('jocuri/img/' + id + '/s' + r[0] + '.svg', c.mediaBase).href; im.loading = 'lazy'; im.width = 560; im.height = 420; im.alt = (t('tu_alt') || '').replace('{n}', i + 1);
      const p = document.createElement('p'); const tx = (b[i] && b[i][1]) || r[1]; p.textContent = tx; if (lg !== 'en' && b[i] && b[i][1]) p.lang = lg;
      li.append(im, p); ol.appendChild(li);
    });
  }
  $('tut5').onclick = () => { tlv = 'eli5'; tutRender(); }; $('tut10').onclick = () => { tlv = 'eli10'; tutRender(); };

  // ---------- keyboard shortcuts (not while typing in a field)
  function onKey(e) {
    if (e.altKey || e.ctrlKey || e.metaKey) return;
    const tag = (e.target && e.target.tagName) || ''; if (/^(INPUT|SELECT|TEXTAREA)$/.test(tag) && e.key !== 'Escape') return;
    const k = e.key; let h = true;
    if (k === '3') setV3(!v3); else if (k === 'n' || k === 'N') { if (M) start(); } else if (k === 'r' || k === 'R') openDrawer('rules');
    else if (k === 'h' || k === 'H') { if (c.hasTut) openDrawer('tut'); } else if (k === 'm' || k === 'M') openDrawer('moves');
    else if (k === 'd' || k === 'D') $('dtgl').click(); else if (k === '[') c.onNeighbor(-1); else if (k === ']') c.onNeighbor(1);
    else if (k === 'Escape') { if ($('drawer').dataset.open === '1') closeDrawer(); else c.onBack(); } else h = false;
    if (h) e.preventDefault();
  }
  document.addEventListener('keydown', onKey);
  let rz = 0; const ro = new ResizeObserver(() => { clearTimeout(rz); rz = setTimeout(() => { if (M && !covered) paint(); }, 100); }); ro.observe(cvs);

  // ---------- boot
  labels();
  v3 = new URLSearchParams(location.search).get('v') === '3d' || (LS.get('ptt_3d') === '1');
  if (v3 && !can3()) v3 = false;
  $('b2d').setAttribute('aria-pressed', String(!v3)); $('b3d').setAttribute('aria-pressed', String(v3)); $('d3c').hidden = !v3;
  $('mode').value = '0'; $('level').value = '1';
  try { start(); started = true; } catch (e) { console.error(e); $('gload').textContent = t('err'); }
  return {
    relabel: labels, redraw() { if (M && !covered) paint(); }, newGame() { if (M) start(); }, openDrawer, closeDrawer,
    isStarted: () => started, set3d: setV3, is3d: () => v3, tutorialReady() { c.hasTut = true; tutUi(); },
    destroy() { alive = false; document.removeEventListener('keydown', onKey); ro.disconnect(); stage3.stop(); host.textContent = ''; },
  };
}
