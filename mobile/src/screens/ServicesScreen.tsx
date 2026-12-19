import React from 'react'
import { Alert, Pressable, Text, View } from 'react-native'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Empty, Muted, Screen, Title, colors } from '@/components/UI'
import { useContent } from '@/services/useContent'
import type { ServicesStackParamList } from '../../App'

type Props = NativeStackScreenProps<ServicesStackParamList, 'ServicesList'>

export default function ServicesScreen({ navigation }: Props) {
  const { content, update } = useContent()

  function move(index: number, dir: -1 | 1) {
    update((draft) => {
      const next = index + dir
      if (next < 0 || next >= draft.services.length) return
      const [item] = draft.services.splice(index, 1)
      draft.services.splice(next, 0, item)
    })
  }

  function remove(index: number) {
    const s = content?.services[index]
    Alert.alert('Delete service?', `"${s?.title || 'This service'}" will be removed (commit to apply).`, [
      { text: 'Cancel', style: 'cancel' },
      { text: 'Delete', style: 'destructive', onPress: () => update((d) => { d.services.splice(index, 1) }) },
    ])
  }

  return (
    <Screen>
      <Title>Services</Title>
      <Btn title="+ New service" onPress={() => navigation.navigate('ServiceEdit', { create: true })} />
      <View style={{ height: 12 }} />
      {!content ? <Empty text="Load content from GitHub on the Dashboard tab first." /> :
      content.services.length === 0 ? <Empty text="No services yet." /> :
      content.services.map((s, i) => (
        <Card key={`${s.title}-${i}`}>
          <Pressable onPress={() => navigation.navigate('ServiceEdit', { index: i })}>
            <Text style={{ color: colors.text, fontSize: 16, fontWeight: '700' }}>{s.title || '(untitled service)'}</Text>
            <Muted style={{ marginTop: 4 }}>{s.track} · {s.icon}</Muted>
            <Muted style={{ marginTop: 4, fontSize: 12 }} numberOfLines={2}>{s.description || 'No description'}</Muted>
          </Pressable>
          <View style={{ flexDirection: 'row', gap: 8, marginTop: 10 }}>
            <SmallBtn label="Up" onPress={() => move(i, -1)} />
            <SmallBtn label="Down" onPress={() => move(i, 1)} />
            <SmallBtn label="Delete" onPress={() => remove(i)} danger />
          </View>
        </Card>
      ))}
    </Screen>
  )
}

function SmallBtn({ label, onPress, danger }: { label: string; onPress: () => void; danger?: boolean }) {
  return (
    <Pressable onPress={onPress} style={{ paddingVertical: 8, paddingHorizontal: 12, borderRadius: 8, backgroundColor: danger ? '#3b1622' : colors.surface2, borderWidth: 1, borderColor: danger ? '#6d2438' : colors.border }}>
      <Text style={{ color: danger ? '#fca5a5' : colors.text, fontWeight: '600', fontSize: 13 }}>{label}</Text>
    </Pressable>
  )
}
