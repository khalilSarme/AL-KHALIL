# Customization Guide

This site is designed so that **non-developers can maintain almost everything**
from one friendly local dashboard (`pnpm dashboard` → http://127.0.0.1:5174,
see [DASHBOARD.md](DASHBOARD.md)) — or by editing one plain-JSON file.
Developers only need to touch components for structural changes.

There are just **three places** to customize:

| #   | What             | Where                                                    |
| --- | ---------------- | -------------------------------------------------------- |
| 1   | All text content | Dashboard (`pnpm dashboard`) → `src/data/content.json`   |
| 2   | Colours & fonts  | `src/styles/main.css` (the `@theme` block)               |
| 3   | Images           | Dashboard upload → `public/images/projects/` / `…/team/` |

---

## 1. Content — dashboard or `src/data/content.json`

**Recommended:** run `pnpm dashboard`, click sections in the sidebar, edit the
forms, press **Save changes**. The dashboard validates your edits, backs up
the previous file to `.dashboard-backups/`, and rewrites `content.json` — the
portfolio site (`pnpm dev`) picks the change up on refresh. Full walkthrough,
validation rules and troubleshooting: [DASHBOARD.md](DASHBOARD.md).

**By hand:** open `src/data/content.json`. It is plain JSON with six top-level
keys (`site`, `services`, `processSteps`, `teamMembers`, `projects`,
`testimonials`); field types are defined in `shared/content-types.ts`.
`src/data/portfolio.ts` is now only a thin loader (labels + helpers) — there
is no content left in it to edit. Copy an entry, change the words, save,
refresh. (JSON has no comments, so the snippets below use `// ← …` notes
that are **not** part of the file.)

### Site settings (`site`)

```json
{
  "name": "AL",
  "suffix": "KHALIL",
  "tagline": "UI/UX Design & Front-End Development Team",
  "heroTitleTop": "We design products",
  "heroTitleAccent": "people love",
  "heroTitleBottom": "to use.",
  "heroLead": "One or two sentences under the hero headline…",
  "email": "hello@forma.studio",
  "phone": "+49 30 555 0142",
  "location": "Berlin · Remote-first, worldwide",
  "availability": "Booking new projects for Q3 2026",
  "stats": [{ "value": "48+", "label": "Projects shipped" }],
  "clients": ["Lumen Bank"],
  "marquee": ["UX Research"],
  "socials": { "linkedin": "…", "github": "…", "dribbble": "…", "x": "…" }
}
```

(`name` = logo first word, `suffix` = muted second word, `heroTitleAccent` =
accent-coloured words.)

Tip: delete an optional social (e.g. `x`) — or leave its dashboard field
empty — and its footer/icon links disappear automatically.

### Add or edit a team member

In the dashboard: **Team → New**, or copy any object inside `teamMembers`:

```json
{
  "id": "alex-rivera",
  "name": "Alex Rivera",
  "role": "Lead Front-End Engineer",
  "track": "frontend",
  "bio": "One or two sentences…",
  "location": "Barcelona, ES",
  "photo": "/images/team/alex.jpg",
  "skills": ["Vue 3", "TypeScript"],
  "hue": 262,
  "socials": { "linkedin": "…", "github": "…" }
}
```

(`id` = unique kebab-case; `track` is `frontend` or `design`; omit `photo`
— or clear it in the dashboard — to use the initials avatar coloured by
`hue`, 0–360; keep only socials you have.)

- `track: 'design'` shows under the **UI/UX Design** filter; `'frontend'` under **Front-End Development**.
- With no `photo`, a nice initials avatar is generated (colour from `hue`).

### Add a project (case study)

In the dashboard: **Projects → New** (or **Overview → New project**), or copy
any object inside `projects`:

```json
{
  "slug": "my-project",
  "title": "My Project",
  "client": "Client Name",
  "year": "2026",
  "category": "product",
  "platform": "vue",
  "summary": "One-liner for cards.",
  "cover": "/images/projects/my-project.jpg",
  "coverAlt": "Describe the image for screen readers",
  "liveUrl": "https://you.github.io/my-project/",
  "repoUrl": "https://github.com/you/my-project",
  "tags": ["SaaS", "Vue 3"],
  "featured": true,
  "services": ["UX Research", "UI Design"],
  "stack": ["Vue 3", "TypeScript"],
  "deliverables": ["Design system", "Web app"],
  "challenge": "…",
  "approach": "…",
  "outcome": "…",
  "metrics": [{ "value": "+40%", "label": "Conversion" }]
}
```

