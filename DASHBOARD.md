# Local Content Dashboard

A small, **local-only** admin UI for editing everything on the portfolio site —
projects, team, services, testimonials, process steps and site settings —
without touching code. It replaces hand-editing the old `portfolio.ts` file.

> 📱 **Prefer editing from your phone?** The Rust manager PWA in
> [`manager/`](manager/README.md) edits the same `content.json` with
> offline drafts and publishes by committing to GitHub. It is deployed
> with the site at `/manager/`. This local dashboard remains available
> for offline, no-token editing on your own machine.
>
> ⚠️ The dashboard is a development tool that runs on your own machine at
> `127.0.0.1:5174` with **no authentication**. Never deploy it, never expose
> its port, and never point it at a public host. Only the portfolio site
> (`pnpm build` → `dist/`) is deployed.

## Quick start

```bash
pnpm install                  # installs the portfolio site
pnpm --dir dashboard install  # once only: installs the standalone dashboard
pnpm dashboard                # this terminal: dashboard + its local file API on :5174
pnpm dev                      # second terminal: the portfolio site itself on :5173
```

The `dashboard/` folder is **git-ignored and never published** (see
`.gitignore`) — it has its own lockfile and is not part of the repo
workspace. Open <http://127.0.0.1:5174>. The dashboard loads
`src/data/content.json` through the dev server, so **it only works when
started with `pnpm dashboard`** (a static `dashboard:build` output has no
file API and shows a “Couldn’t load your content” error).

## How it works

```
dashboard/                 Vue 3 app (this UI)
└── vite.config.ts         …plus a dev-server plugin that adds the local API:

  GET  /api/health         liveness + whether content.json exists
  GET  /api/content        read  src/data/content.json
  POST /api/content        validate → back up → atomically rewrite content.json
  POST /api/upload         write an image to public/images/{projects,team}/
  GET  /api/image?path=…   preview an image from public/images/…

src/data/content.json      ★ the single content file the site reads
src/data/portfolio.ts      loader + labels (category/platform/track), assetUrl()
shared/content-types.ts    shared TypeScript types for site AND dashboard
.dashboard-backups/        automatic backups, last 20 saves (git-ignored)
```

The same JSON shape is typed once in `shared/content-types.ts`, validated
client-side for friendly messages, and re-validated server-side on every save —
a bad save can’t corrupt the file (the write is atomic via a temp file +
rename, after a timestamped backup). On load/import, content is also
_normalised_ (`dashboard/src/normalize.ts`): missing fields get safe defaults
and empty optional strings are dropped, so an older or hand-edited
`content.json` can’t white-screen the editors — structurally wrong files
(including unknown/missing top-level keys) are rejected with a readable
message instead. A failed reload never discards unsaved dashboard work.

## Editing content

| Section           | What you can do                                                                                                                                                                                                                                                                                   |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Overview**      | Counts, content-health report (errors / warnings / tips), storage info, quick “New project”                                                                                                                                                                                                       |
| **Projects**      | Search/filter, add, duplicate, reorder, delete; title, client, slug, year, category, platform (Vue/React/React Native/UI-UX/other), featured flag, summary, cover (upload or path) + alt text, live-demo & repository URLs, tags/services/stack/deliverables, challenge/approach/outcome, metrics |
| **Team**          | Add, duplicate, reorder, delete; name, role, track, id, location, initials override, bio, skills, photo upload or path, avatar hue, social links                                                                                                                                                  |
| **Services**      | Add/reorder/delete; icon (must exist in the site’s icon map), track, title, description, bullet points                                                                                                                                                                                            |
| **Testimonials**  | Add/reorder/delete; quote, author, role, company                                                                                                                                                                                                                                                  |
| **Process**       | Add/reorder/delete steps; number, title, duration, description                                                                                                                                                                                                                                    |
| **Site settings** | Brand name/suffix/tagline, hero lines + lead, email/phone/location/availability, hero stats, client names, marquee words, footer socials                                                                                                                                                          |

Workflow:

1. Edit in the dashboard — the top bar shows **Unsaved changes** until you save.
2. Click **Save changes**. The server validates, backs up the previous file to
   `.dashboard-backups/content-<timestamp>.json`, and rewrites `content.json`.
3. Preview on the site (`pnpm dev`, or the dashboard’s **View portfolio** button).
4. Commit and deploy (below). Uploaded images land directly in
   `public/images/projects/` or `public/images/team/` — commit those too.

Other top-bar actions: **Reload** from disk, **Discard** unsaved changes,
**Export** `content.json`, **Import** a `content.json` (must contain `site`,
`services`, `processSteps`, `teamMembers`, `projects`, `testimonials`).
No image is ever deleted for you — remove unused files from `public/images/`
by hand or with Git.

