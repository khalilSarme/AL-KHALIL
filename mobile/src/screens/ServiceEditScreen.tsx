import React, { useState } from 'react'
import { Alert } from 'react-native'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Field, Screen, Title } from '@/components/UI'
import { useContent } from '@/services/useContent'
import { normalizeList, toListInput } from '@/utils/helpers'
import type { ServicesStackParamList } from '../../App'
import type { Service } from '@/types'

type Props = NativeStackScreenProps<ServicesStackParamList, 'ServiceEdit'>

const EMPTY: Service = { icon: 'sparkles', track: 'both', title: '', description: '', points: [] }

export default function ServiceEditScreen({ route, navigation }: Props) {
  const { content, update } = useContent()
  const isCreate = 'create' in route.params
  const index = 'index' in route.params ? route.params.index : -1
  const source = !isCreate && content?.services[index] ? content.services[index] : null
  const [form, setForm] = useState<Service>(() => structuredClone(source ?? EMPTY))
  const [points, setPoints] = useState(toListInput(source?.points || []))

  function set<K extends keyof Service>(key: K, value: Service[K]) { setForm((p) => ({ ...p, [key]: value })) }

  function save() {
    if (!form.title.trim()) { Alert.alert('Missing title', 'Service title is required.'); return }
    const next: Service = { ...form, points: normalizeList(points) }
    update((draft) => {
      if (isCreate) draft.services.push(next)
      else if (draft.services[index]) draft.services[index] = next
    })
    navigation.goBack()
  }

  return (
    <Screen>
      <Title>{isCreate ? 'New service' : 'Edit service'}</Title>
      <Card>
        <Field label="Title *" value={form.title} onChangeText={(v) => set('title', v)} />
        <Field label="Icon (pen-tool, code, accessibility, search, sparkles, rocket)" value={form.icon} onChangeText={(v) => set('icon', v as any)} autoCapitalize="none" />
        <Field label="Track (design/frontend/both)" value={form.track} onChangeText={(v) => set('track', v as any)} autoCapitalize="none" />
        <Field label="Description" value={form.description} onChangeText={(v) => set('description', v)} multiline />
        <Field label="Bullet points (comma or new line separated)" value={points} onChangeText={setPoints} multiline />
        <Btn title="Save service (local)" onPress={save} />
      </Card>
    </Screen>
  )
}
