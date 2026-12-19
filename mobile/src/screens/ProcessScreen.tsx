import React from 'react'
import { Alert, Pressable, Text, View } from 'react-native'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Empty, Muted, Screen, Title, colors } from '@/components/UI'
import { useContent } from '@/services/useContent'
import type { ProcessStackParamList } from '../../App'
type Props = NativeStackScreenProps<ProcessStackParamList, 'ProcessList'>
export default function ProcessScreen({ navigation }: Props) {
  const { content, update } = useContent()
  function move(index:number,dir:-1|1){update((d)=>{const n=index+dir; if(n<0||n>=d.processSteps.length) return; const [it]=d.processSteps.splice(index,1); d.processSteps.splice(n,0,it)})}
  function remove(index:number){const s=content?.processSteps[index]; Alert.alert('Delete step?',`"${s?.title||'This step'}" will be removed.`,[{text:'Cancel',style:'cancel'},{text:'Delete',style:'destructive',onPress:()=>update((d)=>{d.processSteps.splice(index,1)})}])}
  return (<Screen>
    <Title>Process</Title>
    <Btn title="+ New step" onPress={() => navigation.navigate('ProcessEdit', { create: true })} />
    <View style={{height:12}} />
    {!content ? <Empty text="Load content from GitHub on the Dashboard tab first." /> :
    content.processSteps.length===0 ? <Empty text="No process steps yet." /> :
    content.processSteps.map((s,i)=> (
      <Card key={`${s.number}-${i}`}>
        <Pressable onPress={()=>navigation.navigate('ProcessEdit',{index:i})}>
          <Text style={{color:colors.brand,fontWeight:'800',fontSize:12}}>{s.number || String(i+1).padStart(2,'0')}</Text>
          <Text style={{color:colors.text,fontSize:16,fontWeight:'700',marginTop:4}}>{s.title||'(untitled step)'}</Text>
          <Muted style={{marginTop:4}}>{s.duration || 'No duration'}</Muted>
        </Pressable>
        <View style={{flexDirection:'row',gap:8,marginTop:10}}>
          <SmallBtn label="Up" onPress={()=>move(i,-1)} />
          <SmallBtn label="Down" onPress={()=>move(i,1)} />
          <SmallBtn label="Delete" onPress={()=>remove(i)} danger />
        </View>
      </Card>
    ))}
  </Screen>)
}
function SmallBtn({ label, onPress, danger }: { label: string; onPress: () => void; danger?: boolean }) {
  return (<Pressable onPress={onPress} style={{ paddingVertical: 8, paddingHorizontal: 12, borderRadius: 8, backgroundColor: danger ? '#3b1622' : colors.surface2, borderWidth: 1, borderColor: danger ? '#6d2438' : colors.border }}><Text style={{ color: danger ? '#fca5a5' : colors.text, fontWeight: '600', fontSize: 13 }}>{label}</Text></Pressable>)
}
