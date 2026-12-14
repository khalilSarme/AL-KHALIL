/*
 * GitHub Pages SPA fallback: copy the built index.html to 404.html so
 * deep links (/work/my-project, /team, …) serve the app instead of
 * GitHub's 404 page. Harmless on other static hosts. Run automatically
 * at the end of `pnpm build`.
 */
import { copyFileSync, existsSync } from 'node:fs'
import { join } from 'node:path'

const indexHtml = join(process.cwd(), 'dist', 'index.html')
const fallback = join(process.cwd(), 'dist', '404.html')

if (!existsSync(indexHtml)) {
  console.error(`[spa-fallback] ${indexHtml} not found — build first.`)
  process.exit(1)
}

copyFileSync(indexHtml, fallback)
console.log('[spa-fallback] dist/index.html -> dist/404.html (GitHub Pages deep links)')
