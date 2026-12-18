# AL KHALIL Manager — Rust PWA

An installable Progressive Web App, written in **Rust (Yew → WebAssembly)**,
for managing the [AL KHALIL portfolio](https://github.com/khalilSarme/Al-Khalil)
from your phone or desktop — with **GitHub sync** and **offline drafts**.

Everything the portfolio site displays lives in one file,
`src/data/content.json` (site settings, services, process steps, team,
projects, testimonials). This app is a friendly editor for that file:

1. **Load from GitHub** pulls the current `content.json` (no token needed —
   the repo is public).
2. Edit anything: projects (incl. metrics, tags, stack, case study), team
   (track, skills, avatar hue, socials), services, process, testimonials,
   site/hero/contact settings. Add / duplicate / delete / reorder everywhere.
3. Drafts **autosave on the device** on every change and survive closing
   the app — fully offline.
4. **Publish to GitHub** commits the updated `content.json` to
   `khalilSarme/Al-Khalil` via the GitHub Contents API. That push triggers
   the repo's existing GitHub Pages workflow, which rebuilds and redeploys
   the portfolio automatically.

Cover/photo images can also be uploaded from the editors; they commit
immediately to `public/images/projects/` or `public/images/team/` in the
repo (separately from publishing `content.json`, which then references
them). Import/export of `content.json` as a file is in the Sync tab.

## Quick start (local development)

Prerequisites: [Rust](https://rustup.rs) (stable) with the WASM target, and
[Trunk](https://trunkrs.dev):

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked   # or download a Trunk binary release

cd manager
trunk serve                    # http://127.0.0.1:8080 (hot reload)
```

Production build:

```bash
trunk build --release          # outputs dist/
```

The build uses a **relative public URL** (`./`, see `Trunk.toml`), so the
same `dist/` works from a domain root and from a sub-path like `/manager/`
without rebuilding. Serve `dist/` with any static host, e.g.
`python3 -m http.server -d dist 8080`.

Run the model/validation tests (native, no browser needed):

```bash
cargo test
```

## Create your GitHub token (one time, ~2 minutes)

Publishing needs a token. Use a **fine-grained personal access token**
scoped to only this one repository:

1. Go to <https://github.com/settings/personal-access-tokens/new>
   (GitHub → Settings → Developer settings → Personal access tokens →
   Fine-grained tokens → Generate new token).
2. **Token name:** e.g. `AL KHALIL Manager`. **Expiration:** pick something
   you're comfortable with (e.g. 90 days — you can regenerate later).
3. **Repository access:** *Only select repositories* → `khalilSarme/Al-Khalil`.
4. **Repository permissions:** set **Contents** to **Read and write**.
   Leave everything else as *No access*.
5. Generate, copy the token (`github_pat_…`), and paste it into the app's
   **Sync** tab. Never send it to anyone or commit it anywhere.

### Token storage & security

- By default the token is kept **in memory only** — close the app and it's
  gone; you'll paste it again next session.
- The Sync tab has an opt-in **"Remember token on this device"** checkbox.
  Only enable it on your own phone/computer: the token is then stored in
  the browser's `localStorage`, where anyone with access to that browser
  profile could read it. **Forget token** wipes it.
- The token is only ever sent to `api.github.com` as an `Authorization`
  header. It is never logged, never put in the draft, and never exported.
- Because the token can only write contents of this one repo, the worst
  case if it leaks is someone editing your portfolio — revoke it any time
  from the same GitHub settings page.

## How sync & publishing work

- **Load** — `GET /repos/{owner}/{repo}/contents/{path}?ref={branch}`.
  The response's base64 content is decoded and the blob **SHA is stored**.
- **Publish** — `PUT` to the same endpoint with pretty-printed JSON
  (2-space indent + trailing newline), your commit message, the branch,
  and the stored SHA.
- **Conflict safety** — if `content.json` changed on GitHub since you
  loaded it (another device, a manual commit), GitHub rejects the publish
  (409/422) and the app tells you to Load first and re-apply your edits.
  It **never force-overwrites**.
- Validation mirrors the old local dashboard (`DASHBOARD.md`): required
  fields, unique kebab-case slugs/ids, email shape, http(s) URLs, hue
  0–360, fixed category/track/platform values. Errors block publishing;
  warnings (missing cover alt text, no featured project, …) don't.
- Owner/repo/branch/path and the commit message are editable in the Sync
  tab (defaults: `khalilSarme` / `Al-Khalil` / `main` /
  `src/data/content.json`).

### Offline behaviour

- The service worker precaches the app shell and runtime-caches the
  hashed JS/WASM/CSS, so after the first visit the app opens offline.
- Your draft, the last synced snapshot, settings and blob SHA are stored
  in `localStorage` and restored on launch. The header shows
  **Unsaved changes** whenever the draft differs from the last synced
  version; **Discard draft** reverts to it.
- First run (no draft yet) seeds from the repo's `src/data/content.json`
  as it was when the app was built (embedded from
  `../src/data/content.json` at compile time), so it works offline
  immediately. Use **Load from GitHub** to get the live version.
- GitHub API calls and image previews are never cached.

## Deployment

> ⚠️ PWA installation (and service workers) require **HTTPS or
> localhost**. Opening `dist/index.html` as a `file://` page won't install.

This project lives in the portfolio repo as `manager/`, and the repo's
existing Pages workflow (`.github/workflows/deploy-pages.yml`) builds it
on every push to `main` and serves it next to the portfolio:

- Portfolio: `https://khalilsarme.github.io/Al-Khalil/`
- Manager:   `https://khalilsarme.github.io/Al-Khalil/manager/`

The workflow installs Rust + Trunk, runs `cargo test`, builds the PWA
with a relative public URL (`./`, see `Trunk.toml`), and copies the
result into `dist/manager/` before uploading the Pages artifact. The
service worker and manifest use relative scope (`./`), so the manager
only controls `/manager/` and never interferes with the portfolio.
Publishing from the manager commits `src/data/content.json`, which
triggers the same workflow — so the portfolio and the manager's embedded
seed are rebuilt from the new content automatically.

The manager UI is public (anyone can open the page) but contains no
secrets: publishing still requires your personal token, entered in your
own browser. To remove the manager, delete the `manager/` folder and the
manager steps from the workflow, then push.

## Project layout

```
index.html              PWA shell, manifest/SW/install glue (minimal JS)
styles.css              Brand tokens from the portfolio (navy/periwinkle)
manifest.webmanifest    Install metadata + icons
sw.js                   Service worker (app-shell + runtime cache)
icon.svg, icons/        AK brand icons (192/512/maskable/apple-touch)
src/main.rs             Entry point (mounts the Yew app)
src/model.rs            Content types, normalisation, validation, slugify,
                        base64 — pure logic, covered by `cargo test`
src/github.rs           GitHub Contents API client (load/publish/upload)
src/app.rs              Yew UI: all section editors, drafts, sync UI
```

Stack: Rust stable · Yew 0.21 (CSR) · wasm-bindgen 0.2 · gloo-net 0.6 ·
gloo-file 0.3 · serde/serde_json · base64 0.22 · Trunk 0.22.

## Known limitations (v1)

- Live publish/upload can only be exercised with your real token; the API
  calls follow the documented Contents API contract and handle
  401/403/404/409/422 with readable messages.
- Image upload replaces a same-named file in `public/images/…` (after a
  confirmation) and commits immediately — there's no image library or
  delete; remove unused images in Git.
- Service icons are limited to the portfolio's icon map
  (`sparkles`, `pen-tool`, `code`, `search`, `rocket`, `accessibility`).
- One content file, one branch at a time; no multi-user collaboration or
  merge UI — conflicts are resolved by reloading and re-applying edits.
