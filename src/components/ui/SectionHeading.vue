<script setup lang="ts">
import Reveal from './Reveal.vue'

defineProps<{
  /** Small mono eyebrow label, e.g. "01 — Services". */
  eyebrow: string
  title: string
  lead?: string
  align?: 'left' | 'center'
}>()
</script>

<template>
  <Reveal>
    <div :class="align === 'center' ? 'mx-auto max-w-2xl text-center' : 'max-w-2xl'">
      <p
        class="font-mono text-xs font-medium tracking-[0.22em] text-accent uppercase"
        :class="align === 'center' ? 'flex items-center justify-center gap-3' : ''"
      >
        <span class="inline-block h-px w-8 bg-accent" aria-hidden="true" />
        {{ eyebrow }}
      </p>
      <h2
        class="mt-4 font-display text-3xl font-semibold tracking-tight text-balance sm:text-4xl lg:text-[2.75rem] lg:leading-[1.1]"
      >
        {{ title }}
      </h2>
      <p v-if="lead" class="mt-4 text-base leading-relaxed text-muted sm:text-lg">
        {{ lead }}
      </p>
    </div>
  </Reveal>
</template>
