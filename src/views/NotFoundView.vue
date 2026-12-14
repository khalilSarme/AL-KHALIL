<script setup lang="ts">
import { ArrowLeft } from 'lucide-vue-next'
</script>

<template>
  <main id="main-content" class="grain">
    <div class="mx-auto max-w-3xl px-5 py-24 text-center sm:px-8 lg:py-32">
      <p class="font-mono text-sm tracking-[0.22em] text-accent uppercase">404</p>
      <h1 class="mt-4 font-display text-5xl font-bold tracking-tight sm:text-6xl">
        This page wandered off.
      </h1>
      <p class="mx-auto mt-4 max-w-md leading-relaxed text-muted">
        The link may be broken, or the project may have been renamed. Let’s get you back to solid
        ground.
      </p>
      <div class="mt-8 flex flex-wrap justify-center gap-3">
        <RouterLink
          to="/"
          class="inline-flex items-center gap-2 rounded-full bg-ink px-6 py-3 text-sm font-semibold text-paper transition hover:bg-accent hover:text-white dark:bg-paper dark:text-ink"
        >
          <ArrowLeft class="size-4" aria-hidden="true" />
          Back home
        </RouterLink>
        <RouterLink
          to="/work"
          class="inline-flex items-center rounded-full border border-line bg-paper px-6 py-3 text-sm font-semibold transition hover:border-ink"
        >
          Browse work
        </RouterLink>
      </div>
    </div>
  </main>
</template>
