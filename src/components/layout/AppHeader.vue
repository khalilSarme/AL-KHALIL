<script setup lang="ts">
import { ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { Menu, Moon, Sun, X } from 'lucide-vue-next'
import { assetUrl, site } from '@/data/portfolio'
import { usePreferencesStore } from '@/stores/preferences'

const store = usePreferencesStore()
const route = useRoute()
const menuOpen = ref(false)

watch(
  () => route.fullPath,
  () => {
    menuOpen.value = false
  },
)

const links = [
  { label: 'Work', to: '/work' },
  { label: 'Team', to: '/team' },
  { label: 'Services', to: '/#services' },
  { label: 'Process', to: '/#process' },
]

function isActive(to: string): boolean {
  if (to.includes('#')) return false
  return route.path === to
}
</script>

<template>
  <header class="site-header-glass sticky top-0 z-50 border-b backdrop-blur-xl">
    <div class="mx-auto flex h-[68px] max-w-7xl items-center justify-between gap-4 px-5 sm:px-8">
      <RouterLink
        to="/"
        class="group flex items-center gap-2.5"
        :aria-label="`${site.name} ${site.suffix} — home`"
      >
        <img
          :src="assetUrl('/images/brand/al-khalil-logo.jpg')"
          alt=""
          class="size-10 rounded-lg object-cover shadow-sm ring-1 ring-line transition-transform group-hover:scale-[1.03]"
          aria-hidden="true"
        />
        <span class="font-display text-lg font-semibold tracking-tight">
          {{ site.name }}<span class="text-muted"> {{ site.suffix }}</span>
        </span>
      </RouterLink>

      <nav class="hidden items-center gap-1 md:flex" aria-label="Primary">
        <RouterLink
          v-for="link in links"
          :key="link.label"
          :to="link.to"
          class="rounded-full px-3.5 py-2 text-sm font-medium transition-colors"
          :class="
            isActive(link.to)
              ? 'bg-ink text-paper dark:bg-paper dark:text-ink'
              : 'text-ink-soft hover:bg-paper-deep hover:text-ink'
          "
        >
          {{ link.label }}
        </RouterLink>
      </nav>

      <div class="flex items-center gap-2">
        <button
          type="button"
          class="grid size-10 place-items-center rounded-full border border-line bg-paper text-ink-soft transition-colors hover:border-accent hover:text-accent"
          :aria-label="store.isDark ? 'Switch to light theme' : 'Switch to dark theme'"
          :title="store.isDark ? 'Light mode' : 'Dark mode'"
          @click="store.toggleTheme()"
        >
          <Sun v-if="store.isDark" class="size-[18px]" aria-hidden="true" />
          <Moon v-else class="size-[18px]" aria-hidden="true" />
        </button>

        <RouterLink
          to="/contact"
          class="hidden rounded-full aurora-gradient px-5 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:brightness-110 sm:inline-flex"
        >
          Start a project
        </RouterLink>

        <button
          type="button"
          class="grid size-10 place-items-center rounded-full border border-line bg-paper md:hidden"
          :aria-expanded="menuOpen"
          aria-label="Toggle menu"
          @click="menuOpen = !menuOpen"
        >
          <X v-if="menuOpen" class="size-5" aria-hidden="true" />
          <Menu v-else class="size-5" aria-hidden="true" />
        </button>
      </div>
    </div>

    <Transition name="menu">
      <nav
        v-if="menuOpen"
        class="border-t border-line/70 bg-paper px-5 py-3 md:hidden"
        aria-label="Mobile"
      >
        <RouterLink
          v-for="link in links"
          :key="link.label"
          :to="link.to"
          class="block rounded-lg px-3 py-2.5 text-base font-medium hover:bg-paper-deep"
          @click="menuOpen = false"
        >
          {{ link.label }}
        </RouterLink>
        <RouterLink
          to="/contact"
          class="mt-2 block rounded-full aurora-gradient px-5 py-3 text-center text-sm font-semibold text-white"
          @click="menuOpen = false"
        >
          Start a project
        </RouterLink>
      </nav>
    </Transition>
  </header>
</template>

<style scoped>
.menu-enter-active,
.menu-leave-active {
  transition:
    opacity 0.2s ease,
    transform 0.2s ease;
}
.menu-enter-from,
.menu-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}
</style>
