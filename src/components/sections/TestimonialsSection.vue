<script setup lang="ts">
import { Quote } from 'lucide-vue-next'
import { site, testimonials } from '@/data/portfolio'
import Reveal from '@/components/ui/Reveal.vue'
import SectionHeading from '@/components/ui/SectionHeading.vue'
</script>

<template>
  <section class="border-y border-line bg-paper-deep/50">
    <div class="mx-auto max-w-7xl px-5 py-20 sm:px-8 lg:py-28">
      <SectionHeading
        eyebrow="05 — Client voices"
        title="Kind words from shipped products."
        align="center"
      />

      <div class="mt-12 grid gap-5 md:grid-cols-3">
        <Reveal
          v-for="(testimonial, index) in testimonials"
          :key="testimonial.name"
          :delay="index * 100"
        >
          <figure
            class="flex h-full flex-col rounded-2xl border border-line bg-paper p-7 shadow-card"
          >
            <Quote class="size-7 text-accent" aria-hidden="true" />
            <blockquote class="mt-4 flex-1 leading-relaxed text-ink-soft">
              “{{ testimonial.quote }}”
            </blockquote>
            <figcaption class="mt-6 border-t border-line pt-5">
              <p class="font-display font-semibold">{{ testimonial.name }}</p>
              <p class="text-sm text-muted">{{ testimonial.role }} · {{ testimonial.company }}</p>
            </figcaption>
          </figure>
        </Reveal>
      </div>

      <Reveal :delay="150">
        <p class="mt-12 text-center font-mono text-xs tracking-[0.18em] text-muted uppercase">
          Trusted by teams at
        </p>
        <ul
          class="mt-4 flex flex-wrap items-center justify-center gap-x-8 gap-y-3"
          aria-label="Clients"
        >
          <li
            v-for="client in site.clients"
            :key="client"
            class="font-display text-lg font-semibold tracking-tight text-ink/45 transition hover:text-ink"
          >
            {{ client }}
          </li>
        </ul>
      </Reveal>
    </div>
  </section>
</template>
