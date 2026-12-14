<script setup lang="ts">
import ContactSection from '@/components/sections/ContactSection.vue'
import { site } from '@/data/portfolio'
</script>

<template>
  <main id="main-content">
    <div class="grain border-b border-line">
      <div class="mx-auto max-w-7xl px-5 py-16 sm:px-8 lg:py-20">
        <p class="font-mono text-xs font-medium tracking-[0.22em] text-accent uppercase">Contact</p>
        <h1
          class="mt-4 max-w-3xl font-display text-4xl font-bold tracking-tight text-balance sm:text-5xl"
        >
          Let’s build something people love to use.
        </h1>
        <p class="mt-4 max-w-2xl text-lg leading-relaxed text-muted">
          {{ site.availability }} — two project slots are open. Tell us where you are and where you
          want to be; we’ll reply within one business day.
        </p>
      </div>
    </div>
    <ContactSection />
  </main>
</template>
