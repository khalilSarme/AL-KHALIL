import React, { useState } from 'react'
import { Alert } from 'react-native'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Field, Screen, Title } from '@/components/UI'
import { useContent } from '@/services/useContent'
import type { ProcessStackParamList } from '../../App'
import type { ProcessStep } from '@/types'
type Props = NativeStackScreenProps<ProcessStackParamList, 'ProcessEdit'>
const EMPTY: ProcessStep = { number: '', title: '', description: '', duration: '' }
export default function ProcessEditScreen({ route, navigation }: Props) {
  const { content, update } = useContent()
  const isCreate = 'create' in route.params
  const index = 'index' in route.params ? route.params.index : -1
  const source = !isCreate && content?.processSteps[index] ? content.processSteps[index] : null
  const [form, setForm] = useState<ProcessStep>(() => structuredClone(source ?? { ...EMPTY, number: String((content?.processSteps.length ?? 0) + 1).padStart(2,'0') }))
  function set<K extends keyof ProcessStep>(k:K,v:ProcessStep[K]){setForm((p)=>({...p,[k]:v}))}
  function save(){ if(!form.title.trim()){Alert.alert('Missing title','Step title is required.'); return} if(!form.number.trim()) form.number = String(index+1).padStart(2,'0'); update((d)=>{ if(isCreate) d.processSteps.push(form); else if(d.processSteps[index]) d.processSteps[index]=form }); navigation.goBack() }
  return (<Screen><Title>{isCreate?'New process step':'Edit process step'}</Title><Card>
    <Field label="Number" value={form.number} onChangeText={(v)=>set('number',v)} placeholder="01" />
    <Field label="Title *" value={form.title} onChangeText={(v)=>set('title',v)} />
    <Field label="Duration" value={form.duration} onChangeText={(v)=>set('duration',v)} placeholder="Week 1–2" />
    <Field label="Description" value={form.description} onChangeText={(v)=>set('description',v)} multiline />
    <Btn title="Save step (local)" onPress={save} />
  </Card></Screen>)
}
