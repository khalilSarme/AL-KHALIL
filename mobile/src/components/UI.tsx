import React from 'react'
import {
  ActivityIndicator,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  View,
  type TextInputProps,
  type ViewStyle,
} from 'react-native'

// Aurora / Glassmorphism theme
export const colors = {
  bg: '#070B19',
  bgGlowA: '#1E3A8A',
  bgGlowB: '#581C87',
  surface: 'rgba(255,255,255,0.05)',
  surface2: 'rgba(255,255,255,0.08)',
  border: 'rgba(255,255,255,0.10)',
  borderStrong: 'rgba(255,255,255,0.18)',
  text: '#EEF2FF',
  muted: '#A7B4D6',
  brand: '#38BDF8',
  brandSoft: '#A855F7',
  danger: '#dc2626',
  success: '#34d399',
  warn: '#fbbf24',
  input: 'rgba(255,255,255,0.04)',
}

export function Screen({ children, scroll = true }: { children: React.ReactNode; scroll?: boolean }) {
  const inner = (
    <>
      <View pointerEvents="none" style={styles.glowA} />
      <View pointerEvents="none" style={styles.glowB} />
      {children}
    </>
  )
  if (!scroll) return <View style={styles.screen}>{inner}</View>
  return (
    <ScrollView style={styles.screen} contentContainerStyle={styles.content}>
      {inner}
    </ScrollView>
  )
}

export function Card({ children, style }: { children: React.ReactNode; style?: ViewStyle }) {
  return <View style={[styles.card, style]}>{children}</View>
}

export function Title({ children }: { children: React.ReactNode }) {
  return <Text style={styles.title}>{children}</Text>
}
export function Label({ children }: { children: React.ReactNode }) {
  return <Text style={styles.label}>{children}</Text>
}
export function Muted({ children, style, numberOfLines }: { children: React.ReactNode; style?: any; numberOfLines?: number }) {
  return <Text style={[styles.muted, style]} numberOfLines={numberOfLines}>{children}</Text>
}

export function Field(props: TextInputProps & { label: string; hint?: string }) {
  const { label, hint, style, ...rest } = props
  return (
    <View style={{ marginBottom: 14 }}>
      <Label>{label}</Label>
      <TextInput
        placeholderTextColor="#6f78a8"
        style={[styles.input, (props.multiline ? styles.inputMulti : null) as any, style as any]}
        {...rest}
      />
      {hint ? <Muted style={{ marginTop: 4, fontSize: 12 }}>{hint}</Muted> : null}
    </View>
  )
}

export function Btn({
  title,
  onPress,
  tone = 'primary',
  disabled,
  loading,
}: {
  title: string
  onPress: () => void
  tone?: 'primary' | 'secondary' | 'danger'
  disabled?: boolean
  loading?: boolean
}) {
  const bg = tone === 'primary' ? colors.brand : tone === 'danger' ? colors.danger : colors.surface2
  return (
    <Pressable
      onPress={onPress}
      disabled={disabled || loading}
      style={({ pressed }) => [
        styles.btn,
        { backgroundColor: bg, opacity: disabled || loading ? 0.5 : pressed ? 0.85 : 1 },
      ]}
    >
      {loading ? <ActivityIndicator color="#fff" /> : <Text style={styles.btnText}>{title}</Text>}
    </Pressable>
  )
}

export function Row({ children, style }: { children: React.ReactNode; style?: ViewStyle }) {
  return <View style={[{ flexDirection: 'row', gap: 10 }, style]}>{children}</View>
}

export function Empty({ text }: { text: string }) {
  return (
    <Card>
      <Muted>{text}</Muted>
    </Card>
  )
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: colors.bg },
  content: { padding: 16, paddingBottom: 40 },
  glowA: {
    position: 'absolute',
    top: -120,
    left: -80,
    width: 320,
    height: 320,
    borderRadius: 999,
    backgroundColor: colors.bgGlowA,
    opacity: 0.35,
  },
  glowB: {
    position: 'absolute',
    top: 120,
    right: -100,
    width: 300,
    height: 300,
    borderRadius: 999,
    backgroundColor: colors.bgGlowB,
    opacity: 0.30,
  },
  card: {
    backgroundColor: colors.surface,
    borderColor: colors.border,
    borderWidth: 1,
    borderRadius: 16,
    padding: 14,
    marginBottom: 12,
    shadowColor: '#000',
    shadowOpacity: 0.25,
    shadowRadius: 16,
    shadowOffset: { width: 0, height: 8 },
  },
  title: { color: colors.text, fontSize: 20, fontWeight: '700', marginBottom: 10 },
  label: {
    color: '#C2CBE6',
    fontSize: 12,
    fontWeight: '700',
    marginBottom: 6,
    textTransform: 'uppercase',
    letterSpacing: 0.5,
  },
  muted: { color: colors.muted, fontSize: 14, lineHeight: 20 },
  input: {
    backgroundColor: colors.input,
    borderColor: colors.border,
    borderWidth: 1,
    borderRadius: 12,
    paddingHorizontal: 12,
    paddingVertical: 10,
    color: colors.text,
    fontSize: 15,
  },
  inputMulti: { minHeight: 96, textAlignVertical: 'top' },
  btn: {
    borderRadius: 12,
    paddingVertical: 12,
    paddingHorizontal: 14,
    alignItems: 'center',
    justifyContent: 'center',
    minHeight: 46,
    flex: 1,
    borderWidth: 1,
    borderColor: 'transparent',
  },
  btnText: { color: '#fff', fontWeight: '700', fontSize: 15 },
})
