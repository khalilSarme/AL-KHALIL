import React, { useMemo, useState } from 'react'
import { Alert, Platform, Pressable, Text, View } from 'react-native'
import * as ImagePicker from 'expo-image-picker'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Field, Muted, Row, Screen, Title, colors } from '@/components/UI'
import { useContent } from '@/services/useContent'
import { slugify, toListInput, normalizeList } from '@/utils/helpers'
import { getConfig, getToken } from '@/services/storage'
import { uploadImageFile } from '@/services/github'
import { bytesToBase64 } from '@/utils/base64'
import type { ProjectsStackParamList } from '../../App'
import type { Project } from '@/types'

type Props = NativeStackScreenProps<ProjectsStackParamList, 'ProjectEdit'>

const EMPTY: Project = {
  slug: '',
  title: '',
  client: '',
  year: String(new Date().getFullYear()),
  category: 'frontend',
  platform: 'react',
  summary: '',
  cover: '',
  coverAlt: '',
  liveUrl: '',
  repoUrl: '',
  tags: [],
  featured: false,
  services: [],
  stack: [],
  deliverables: [],
  challenge: '',
  approach: '',
  outcome: '',
  metrics: [],
}

export default function ProjectEditScreen({ route, navigation }: Props) {
  const { content, update } = useContent()
  const create = 'create' in route.params
  const index = 'index' in route.params ? route.params.index : -1
  const original = !create && content ? content.projects[index] : null

  const [p, setP] = useState<Project>(() => structuredClone(original ?? EMPTY))
  const [tags, setTags] = useState(toListInput(original?.tags))
  const [stack, setStack] = useState(toListInput(original?.stack))
  const [services, setServices] = useState(toListInput(original?.services))
  const [deliverables, setDeliverables] = useState(toListInput(original?.deliverables))
  const [busy, setBusy] = useState('')

  const canSave = useMemo(() => p.title.trim().length > 0, [p.title])

  function set<K extends keyof Project>(key: K, value: Project[K]) {
    setP((prev) => ({ ...prev, [key]: value }))
  }

  function onSave() {
    const next: Project = {
      ...p,
      slug: p.slug.trim() || slugify(p.title),
      tags: normalizeList(tags),
      stack: normalizeList(stack),
      services: normalizeList(services),
      deliverables: normalizeList(deliverables),
    }
    if (!next.slug) {
      Alert.alert('Missing slug', 'Enter a title or slug.')
      return
    }
    if (!next.title.trim() || !next.client.trim() || !next.summary.trim()) {
      Alert.alert('Missing fields', 'Title, client and summary are required.')
      return
    }

    const existing = content?.projects ?? []
    const dup = existing.findIndex((x, i) => x.slug === next.slug && i !== index)
    if (dup !== -1) {
      Alert.alert('Duplicate slug', `Slug "${next.slug}" is already used.`)
      return
    }

    update((draft) => {
      if (create) draft.projects.unshift(next)
      else if (index >= 0 && index < draft.projects.length) draft.projects[index] = next
    })
    navigation.goBack()
  }

  async function pickAndUploadCover() {
    try {
      const perm = await ImagePicker.requestMediaLibraryPermissionsAsync()
      if (!perm.granted) {
        Alert.alert('Permission needed', 'Allow photo access to upload a cover image.')
        return
      }

      // On Android, the default picker can route through the Google Play
      // services Photo Picker module; on some devices that surfaces a
      // "Something went wrong" Google Play Services error. Use the legacy
      // system picker on Android for reliability. Fall back to the default
      // picker if the legacy option is unavailable.
      let result: ImagePicker.ImagePickerResult
      try {
        result = await ImagePicker.launchImageLibraryAsync({
          mediaTypes: ['images'],
          quality: 0.9,
          base64: false,
          ...(Platform.OS === 'android' ? { legacy: true } : {}),
        })
      } catch (err) {
        if (Platform.OS !== 'android') throw err
        result = await ImagePicker.launchImageLibraryAsync({
          mediaTypes: ['images'],
          quality: 0.9,
          base64: false,
        })
      }

      if (result.canceled || !result.assets?.[0]) return
      const asset = result.assets[0]
      const name = (asset.fileName || `cover-${p.slug || slugify(p.title) || 'project'}`).replace(/[^a-zA-Z0-9._-]+/g, '-')
      const ext = name.includes('.') ? name.split('.').pop()?.toLowerCase() : 'jpg'
      const safeName = name.includes('.') ? name : `${name}.${ext || 'jpg'}`
      const remotePath = `public/images/projects/${safeName}`

      setBusy('upload')
      const token = await getToken()
      if (!token) throw new Error('No GitHub token configured. Add it in Settings.')
      const config = await getConfig()

      // fetch local file as bytes
      const res = await fetch(asset.uri)
      const buf = new Uint8Array(await res.arrayBuffer())
      const base64 = bytesToBase64(buf)

      await uploadImageFile(token, config, {
        path: remotePath,
        base64,
        message: `Upload project image: ${safeName} (mobile manager)`,
      })
      set('cover', `/images/projects/${safeName}`)
      Alert.alert('Image uploaded', `Committed to GitHub at ${remotePath}. Cover path set.`)
    } catch (e: any) {
      Alert.alert('Upload failed', e?.message ?? String(e))
    } finally {
      setBusy('')
    }
  }

  if (!content && !create) {
    return (
      <Screen>
        <Card><Muted>Load content from GitHub first.</Muted></Card>
      </Screen>
    )
  }

  return (
    <Screen>
      <Title>{create ? 'New project' : 'Edit project'}</Title>
      <Card>
        <Field label="Title *" value={p.title} onChangeText={(v) => { set('title', v); if (create && !p.slug) set('slug', slugify(v)) }} placeholder="Project name" />
        <Field label="Slug (URL) *" value={p.slug} onChangeText={(v) => set('slug', slugify(v))} autoCapitalize="none" placeholder="my-project" hint="Used in /work/<slug>" />
        <Field label="Client *" value={p.client} onChangeText={(v) => set('client', v)} placeholder="Client name" />
        <Field label="Year *" value={p.year} onChangeText={(v) => set('year', v)} placeholder="2026" keyboardType="number-pad" />
        <Field label="Category (uiux / frontend / product)" value={p.category} onChangeText={(v) => set('category', v as any)} autoCapitalize="none" />
        <Field label="Platform (vue / react / react-native / uiux / other)" value={p.platform || ''} onChangeText={(v) => set('platform', (v || undefined) as any)} autoCapitalize="none" />
        <Toggle label="Featured on home page" value={!!p.featured} onChange={(v) => set('featured', v)} />
        <Field label="Summary *" value={p.summary} onChangeText={(v) => set('summary', v)} multiline placeholder="One-liner shown on cards" />
        <Field label="Cover path" value={p.cover} onChangeText={(v) => set('cover', v)} autoCapitalize="none" placeholder="/images/projects/..." hint="Upload an image below or paste a path/URL." />
        <Row>
          <Btn title={busy === 'upload' ? 'Uploading…' : 'Upload cover image'} onPress={pickAndUploadCover} tone="secondary" loading={busy === 'upload'} />
        </Row>
        <View style={{ height: 10 }} />
        <Field label="Cover alt text" value={p.coverAlt} onChangeText={(v) => set('coverAlt', v)} placeholder="Describe the cover" />
        <Field label="Live demo URL" value={p.liveUrl || ''} onChangeText={(v) => set('liveUrl', v)} autoCapitalize="none" placeholder="https://..." />
        <Field label="Repo URL" value={p.repoUrl || ''} onChangeText={(v) => set('repoUrl', v)} autoCapitalize="none" placeholder="https://github.com/..." />
        <Field label="Tags (comma separated)" value={tags} onChangeText={setTags} autoCapitalize="none" />
        <Field label="Services (comma separated)" value={services} onChangeText={setServices} />
        <Field label="Stack (comma separated)" value={stack} onChangeText={setStack} />
        <Field label="Deliverables (comma separated)" value={deliverables} onChangeText={setDeliverables} />
        <Field label="Challenge" value={p.challenge} onChangeText={(v) => set('challenge', v)} multiline />
        <Field label="Approach" value={p.approach} onChangeText={(v) => set('approach', v)} multiline />
        <Field label="Outcome" value={p.outcome} onChangeText={(v) => set('outcome', v)} multiline />
        <Row>
          <Btn title="Save project" onPress={onSave} disabled={!canSave} />
          <Btn title="Cancel" onPress={() => navigation.goBack()} tone="secondary" />
        </Row>
        <Muted style={{ marginTop: 10, fontSize: 12 }}>Saves locally in the app. Use "Commit changes" on the Dashboard tab to push to GitHub.</Muted>
      </Card>
    </Screen>
  )
}

function Toggle({ label, value, onChange }: { label: string; value: boolean; onChange: (v: boolean) => void }) {
  return (
    <Pressable onPress={() => onChange(!value)} style={{ flexDirection: 'row', alignItems: 'center', marginBottom: 14, gap: 10 }}>
      <View style={{ width: 44, height: 26, borderRadius: 13, backgroundColor: value ? colors.brand : colors.border, padding: 3 }}>
        <View style={{ width: 20, height: 20, borderRadius: 10, backgroundColor: '#fff', marginLeft: value ? 18 : 0 }} />
      </View>
      <Text style={{ color: colors.text, fontSize: 15 }}>{label}</Text>
    </Pressable>
  )
}
