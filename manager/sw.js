/* AL KHALIL Manager service worker.
   App-shell precache + runtime cache-first for same-origin GETs, so the
   hashed Rust/WASM/JS assets Trunk emits are cached on first visit and the
   manager then opens fully offline. Cross-origin requests (GitHub API,
   raw.githubusercontent.com previews) are never cached. */
const CACHE = "al-khalil-manager-v1";
const SHELL = [
  "./",
  "./index.html",
  "./manifest.webmanifest",
  // Note: Trunk emits hashed CSS/JS/WASM filenames; those are cached at
  // runtime by the fetch handler below instead of precached here.
  "./icon.svg",
  "./icons/icon-192.png",
  "./icons/icon-512.png",
  "./icons/icon-maskable-512.png",
  "./icons/apple-touch-icon.png",
];

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches
      .open(CACHE)
      .then((cache) => cache.addAll(SHELL))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k)))
      )
      .then(() => self.clients.claim())
  );
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return; // GitHub API etc.: network only

  if (request.mode === "navigate") {
    // Network-first for navigations so a new deploy is picked up, with the
    // cached shell as the offline fallback.
    event.respondWith(
      fetch(request)
        .then((response) => {
          const copy = response.clone();
          caches.open(CACHE).then((cache) => cache.put("./index.html", copy));
          return response;
        })
        .catch(() => caches.match("./index.html"))
    );
    return;
  }

  // Cache-first for static assets (hashed wasm/js/css/icons).
  event.respondWith(
    caches.match(request).then(
      (cached) =>
        cached ||
        fetch(request).then((response) => {
          if (response.ok) {
            const copy = response.clone();
            caches.open(CACHE).then((cache) => cache.put(request, copy));
          }
          return response;
        })
    )
  );
});
