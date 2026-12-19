import React, { useMemo, useState } from 'react'
import { Alert, View } from 'react-native'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Field, Muted, Row, Screen, Title } from '@/components/UI'
import { useContent } from '@/services/useContent'
import { slugify, toListInput, normalizeList } from '@/utils/helpers'
import type { TeamStackParamList } from '../../App'
import type { TeamMember } from '@/types'

type Props = NativeStackScreenProps<TeamStackParamList, 'TeamEdit'>

const EMPTY: TeamMember = {
  id: '',
  name: '',
  role: '',
  track: 'frontend',
  bio: '',
  location: '',
  initials: '',
  photo: '',
  skills: [],
  hue: 200,
  socials: {},
}

export default function TeamEditScreen({ route, navigation }: Props) {
  const { content, update } = useContent()
  const create = 'create' in route.params
  const index = 'index' in route.params ? route.params.index : -1
  const original = !create && content ? content.teamMembers[index] : null

  const [m, setM] = useState<TeamMember>(() => structuredClone(original ?? EMPTY))
  const [skills, setSkills] = useState(toListInput(original?.skills))

  const canSave = useMemo(() => m.name.trim().length > 0, [m.name])

  function set<K extends keyof TeamMember>(key: K, value: TeamMember[K]) {
    setM((prev) => ({ ...prev, [key]: value }))
  }

  function onSave() {
    const next: TeamMember = {
      ...m,
      id: m.id.trim() || slugify(m.name),
      name: m.name.trim(),
      role: m.role.trim(),
      bio: m.bio.trim(),
      location: m.location.trim(),
      skills: normalizeList(skills),
      hue: Number.isFinite(Number(m.hue)) ? Math.max(0, Math.min(360, Number(m.hue))) : 200,
      socials: {
        linkedin: m.socials.linkedin?.trim() || undefined,
        github: m.socials.github?.trim() || undefined,
        dribbble: m.socials.dribbble?.trim() || undefined,
        website: m.socials.website?.trim() || undefined,
        x: m.socials.x?.trim() || undefined,
      },
    }
    if (next.photo === '') delete (next as any).photo
    if (next.initials === '') delete (next as any).initials
    if (!next.id) return Alert.alert('Missing id', 'Enter a name or id.')
    if (!next.name || !next.role) return Alert.alert('Missing fields', 'Name and role are required.')

    update((draft) => {
      const dup = draft.teamMembers.findIndex((x, i) => x.id === next.id && i !== index)
      if (dup !== -1) {
        Alert.alert('Duplicate id', `Member id "${next.id}" is already used.`)
        return
      }
      if (create) draft.teamMembers.push(next)
      else if (index >= 0 && index < draft.teamMembers.length) draft.teamMembers[index] = next
    })
    // only navigate back if no duplicate was detected by checking current state
    // (simple approach: navigate back; duplicate alert already shown)
    navigation.goBack()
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
      <Title>{create ? 'New member' : 'Edit member'}</Title>
      <Card>
        <Field label="Name *" value={m.name} onChangeText={(v) => { set('name', v); if (create && !m.id) set('id', slugify(v)) }} placeholder="Full name" />
        <Field label="ID (kebab-case) *" value={m.id} onChangeText={(v) => set('id', slugify(v))} autoCapitalize="none" placeholder="john-doe" />
        <Field label="Role *" value={m.role} onChangeText={(v) => set('role', v)} placeholder="UI/UX Designer" />
        <Field label="Track (design / frontend)" value={m.track} onChangeText={(v) => set('track', (v as any) || 'frontend')} autoCapitalize="none" />
        <Field label="Location" value={m.location} onChangeText={(v) => set('location', v)} placeholder="City, Country" />
        <Field label="Bio" value={m.bio} onChangeText={(v) => set('bio', v)} multiline />
        <Field label="Skills (comma separated)" value={skills} onChangeText={setSkills} />
        <Field label="Photo path (optional)" value={m.photo || ''} onChangeText={(v) => set('photo', v)} autoCapitalize="none" placeholder="/images/team/name.jpg" />
        <Field label="Initials (optional)" value={m.initials || ''} onChangeText={(v) => set('initials', v)} autoCapitalize="none" />
        <Field label="Avatar hue (0-360)" value={String(m.hue)} onChangeText={(v) => set('hue', Number(v))} keyboardType="number-pad" />
        <Field label="LinkedIn URL" value={m.socials.linkedin || ''} onChangeText={(v) => set('socials', { ...m.socials, linkedin: v })} autoCapitalize="none" />
        <Field label="GitHub URL" value={m.socials.github || ''} onChangeText={(v) => set('socials', { ...m.socials, github: v })} autoCapitalize="none" />
        <Field label="Dribbble URL" value={m.socials.dribbble || ''} onChangeText={(v) => set('socials', { ...m.socials, dribbble: v })} autoCapitalize="none" />
        <Field label="Website URL" value={m.socials.website || ''} onChangeText={(v) => set('socials', { ...m.socials, website: v })} autoCapitalize="none" />
        <Field label="X URL" value={m.socials.x || ''} onChangeText={(v) => set('socials', { ...m.socials, x: v })} autoCapitalize="none" />
        <Row>
          <Btn title="Save member" onPress={onSave} disabled={!canSave} />
          <Btn title="Cancel" onPress={() => navigation.goBack()} tone="secondary" />
        </Row>
        <View style={{ height: 6 }} />
        <Muted style={{ fontSize: 12 }}>Saves locally in the app. Use "Commit changes" on the Dashboard tab to push to GitHub.</Muted>
      </Card>
    </Screen>
  )
}
