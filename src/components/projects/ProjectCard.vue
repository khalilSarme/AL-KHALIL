<script setup lang="ts">
import { ArrowUpRight } from 'lucide-vue-next'
import { assetUrl, categoryLabels, type Project } from '@/data/portfolio'

defineProps<{ project: Project }>()
</script>

<template>
  <RouterLink
    :to="`/work/${project.slug}`"
    class="group block overflow-hidden rounded-2xl border border-line bg-paper-deep/60 shadow-card backdrop-blur-md transition duration-300 hover:-translate-y-1 hover:shadow-pop hover:border-accent/30"
    :aria-label="`${project.title} — ${project.summary}`"
  >
    <div class="relative aspect-[3/2] overflow-hidden bg-paper-deep">
      <img
        :src="assetUrl(project.cover)"
        :alt="project.coverAlt"
        loading="lazy"
        class="h-full w-full object-cover transition duration-500 group-hover:scale-[1.04]"
      />
      <span
        class="absolute top-4 left-4 rounded-full bg-ink/85 px-3 py-1 text-xs font-semibold text-paper backdrop-blur-sm"
      >
        {{ categoryLabels[project.category] }}
      </span>
      <span
        class="absolute right-4 bottom-4 grid size-10 translate-y-2 place-items-center rounded-full aurora-gradient text-white opacity-0 transition duration-300 group-hover:translate-y-0 group-hover:opacity-100"
        aria-hidden="true"
      >
        <ArrowUpRight class="size-5" />
      </span>
    </div>

    <div class="p-6">
      <div class="flex items-baseline justify-between gap-3">
        <h3 class="font-display text-xl font-semibold tracking-tight group-hover:text-accent">
          {{ project.title }}
        </h3>
        <span class="font-mono text-xs text-muted">{{ project.year }}</span>
      </div>
      <p class="mt-1 text-sm font-medium text-muted">{{ project.client }}</p>
      <p class="mt-3 text-sm leading-relaxed text-ink-soft">{{ project.summary }}</p>
      <ul class="mt-4 flex flex-wrap gap-1.5" aria-label="Project tags">
        <li
          v-for="tag in project.tags"
          :key="tag"
          class="rounded-full bg-paper-deep/60 border border-line px-2.5 py-1 text-xs font-medium text-ink-soft"
        >
          {{ tag }}
        </li>
      </ul>
    </div>
  </RouterLink>
</template>
