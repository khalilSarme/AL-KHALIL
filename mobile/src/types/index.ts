export type {
  PortfolioContent,
  Project,
  ProjectCategory,
  ProjectMetric,
  ProjectPlatform,
  Service,
  SiteSettings,
  TeamMember,
  TeamTrack,
  Testimonial,
  ProcessStep,
  SocialLinks,
} from '@shared/content-types'

export const CATEGORY_OPTIONS = [
  { value: 'uiux', label: 'UI/UX Design' },
  { value: 'frontend', label: 'Front-End' },
  { value: 'product', label: 'Design + Build' },
] as const

export const TEAM_TRACK_OPTIONS = [
  { value: 'design', label: 'UI/UX Design' },
  { value: 'frontend', label: 'Front-End Development' },
] as const

export const PLATFORM_OPTIONS = [
  { value: '', label: 'Not specified' },
  { value: 'vue', label: 'Vue' },
  { value: 'react', label: 'React' },
  { value: 'react-native', label: 'React Native' },
  { value: 'uiux', label: 'UI/UX only' },
  { value: 'other', label: 'Other' },
] as const
