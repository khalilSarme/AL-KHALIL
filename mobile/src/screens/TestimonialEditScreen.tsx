import React, { useState } from 'react'
import { Alert } from 'react-native'
import type { NativeStackScreenProps } from '@react-navigation/native-stack'
import { Btn, Card, Field, Screen, Title } from '@/components/UI'
import { useContent } from '@/services/useContent'
import type { TestimonialsStackParamList } from '../../App'
import type { Testimonial } from '@/types'
type Props = NativeStackScreenProps<TestimonialsStackParamList, 'TestimonialEdit'>
const EMPTY: Testimonial = { quote: '', name: '', role: '', company: '' }
export default function TestimonialEditScreen({ route, navigation }: Props) {
  const { content, update } = useContent()
  const isCreate = 'create' in route.params
  const index = 'index' in route.params ? route.params.index : -1
  const source = !isCreate && content?.testimonials[index] ? content.testimonials[index] : null
  const [form, setForm] = useState<Testimonial>(() => structuredClone(source ?? EMPTY))
  function set<K extends keyof Testimonial>(k: K, v: Testimonial[K]) { setForm((p)=>({...p,[k]:v})) }
  function save(){ if(!form.quote.trim()||!form.name.trim()){Alert.alert('Missing fields','Quote and name are required.'); return} update((d)=>{ if(isCreate) d.testimonials.push(form); else if(d.testimonials[index]) d.testimonials[index]=form }); navigation.goBack() }
  return (<Screen><Title>{isCreate?'New testimonial':'Edit testimonial'}</Title><Card>
    <Field label="Quote *" value={form.quote} onChangeText={(v)=>set('quote',v)} multiline />
    <Field label="Name *" value={form.name} onChangeText={(v)=>set('name',v)} />
    <Field label="Role" value={form.role} onChangeText={(v)=>set('role',v)} />
    <Field label="Company" value={form.company} onChangeText={(v)=>set('company',v)} />
    <Btn title="Save testimonial (local)" onPress={save} />
  </Card></Screen>)
}
