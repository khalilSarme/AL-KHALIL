/*
 * ═══════════════════════════════════════════════════════════════════
 *  PORTFOLIO CONTENT  —  data now lives in `content.json` next to
 *  this file, and is managed with the local dashboard:
 *
 *      pnpm dashboard        →  http://127.0.0.1:5174  (local only)
 *
 *  You can still edit `content.json` by hand — it is plain JSON,
 *  fully typed through `shared/content-types.ts` (used by both the
 *  site and the dashboard). This module only loads + labels it.
 *  See DASHBOARD.md and CUSTOMIZATION.md.
 * ═══════════════════════════════════════════════════════════════════
 */

import content from './content.json'
import type {
  PortfolioContent,
  ProjectCategory,
  ProjectPlatform,
  TeamTrack,
} from '../../shared/content-types'

export type {
  PortfolioContent,
  ProcessStep,
  Project,
  ProjectCategory,
  ProjectMetric,
  ProjectPlatform,
  Service,
  SiteSettings,
  SocialLinks,
  TeamMember,
  TeamTrack,
  Testimonial,
} from '../../shared/content-types'

const data = content as unknown as PortfolioContent

export const site = data.site
export const services = data.services
export const processSteps = data.processSteps
export const teamMembers = data.teamMembers
export const projects = data.projects
export const testimonials = data.testimonials

export const categoryLabels: Record<ProjectCategory, string> = {
  uiux: 'UI/UX Design',
  frontend: 'Front-End',
  product: 'Design + Build',
}

export const trackLabels: Record<TeamTrack, string> = {
  design: 'UI/UX Design',
  frontend: 'Front-End Development',
}

export const platformLabels: Record<ProjectPlatform, string> = {
  vue: 'Vue',
  react: 'React',
  'react-native': 'React Native',
  uiux: 'UI/UX only',
  other: 'Other',
}

/* ── Helpers ───────────────────────────────────────────────────── */

export function getProjectBySlug(slug: string): PortfolioContent['projects'][number] | undefined {
  return projects.find((p) => p.slug === slug)
}

export function getNextProject(slug: string): PortfolioContent['projects'][number] | undefined {
  const index = projects.findIndex((p) => p.slug === slug)
  if (index === -1) return undefined
  return projects[(index + 1) % projects.length]
}

/**
 * Resolve a public/ asset path (e.g. "/images/projects/x.svg") against
 * Vite's BASE_URL so covers keep working when the site is deployed to
 * a GitHub Pages sub-path (`VITE_BASE=/repo-name/`). External and
 * data/blob URLs pass through untouched.
 */
export function assetUrl(path: string | undefined): string {
  if (!path) return ''
  if (/^(https?:|data:|blob:)/.test(path)) return path
  const base = import.meta.env.BASE_URL.replace(/\/$/, '')
  return path.startsWith('/') ? `${base}${path}` : `${base}/${path}`
}

export function initialsOf(name: string): string {
  return name
    .split(' ')
    .map((part) => part[0] ?? '')
    .slice(0, 2)
    .join('')
    .toUpperCase()
}
