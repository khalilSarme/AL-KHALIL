/*
 * Shared content types — single source of truth for BOTH apps:
 *   • the portfolio site (src/data/portfolio.ts re-exports these)
 *   • the local content dashboard (dashboard/)
 *
 * The actual data lives in src/data/content.json and is edited
 * either by hand or through the dashboard (see DASHBOARD.md).
 */

export type TeamTrack = 'design' | 'frontend'
export type ProjectCategory = 'uiux' | 'frontend' | 'product'

/** Tech platform a project was built with (shown on the project page). */
export type ProjectPlatform = 'vue' | 'react' | 'react-native' | 'uiux' | 'other'

export interface SocialLinks {
  linkedin?: string
  github?: string
  dribbble?: string
  website?: string
  x?: string
}

export interface TeamMember {
  id: string
  name: string
  role: string
  track: TeamTrack
  bio: string
  location: string
  /** Shown when no photo is provided, e.g. "MC". Computed automatically if omitted. */
  initials?: string
  /** Optional photo, e.g. "/images/team/maya.jpg". Omit to use the initials avatar. */
  photo?: string
  skills: string[]
  /** Accent hue (0–360) used for the initials avatar gradient. */
  hue: number
  socials: SocialLinks
}

export interface ProjectMetric {
  value: string
  label: string
}

export interface Project {
  slug: string
  title: string
  client: string
  year: string
  category: ProjectCategory
  /** Optional: 'vue' | 'react' | 'react-native' | 'uiux' | 'other' */
  platform?: ProjectPlatform
  /** Short one-liner shown on cards. */
  summary: string
  /** Cover image path under /public, e.g. "/images/projects/lumen-bank.svg" */
  cover: string
  coverAlt: string
  /**
   * Live deployed build — e.g. the `dist/` of your Vue/React project
   * published on GitHub Pages: "https://you.github.io/my-project/"
   */
  liveUrl?: string
  /** Source-code repository, e.g. "https://github.com/you/my-project" */
  repoUrl?: string
  tags: string[]
  featured?: boolean
  services: string[]
  stack: string[]
  deliverables: string[]
  /** Case-study story shown on the project page. */
  challenge: string
  approach: string
  outcome: string
  metrics: ProjectMetric[]
}

export interface Service {
  icon: string
  track: 'design' | 'frontend' | 'both'
  title: string
  description: string
  points: string[]
}

export interface Testimonial {
  quote: string
  name: string
  role: string
  company: string
}

export interface ProcessStep {
  number: string
  title: string
  description: string
  duration: string
}

export interface SiteStat {
  value: string
  label: string
}

export interface SiteSettings {
  name: string
  suffix: string
  tagline: string
  heroTitleTop: string
  heroTitleAccent: string
  heroTitleBottom: string
  heroLead: string
  email: string
  phone: string
  location: string
  availability: string
  stats: SiteStat[]
  clients: string[]
  marquee: string[]
  socials: SocialLinks
}

/** Shape of src/data/content.json — everything the dashboard manages. */
export interface PortfolioContent {
  site: SiteSettings
  services: Service[]
  processSteps: ProcessStep[]
  teamMembers: TeamMember[]
  projects: Project[]
  testimonials: Testimonial[]
}
