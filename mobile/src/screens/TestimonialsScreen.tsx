import React from 'react'
import { Alert, Pressable, Text, View } from 'react-native'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Empty, Muted, Screen, Title, colors } from '@/components/UI'
import { useContent } from '@/services/useContent'
import type { TestimonialsStackParamList } from '../../App'

type Props = NativeStackScreenProps<TestimonialsStackParamList, 'TestimonialsList'>

export default function TestimonialsScreen({ navigation }: Props) {
  const { content, update } = useContent()
  function move(index: number, dir: -1 | 1) { update((d) => { const n=index+dir; if(n<0||n>=d.testimonials.length) return; const [it]=d.testimonials.splice(index,1); d.testimonials.splice(n,0,it) }) }
  function remove(index: number) { const t = content?.testimonials[index]; Alert.alert('Delete testimonial?', `"${t?.name || 'This testimonial'}" will be removed.`, [{text:'Cancel',style:'cancel'},{text:'Delete',style:'destructive',onPress:()=>update((d)=>{d.testimonials.splice(index,1)})}]) }
  return (
    <Screen>
      <Title>Testimonials</Title>
      <Btn title="+ New testimonial" onPress={() => navigation.navigate('TestimonialEdit', { create: true })} />
      <View style={{ height: 12 }} />
      {!content ? <Empty text="Load content from GitHub on the Dashboard tab first." /> :
      content.testimonials.length===0 ? <Empty text="No testimonials yet." /> :
      content.testimonials.map((t,i)=> (
        <Card key={`${t.name}-${i}`}>
          <Pressable onPress={() => navigation.navigate('TestimonialEdit', { index: i })}>
            <Text style={{ color: colors.text, fontSize: 15, fontWeight: '700' }} numberOfLines={2}>“{t.quote || '...'}”</Text>
            <Muted style={{ marginTop: 6 }}>{t.name || '(no name)'}{t.company ? ` · ${t.company}` : ''}</Muted>
          </Pressable>
          <View style={{ flexDirection:'row', gap:8, marginTop:10 }}>
            <SmallBtn label="Up" onPress={() => move(i,-1)} />
            <SmallBtn label="Down" onPress={() => move(i,1)} />
            <SmallBtn label="Delete" onPress={() => remove(i)} danger />
          </View>
        </Card>
      ))}
    </Screen>
  )
}
function SmallBtn({ label, onPress, danger }: { label: string; onPress: () => void; danger?: boolean }) {
  return (<Pressable onPress={onPress} style={{ paddingVertical: 8, paddingHorizontal: 12, borderRadius: 8, backgroundColor: danger ? '#3b1622' : colors.surface2, borderWidth: 1, borderColor: danger ? '#6d2438' : colors.border }}><Text style={{ color: danger ? '#fca5a5' : colors.text, fontWeight: '600', fontSize: 13 }}>{label}</Text></Pressable>)
}
