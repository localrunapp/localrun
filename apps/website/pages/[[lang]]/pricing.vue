<script setup lang="ts">
definePageMeta({ layout: 'default' })

const { localePath } = useDocusI18n()
const copy = useSiteCopy()
const pricing = computed(() => copy.value.pricing)

useSeoMeta({
  title: () => pricing.value.seoTitle,
  ogTitle: () => pricing.value.seoTitle,
  description: () => pricing.value.seoDescription,
  ogDescription: () => pricing.value.seoDescription,
})
</script>

<template>
  <UContainer class="py-14 md:py-24">
    <h1 class="max-w-[16ch] text-balance text-4xl font-extrabold tracking-[-0.03em] text-highlighted md:text-6xl">{{ pricing.title }}</h1>
    <p class="mt-6 max-w-[60ch] text-lg leading-relaxed text-toned">{{ pricing.text }}</p>

    <div class="mt-14 grid gap-12 lg:grid-cols-2 lg:gap-0">
      <section class="border-t-2 border-primary pt-6 lg:pr-14">
        <h2 class="text-xl font-semibold text-highlighted">{{ pricing.community.name }}</h2>
        <p class="mt-4 text-5xl font-bold tracking-tight text-highlighted">{{ pricing.community.price }}</p>
        <p class="mt-3 text-muted">{{ pricing.community.note }}</p>
        <UButton :to="localePath('/getting-started/installation')" size="xl" class="mt-7">{{ pricing.community.action }}</UButton>
        <ul class="mt-8 space-y-3">
          <li v-for="item in pricing.community.items" :key="item" class="flex gap-3 text-toned">
            <UIcon name="i-lucide-check" class="mt-1 size-4 shrink-0 text-primary" />
            {{ item }}
          </li>
        </ul>
      </section>

      <section class="border-t-2 border-dashed border-accented pt-6 lg:pl-14">
        <h2 class="flex items-center gap-3 text-xl font-semibold text-highlighted">
          {{ pricing.plus.name }}
          <UBadge color="neutral" variant="subtle">{{ pricing.plus.badge }}</UBadge>
        </h2>
        <p class="mt-4 text-5xl font-bold tracking-tight text-highlighted">
          {{ pricing.plus.price }} <span class="text-lg font-normal tracking-normal text-muted">{{ pricing.plus.period }}</span>
        </p>
        <p class="mt-3 text-muted">{{ pricing.plus.note }}</p>
        <UButton :to="WAITLIST_URL" target="_blank" size="xl" color="neutral" variant="outline" class="mt-7">{{ pricing.plus.action }}</UButton>
        <p class="mt-3 text-sm text-muted">{{ pricing.plus.hint }}</p>
        <dl class="mt-8 space-y-5">
          <div v-for="[term, text] in pricing.plus.items" :key="term">
            <dt class="font-semibold text-highlighted">{{ term }}</dt>
            <dd class="mt-1 max-w-[52ch] text-toned">{{ text }}</dd>
          </div>
        </dl>
      </section>
    </div>

    <section class="mt-20 md:mt-28">
      <h2 class="text-3xl font-bold tracking-tight text-highlighted">{{ pricing.faqTitle }}</h2>
      <dl class="mt-8 divide-y divide-default border-y border-default">
        <div v-for="[question, answer] in pricing.faq" :key="question" class="grid gap-2 py-6 md:grid-cols-[1fr_1.6fr] md:gap-10">
          <dt class="font-semibold text-highlighted">{{ question }}</dt>
          <dd class="max-w-[60ch] text-toned">{{ answer }}</dd>
        </div>
      </dl>
    </section>
  </UContainer>
</template>
