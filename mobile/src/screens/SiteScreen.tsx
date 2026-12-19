import React, { useEffect, useState } from 'react'
import { Alert, Text, View } from 'react-native'
import { Btn, Card, Field, Muted, Screen, Title, colors } from '@/components/UI'
import { useContent } from '@/services/useContent'
import { normalizeList, toListInput } from '@/utils/helpers'
import type { SiteSettings } from '@/types'

type SiteStat = { value: string; label: string }

function emptyStat(): SiteStat { return { value: '', label: '' } }

export default function SiteScreen() {
  const { content, update } = useContent()
  const [site, setSite] = useState<SiteSettings | null>(null)
  const [clients, setClients] = useState('')
  const [marquee, setMarquee] = useState('')

  useEffect(() => {
    if (content?.site) {
      setSite(structuredClone(content.site))
      setClients(toListInput(content.site.clients))
      setMarquee(toListInput(content.site.marquee))
    }
  }, [content?.site])

  if (!content || !site) {
    return (
      <Screen>
        <Title>Site settings</Title>
        <Card><Muted>Load content from GitHub on the Dashboard tab first.</Muted></Card>
      </Screen>
    )
  }

  function set<K extends keyof SiteSettings>(key: K, value: SiteSettings[K]) {
    setSite((prev) => (prev ? { ...prev, [key]: value } : prev))
  }
  function setStat(i: number, key: keyof SiteStat, value: string) {
    setSite((prev) => {
      if (!prev) return prev
      const stats = prev.stats.map((s, idx) => idx === i ? { ...s, [key]: value } : s)
      return { ...prev, stats }
    })
  }
  function addStat() { setSite((p) => p ? ({ ...p, stats: [...p.stats, emptyStat()] }) : p) }
  function removeStat(i: number) { setSite((p) => p ? ({ ...p, stats: p.stats.filter((_, idx) => idx !== i) }) : p) }
  function moveStat(i: number, dir: -1|1) { setSite((p) => { if(!p) return p; const n=i+dir; if(n<0||n>=p.stats.length) return p; const stats=[...p.stats]; const [it]=stats.splice(i,1); stats.splice(n,0,it); return {...p, stats} }) }

  function save() {
    if (!site) return
    const next: SiteSettings = { ...site, clients: normalizeList(clients), marquee: normalizeList(marquee), stats: site.stats.filter((s)=>s.value.trim()||s.label.trim()) }
    update((draft) => { draft.site = next })
    Alert.alert('Saved locally', 'Site settings updated. Use "Commit changes" on the Dashboard tab to push to GitHub.')
  }

  return (
    <Screen>
      <Title>Site settings</Title>
      <Card>
        <Field label="Brand name" value={site.name} onChangeText={(v) => set('name', v)} />
        <Field label="Suffix" value={site.suffix} onChangeText={(v) => set('suffix', v)} />
        <Field label="Tagline" value={site.tagline} onChangeText={(v) => set('tagline', v)} />
        <Field label="Hero title (top)" value={site.heroTitleTop} onChangeText={(v) => set('heroTitleTop', v)} />
        <Field label="Hero title (accent)" value={site.heroTitleAccent} onChangeText={(v) => set('heroTitleAccent', v)} />
        <Field label="Hero title (bottom)" value={site.heroTitleBottom} onChangeText={(v) => set('heroTitleBottom', v)} />
        <Field label="Hero lead" value={site.heroLead} onChangeText={(v) => set('heroLead', v)} multiline />
        <Field label="Email" value={site.email} onChangeText={(v) => set('email', v)} autoCapitalize="none" keyboardType="email-address" />
        <Field label="Phone" value={site.phone} onChangeText={(v) => set('phone', v)} keyboardType="phone-pad" />
        <Field label="Location" value={site.location} onChangeText={(v) => set('location', v)} />
        <Field label="Availability" value={site.availability} onChangeText={(v) => set('availability', v)} />
        <Field label="Clients (comma separated)" value={clients} onChangeText={setClients} />
        <Field label="Marquee words (comma separated)" value={marquee} onChangeText={setMarquee} />
      </Card>

      <Card>
        <Text style={{ color: colors.text, fontWeight: '700', marginBottom: 8 }}>Hero stats</Text>
        {site.stats.map((stat, i) => (
          <View key={i} style={{ marginBottom: 12, padding: 10, borderWidth: 1, borderColor: colors.border, borderRadius: 12, backgroundColor: 'rgba(255,255,255,0.03)' }}>
            <Field label={`Stat ${i + 1} value`} value={stat.value} onChangeText={(v) => setStat(i, 'value', v)} placeholder="24+" />
            <Field label={`Stat ${i + 1} label`} value={stat.label} onChangeText={(v) => setStat(i, 'label', v)} placeholder="Projects shipped" />
            <View style={{ flexDirection:'row', gap:8 }}>
              <Small label="Up" onPress={() => moveStat(i,-1)} />
              <Small label="Down" onPress={() => moveStat(i,1)} />
              <Small label="Remove" onPress={() => removeStat(i)} danger />
            </View>
          </View>
        ))}
        <Btn title="+ Add stat" onPress={addStat} tone="secondary" />
      </Card>

      <Card>
        <Text style={{ color: colors.text, fontWeight: '700', marginBottom: 8 }}>Social links</Text>
        <Field label="LinkedIn URL" value={site.socials.linkedin || ''} onChangeText={(v) => set('socials', { ...site.socials, linkedin: v })} autoCapitalize="none" />
        <Field label="GitHub URL" value={site.socials.github || ''} onChangeText={(v) => set('socials', { ...site.socials, github: v })} autoCapitalize="none" />
        <Field label="Dribbble URL" value={site.socials.dribbble || ''} onChangeText={(v) => set('socials', { ...site.socials, dribbble: v })} autoCapitalize="none" />
        <Field label="Website URL" value={site.socials.website || ''} onChangeText={(v) => set('socials', { ...site.socials, website: v })} autoCapitalize="none" />
        <Field label="X URL" value={site.socials.x || ''} onChangeText={(v) => set('socials', { ...site.socials, x: v })} autoCapitalize="none" />
      </Card>

      <Btn title="Save site settings (local)" onPress={save} />
      <View style={{ height: 20 }} />
    </Screen>
  )
}

function Small({ label, onPress, danger }: { label: string; onPress: () => void; danger?: boolean }) {
  return <Text onPress={onPress} style={{ color: danger ? '#fca5a5' : colors.text, paddingVertical: 8, paddingHorizontal: 10, borderWidth:1, borderColor: danger ? '#6d2438' : colors.border, borderRadius:8, backgroundColor: danger ? '#3b1622' : colors.surface2, overflow:'hidden', fontSize:12, fontWeight:'700' }}>{label}</Text>
}