(`slug` = page URL `/work/my-project`; upload the cover via the dashboard or
put the file in `public/images/projects/`; `featured: true` shows it in
“Selected work” on the home page; `metrics` render as big numbers. Optional
extras: `platform` — `vue` | `react` | `react-native` | `uiux` | `other`,
shown as “Built with” — plus `liveUrl` (deployed build URL) and `repoUrl`
(source repo), which power the buttons on the project page.)

Categories drive the filter tabs on the Work page:

- `'uiux'` → **UI/UX Design**
- `'frontend'` → **Front-End**
- `'product'` → **Design + Build**

(Labels can be renamed in `categoryLabels` in `src/data/portfolio.ts` — the
loader file next to `content.json`; that is a developer/brand-string change,
the dashboard values themselves stay `uiux` / `frontend` / `product`.)

### Services, process, testimonials

- `services` — each card has an `icon` name (`search`, `pen-tool`, `code`, `sparkles`, `accessibility`, `rocket`), a `track` (`design` | `frontend` | `both`) for its badge, title, description and bullet points.
- `processSteps` — the numbered “How we work” timeline.
- `testimonials` — client quotes (shown on the home page above the client list).

---

## 2. Brand colours & fonts — `src/styles/main.css`

The `@theme` block defines design tokens used everywhere:

```css
@theme {
  --font-sans: 'Inter', ui-sans-system, system-ui, sans-serif;
  --font-display: 'Space Grotesk', 'Inter', sans-serif;  /* headings */
  --font-mono: 'JetBrains Mono', monospace;              /* labels */

  --color-paper: #f7f5f0;        /* page background (light)   */
  --color-ink: #141310;          /* main text / dark surfaces */
  --color-muted: #6f6c62;        /* secondary text            */
  --color-line: #dedacd;         /* borders                   */
  --color-accent: #ff4d24;       /* brand accent (buttons…)   */
  --color-accent-deep: #d93a16;  /* accent hover              */
  …
}
```

Change `--color-accent` and the whole site re-brands instantly. Dark-mode
values live in the `.dark { … }` block right below — adjust them in parallel.

Fonts are loaded in `index.html` (Google Fonts). To swap fonts, replace the
`<link>` there and update the `--font-*` variables above.

---

## 3. Images

| What                   | Folder                    | Notes                                  |
| ---------------------- | ------------------------- | -------------------------------------- |
| Project covers         | `public/images/projects/` | 1200×800 (3:2) looks best; SVG/PNG/JPG |
| Team photos (optional) | `public/images/team/`     | Square portraits; omit to use initials |
| Favicon / logo mark    | `public/favicon.svg`      | Single-colour SVG works best           |

Easiest: use the dashboard’s image picker (upload lands the file in the right
folder and fills the path for you). By hand, reference the file in
`content.json`, e.g. `"cover": "/images/projects/my-project.jpg"`, then
commit both the image and `content.json` (see DASHBOARD.md → Deploying).

> The six sample covers are original abstract SVG artworks generated for this
> template — replace them with real project screenshots any time.

---

## 4. Logo & name

- Text logo: `site.name` + `site.suffix` (dashboard → Site settings, or
  `content.json`). The little “F.” monogram
  tile in `AppHeader.vue`/`AppFooter.vue` is a styled `<span>` — swap the letter
  to match your name, or replace with an `<img src="/logo.svg">`.
- Favicon: replace `public/favicon.svg`.

## 5. Page title & SEO

Edit `<title>` and the `<meta name="description">` / Open Graph tags in `index.html`.
Per-page titles are composed in `src/router/index.ts` from `site` settings.

## 6. Contact form delivery

The form is a front-end demo (validates + shows success). To receive real
messages, POST to a form service from `submit()` in
`src/components/sections/ContactSection.vue` — e.g. Formspree:

```ts
await fetch('https://formspree.io/f/YOUR_FORM_ID', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
  body: JSON.stringify(form),
})
```

Full details in `README.md` → “Connecting the contact form”.

## 7. Adding a page (developers)

1. Create `src/views/MyView.vue`.
2. Register it in `src/router/index.ts` (lazy `() => import(...)`, give it a `meta.title`).
3. Add a link in `AppHeader.vue` (`links`) and, if suitable, `AppFooter.vue`.
4. Reuse section components (`ContactSection`, `SectionHeading`, `Reveal`…) to keep the design consistent.
