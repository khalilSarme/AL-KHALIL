import * as SecureStore from 'expo-secure-store'
import AsyncStorage from '@react-native-async-storage/async-storage'

const TOKEN_KEY = 'gh_token'
const CONFIG_KEY = 'gh_config'

export interface RepoConfig {
  owner: string
  repo: string
  branch: string // e.g. main
  contentPath: string // e.g. src/data/content.json
}

export const DEFAULT_CONFIG: RepoConfig = {
  owner: 'khalilSarme',
  repo: 'AL-KHALIL',
  branch: 'main',
  contentPath: 'src/data/content.json',
}

export async function saveToken(token: string): Promise<void> {
  await SecureStore.setItemAsync(TOKEN_KEY, token.trim())
}

export async function getToken(): Promise<string | null> {
  return SecureStore.getItemAsync(TOKEN_KEY)
}

export async function clearToken(): Promise<void> {
  await SecureStore.deleteItemAsync(TOKEN_KEY)
}

export async function saveConfig(config: RepoConfig): Promise<void> {
  await AsyncStorage.setItem(CONFIG_KEY, JSON.stringify(config))
}

export async function getConfig(): Promise<RepoConfig> {
  const raw = await AsyncStorage.getItem(CONFIG_KEY)
  if (!raw) return DEFAULT_CONFIG
  try {
    return { ...DEFAULT_CONFIG, ...(JSON.parse(raw) as Partial<RepoConfig>) }
  } catch {
    return DEFAULT_CONFIG
  }
}