## Validation rules (errors block saving)

- Project slugs and team ids: unique, kebab-case (`a-z`, `0-9`, `-`).
- Required text must be non-empty (titles, clients, summaries, covers, …).
- `site.email` must look like an email; `liveUrl`/`repoUrl` must be valid
  `http(s)` URLs when set.
- Team `hue` 0–360; category/track/platform values from the fixed lists.

Warnings and tips (Overview → _Content health_) don’t block saving: missing
cover alt text, empty case-study sections, no featured project, members
without photos, missing live-demo URLs, and similar polish.

## Deploying what the dashboard produced

The dashboard manages the deployed site **indirectly, through Git** — GitHub
Pages is a static host with no server or database, so nothing can save
directly to the live site. The loop is:

```bash
# 1. Edit + Save in the dashboard (writes content.json, uploads land in public/images)
# 2. Preview locally:  pnpm dev  (or pnpm build && pnpm preview)
# 3. Commit the content the dashboard wrote, and push:
git add src/data/content.json public/images
git commit -m "Update portfolio content"
git push
# 4. GitHub Actions rebuilds dist/ and publishes it (see below).
```

This publishes the **built files only**: Pages serves the `dist/` artifact,
never the source, and never the dashboard (`dashboard:build` exists only as a
compile sanity-check).

### Option A — GitHub Actions (recommended, already wired)

This repo ships [`.github/workflows/deploy-pages.yml`](.github/workflows/deploy-pages.yml).
It triggers on every push to `main`, builds with the correct base path
automatically (`/<repo>/` for project sites, `/` for `<user>.github.io`
sites), and publishes `dist/` via the official Pages actions.

One-time setup: on GitHub go to **Settings → Pages → Build and deployment →
Source: “GitHub Actions”**, then push. Your site appears at
`https://<user>.github.io/<repo>/` (watch the Actions tab for the URL).

### Option B — Publish a built `dist/` manually (no Actions)

```bash
VITE_BASE=/<repo-name>/ pnpm build   # omit VITE_BASE for a user/custom-domain site
npx gh-pages -d dist                 # pushes dist/ contents to a gh-pages branch…
# …then Settings → Pages → Source: "Deploy from a branch" → gh-pages / root
```

(Equivalently: copy the _contents_ of `dist/` into a `<user>.github.io` repo
and push — that repo then serves the build as-is.)

### Notes

- For a GitHub Pages **project** site served from a sub-path
  (`https://you.github.io/<repo>/`), cover/photo/logo paths are resolved
  against `VITE_BASE` automatically (`assetUrl()` in
  `src/data/portfolio.ts`); with Option A you don't set it by hand.
- `pnpm build` already copies `index.html` → `404.html`
  (`scripts/spa-fallback.mjs`) so deep links like `/work/my-project` work
  on GitHub Pages.
- Link your own deployed projects the same way: publish each project's
  build (its own repo/Pages site), then paste its URL into the dashboard
  project's _Live demo URL_ — the portfolio links out to it.

## Editing by hand (alternative)

`src/data/content.json` is plain JSON — you can edit it directly (or export
from the dashboard and import back later). Keep the six top-level keys
(`site`, `services`, `processSteps`, `teamMembers`, `projects`,
`testimonials`) and field names/types from `shared/content-types.ts`.
`src/data/portfolio.ts` only loads the JSON and adds labels/helpers; there is
no content left in it to edit. (`content.json` is machine-written by the
dashboard on save, so it is excluded from Prettier via `.prettierignore` —
like `pnpm-lock.yaml`.) Colors/fonts still live in
`src/styles/main.css`, and the step-by-step guide is in
[CUSTOMIZATION.md](CUSTOMIZATION.md).

## Troubleshooting

- **“Couldn’t load your content”** — the dashboard wasn’t started with
  `pnpm dashboard` (the API exists only in its dev server), or
  `src/data/content.json` is missing/invalid JSON. Start it from the repo
  root and click **Try again**.
- **Port 5174 already in use** — stop the other process, or run
  `pnpm --filter uiux-frontend-portfolio-dashboard dev -- --port 5176`
  locally (the site needs no change; only the dashboard uses this port).
- **Save rejected** — the error banner lists every validation problem from
  the server; fix those fields on the Overview health report / editors.
- **Restore the previous content** — copy the newest file from
  `.dashboard-backups/` back over `src/data/content.json`, or use Git
  (`git checkout -- src/data/content.json public/images`).
- **Uploaded image doesn’t show on the deployed site** — make sure the file
  under `public/images/…` is committed, then rebuild; check the project’s
  `cover` (or member `photo`) path matches exactly.
