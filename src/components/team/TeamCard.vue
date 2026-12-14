<script setup lang="ts">
import { Dribbble, Github, Globe, Linkedin, MapPin, Twitter } from 'lucide-vue-next'
import { assetUrl, initialsOf, trackLabels, type TeamMember } from '@/data/portfolio'

defineProps<{ member: TeamMember }>()

function avatarStyle(hue: number) {
  return {
    background: `linear-gradient(135deg, hsl(${hue} 82% 58%), hsl(${(hue + 45) % 360} 78% 44%))`,
  }
}
</script>

<template>
  <article
    class="group flex h-full flex-col overflow-hidden rounded-2xl border border-line bg-paper shadow-card transition duration-300 hover:-translate-y-1 hover:shadow-pop"
  >
    <div class="flex items-start justify-between p-6 pb-0">
      <div class="relative">
        <img
          v-if="member.photo"
          :src="assetUrl(member.photo)"
          :alt="`Portrait of ${member.name}`"
          loading="lazy"
          class="size-20 rounded-2xl object-cover"
        />
        <div
          v-else
          class="grid size-20 place-items-center rounded-2xl font-display text-2xl font-bold text-white shadow-inner"
          :style="avatarStyle(member.hue)"
          role="img"
          :aria-label="`Initials avatar for ${member.name}`"
        >
          {{ member.initials ?? initialsOf(member.name) }}
        </div>
        <span
          class="absolute -right-2 -bottom-2 rounded-full border border-line bg-paper px-2 py-0.5 text-[10px] font-bold tracking-wide uppercase"
          :class="member.track === 'design' ? 'text-accent' : 'text-sky-600 dark:text-sky-400'"
        >
          {{ member.track === 'design' ? 'UX/UI' : 'Front-End' }}
        </span>
      </div>

      <div class="flex gap-1.5">
        <a
          v-if="member.socials.linkedin"
          :href="member.socials.linkedin"
          target="_blank"
          rel="noreferrer noopener"
          :aria-label="`${member.name} on LinkedIn`"
          class="grid size-8 place-items-center rounded-full border border-line text-muted transition hover:border-accent hover:text-accent"
        >
          <Linkedin class="size-4" aria-hidden="true" />
        </a>
        <a
          v-if="member.socials.github"
          :href="member.socials.github"
          target="_blank"
          rel="noreferrer noopener"
          :aria-label="`${member.name} on GitHub`"
          class="grid size-8 place-items-center rounded-full border border-line text-muted transition hover:border-accent hover:text-accent"
        >
          <Github class="size-4" aria-hidden="true" />
        </a>
        <a
          v-if="member.socials.dribbble"
          :href="member.socials.dribbble"
          target="_blank"
          rel="noreferrer noopener"
          :aria-label="`${member.name} on Dribbble`"
          class="grid size-8 place-items-center rounded-full border border-line text-muted transition hover:border-accent hover:text-accent"
        >
          <Dribbble class="size-4" aria-hidden="true" />
        </a>
        <a
          v-if="member.socials.website"
          :href="member.socials.website"
          target="_blank"
          rel="noreferrer noopener"
          :aria-label="`${member.name}'s website`"
          class="grid size-8 place-items-center rounded-full border border-line text-muted transition hover:border-accent hover:text-accent"
        >
          <Globe class="size-4" aria-hidden="true" />
        </a>
        <a
          v-if="member.socials.x"
          :href="member.socials.x"
          target="_blank"
          rel="noreferrer noopener"
          :aria-label="`${member.name} on X`"
          class="grid size-8 place-items-center rounded-full border border-line text-muted transition hover:border-accent hover:text-accent"
        >
          <Twitter class="size-4" aria-hidden="true" />
        </a>
      </div>
    </div>

    <div class="flex flex-1 flex-col p-6">
      <h3 class="font-display text-xl font-semibold tracking-tight">{{ member.name }}</h3>
      <p class="mt-0.5 text-sm font-semibold text-accent">{{ member.role }}</p>
      <p class="mt-1 inline-flex items-center gap-1 text-xs text-muted">
        <MapPin class="size-3.5" aria-hidden="true" />
        {{ member.location }} · {{ trackLabels[member.track] }}
      </p>
      <p class="mt-3 flex-1 text-sm leading-relaxed text-ink-soft">{{ member.bio }}</p>
      <ul class="mt-4 flex flex-wrap gap-1.5" :aria-label="`${member.name}'s skills`">
        <li
          v-for="skill in member.skills"
          :key="skill"
          class="rounded-full bg-paper-deep px-2.5 py-1 text-xs font-medium text-ink-soft"
        >
          {{ skill }}
        </li>
      </ul>
    </div>
  </article>
</template>
