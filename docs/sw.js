// PolyTabletop service worker (generat de tools/site/gen_pages.py; nu editați manual).
// Cache-ul e versionat după conținut (5cd884c57a + sufixul .u… pus de gen_upd.py): la deploy se creează unul nou, cele vechi se șterg la activare.
// Worker-ul nou NU se activează singur: așteaptă „Update” din bara paginii (ptx/ptx.js) sau închiderea tuturor filelor.
const CACHE = "polytabletop-5cd884c57a.ufd702b05";
/*fff-upd*/self.addEventListener("message", e => { if (e.data && (e.data === "SKIP_WAITING" || e.data.type === "SKIP_WAITING")) self.skipWaiting(); });
const FILES = ["./", "index.html", "jocuri/index.html", "ptx/ptx.js", "ptx/ptx-ui.js", "ptx/ptl.js", "ptx/ptx.css", "ptx/qr.js", "play/", "play/scene.js", "play/scene3d.js", "play/scene_fx.js", "play/pkg/polytabletop_web.js", "jocuri/embed/game.js", "jocuri/embed/player.js", "jocuri/embed/engine.js", "jocuri/embed/dom.js", "jocuri/embed/icons.js", "jocuri/embed/lang.js", "jocuri/embed/player.css", "jocuri/embed/panels.css", "jocuri/embed/i18n/en.json", "manifest.webmanifest", "icon.svg", "icon-192.png", "icon-512.png", "icon-maskable-512.png"];
const MAX_ENTRIES = 250;   // a visitor browsing 1200 game pages must not fill the quota: oldest non-core entries are evicted (FIFO)
const CORE = new Set(FILES.map(f => new URL(f, self.registration.scope).pathname));
async function trim(c) {
  const ks = await c.keys();
  for (const k of ks.slice(0, Math.max(0, ks.length - MAX_ENTRIES))) if (!CORE.has(new URL(k.url).pathname)) await c.delete(k);
}
// The engine (play/pkg) is deployed by CI: while it is missing the server answers 404 (never cached: only complete 200 responses are stored) and a host
// could answer 200 with an HTML page for it; that must never replace a good cached engine, so a pkg/ response that is HTML is not stored either.
const soft404 = res => /\/play\/pkg\//.test(new URL(res.url).pathname) && /text\/html/i.test(res.headers.get("content-type") || "");
const OFFLINE = '<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><title>PolyTabletop</title><body style="font:16px system-ui;margin:2rem"><h1>PolyTabletop</h1><p>Offline. Reconnect and reload.</p>';
self.addEventListener("install", e => {
  // cache: "reload" = direct de pe server, nu din cache-ul HTTP al browserului (altfel worker-ul nou ar putea reține fișierele vechi)
  // Paginile, scripturile și stilurile sunt esențiale: dacă una nu se descarcă, instalarea eșuează și rămân worker-ul și cache-ul vechi.
  // Opționale: motorul (play/pkg îl publică CI și poate lipsi o vreme), manifestul și iconițele.
  const req = f => new Request(f, { cache: "reload" }), optional = f => /^(play\/pkg\/|manifest|icon)/.test(f);
  e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES.filter(f => !optional(f)).map(req)).then(() => Promise.all(FILES.filter(optional).map(f => c.add(req(f)).catch(() => {}))))));
});
self.addEventListener("activate", e => {
  e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== CACHE && !k.startsWith("polytabletop-wasm")).map(k => caches.delete(k)))).then(() => self.clients.claim()));
});
// A game page tells the worker what it has just loaded (itself, the player modules, the engine file, the language files): they are stored now, so the page
// and the game work offline after the FIRST visit (requests made before the worker took control are not seen by the fetch handler).
self.addEventListener("message", e => {
  const d = e.data;
  if (!d || !Array.isArray(d.keep)) return;
  e.waitUntil((async () => {
    const scope = new URL(self.registration.scope).pathname;
    for (const u of d.keep.slice(0, 60)) {
      let url; try { url = new URL(String(u), self.registration.scope); } catch (x) { continue; }
      if (url.origin !== location.origin || !url.pathname.startsWith(scope) || url.pathname.includes("/media/")) continue;
      const key = url.pathname, wasm = /\/play\/pkg\/polytabletop_web_bg\.[0-9a-f]{10}\.wasm$/.test(key);
      if (!wasm && !/\.(html|js|css|json|tsv)$/.test(key) && !key.endsWith("/")) continue;
      try {
        const c = await caches.open(wasm ? "polytabletop-wasm" : CACHE);
        if (await c.match(key)) continue;
        const res = await fetch(key);
        if (res.status !== 200 || res.type !== "basic" || res.redirected || soft404(res)) continue;
        if (wasm) await Promise.all((await c.keys()).map(k => c.delete(k)));
        await c.put(key, res);
        if (!wasm) await trim(c);
      } catch (x) { /* offline or blocked: skip */ }
    }
  })());
});
self.addEventListener("fetch", e => {
  const r = e.request;
  if (r.method !== "GET" || r.headers.has("range")) return;
  const url = new URL(r.url);
  if (url.origin !== location.origin) return;
  const key = url.pathname;
  // capturile (WebP lossless) și clipurile (H.264) din docs/media nu se pun în cache: browserul le cere direct (cache HTTP normal)
  if (key.includes("/media/")) return;
  // the engine: its file name carries a content hash (pages.yml), so a cached copy is never stale: cache first, repeat visits do not download it again
  if (/\/play\/pkg\/polytabletop_web_bg\.[0-9a-f]{10}\.wasm$/.test(key)) {
    e.respondWith(caches.open("polytabletop-wasm").then(async c => {
      const hit = await c.match(key);
      if (hit) return hit;
      const res = await fetch(r);
      if (res.status === 200 && res.type === "basic" && !res.redirected && !soft404(res)) {
        const copy = res.clone();
        e.waitUntil(c.keys().then(ks => Promise.all(ks.map(k => c.delete(k)))).then(() => c.put(key, copy)).catch(() => {}));
      }
      return res;
    }));
    return;
  }
  // network first (updates arrive), cache as the offline fallback; ?lang=xx / ?g=id share the page entry.
  // Only complete, same-origin, non-redirected 200 responses are stored (no error pages, no partial content).
  e.respondWith(fetch(r).then(res => {
    if (res.status === 200 && res.type === "basic" && !res.redirected && !soft404(res)) {
      const copy = res.clone();
      e.waitUntil(caches.open(CACHE).then(c => c.put(key, copy).then(() => trim(c))).catch(() => {}));
    }
    return res;
  }).catch(async () => (await caches.match(key)) || (r.mode === "navigate" && key.includes("/jocuri/") ? await caches.match("jocuri/index.html") : null) || (r.mode === "navigate" ? await caches.match("index.html") : null) || (r.mode === "navigate" ? new Response(OFFLINE, { status: 503, headers: { "Content-Type": "text/html; charset=utf-8" } }) : Response.error())));
});
