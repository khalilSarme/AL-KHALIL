import { getConfig, getToken } from './storage'
import { getContentFile, saveContentFile } from './github'
import { validateContent } from '@/utils/validation'
import type { PortfolioContent } from '@/types'

/**
 * In-memory working copy of content.json (like the web dashboard's store),
 * backed by GitHub (the source of truth). The `sha` guards against
 * overwriting remote changes.
 */
let working: PortfolioContent | null = null
let savedSnapshot = ''
let remoteSha: string | null = null
let lastLoadedAt = ''

type Listener = () => void
const listeners = new Set<Listener>()

function notify() {
  for (const l of listeners) l()
}

export function subscribe(listener: Listener): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

export function getWorking(): PortfolioContent | null {
  return working
}

export function getMeta() {
  return { sha: remoteSha, lastLoadedAt }
}

export function isDirty(): boolean {
  return working !== null && JSON.stringify(working) !== savedSnapshot
}

export function setWorking(next: PortfolioContent): void {
  working = structuredClone(next)
  notify()
}

export function updateWorking(mutator: (draft: PortfolioContent) => void): void {
  if (!working) return
  const draft = structuredClone(working)
  mutator(draft)
  working = draft
  notify()
}

export function discard(): void {
  if (!savedSnapshot) return
  working = JSON.parse(savedSnapshot) as PortfolioContent
  notify()
}

export async function loadFromGitHub(): Promise<PortfolioContent> {
  const token = await getToken()
  if (!token) throw new Error('No GitHub token configured. Open Settings and add your token.')
  const config = await getConfig()
  const { sha, content } = await getContentFile(token, config)
  working = content
  savedSnapshot = JSON.stringify(content)
  remoteSha = sha
  lastLoadedAt = new Date().toISOString()
  notify()
  return content
}

export async function saveToGitHub(commitMessage?: string): Promise<string> {
  if (!working) throw new Error('Nothing to save.')
  if (!remoteSha) throw new Error('Missing remote file SHA. Reload content first.')
  const issues = validateContent(working)
  const errors = issues.filter((i) => i.level === 'error')
  if (errors.length) {
    throw new Error(`Fix before saving:\n${errors.map((e) => `- ${e.message}`).join('\n')}`)
  }
  const token = await getToken()
  if (!token) throw new Error('No GitHub token configured. Open Settings and add your token.')
  const config = await getConfig()
  const message = commitMessage?.trim() || 'Update portfolio content (mobile manager)'
  const newSha = await saveContentFile(token, config, working, remoteSha, message)
  remoteSha = newSha
  savedSnapshot = JSON.stringify(working)
  lastLoadedAt = new Date().toISOString()
  notify()
  return newSha
}
