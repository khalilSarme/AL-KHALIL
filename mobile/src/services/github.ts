import type { RepoConfig } from './storage'
import type { PortfolioContent } from '@/types'
import { base64ToUtf8, utf8ToBase64, bytesToBase64 } from '@/utils/base64'

const API = 'https://api.github.com'

export interface GitHubUser {
  login: string
  name: string | null
  avatar_url: string
}

export interface RemoteFile {
  sha: string
  content: PortfolioContent
}

function headers(token: string): Record<string, string> {
  return {
    Authorization: `Bearer ${token}`,
    Accept: 'application/vnd.github+json',
    'X-GitHub-Api-Version': '2022-11-28',
    'Content-Type': 'application/json',
    'User-Agent': 'AL-KHALIL-Manager',
  }
}

async function gh<T>(token: string, path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`${API}${path}`, {
    ...init,
    headers: { ...headers(token), ...(init?.headers as Record<string, string> | undefined) },
  })
  if (!res.ok) {
    let message = `GitHub API error (${res.status})`
    try {
      const body = (await res.json()) as { message?: string }
      if (body?.message) message = body.message
    } catch {
      /* ignore */
    }
    if (res.status === 401) message = 'Invalid or expired GitHub token. Check your token in Settings.'
    if (res.status === 404) message = 'Repository/file not found (or token has no access). Check owner/repo/branch/path.'
    if (res.status === 409) message = 'Conflict: the file changed on GitHub. Reload content, then try again.'
    throw new Error(message)
  }
  return (await res.json()) as T
}

export async function verifyToken(token: string): Promise<GitHubUser> {
  return gh<GitHubUser>(token, '/user')
}

function decodeContent(b64: string): string {
  return base64ToUtf8(b64)
}

function encodeContent(text: string): string {
  return utf8ToBase64(text)
}

export function encodeBase64(bytes: Uint8Array): string {
  return bytesToBase64(bytes)
}

export async function getContentFile(token: string, config: RepoConfig): Promise<RemoteFile> {
  const path = encodeURIComponent(config.contentPath).replace(/%2F/g, '/')
  const data = await gh<{ sha: string; content: string; encoding: string }>(
    token,
    `/repos/${config.owner}/${config.repo}/contents/${path}?ref=${encodeURIComponent(config.branch)}`,
  )
  if (data.encoding !== 'base64') throw new Error('Unexpected content encoding from GitHub.')
  const text = decodeContent(data.content)
  const content = JSON.parse(text) as PortfolioContent
  return { sha: data.sha, content }
}

export async function saveContentFile(
  token: string,
  config: RepoConfig,
  content: PortfolioContent,
  sha: string,
  message: string,
): Promise<string> {
  const path = encodeURIComponent(config.contentPath).replace(/%2F/g, '/')
  const body = {
    message,
    content: encodeContent(JSON.stringify(content, null, 2) + '\n'),
    sha,
    branch: config.branch,
  }
  const data = await gh<{ content: { sha: string } }>(
    token,
    `/repos/${config.owner}/${config.repo}/contents/${path}`,
    { method: 'PUT', body: JSON.stringify(body) },
  )
  return data.content.sha
}

export async function uploadImageFile(
  token: string,
  config: RepoConfig,
  args: { path: string; base64: string; message: string },
): Promise<void> {
  const path = encodeURIComponent(args.path).replace(/%2F/g, '/')
  // check if exists to get sha (so we can replace)
  let sha: string | undefined
  try {
    const existing = await gh<{ sha: string }>(
      token,
      `/repos/${config.owner}/${config.repo}/contents/${path}?ref=${encodeURIComponent(config.branch)}`,
    )
    sha = existing.sha
  } catch {
    /* file doesn't exist - that's fine */
  }
  const body: Record<string, string> = {
    message: args.message,
    content: args.base64,
    branch: config.branch,
  }
  if (sha) body.sha = sha
  await gh<unknown>(token, `/repos/${config.owner}/${config.repo}/contents/${path}`, {
    method: 'PUT',
    body: JSON.stringify(body),
  })
}

export function isManagedImagePath(path: string | undefined): path is string {
  return typeof path === 'string' && /^\/images\/(projects|team)\/[A-Za-z0-9._-]+$/.test(path)
}

/** Resolve a site image path (/images/...) to a repo path (public/images/...). */
export function repoImagePath(path: string): string {
  return path.replace(/^\//, 'public/')
}

export async function deleteRepoFile(
  token: string,
  config: RepoConfig,
  args: { path: string; message: string },
): Promise<'deleted' | 'missing'> {
  const path = encodeURIComponent(args.path).replace(/%2F/g, '/')
  let sha: string
  try {
    const existing = await gh<{ sha: string }>(
      token,
      `/repos/${config.owner}/${config.repo}/contents/${path}?ref=${encodeURIComponent(config.branch)}`,
    )
    sha = existing.sha
  } catch (e: any) {
    if (String(e?.message || '').includes('not found') || String(e?.message || '').includes('Not Found')) return 'missing'
    // For 404 mapped message
    if (String(e?.message || '').includes('Repository/file not found')) return 'missing'
    throw e
  }
  await gh<unknown>(token, `/repos/${config.owner}/${config.repo}/contents/${path}`, {
    method: 'DELETE',
    body: JSON.stringify({ message: args.message, sha, branch: config.branch }),
  })
  return 'deleted'
}
