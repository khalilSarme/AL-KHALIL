import React, { useState } from 'react'
import { Alert, Share, Text, View } from 'react-native'
import { Btn, Card, Field, Muted, Row, Screen, Title, colors } from '@/components/UI'
import { useContent } from '@/services/useContent'
import { validateContent } from '@/utils/validation'

export default function HomeScreen() {
  const { content, dirty, meta, reload, save, discard } = useContent()
  const [busy, setBusy] = useState('')
  const [commitMessage, setCommitMessage] = useState('')
  const [message, setMessage] = useState('')

  async function onLoad() {
    setBusy('load'); setMessage('')
    try { await reload(); setMessage('Loaded latest content from GitHub.') }
    catch (e: any) { Alert.alert('Load failed', e?.message ?? String(e)) }
    finally { setBusy('') }
  }

  async function onSave() {
    if (!content) return
    const issues = validateContent(content)
    const errors = issues.filter((i) => i.level === 'error')
    if (errors.length) { Alert.alert('Fix before saving', errors.slice(0, 8).map((e) => `• ${e.message}`).join('\n')); return }
    setBusy('save'); setMessage('')
    try {
      const sha = await save(commitMessage || 'Update portfolio content (mobile manager)')
      setMessage(`Committed to GitHub (sha ${sha.slice(0, 7)}). GitHub Actions will deploy.`)
      setCommitMessage('')
    } catch (e: any) { Alert.alert('Save failed', e?.message ?? String(e)) }
    finally { setBusy('') }
  }

  async function onExport() {
    if (!content) return
    try { await Share.share({ message: JSON.stringify(content, null, 2), title: 'content.json' }) }
    catch (e: any) { Alert.alert('Export failed', e?.message ?? String(e)) }
  }

  async function onImport() {
    Alert.prompt?.(
      'Import JSON',
      'Paste full content.json. This replaces local working copy (not committed until you commit).',
      [
        { text: 'Cancel', style: 'cancel' },
        { text: 'Import', onPress: (text?: string) => {
          try {
            const parsed = JSON.parse(text || '')
            // minimal shape check
            if (!parsed || typeof parsed !== 'object' || !Array.isArray(parsed.projects) || !parsed.site) throw new Error('Invalid content.json shape.')
            const { setWorking } = require('@/services/contentStore')
            setWorking(parsed)
            setMessage('JSON imported locally. Review then commit changes.')
          } catch (e: any) { Alert.alert('Import failed', e?.message ?? String(e)) }
        } },
      ],
      'plain-text'
    )
    if (!Alert.prompt) {
      Alert.alert('Import on this device', 'Import prompt is not available on this platform. Use the web dashboard import, or paste JSON via a file/share workflow.')
    }
  }

  function onDiscard() {
    Alert.alert('Discard local edits?', 'This reloads the last loaded/saved snapshot on this device.', [
      { text: 'Cancel', style: 'cancel' },
      { text: 'Discard', style: 'destructive', onPress: () => { discard(); setMessage('Local edits discarded.') } },
    ])
  }

  const projects = content?.projects.length ?? 0
  const team = content?.teamMembers.length ?? 0
  const featured = content?.projects.filter((p) => p.featured).length ?? 0
  const issues = content ? validateContent(content) : []
  const errors = issues.filter((i) => i.level === 'error')

  return (
    <Screen>
      <Title>AL KHALIL Manager</Title>
      <Card>
        <Muted style={{ marginBottom: 10 }}>
          Mobile dashboard for your portfolio. Uses the same GitHub PAT/FAT token flow as the web dashboard. Edits commit to GitHub, then Actions deploy.
        </Muted>
        <Row>
          <Btn title={busy === 'load' ? 'Loading…' : 'Load from GitHub'} onPress={onLoad} loading={busy === 'load'} />
        </Row>
        <View style={{ height: 10 }} />
        <Field label="Commit message (optional)" value={commitMessage} onChangeText={setCommitMessage} placeholder="Update portfolio content (mobile manager)" autoCapitalize="none" />
        <Row>
          <Btn title={busy === 'save' ? 'Committing…' : 'Commit changes'} onPress={onSave} loading={busy === 'save'} disabled={!content || !dirty} />
          <Btn title="Discard local edits" onPress={onDiscard} tone="secondary" disabled={!dirty} />
        </Row>
        <View style={{ height: 10 }} />
        <Row>
          <Btn title="Export JSON" onPress={onExport} tone="secondary" disabled={!content} />
          <Btn title="Import JSON" onPress={onImport} tone="secondary" disabled={!content && !meta.lastLoadedAt} />
        </Row>
        <Muted style={{ marginTop: 10, fontSize: 12 }}>
          {dirty ? '● Unsaved local changes' : '✓ No local changes'}{meta.lastLoadedAt ? ` · loaded ${new Date(meta.lastLoadedAt).toLocaleString()}` : ''}
        </Muted>
        {message ? <Muted style={{ marginTop: 8, color: colors.success, fontSize: 12 }}>{message}</Muted> : null}
      </Card>

      <Card>
        <Text style={{ color: colors.text, fontWeight: '700', marginBottom: 8 }}>Overview</Text>
        {content ? (
          <View style={{ gap: 6 }}>
            <Muted>Projects: <Text style={{ color: colors.text }}>{projects}</Text> ({featured} featured)</Muted>
            <Muted>Team members: <Text style={{ color: colors.text }}>{team}</Text></Muted>
            <Muted>Services: <Text style={{ color: colors.text }}>{content.services.length}</Text> · Testimonials: <Text style={{ color: colors.text }}>{content.testimonials.length}</Text> · Process: <Text style={{ color: colors.text }}>{content.processSteps.length}</Text></Muted>
            <Muted>Validation errors: <Text style={{ color: errors.length ? '#fca5a5' : colors.success }}>{errors.length}</Text></Muted>
          </View>
        ) : (
          <Muted>No content loaded yet. Tap "Load from GitHub" (configure token in Settings first).</Muted>
        )}
      </Card>

      {errors.length > 0 ? (
        <Card>
          <Text style={{ color: '#fca5a5', fontWeight: '700', marginBottom: 8 }}>Fix before commit</Text>
          <View style={{ gap: 6 }}>
            {errors.slice(0, 12).map((e, i) => <Muted key={i} style={{ fontSize: 12 }}>• [{e.section}] {e.message}</Muted>)}
          </View>
        </Card>
      ) : null}

      <Card>
        <Text style={{ color: colors.text, fontWeight: '700', marginBottom: 8 }}>Safety</Text>
        <Muted style={{ fontSize: 13 }}>
          - Token is stored on-device (secure storage), not in the repo.{'\n'}
          - Saving is blocked when validation errors exist.{'\n'}
          - Saves use the file SHA, so stale writes are rejected (reload then retry).{'\n'}
          - Project/team image delete can also remove the managed image file from GitHub.
        </Muted>
      </Card>
    </Screen>
  )
}
