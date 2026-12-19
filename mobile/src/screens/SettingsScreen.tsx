import React, { useEffect, useState } from 'react'
import { Alert, Text, View } from 'react-native'
import { Btn, Card, Field, Muted, Screen, Title, colors } from '@/components/UI'
import { clearToken, getConfig, getToken, saveConfig, saveToken, DEFAULT_CONFIG, type RepoConfig } from '@/services/storage'
import { verifyToken, type GitHubUser } from '@/services/github'

export default function SettingsScreen() {
  const [token, setToken] = useState('')
  const [hasToken, setHasToken] = useState(false)
  const [config, setConfig] = useState<RepoConfig>(DEFAULT_CONFIG)
  const [user, setUser] = useState<GitHubUser | null>(null)
  const [busy, setBusy] = useState('')
  const [status, setStatus] = useState('')

  useEffect(() => {
    ;(async () => {
      const t = await getToken()
      setHasToken(!!t)
      if (t) setToken(t)
      setConfig(await getConfig())
    })()
  }, [])

  async function onSaveToken() {
    if (!token.trim()) {
      Alert.alert('Token required', 'Paste your GitHub token first.')
      return
    }
    setBusy('save')
    try {
      await saveToken(token.trim())
      setHasToken(true)
      setStatus('Token saved securely on this device.')
    } catch (e: any) {
      Alert.alert('Could not save token', e?.message ?? String(e))
    } finally {
      setBusy('')
    }
  }

  async function onTest() {
    setBusy('test')
    setStatus('')
    try {
      const t = token.trim() || (await getToken())
      if (!t) throw new Error('No token saved. Paste a token and save it first.')
      const u = await verifyToken(t)
      setUser(u)
      setStatus(`Connected as ${u.login}${u.name ? ` (${u.name})` : ''}.`)
    } catch (e: any) {
      setUser(null)
      setStatus(`Connection failed: ${e?.message ?? String(e)}`)
    } finally {
      setBusy('')
    }
  }

  async function onSaveConfig() {
    setBusy('config')
    try {
      await saveConfig(config)
      setStatus('Repository settings saved.')
    } catch (e: any) {
      Alert.alert('Could not save settings', e?.message ?? String(e))
    } finally {
      setBusy('')
    }
  }

  async function onClearToken() {
    Alert.alert('Remove token?', 'This removes the GitHub token from this device. You can add it again later.', [
      { text: 'Cancel', style: 'cancel' },
      {
        text: 'Remove',
        style: 'destructive',
        onPress: async () => {
          await clearToken()
          setToken('')
          setHasToken(false)
          setUser(null)
          setStatus('Token removed from this device.')
        },
      },
    ])
  }

  return (
    <Screen>
      <Title>Connection</Title>
      <Card>
        <Muted style={{ marginBottom: 12 }}>
          Same token model as the desktop dashboard: use a GitHub PAT/FAT to read/write portfolio content and trigger GitHub Actions deploy.
          Token is stored securely on this device (SecureStore) and is never committed to git.
        </Muted>
        <View style={{ marginBottom: 12, padding: 10, backgroundColor: colors.surface2, borderRadius: 10 }}>
          <Text style={{ color: colors.text, fontWeight: '700', marginBottom: 4 }}>Recommended token (FA / fine-grained)</Text>
          <Muted style={{ fontSize: 13 }}>
            Fine-grained Personal Access Token (FA) with access to this repo only, permission: Repository contents = Read and write.
            This is the safest option.
          </Muted>
          <Text style={{ color: colors.text, fontWeight: '700', marginTop: 10, marginBottom: 4 }}>Also supported (PA / classic)</Text>
          <Muted style={{ fontSize: 13 }}>
            Classic Personal Access Token (PA) with the "repo" scope (for private repos) or "public_repo" (for public repos).
          </Muted>
        </View>

        <Field
          label="GitHub token (FA or PA)"
          value={token}
          onChangeText={setToken}
          placeholder="github_pat_... or ghp_..."
          autoCapitalize="none"
          autoCorrect={false}
          secureTextEntry
          hint={hasToken ? 'A token is saved on this device. Paste a new one to replace it.' : 'Paste your token. It will be stored securely on-device.'}
        />
        <View style={{ flexDirection: 'row', gap: 10 }}>
          <Btn title={busy === 'save' ? 'Saving…' : 'Save token'} onPress={onSaveToken} loading={busy === 'save'} />
          <Btn title="Test connection" onPress={onTest} tone="secondary" loading={busy === 'test'} />
        </View>
        <View style={{ height: 10 }} />
        <Btn title="Remove token from device" onPress={onClearToken} tone="danger" />
        {status ? <Muted style={{ marginTop: 12, color: status.startsWith('Connection failed') ? '#fca5a5' : colors.success }}>{status}</Muted> : null}
        {user ? <Muted style={{ marginTop: 6 }}>GitHub user: {user.login}</Muted> : null}
      </Card>

      <Title>Repository</Title>
      <Card>
        <Muted style={{ marginBottom: 12 }}>
          Where your portfolio content lives. Defaults are pre-filled for this project.
        </Muted>
        <Field label="Owner" value={config.owner} onChangeText={(v) => setConfig({ ...config, owner: v })} autoCapitalize="none" />
        <Field label="Repository" value={config.repo} onChangeText={(v) => setConfig({ ...config, repo: v })} autoCapitalize="none" />
        <Field label="Branch" value={config.branch} onChangeText={(v) => setConfig({ ...config, branch: v })} autoCapitalize="none" hint="The branch GitHub Pages deploys from (usually main)." />
        <Field label="Content file path" value={config.contentPath} onChangeText={(v) => setConfig({ ...config, contentPath: v })} autoCapitalize="none" />
        <Btn title={busy === 'config' ? 'Saving…' : 'Save repository settings'} onPress={onSaveConfig} loading={busy === 'config'} />
      </Card>

      <Card>
        <Text style={{ color: colors.text, fontWeight: '700', marginBottom: 6 }}>How deployment works</Text>
        <Muted style={{ fontSize: 13 }}>
          1. This app loads src/data/content.json from GitHub.{'\n'}
          2. You edit content on your phone.{'\n'}
          3. "Commit changes" creates a Git commit via GitHub API.{'\n'}
          4. Your existing GitHub Actions workflow rebuilds and deploys the portfolio automatically.
        </Muted>
      </Card>
    </Screen>
  )
}
