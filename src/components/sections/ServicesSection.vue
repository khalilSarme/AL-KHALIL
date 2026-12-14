<script setup lang="ts">
import {
  Accessibility,
  Check,
  Code2,
  PenTool,
  Rocket,
  Search,
  Sparkles,
  type LucideIcon,
} from 'lucide-vue-next'
import { services, type Service } from '@/data/portfolio'
import Reveal from '@/components/ui/Reveal.vue'
import SectionHeading from '@/components/ui/SectionHeading.vue'

const iconMap: Record<string, LucideIcon> = {
  accessibility: Accessibility,
  code: Code2,
  'pen-tool': PenTool,
  rocket: Rocket,
  search: Search,
  sparkles: Sparkles,
}

function iconFor(service: Service): LucideIcon {
  return iconMap[service.icon] ?? Sparkles
}

const trackBadge: Record<Service['track'], string> = {
  design: 'UI/UX',
  frontend: 'Front-End',
  both: 'Design + Build',
}
</script>

<template>
  <section id="services" class="scroll-mt-24">
    <div class="mx-auto max-w-7xl px-5 py-20 sm:px-8 lg:py-28">
      <SectionHeading
        eyebrow="01 — What we do"
        title="Two crafts. One team. No hand-off gaps."
        lead="Designers who read code and engineers who sit in user tests. Everything below is delivered in-house by the same six people you'll see on the team page."
      />

      <div class="mt-12 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
        <Reveal v-for="(service, index) in services" :key="service.title" :delay="(index % 3) * 90">
          <article
            class="group h-full rounded-2xl border border-line bg-paper p-7 shadow-card transition duration-300 hover:-translate-y-1 hover:border-accent/50 hover:shadow-pop"
          >
            <div class="flex items-start justify-between">
              <span
                class="grid size-12 place-items-center rounded-xl bg-ink text-paper transition-colors group-hover:bg-accent dark:bg-paper dark:text-ink"
              >
                <component :is="iconFor(service)" class="size-6" aria-hidden="true" />
              </span>
              <span
                class="rounded-full px-2.5 py-1 text-[11px] font-bold tracking-wide uppercase"
                :class="
                  service.track === 'design'
                    ? 'bg-accent-soft text-accent-deep dark:text-accent'
                    : service.track === 'frontend'
                      ? 'bg-sky-100 text-sky-700 dark:bg-sky-950 dark:text-sky-300'
                      : 'bg-lime-pop/60 text-ink'
                "
              >
                {{ trackBadge[service.track] }}
              </span>
            </div>
            <h3 class="mt-5 font-display text-xl font-semibold tracking-tight">
              {{ service.title }}
            </h3>
            <p class="mt-2.5 text-sm leading-relaxed text-muted">{{ service.description }}</p>
            <ul class="mt-5 space-y-2 border-t border-line pt-5">
              <li
                v-for="point in service.points"
                :key="point"
                class="flex items-center gap-2 text-sm text-ink-soft"
              >
                <Check class="size-4 shrink-0 text-accent" aria-hidden="true" />
                {{ point }}
              </li>
            </ul>
          </article>
        </Reveal>
      </div>
    </div>
  </section>
</template>
