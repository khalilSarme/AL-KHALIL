import React from 'react'
import { Alert, Pressable, Text, View } from 'react-native'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Empty, Muted, Screen, Title, colors } from '@/components/UI'
import { useContent } from '@/services/useContent'
import { getConfig, getToken } from '@/services/storage'
import { deleteRepoFile, isManagedImagePath, repoImagePath } from '@/services/github'
import type { TeamStackParamList } from '../../App'

type Props = NativeStackScreenProps<TeamStackParamList, 'TeamList'>

export default function TeamScreen({ navigation }: Props) {
  const { content, update } = useContent()

  function remove(index: number) {
    const m = content?.teamMembers[index]
    const name = m?.name || m?.id || 'this member'
    const managed = isManagedImagePath(m?.photo)
    const removeEntry = () => update((d) => { d.teamMembers.splice(index, 1) })

    const removeEntryAndImage = async () => {
      try {
        const token = await getToken()
        if (!token) throw new Error('No GitHub token configured. Add it in Settings.')
        const config = await getConfig()
        if (managed && m?.photo) {
          await deleteRepoFile(token, config, {
            path: repoImagePath(m.photo),
            message: `Delete team photo: ${m.photo} (mobile manager)`,
          })
        }
        removeEntry()
        Alert.alert('Member removed', managed ? 'Member removed and photo deleted from GitHub. Commit changes to publish the content update.' : 'Member removed. Commit changes to publish.')
      } catch (e: any) {
        Alert.alert('Delete failed', e?.message ?? String(e))
      }
    }

    const buttons: any[] = [{ text: 'Cancel', style: 'cancel' }]
    if (managed) {
      buttons.push({ text: 'Delete entry + photo', style: 'destructive', onPress: () => { void removeEntryAndImage() } })
      buttons.push({ text: 'Delete entry only', onPress: removeEntry })
    } else {
      buttons.push({ text: 'Delete', style: 'destructive', onPress: removeEntry })
    }

    Alert.alert(
      'Delete member?',
      managed
        ? `"${name}" will be removed. You can also delete their photo from ${m?.photo} (committed to GitHub now).`
        : `"${name}" will be removed (commit to apply).`,
      buttons,
    )
  }

  return (
    <Screen>
      <Title>Team</Title>
      <Btn title="+ New member" onPress={() => navigation.navigate('TeamEdit', { create: true })} />
      <View style={{ height: 12 }} />
      {!content ? (
        <Empty text="Load content from GitHub on the Dashboard tab first." />
      ) : content.teamMembers.length === 0 ? (
        <Empty text="No team members yet." />
      ) : (
        content.teamMembers.map((m, i) => (
          <Card key={m.id || String(i)}>
            <Pressable onPress={() => navigation.navigate('TeamEdit', { index: i })}>
              <Text style={{ color: colors.text, fontSize: 16, fontWeight: '700' }}>{m.name || '(unnamed)'}</Text>
              <Muted style={{ marginTop: 4 }}>{m.role} · {m.track === 'design' ? 'UI/UX' : 'Front-End'}</Muted>
              <Muted style={{ marginTop: 4, fontSize: 12 }}>id: {m.id}</Muted>
            </Pressable>
            <View style={{ flexDirection: 'row', gap: 8, marginTop: 10 }}>
              <SmallBtn label="Delete" onPress={() => remove(i)} danger />
            </View>
          </Card>
        ))
      )}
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
