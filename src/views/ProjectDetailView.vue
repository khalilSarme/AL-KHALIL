<script setup lang="ts">
import { computed } from 'vue'
import { ArrowLeft, ArrowRight, CalendarDays, Check, ExternalLink, Github } from 'lucide-vue-next'
import {
  categoryLabels,
  getNextProject,
  getProjectBySlug,
  assetUrl,
  platformLabels,
} from '@/data/portfolio'
import Reveal from '@/components/ui/Reveal.vue'
import Tag from '@/components/ui/Tag.vue'
import NotFoundView from './NotFoundView.vue'

const props = defineProps<{ slug: string }>()

const project = computed(() => getProjectBySlug(props.slug))
const nextProject = computed(() => (project.value ? getNextProject(project.value.slug) : undefined))
</script>

<template>
  <NotFoundView v-if="!project" />
  <main v-else id="main-content">
    <!-- Hero -->
    <section class="grain border-b border-line">
      <div class="mx-auto max-w-7xl px-5 pt-12 pb-10 sm:px-8 lg:pt-16">
        <RouterLink
          to="/work"
          class="inline-flex items-center gap-2 text-sm font-semibold text-muted transition hover:text-accent"
        >
          <ArrowLeft class="size-4" aria-hidden="true" />
          Back to all work
        </RouterLink>

        <div class="mt-8 flex flex-wrap items-start justify-between gap-6">
          <div class="max-w-3xl">
            <p class="flex flex-wrap items-center gap-2">
              <span class="rounded-full bg-accent px-3 py-1 text-xs font-bold text-white">
                {{ categoryLabels[project.category] }}
              </span>
              <span class="inline-flex items-center gap-1.5 font-mono text-xs text-muted">
                <CalendarDays class="size-3.5" aria-hidden="true" />
                {{ project.year }} · {{ project.client }}
              </span>
            </p>
            <h1
              class="mt-4 font-display text-4xl font-bold tracking-tight text-balance sm:text-5xl"
            >
              {{ project.title }}
            </h1>
            <p class="mt-4 text-lg leading-relaxed text-muted">{{ project.summary }}</p>
            <div
              v-if="project.liveUrl || project.repoUrl"
              class="mt-6 flex flex-wrap items-center gap-3"
            >
              <a
                v-if="project.liveUrl"
                :href="project.liveUrl"
                target="_blank"
                rel="noreferrer noopener"
                class="inline-flex items-center gap-2 rounded-full bg-accent px-5 py-2.5 text-sm font-semibold text-white transition hover:bg-accent-deep"
              >
                Visit live project
                <ExternalLink class="size-4" aria-hidden="true" />
              </a>
              <a
                v-if="project.repoUrl"
                :href="project.repoUrl"
                target="_blank"
                rel="noreferrer noopener"
                class="inline-flex items-center gap-2 rounded-full border border-line bg-paper px-5 py-2.5 text-sm font-semibold transition hover:border-ink"
              >
                <Github class="size-4" aria-hidden="true" />
                View source
              </a>
            </div>
          </div>
          <ul class="flex flex-wrap gap-1.5" aria-label="Project tags">
            <li v-for="tag in project.tags" :key="tag"><Tag :label="tag" /></li>
          </ul>
        </div>

        <Reveal class="mt-10">
          <figure class="overflow-hidden rounded-3xl border border-line shadow-pop">
            <img
              :src="assetUrl(project.cover)"
              :alt="project.coverAlt"
              class="aspect-[16/9] w-full object-cover sm:aspect-[21/9]"
            />
          </figure>
        </Reveal>
      </div>
    </section>

    <!-- Body -->
    <section class="mx-auto max-w-7xl px-5 py-14 sm:px-8 lg:py-20">
      <div class="grid gap-12 lg:grid-cols-[1.6fr_1fr]">
        <article class="space-y-12">
          <Reveal>
            <div>
              <h2 class="font-display text-2xl font-semibold tracking-tight">The challenge</h2>
              <p class="mt-3 leading-relaxed text-ink-soft">{{ project.challenge }}</p>
            </div>
          </Reveal>
          <Reveal>
            <div>
              <h2 class="font-display text-2xl font-semibold tracking-tight">Our approach</h2>
              <p class="mt-3 leading-relaxed text-ink-soft">{{ project.approach }}</p>
            </div>
          </Reveal>
          <Reveal>
            <div>
              <h2 class="font-display text-2xl font-semibold tracking-tight">The outcome</h2>
              <p class="mt-3 leading-relaxed text-ink-soft">{{ project.outcome }}</p>
            </div>
          </Reveal>

          <Reveal>
            <ul class="grid gap-4 sm:grid-cols-3" aria-label="Project results">
              <li
                v-for="metric in project.metrics"
                :key="metric.label"
                class="rounded-2xl border border-line bg-paper-deep/60 p-6 text-center"
              >
                <p class="font-display text-3xl font-bold tracking-tight text-accent">
                  {{ metric.value }}
                </p>
                <p class="mt-1.5 text-sm text-muted">{{ metric.label }}</p>
              </li>
            </ul>
          </Reveal>
        </article>

        <aside class="space-y-6">
          <Reveal>
            <div class="rounded-2xl border border-line bg-paper p-6 shadow-card">
              <h2 class="font-mono text-xs font-medium tracking-[0.18em] text-muted uppercase">
                Project facts
              </h2>
              <dl class="mt-5 space-y-5 text-sm">
                <div>
                  <dt class="font-semibold">Client</dt>
                  <dd class="mt-0.5 text-muted">{{ project.client }}</dd>
                </div>
                <div>
                  <dt class="font-semibold">Year</dt>
                  <dd class="mt-0.5 text-muted">{{ project.year }}</dd>
                </div>
                <div v-if="project.platform">
                  <dt class="font-semibold">Built with</dt>
                  <dd class="mt-0.5 text-muted">{{ platformLabels[project.platform] }}</dd>
                </div>
                <div>
                  <dt class="font-semibold">Services</dt>
                  <dd class="mt-2 flex flex-wrap gap-1.5">
                    <Tag v-for="s in project.services" :key="s" :label="s" />
                  </dd>
                </div>
                <div>
                  <dt class="font-semibold">Stack & tools</dt>
                  <dd class="mt-2 flex flex-wrap gap-1.5">
                    <Tag v-for="s in project.stack" :key="s" :label="s" />
                  </dd>
                </div>
                <div>
                  <dt class="font-semibold">Deliverables</dt>
                  <dd class="mt-2">
                    <ul class="space-y-1.5 text-muted">
                      <li
                        v-for="d in project.deliverables"
                        :key="d"
                        class="flex items-center gap-2"
                      >
                        <Check class="size-4 shrink-0 text-accent" aria-hidden="true" />
                        {{ d }}
                      </li>
                    </ul>
                  </dd>
                </div>
              </dl>
            </div>
          </Reveal>

          <Reveal :delay="120">
            <div class="rounded-2xl bg-ink p-6 text-paper dark:bg-paper-deep dark:text-ink">
              <h2 class="font-display text-xl font-semibold">Like what you see?</h2>
              <p class="mt-2 text-sm leading-relaxed text-paper/70 dark:text-ink-soft">
                Tell us about your product — we’ll reply within one business day.
              </p>
              <RouterLink
                to="/contact"
                class="mt-5 inline-flex items-center gap-2 rounded-full bg-accent px-5 py-2.5 text-sm font-semibold text-white transition hover:bg-accent-deep"
              >
                Start a project
                <ArrowRight class="size-4" aria-hidden="true" />
              </RouterLink>
            </div>
          </Reveal>
        </aside>
      </div>
    </section>

    <!-- Next project -->
    <section v-if="nextProject" class="border-t border-line bg-paper-deep/50">
      <RouterLink
        :to="`/work/${nextProject.slug}`"
        class="group mx-auto block max-w-7xl px-5 py-12 sm:px-8"
        :aria-label="`Next project: ${nextProject.title}`"
      >
        <Reveal>
          <p class="font-mono text-xs font-medium tracking-[0.22em] text-accent uppercase">
            Next project
          </p>
          <div class="mt-3 flex flex-wrap items-center justify-between gap-4">
            <h2
              class="font-display text-3xl font-bold tracking-tight transition group-hover:text-accent sm:text-4xl"
            >
              {{ nextProject.title }}
              <span class="text-muted">— {{ nextProject.client }}</span>
            </h2>
            <span
              class="grid size-12 place-items-center rounded-full border border-line bg-paper transition group-hover:border-accent group-hover:bg-accent group-hover:text-white"
            >
              <ArrowRight class="size-5" aria-hidden="true" />
            </span>
          </div>
        </Reveal>
      </RouterLink>
    </section>
  </main>
</template>
