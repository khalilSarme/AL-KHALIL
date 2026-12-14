<script setup lang="ts">
import { computed, ref } from 'vue'
import { ArrowRight } from 'lucide-vue-next'
import { teamMembers, trackLabels, type TeamTrack } from '@/data/portfolio'
import TeamCard from '@/components/team/TeamCard.vue'
import Reveal from '@/components/ui/Reveal.vue'
import SectionHeading from '@/components/ui/SectionHeading.vue'

const props = withDefaults(
  defineProps<{
    /** Home shows a compact preview row; the team page shows everyone with filters. */
    preview?: boolean
  }>(),
  { preview: false },
)

type Filter = TeamTrack | 'all'
const activeFilter = ref<Filter>('all')

const filters: { value: Filter; label: string }[] = [
  { value: 'all', label: 'Everyone' },
  { value: 'design', label: trackLabels.design },
  { value: 'frontend', label: trackLabels.frontend },
]

const designerCount = computed(() => teamMembers.filter((m) => m.track === 'design').length)
const engineerCount = computed(() => teamMembers.filter((m) => m.track === 'frontend').length)

const visibleMembers = computed(() => {
  if (props.preview) return teamMembers.slice(0, 3)
  return activeFilter.value === 'all'
    ? teamMembers
    : teamMembers.filter((m) => m.track === activeFilter.value)
})
</script>

<template>
  <section :id="preview ? 'team-preview' : 'team'" class="scroll-mt-24">
    <div class="mx-auto max-w-7xl px-5 py-20 sm:px-8 lg:py-28">
      <div class="flex flex-wrap items-end justify-between gap-6">
        <SectionHeading
          eyebrow="04 — The team"
          :title="preview ? 'Small team, senior people.' : 'Meet the people behind the work.'"
          :lead="
            preview
              ? `No account managers relaying messages — you talk directly to the designers and engineers doing the work. ${designerCount} designers + ${engineerCount} front-end engineers.`
              : `No account managers relaying messages — you talk directly to the designers and engineers doing the work. Filter by craft to see each discipline.`
          "
        />
        <Reveal v-if="!preview" :delay="120">
          <div class="flex flex-wrap gap-2" role="tablist" aria-label="Filter team by discipline">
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
          v-for="(member, index) in visibleMembers"
          :key="member.id"
          :delay="(index % 3) * 90"
        >
          <TeamCard :member="member" />
        </Reveal>
      </div>

      <Reveal v-if="preview" class="mt-12 text-center">
        <RouterLink
          to="/team"
          class="inline-flex items-center gap-2 rounded-full border border-line bg-paper px-6 py-3 text-sm font-semibold transition hover:border-ink"
        >
          Meet the whole team
          <ArrowRight class="size-4" aria-hidden="true" />
        </RouterLink>
      </Reveal>
    </div>
  </section>
</template>
