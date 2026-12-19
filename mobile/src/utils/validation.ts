import type { PortfolioContent } from '@/types'

export type IssueLevel = 'error' | 'warning' | 'info'
export interface ContentIssue {
  level: IssueLevel
  section: string
  message: string
}

const SLUG_RE = /^[a-z0-9]+(?:-[a-z0-9]+)*$/
const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/

function validHttpUrl(value: string): boolean {
  try {
    const url = new URL(value)
    return url.protocol === 'http:' || url.protocol === 'https:'
  } catch {
    return false
  }
}

export function validateContent(content: PortfolioContent): ContentIssue[] {
  const issues: ContentIssue[] = []
  const push = (level: IssueLevel, section: string, message: string) =>
    issues.push({ level, section, message })

  if (!EMAIL_RE.test(content.site.email)) push('error', 'Site', `Contact email looks invalid.`)

  const slugs = new Set<string>()
  for (const p of content.projects) {
    const label = p.title || p.slug || '(untitled project)'
    if (!p.slug || !SLUG_RE.test(p.slug)) push('error', 'Projects', `"${label}" slug must be kebab-case.`)
    if (p.slug && slugs.has(p.slug)) push('error', 'Projects', `Duplicate slug "${p.slug}".`)
    if (p.slug) slugs.add(p.slug)
    if (!p.title.trim()) push('error', 'Projects', `"${label}" has no title.`)
    if (!p.client.trim()) push('error', 'Projects', `"${label}" has no client.`)
    if (!p.summary.trim()) push('error', 'Projects', `"${label}" has no summary.`)
    if (!p.cover) push('error', 'Projects', `"${label}" has no cover image.`)
    if (p.liveUrl && !validHttpUrl(p.liveUrl)) push('error', 'Projects', `"${label}" live URL is invalid.`)
    if (p.repoUrl && !validHttpUrl(p.repoUrl)) push('error', 'Projects', `"${label}" repo URL is invalid.`)
  }

  const ids = new Set<string>()
  for (const m of content.teamMembers) {
    const label = m.name || m.id || '(unnamed member)'
    if (!m.id || !SLUG_RE.test(m.id)) push('error', 'Team', `"${label}" id must be kebab-case.`)
    if (m.id && ids.has(m.id)) push('error', 'Team', `Duplicate member id "${m.id}".`)
    if (m.id) ids.add(m.id)
    if (!m.name.trim()) push('error', 'Team', `"${label}" has no name.`)
    if (!m.role.trim()) push('error', 'Team', `"${label}" has no role.`)
  }
  return issues
}
