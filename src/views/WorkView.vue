<script setup lang="ts">
import SelectedWorkSection from '@/components/sections/SelectedWorkSection.vue'
import ContactSection from '@/components/sections/ContactSection.vue'
</script>

<template>
  <main id="main-content">
    <div class="grain border-b border-line">
      <div class="mx-auto max-w-7xl px-5 py-16 sm:px-8 lg:py-20">
        <p class="font-mono text-xs font-medium tracking-[0.22em] text-accent uppercase">
          Portfolio
        </p>
        <h1
          class="mt-4 max-w-3xl font-display text-4xl font-bold tracking-tight text-balance sm:text-5xl"
        >
          All work, filterable by craft.
        </h1>
        <p class="mt-4 max-w-2xl text-lg leading-relaxed text-muted">
          UI/UX case studies, front-end builds, and full design-to-code products. Open any project
          for the challenge, approach and measurable outcome.
        </p>
      </div>
    </div>
    <SelectedWorkSection />
    <ContactSection compact />
  </main>
</template>
