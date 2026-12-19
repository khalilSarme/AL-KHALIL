<script setup lang="ts">
import { ArrowRight, ArrowDown, PenTool, Code2 } from 'lucide-vue-next'
import { assetUrl, projects, site } from '@/data/portfolio'
import Reveal from '@/components/ui/Reveal.vue'

const heroProjects = projects.filter((p) => p.featured).slice(0, 2)
const marqueeItems = [...site.marquee, ...site.marquee]
</script>

<template>
  <section class="grain relative overflow-hidden border-b border-line">
    <div class="mx-auto max-w-7xl px-5 pt-16 pb-14 sm:px-8 lg:pt-24 lg:pb-20">
      <div class="grid items-center gap-12 lg:grid-cols-[1.05fr_0.95fr]">
        <div>
          <Reveal>
            <p
              class="inline-flex items-center gap-2 rounded-full border border-line bg-paper px-3.5 py-1.5 text-xs font-semibold tracking-wide text-ink-soft uppercase"
            >
              <span class="relative flex size-2">
                <span
                  class="absolute inline-flex h-full w-full animate-ping rounded-full bg-emerald-500 opacity-60"
                />
                <span class="relative inline-flex size-2 rounded-full bg-emerald-500" />
              </span>
              {{ site.availability }}
            </p>
          </Reveal>

          <Reveal :delay="80">
            <h1
              class="mt-6 font-display text-[2.65rem] leading-[1.04] font-bold tracking-tight text-balance sm:text-6xl lg:text-[4.4rem]"
            >
              {{ site.heroTitleTop }}
              <span class="relative inline-block whitespace-nowrap text-accent">
                {{ site.heroTitleAccent }}
                <svg
                  class="absolute -bottom-2 left-0 w-full text-accent/50"
                  viewBox="0 0 220 12"
                  fill="none"
                  aria-hidden="true"
                  preserveAspectRatio="none"
                >
                  <path
                    d="M3 9C60 3 160 3 217 8"
                    stroke="currentColor"
                    stroke-width="5"
                    stroke-linecap="round"
                  />
                </svg>
              </span>
              {{ site.heroTitleBottom }}
            </h1>
          </Reveal>

          <Reveal :delay="160">
            <p class="mt-6 max-w-xl text-lg leading-relaxed text-muted">{{ site.heroLead }}</p>
          </Reveal>

          <Reveal :delay="240">
            <div class="mt-8 flex flex-wrap items-center gap-3">
              <RouterLink
                to="/work"
                class="inline-flex items-center gap-2 rounded-full aurora-gradient px-6 py-3.5 text-sm font-semibold text-white transition hover:brightness-110"
              >
                See our work
                <ArrowRight class="size-4" aria-hidden="true" />
              </RouterLink>
              <RouterLink
                to="/team"
                class="inline-flex items-center gap-2 rounded-full border border-line bg-paper-deep/60 px-6 py-3.5 text-sm font-semibold text-ink backdrop-blur-sm transition hover:bg-paper-deep hover:border-accent/30"
              >
                Meet the team
              </RouterLink>
            </div>
          </Reveal>

          <Reveal :delay="320">
            <div class="mt-6 flex flex-wrap gap-2" aria-label="Team disciplines">
              <span
                class="inline-flex items-center gap-1.5 rounded-full bg-accent-soft border border-accent/20 px-3 py-1.5 text-xs font-semibold text-accent"
              >
                <PenTool class="size-3.5" aria-hidden="true" /> UI/UX Design
              </span>
              <span
                class="inline-flex items-center gap-1.5 rounded-full bg-sky-100 px-3 py-1.5 text-xs font-semibold text-sky-700 dark:bg-sky-950 dark:text-sky-300"
              >
                <Code2 class="size-3.5" aria-hidden="true" /> Front-End Development
              </span>
              <span
                class="inline-flex items-center rounded-full bg-paper-deep px-3 py-1.5 text-xs font-semibold text-ink-soft"
              >
                One team · Sketch to ship
              </span>
            </div>
          </Reveal>
        </div>

        <Reveal :delay="200" class="relative hidden lg:block">
          <div class="relative mx-auto max-w-[520px]" aria-hidden="true">
            <div
              v-for="(project, index) in heroProjects"
              :key="project.slug"
              class="overflow-hidden rounded-2xl border border-line bg-paper-deep/60 shadow-pop backdrop-blur-md"
              :class="index === 0 ? 'rotate-[-2deg]' : 'relative z-10 -mt-16 ml-16 rotate-[1.5deg]'"
            >
              <img
                :src="assetUrl(project.cover)"
                :alt="project.coverAlt"
                class="aspect-[3/2] w-full object-cover"
              />
              <div class="flex items-center justify-between px-5 py-3.5">
                <span class="font-display font-semibold">{{ project.title }}</span>
                <span class="font-mono text-xs text-muted">{{ project.client }}</span>
              </div>
            </div>
            <div
              class="absolute -bottom-5 left-6 z-20 flex items-center gap-2 rounded-full bg-ink/85 border border-line px-4 py-2 text-xs font-semibold text-ink shadow-pop backdrop-blur-md"
            >
              <ArrowDown class="size-3.5 animate-bounce" />
              Scroll to explore
            </div>
          </div>
        </Reveal>
      </div>

      <Reveal :delay="150">
        <dl class="mt-14 grid grid-cols-2 gap-6 border-t border-line pt-8 sm:grid-cols-4">
          <div v-for="stat in site.stats" :key="stat.label" class="flex flex-col">
            <dt class="order-2 mt-1 text-sm text-muted">{{ stat.label }}</dt>
            <dd class="order-1 font-display text-3xl font-bold tracking-tight sm:text-4xl">
              {{ stat.value }}
            </dd>
          </div>
        </dl>
      </Reveal>
    </div>

    <div
      class="border-t border-line bg-paper-deep/60 py-3.5 text-ink backdrop-blur-sm"
      aria-hidden="true"
    >
      <div class="flex w-max animate-marquee gap-0">
        <div v-for="(item, i) in marqueeItems" :key="i" class="flex items-center">
          <span class="px-5 font-mono text-sm font-medium tracking-wide whitespace-nowrap">{{
            item
          }}</span>
          <span class="text-accent">✦</span>
        </div>
      </div>
    </div>

    <p class="sr-only">Trusted by {{ site.clients.join(', ') }}.</p>
  </section>
</template>
