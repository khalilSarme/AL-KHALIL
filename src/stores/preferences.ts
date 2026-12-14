import { defineStore } from 'pinia'
import { ref, watch } from 'vue'

export type ThemePreference = 'light' | 'dark' | 'system'

const STORAGE_KEY = 'forma-theme'

function systemPrefersDark(): boolean {
  return window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false
}

function storedPreference(): ThemePreference {
  try {
    const value = localStorage.getItem(STORAGE_KEY)
    if (value === 'light' || value === 'dark' || value === 'system') return value
  } catch {
    /* storage unavailable */
  }
  return 'system'
}

/**
 * Global UI preferences (theme). Persisted to localStorage and kept in
 * sync with the OS colour-scheme while set to "system".
 */
export const usePreferencesStore = defineStore('preferences', () => {
  const theme = ref<ThemePreference>(storedPreference())
  const isDark = ref(false)

  function apply() {
    isDark.value = theme.value === 'dark' || (theme.value === 'system' && systemPrefersDark())
    document.documentElement.classList.toggle('dark', isDark.value)
  }

  function setTheme(next: ThemePreference) {
    theme.value = next
    try {
      localStorage.setItem(STORAGE_KEY, next)
    } catch {
      /* storage unavailable */
    }
    apply()
  }

  function toggleTheme() {
    setTheme(isDark.value ? 'light' : 'dark')
  }

  // React to OS changes while following the system.
  const media = window.matchMedia('(prefers-color-scheme: dark)')
  media.addEventListener('change', () => {
    if (theme.value === 'system') apply()
  })

  watch(theme, apply, { immediate: true })

  return { theme, isDark, setTheme, toggleTheme, apply }
})
