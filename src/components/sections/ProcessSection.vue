<script setup lang="ts">
import { processSteps } from '@/data/portfolio'
import Reveal from '@/components/ui/Reveal.vue'
import SectionHeading from '@/components/ui/SectionHeading.vue'
</script>

<template>
  <section id="process" class="scroll-mt-24 bg-ink text-paper dark:bg-paper-deep dark:text-ink">
    <div class="mx-auto max-w-7xl px-5 py-20 sm:px-8 lg:py-28">
      <SectionHeading
        eyebrow="03 — How we work"
        title="A process you can set your watch to."
        lead="Design and development overlap from week one — no big-bang hand-offs, no surprises at launch."
      />

      <ol class="relative mt-14 grid gap-10 md:grid-cols-5 md:gap-6">
        <span
          class="absolute top-6 right-0 left-0 hidden h-px bg-paper/20 md:block dark:bg-ink/15"
          aria-hidden="true"
        />
        <Reveal
          v-for="(step, index) in processSteps"
          :key="step.number"
          as="li"
          :delay="index * 110"
          class="relative"
        >
          <span
            class="relative z-10 grid size-12 place-items-center rounded-full border border-paper/25 bg-ink font-mono text-sm font-semibold text-accent dark:border-ink/20 dark:bg-paper-deep"
          >
            {{ step.number }}
          </span>
          <h3 class="mt-5 font-display text-lg font-semibold tracking-tight">{{ step.title }}</h3>
          <p class="mt-1 font-mono text-xs tracking-wide text-paper/60 uppercase dark:text-ink/50">
            {{ step.duration }}
          </p>
          <p class="mt-3 text-sm leading-relaxed text-paper/75 dark:text-ink-soft">
            {{ step.description }}
          </p>
        </Reveal>
      </ol>
    </div>
  </section>
</template>
