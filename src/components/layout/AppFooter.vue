<script setup lang="ts">
import { ArrowUpRight, Dribbble, Github, Linkedin, Twitter } from 'lucide-vue-next'
import { assetUrl, site } from '@/data/portfolio'

const year = new Date().getFullYear()

const socialItems = [
  { label: 'LinkedIn', href: site.socials.linkedin, Icon: Linkedin },
  { label: 'GitHub', href: site.socials.github, Icon: Github },
  { label: 'Dribbble', href: site.socials.dribbble, Icon: Dribbble },
  { label: 'X (Twitter)', href: site.socials.x, Icon: Twitter },
].filter((item) => Boolean(item.href))
</script>

<template>
  <footer class="border-t border-line bg-paper-deep/60 backdrop-blur-sm">
    <div class="mx-auto max-w-7xl px-5 py-14 sm:px-8">
      <div class="flex flex-col gap-10 md:flex-row md:items-start md:justify-between">
        <div class="max-w-sm">
          <RouterLink
            to="/"
            class="flex items-center gap-2.5"
            :aria-label="`${site.name} ${site.suffix} — home`"
          >
            <img
              :src="assetUrl('/images/brand/al-khalil-logo.jpg')"
              alt=""
              class="size-10 rounded-lg object-cover shadow-sm ring-1 ring-line"
              aria-hidden="true"
            />
            <span class="font-display text-lg font-semibold tracking-tight">
              {{ site.name }}<span class="text-muted"> {{ site.suffix }}</span>
            </span>
          </RouterLink>
          <p class="mt-4 text-sm leading-relaxed text-muted">
            {{ site.tagline }}. {{ site.location }}.
          </p>
          <p
            class="mt-3 inline-flex items-center gap-2 rounded-full border border-line bg-paper px-3 py-1.5 text-xs font-medium text-ink-soft"
          >
            <span class="relative flex size-2">
              <span
                class="absolute inline-flex h-full w-full animate-ping rounded-full bg-emerald-500 opacity-60"
              />
              <span class="relative inline-flex size-2 rounded-full bg-emerald-500" />
            </span>
            {{ site.availability }}
          </p>
        </div>

        <nav class="grid grid-cols-2 gap-10 sm:grid-cols-3" aria-label="Footer">
          <div>
            <h3 class="font-mono text-xs font-medium tracking-[0.18em] text-muted uppercase">
              Explore
            </h3>
            <ul class="mt-4 space-y-2.5 text-sm">
              <li><RouterLink class="hover:text-accent" to="/work">Selected work</RouterLink></li>
              <li><RouterLink class="hover:text-accent" to="/team">Meet the team</RouterLink></li>
              <li><RouterLink class="hover:text-accent" to="/#services">Services</RouterLink></li>
              <li><RouterLink class="hover:text-accent" to="/#process">Our process</RouterLink></li>
            </ul>
          </div>
          <div>
            <h3 class="font-mono text-xs font-medium tracking-[0.18em] text-muted uppercase">
              Contact
            </h3>
            <ul class="mt-4 space-y-2.5 text-sm">
              <li>
                <a class="hover:text-accent" :href="`mailto:${site.email}`">{{ site.email }}</a>
              </li>
              <li>
                <a class="hover:text-accent" :href="`tel:${site.phone.replace(/\s/g, '')}`">{{
                  site.phone
                }}</a>
              </li>
              <li>
                <RouterLink class="hover:text-accent" to="/contact"
                  >Book a discovery call</RouterLink
                >
              </li>
            </ul>
          </div>
          <div>
            <h3 class="font-mono text-xs font-medium tracking-[0.18em] text-muted uppercase">
              Follow
            </h3>
            <ul class="mt-4 space-y-2.5 text-sm">
              <li v-for="item in socialItems" :key="item.label">
                <a
                  :href="item.href"
                  target="_blank"
                  rel="noreferrer noopener"
                  class="inline-flex items-center gap-1.5 hover:text-accent"
                >
                  <component :is="item.Icon" class="size-4" aria-hidden="true" />
                  {{ item.label }}
                  <ArrowUpRight class="size-3.5 text-muted" aria-hidden="true" />
                </a>
              </li>
            </ul>
          </div>
        </nav>
      </div>

      <div
        class="mt-12 flex flex-col gap-3 border-t border-line pt-6 text-xs text-muted sm:flex-row sm:items-center sm:justify-between"
      >
        <p>© {{ year }} {{ site.name }} {{ site.suffix }}. All rights reserved.</p>
        <p>Designed & built by our own team — Vue 3 · TypeScript · Tailwind CSS</p>
      </div>
    </div>
  </footer>
</template>
