<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { CheckCircle2, Mail, MapPin, Phone, Send } from 'lucide-vue-next'
import { site } from '@/data/portfolio'
import Reveal from '@/components/ui/Reveal.vue'
import SectionHeading from '@/components/ui/SectionHeading.vue'

withDefaults(
  defineProps<{
    /** Compact embeds the form in a card; full is used on the contact page. */
    compact?: boolean
  }>(),
  { compact: false },
)

const form = reactive({ name: '', email: '', budget: '', message: '' })
const touched = ref(false)
const submitted = ref(false)

const emailValid = computed(() => /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(form.email))
const canSubmit = computed(
  () => form.name.trim().length > 1 && emailValid.value && form.message.trim().length > 9,
)

function submit() {
  touched.value = true
  if (!canSubmit.value) return
  submitted.value = true
}

function reset() {
  form.name = ''
  form.email = ''
  form.budget = ''
  form.message = ''
  touched.value = false
  submitted.value = false
}

const budgets = ['Under €10k', '€10k – €25k', '€25k – €50k', '€50k+', 'Not sure yet']
</script>

<template>
  <section :id="compact ? 'contact' : undefined" class="scroll-mt-24">
    <div class="mx-auto max-w-7xl px-5 py-20 sm:px-8 lg:py-28">
      <div class="grid gap-12 lg:grid-cols-[0.9fr_1.1fr]">
        <div>
          <SectionHeading
            eyebrow="06 — Say hello"
            title="Tell us about your project."
            lead="A short note is enough — we reply within one business day with honest next steps, timings and ballpark costs. No obligations, no sales theatre."
          />

          <Reveal :delay="120">
            <ul class="mt-8 space-y-4 text-sm">
              <li>
                <a
                  :href="`mailto:${site.email}`"
                  class="group inline-flex items-center gap-3 font-medium hover:text-accent"
                >
                  <span
                    class="grid size-10 place-items-center rounded-full border border-line bg-paper group-hover:border-accent"
                  >
                    <Mail class="size-4.5" aria-hidden="true" />
                  </span>
                  {{ site.email }}
                </a>
              </li>
              <li>
                <a
                  :href="`tel:${site.phone.replace(/\s/g, '')}`"
                  class="group inline-flex items-center gap-3 font-medium hover:text-accent"
                >
                  <span
                    class="grid size-10 place-items-center rounded-full border border-line bg-paper group-hover:border-accent"
                  >
                    <Phone class="size-4.5" aria-hidden="true" />
                  </span>
                  {{ site.phone }}
                </a>
              </li>
              <li class="inline-flex items-center gap-3 text-ink-soft">
                <span
                  class="grid size-10 place-items-center rounded-full border border-line bg-paper"
                >
                  <MapPin class="size-4.5" aria-hidden="true" />
                </span>
                {{ site.location }}
              </li>
            </ul>
          </Reveal>
        </div>

        <Reveal :delay="160">
          <div class="rounded-2xl border border-line bg-paper p-6 shadow-card sm:p-8">
            <div v-if="submitted" class="py-10 text-center" role="status">
              <CheckCircle2 class="mx-auto size-14 text-emerald-500" aria-hidden="true" />
              <h3 class="mt-4 font-display text-2xl font-semibold">
                Thanks, {{ form.name.split(' ')[0] }}!
              </h3>
              <p class="mx-auto mt-2 max-w-md text-sm leading-relaxed text-muted">
                Your message is noted. We’ll reply to
                <strong class="text-ink">{{ form.email }}</strong>
                within one business day. Prefer email right away?
                <a class="font-semibold text-accent hover:underline" :href="`mailto:${site.email}`"
                  >Write to {{ site.email }}</a
                >
              </p>
              <button
                type="button"
                class="mt-6 rounded-full border border-line px-5 py-2.5 text-sm font-semibold transition hover:border-ink"
                @click="reset"
              >
                Send another message
              </button>
            </div>

            <form v-else novalidate @submit.prevent="submit" aria-label="Project enquiry form">
              <div class="grid gap-4 sm:grid-cols-2">
                <div>
                  <label for="contact-name" class="mb-1.5 block text-sm font-semibold"
                    >Your name *</label
                  >
                  <input
                    id="contact-name"
                    v-model="form.name"
                    type="text"
                    autocomplete="name"
                    placeholder="Jane Cooper"
                    class="w-full rounded-xl border border-line bg-paper-deep/50 px-4 py-3 text-sm outline-none placeholder:text-muted focus:border-accent"
                    :aria-invalid="touched && form.name.trim().length <= 1"
                  />
                  <p
                    v-if="touched && form.name.trim().length <= 1"
                    class="mt-1.5 text-xs text-red-600 dark:text-red-400"
                  >
                    Please tell us your name.
                  </p>
                </div>
                <div>
                  <label for="contact-email" class="mb-1.5 block text-sm font-semibold"
                    >Work email *</label
                  >
                  <input
                    id="contact-email"
                    v-model="form.email"
                    type="email"
                    autocomplete="email"
                    placeholder="jane@company.com"
                    class="w-full rounded-xl border border-line bg-paper-deep/50 px-4 py-3 text-sm outline-none placeholder:text-muted focus:border-accent"
                    :aria-invalid="touched && !emailValid"
                  />
                  <p
                    v-if="touched && !emailValid"
                    class="mt-1.5 text-xs text-red-600 dark:text-red-400"
                  >
                    Please enter a valid email address.
                  </p>
                </div>
              </div>

              <div class="mt-5">
                <span class="mb-2 block text-sm font-semibold" id="budget-label"
                  >Project budget (optional)</span
                >
                <div class="flex flex-wrap gap-2" role="radiogroup" aria-labelledby="budget-label">
                  <button
                    v-for="budget in budgets"
                    :key="budget"
                    type="button"
                    role="radio"
                    :aria-checked="form.budget === budget"
                    class="rounded-full border px-3.5 py-2 text-sm font-medium transition"
                    :class="
                      form.budget === budget
                        ? 'border-ink aurora-gradient text-white dark:border-paper dark:bg-paper dark:text-ink'
                        : 'border-line bg-paper hover:border-ink'
                    "
                    @click="form.budget = form.budget === budget ? '' : budget"
                  >
                    {{ budget }}
                  </button>
                </div>
              </div>

              <div class="mt-5">
                <label for="contact-message" class="mb-1.5 block text-sm font-semibold"
                  >About the project *</label
                >
                <textarea
                  id="contact-message"
                  v-model="form.message"
                  rows="5"
                  placeholder="What are you building, who is it for, and when do you hope to launch?"
                  class="w-full resize-y rounded-xl border border-line bg-paper-deep/50 px-4 py-3 text-sm leading-relaxed outline-none placeholder:text-muted focus:border-accent"
                  :aria-invalid="touched && form.message.trim().length <= 9"
                  aria-describedby="contact-message-hint"
                />
                <p id="contact-message-hint" class="mt-1.5 text-xs text-muted">
                  <span
                    v-if="touched && form.message.trim().length <= 9"
                    class="text-red-600 dark:text-red-400"
                  >
                    A sentence or two helps us help you ({{ form.message.trim().length }}/10
                    characters min).
                  </span>
                  <span v-else
                    >Minimum 10 characters. Attach links in your reply email if helpful.</span
                  >
                </p>
              </div>

              <button
                type="submit"
                class="mt-6 inline-flex w-full items-center justify-center gap-2 rounded-full aurora-gradient px-6 py-3.5 text-sm font-semibold text-white transition hover:brightness-110 sm:w-auto"
              >
                Send enquiry
                <Send class="size-4" aria-hidden="true" />
              </button>
              <p class="mt-3 text-xs text-muted">
                Demo form — nothing is sent anywhere. Connect it to your inbox or CRM in minutes
                (see README).
              </p>
            </form>
          </div>
        </Reveal>
      </div>
    </div>
  </section>
</template>
