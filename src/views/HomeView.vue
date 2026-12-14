<script setup lang="ts">
import HeroSection from '@/components/sections/HeroSection.vue'
import ServicesSection from '@/components/sections/ServicesSection.vue'
import SelectedWorkSection from '@/components/sections/SelectedWorkSection.vue'
import ProcessSection from '@/components/sections/ProcessSection.vue'
import TeamSection from '@/components/sections/TeamSection.vue'
import TestimonialsSection from '@/components/sections/TestimonialsSection.vue'
import ContactSection from '@/components/sections/ContactSection.vue'
</script>

<template>
  <main id="main-content">
    <HeroSection />
    <ServicesSection />
    <SelectedWorkSection featured-only />
    <ProcessSection />
    <TeamSection preview />
    <TestimonialsSection />
    <ContactSection compact />
  </main>
</template>
