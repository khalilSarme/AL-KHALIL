<script setup lang="ts">
import { computed, ref } from 'vue'
import { ArrowRight } from 'lucide-vue-next'
import { categoryLabels, projects, type ProjectCategory } from '@/data/portfolio'
import ProjectCard from '@/components/projects/ProjectCard.vue'
import Reveal from '@/components/ui/Reveal.vue'
import SectionHeading from '@/components/ui/SectionHeading.vue'

const props = withDefaults(
  defineProps<{
    /** Show only featured projects (home) or all (work page). */
    featuredOnly?: boolean
  }>(),
  { featuredOnly: false },
)

type Filter = ProjectCategory | 'all'
const activeFilter = ref<Filter>('all')

const filters: { value: Filter; label: string }[] = [
  { value: 'all', label: 'All work' },
  { value: 'uiux', label: categoryLabels.uiux },
  { value: 'frontend', label: categoryLabels.frontend },
  { value: 'product', label: categoryLabels.product },
]

const visibleProjects = computed(() => {
  const pool = props.featuredOnly ? projects.filter((p) => p.featured) : projects
  return activeFilter.value === 'all' ? pool : pool.filter((p) => p.category === activeFilter.value)
})
</script>

<template>
  <section class="border-y border-line bg-paper-deep/50">
    <div class="mx-auto max-w-7xl px-5 py-20 sm:px-8 lg:py-28">
      <div class="flex flex-wrap items-end justify-between gap-6">
        <SectionHeading
          eyebrow="02 — Selected work"
          title="Recent projects, real outcomes."
          lead="Every case study includes the numbers — what changed for users and for the business."
        />
        <Reveal :delay="120">
          <div class="flex flex-wrap gap-2" role="tablist" aria-label="Filter projects by category">
            <button
              v-for="filter in filters"
              :key="filter.value"
              type="button"
              role="tab"
              :aria-selected="activeFilter === filter.value"
              class="rounded-full border px-4 py-2 text-sm font-semibold transition"
              :class="
                activeFilter === filter.value
                  ? 'border-ink bg-ink text-paper dark:border-paper dark:bg-paper dark:text-ink'
                  : 'border-line bg-paper text-ink-soft hover:border-ink'
              "
              @click="activeFilter = filter.value"
            >
              {{ filter.label }}
            </button>
          </div>
        </Reveal>
      </div>

      <div class="mt-10 grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
        <Reveal
          v-for="(project, index) in visibleProjects"
          :key="project.slug"
          :delay="(index % 3) * 90"
        >
          <ProjectCard :project="project" />
        </Reveal>
      </div>

      <p
        v-if="visibleProjects.length === 0"
        class="mt-10 rounded-2xl border border-dashed border-line bg-paper p-10 text-center text-muted"
      >
        No projects in this category yet — check back soon.
      </p>

      <Reveal v-if="featuredOnly" class="mt-12 text-center">
        <RouterLink
          to="/work"
          class="inline-flex items-center gap-2 rounded-full border border-line bg-paper px-6 py-3 text-sm font-semibold transition hover:border-ink"
        >
          Browse all projects
          <ArrowRight class="size-4" aria-hidden="true" />
        </RouterLink>
      </Reveal>
    </div>
  </section>
</template>
