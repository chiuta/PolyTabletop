// PolyTabletop service worker (generat de tools/site/gen_pages.py; nu editați manual).
// Cache-ul e versionat după conținut (34b4d6083d): la deploy se creează unul nou, cele vechi se șterg la activare.
const CACHE = "polytabletop-34b4d6083d";
const FILES = ["./", "index.html", "jocuri/index.html", "play/", "play/scene.js", "play/scene3d.js", "play/scene_fx.js", "manifest.webmanifest", "icon.svg", "icon-192.png", "icon-512.png", "icon-maskable-512.png"];
const MAX_ENTRIES = 250;   // a visitor browsing 1200 game pages must not fill the quota: oldest non-core entries are evicted (FIFO)
const CORE = new Set(FILES.map(f => new URL(f, self.registration.scope).pathname));
async function trim(c) {
  const ks = await c.keys();
  for (const k of ks.slice(0, Math.max(0, ks.length - MAX_ENTRIES))) if (!CORE.has(new URL(k.url).pathname)) await c.delete(k);
}
const OFFLINE = '<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>PolyTabletop</title><body style="font:16px system-ui;margin:2rem"><h1>PolyTabletop</h1><p>Offline. Reconnect and reload.</p>';
self.addEventListener("install", e => {
  e.waitUntil(caches.open(CACHE).then(c => Promise.all(FILES.map(f => c.add(f).catch(() => {})))).then(() => self.skipWaiting()));
});
self.addEventListener("activate", e => {
  e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== CACHE && !k.startsWith("polytabletop-wasm")).map(k => caches.delete(k)))).then(() => self.clients.claim()));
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
      if (res.status === 200 && res.type === "basic" && !res.redirected) {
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
    if (res.status === 200 && res.type === "basic" && !res.redirected) {
      const copy = res.clone();
      e.waitUntil(caches.open(CACHE).then(c => c.put(key, copy).then(() => trim(c))).catch(() => {}));
    }
    return res;
  }).catch(async () => (await caches.match(key)) || (r.mode === "navigate" && key.includes("/jocuri/") ? await caches.match("jocuri/index.html") : null) || (r.mode === "navigate" ? await caches.match("index.html") : null) || (r.mode === "navigate" ? new Response(OFFLINE, { status: 503, headers: { "Content-Type": "text/html; charset=utf-8" } }) : Response.error())));
});
