# AL KHALIL — UI/UX · Web & App Development Portfolio

A professional, manageable and fully customizable portfolio website for a combined
**UI/UX design + Front-End development team**, built with **Vue 3, Vite, TypeScript
and Tailwind CSS v4**, using **pnpm** as the package manager.

> Everything you see on the site — people, projects, services, testimonials,
> contact details — lives in **one file**: [`src/data/content.json`](src/data/content.json),
> editable through a friendly **local dashboard** (`pnpm dashboard` →
> <http://127.0.0.1:5174>, never deployed) or by hand as plain JSON.
> No component code required. See [DASHBOARD.md](DASHBOARD.md) and
> [CUSTOMIZATION.md](CUSTOMIZATION.md).

## ✨ Features

- **Pages** — Home (hero, services, selected work, process, team preview, testimonials, contact), `/work` (filterable portfolio), `/work/:slug` (full case studies with metrics + next-project navigation), `/team` (filterable by UI/UX vs Front-End), `/contact`, and a friendly 404.
- **Design + Front-End story** — services, process and team are structured around the two crafts, with consistent badges/filters (`UI/UX`, `Front-End`, `Design + Build`).
- **Light / dark mode** — persisted in `localStorage`, respects the OS setting, applied pre-paint to avoid flashing. Toggle in the header.
- **Accessible by default** — skip link, semantic landmarks, focus-visible rings, `prefers-reduced-motion` support, keyboard-operable filters, labelled forms with inline validation.
- **Animated but calm** — scroll-reveal sections, capability marquee, page transitions, hover lifts on cards.
- **Contact form** — validated front-end form with a success state. Demo mode by default; wiring instructions below.
- **Type-safe content** — all portfolio data is typed (`TeamMember`, `Project`, `Service`…) in `shared/content-types.ts`, so the site and dashboard can never drift.
- **Local content dashboard** — a never-deployed, localhost-only Vue app (`pnpm dashboard`) for editing projects/team/services/testimonials/process/site settings and uploading images, with validation, automatic backups and Export/Import. See [DASHBOARD.md](DASHBOARD.md).

- **Manager PWA** — an installable Rust (Yew → WebAssembly) app in [`manager/`](manager/), deployed with the site at `/manager/`, for editing the same `content.json` from phone or desktop with offline drafts and GitHub sync (publishing commits `content.json`, which redeploys the site). See [manager/README.md](manager/README.md).

## 🛠 Tech stack

| Layer         | Choice                                               |
| ------------- | ---------------------------------------------------- |
| Framework     | Vue 3 (Composition API, `<script setup>`)            |
| Build tool    | Vite 7                                               |
| Language      | TypeScript 5.8 + `vue-tsc`                           |
| Routing       | Vue Router 4 (lazy-loaded views)                     |
| State         | Pinia 3 (theme preferences)                          |
| Styling       | Tailwind CSS v4 (`@theme` design tokens)             |
| Utilities     | `@vueuse/core`, `lucide-vue-next` icons              |
| Package mgr   | **pnpm 10** (pinned via `packageManager` + Corepack) |
| Lint / format | ESLint 9 (Vue + TS) · Prettier 3                     |

## 🚀 Getting started

Prerequisites: **Node ≥ 20** and **pnpm ≥ 10**.

```bash
# If pnpm is not installed yet, enable it via Corepack (ships with Node):
corepack enable
corepack prepare pnpm@10.13.1 --activate

# Inside the project folder:
pnpm install     # install dependencies
pnpm dev         # start the dev server → http://localhost:5173
```

The exact pnpm version is pinned in `package.json` (`packageManager` field),
so Corepack will use the right version automatically.

### Scripts

| Command                     | What it does                                         |
| --------------------------- | ---------------------------------------------------- |
| `pnpm dev`                  | Start Vite dev server with HMR                       |
| `pnpm build`                | Type-check (`vue-tsc`) + production build to `dist/` |
| `pnpm preview`              | Preview the production build locally                 |
| `pnpm type-check`           | Type-check only                                      |
| `pnpm lint`                 | ESLint over the whole project                        |
| `pnpm lint:fix`             | ESLint with auto-fix                                 |
| `pnpm format`               | Format everything with Prettier                      |
| `pnpm format:check`         | Check formatting (CI-friendly)                       |
| `pnpm dashboard`            | Start the local content dashboard (127.0.0.1:5174)   |
| `pnpm dashboard:build`      | Sanity-check that the dashboard compiles             |
| `pnpm dashboard:type-check` | Type-check the dashboard only                        |

## 📁 Project structure

```
uiux-frontend-portfolio/
├── public/
│   ├── favicon.svg
│   └── images/
│       └── projects/            ← project cover artwork (SVG/PNG/JPG)
├── dashboard/                   Local-only content dashboard (git-ignored, never published)
├── shared/
│   └── content-types.ts         Types shared by site + dashboard
├── src/
│   ├── data/
│   │   ├── content.json         ★ THE content file — edit via dashboard / by hand
│   │   └── portfolio.ts         Loader + labels/helpers (no content here)
│   ├── assets/                  (optional: images imported by components)
│   ├── components/
│   │   ├── layout/              AppHeader.vue · AppFooter.vue
│   │   ├── sections/            Hero · Services · Work · Process · Team · Testimonials · Contact
│   │   ├── projects/            ProjectCard.vue
│   │   ├── team/                TeamCard.vue
│   │   └── ui/                  Reveal · SectionHeading · Tag
│   ├── stores/
│   │   └── preferences.ts       Pinia store (theme)
│   ├── styles/
│   │   └── main.css             ★ Design tokens (colours, fonts) — re-brand here
│   ├── views/                   Home · Work · ProjectDetail · Team · Contact · 404
│   ├── router/index.ts
│   ├── main.ts                  App entry (Pinia + Router)
│   └── App.vue
├── index.html                   Title, meta, fonts, theme pre-paint script
├── vite.config.ts               Vue + Tailwind plugins, `@` alias
├── eslint.config.ts · .prettierrc.json
├── DASHBOARD.md                 ★ Local dashboard guide (run, edit, deploy, fix)
└── CUSTOMIZATION.md             ★ Step-by-step customization guide
```

## 🎨 Customization (short version)

1. **Content** — run `pnpm dashboard` and edit there (team, projects, services, contact email…), or edit `src/data/content.json` directly as plain JSON. Field types live in `shared/content-types.ts`.
2. **Brand colours & fonts** — edit the `@theme` block in `src/styles/main.css`.
3. **Images** — upload via the dashboard, or drop files into `public/images/projects/` (covers) / `public/images/team/` (member photos) and reference them in `content.json`.
4. **Logo / name** — `site.name` / `site.suffix` in the dashboard’s Site settings (or `content.json`), plus `public/favicon.svg`.

Full instructions: **[DASHBOARD.md](DASHBOARD.md)** · **[CUSTOMIZATION.md](CUSTOMIZATION.md)**

## ✉️ Connecting the contact form

The form today is a polished demo: it validates input and shows a success state,
but does not transmit anywhere. To receive real enquiries, pick one:

- **Formspree / Web3Forms / Getform** — create a form endpoint, then in
  `ContactSection.vue` replace the `submit()` handler’s `submitted.value = true`
  with a `fetch('https://formspree.io/f/YOUR_ID', { method: 'POST', body: … })`.
- **Your own API** — `POST` the `form` object to your backend endpoint the same way.
- **Mailto fallback** — already linked in the success message and contact details.

## 🚢 Deployment

```bash
pnpm build        # produces dist/
```

Deploy `dist/` to any static host (Netlify, Vercel, Cloudflare Pages, GitHub Pages…).
The build already copies `index.html` to `404.html` (`scripts/spa-fallback.mjs`)
so GitHub Pages deep links work; on other hosts add the standard SPA fallback
(rewrite all routes to `index.html`) as needed. For a GitHub Pages **project**
site under a sub-path, build with `VITE_BASE=/<repo-name>/ pnpm build`.
The dashboard is never deployed — see [DASHBOARD.md](DASHBOARD.md).

## ♿ Accessibility & performance notes

- WCAG-minded markup: landmarks, skip link, focus states, labelled controls, sufficient contrast in both themes.
- `prefers-reduced-motion` disables marquee/reveal/page animations.
- Lazy-loaded route chunks, lazy images, system-font fallbacks for the webfonts.

## 📄 License

Private portfolio template — replace the placeholder content with your team's
real work. Sample people/projects are fictional placeholders.
