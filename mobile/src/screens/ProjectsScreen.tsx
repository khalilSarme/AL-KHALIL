import React from 'react'
import { Alert, Pressable, Text, View } from 'react-native'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Empty, Muted, Screen, Title, colors } from '@/components/UI'
import { useContent } from '@/services/useContent'
import { getConfig, getToken } from '@/services/storage'
import { deleteRepoFile, isManagedImagePath, repoImagePath } from '@/services/github'
import type { ProjectsStackParamList } from '../../App'

type Props = NativeStackScreenProps<ProjectsStackParamList, 'ProjectsList'>

export default function ProjectsScreen({ navigation }: Props) {
  const { content, update } = useContent()

  function move(index: number, dir: -1 | 1) {
    update((draft) => {
      const next = index + dir
      if (next < 0 || next >= draft.projects.length) return
      const [item] = draft.projects.splice(index, 1)
      draft.projects.splice(next, 0, item)
    })
  }

  function remove(index: number) {
    const p = content?.projects[index]
    const title = p?.title || p?.slug || 'this project'
    const managed = isManagedImagePath(p?.cover)

    const removeEntry = () => update((draft) => { draft.projects.splice(index, 1) })

    const removeEntryAndImage = async () => {
      try {
        const token = await getToken()
        if (!token) throw new Error('No GitHub token configured. Add it in Settings.')
        const config = await getConfig()
        if (managed && p?.cover) {
          await deleteRepoFile(token, config, {
            path: repoImagePath(p.cover),
            message: `Delete project image: ${p.cover} (mobile manager)`,
          })
        }
        removeEntry()
        Alert.alert('Project removed', managed ? 'Project entry removed and cover image deleted from GitHub. Commit changes to publish the content update.' : 'Project entry removed. Commit changes to publish.')
      } catch (e: any) {
        Alert.alert('Delete failed', e?.message ?? String(e))
      }
    }

    const buttons: any[] = [{ text: 'Cancel', style: 'cancel' }]
    if (managed) {
      buttons.push({ text: 'Delete entry + image', style: 'destructive', onPress: () => { void removeEntryAndImage() } })
      buttons.push({ text: 'Delete entry only', onPress: removeEntry })
    } else {
      buttons.push({ text: 'Delete', style: 'destructive', onPress: removeEntry })
    }

    Alert.alert(
      'Delete project?',
      managed
        ? `"${title}" will be removed. You can also delete its cover image from ${p?.cover} (committed to GitHub now).`
        : `"${title}" will be removed from the content (commit to apply).`,
      buttons,
    )
  }

  return (
    <Screen>
      <RowTop onNew={() => navigation.navigate('ProjectEdit', { create: true })} />
      {!content ? (
        <Empty text="Load content from GitHub on the Dashboard tab first." />
      ) : content.projects.length === 0 ? (
        <Empty text="No projects yet. Create one." />
      ) : (
        content.projects.map((p, i) => (
          <Card key={p.slug || String(i)}>
            <Pressable onPress={() => navigation.navigate('ProjectEdit', { index: i })}>
              <Text style={{ color: colors.text, fontSize: 16, fontWeight: '700' }}>
                {p.title || '(untitled)'} {p.featured ? '★' : ''}
              </Text>
              <Muted style={{ marginTop: 4 }}>
                {p.client || 'No client'} · {p.year || '—'} · {p.category} {p.platform ? `· ${p.platform}` : ''}
              </Muted>
              <Muted style={{ marginTop: 4, fontSize: 12 }} numberOfLines={1}>/{p.slug}</Muted>
            </Pressable>
            <View style={{ flexDirection: 'row', gap: 8, marginTop: 10 }}>
              <SmallBtn label="Up" onPress={() => move(i, -1)} />
              <SmallBtn label="Down" onPress={() => move(i, 1)} />
              <SmallBtn label="Delete" onPress={() => remove(i)} danger />
            </View>
          </Card>
        ))
      )}
    </Screen>
  )
}

function RowTop({ onNew }: { onNew: () => void }) {
  return (
    <View style={{ marginBottom: 8 }}>
      <Title>Projects</Title>
      <Btn title="+ New project" onPress={onNew} />
      <View style={{ height: 8 }} />
    </View>
  )
}

function SmallBtn({ label, onPress, danger }: { label: string; onPress: () => void; danger?: boolean }) {
  return (
    <Pressable onPress={onPress} style={{ paddingVertical: 8, paddingHorizontal: 12, borderRadius: 8, backgroundColor: danger ? '#3b1622' : colors.surface2, borderWidth: 1, borderColor: danger ? '#6d2438' : colors.border }}>
      <Text style={{ color: danger ? '#fca5a5' : colors.text, fontWeight: '600', fontSize: 13 }}>{label}</Text>
    </Pressable>
  )
}
