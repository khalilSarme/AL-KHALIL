<script setup lang="ts">
import TeamSection from '@/components/sections/TeamSection.vue'
import ContactSection from '@/components/sections/ContactSection.vue'
import { site, teamMembers } from '@/data/portfolio'
</script>

<template>
  <main id="main-content">
    <div class="grain border-b border-line">
      <div class="mx-auto max-w-7xl px-5 py-16 sm:px-8 lg:py-20">
        <p class="font-mono text-xs font-medium tracking-[0.22em] text-accent uppercase">Team</p>
        <h1
          class="mt-4 max-w-3xl font-display text-4xl font-bold tracking-tight text-balance sm:text-5xl"
        >
          {{ teamMembers.length }} specialists, zero hand-offs.
        </h1>
        <p class="mt-4 max-w-2xl text-lg leading-relaxed text-muted">
          {{ site.name }} {{ site.suffix }} pairs senior UI/UX designers with senior front-end
          engineers on every engagement — the person who designed your interface reviews the pull
          request that ships it.
        </p>
      </div>
    </div>
    <TeamSection />
    <ContactSection compact />
  </main>
</template>
