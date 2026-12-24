<script setup lang="ts">
const { localePath } = useDocusI18n()
const copy = useSiteCopy()
</script>

<template>
  <div class="not-prose">
    <UContainer class="pb-16 pt-14 md:pt-24">
      <div class="grid items-end gap-10 lg:grid-cols-[1.35fr_1fr] lg:gap-16">
        <div>
          <h1 class="max-w-[14ch] text-balance text-5xl font-extrabold leading-[1.02] tracking-[-0.035em] text-highlighted md:text-7xl">
            {{ copy.hero.title }}
          </h1>
          <p class="mt-6 max-w-[56ch] text-lg leading-relaxed text-toned">{{ copy.hero.text }}</p>
          <div class="mt-8 flex flex-wrap gap-3">
            <UButton :to="localePath('/getting-started/first-tunnel')" size="xl">{{ copy.hero.primary }}</UButton>
            <UButton :to="REPO_URL" target="_blank" size="xl" color="neutral" variant="outline" icon="i-simple-icons-github">
              {{ copy.hero.secondary }}
            </UButton>
          </div>
        </div>
        <div class="min-w-0">
          <InstallCommand />
          <p class="mt-3 text-sm text-muted">{{ copy.hero.requirement }}</p>
        </div>
      </div>
    </UContainer>

    <div class="border-y border-default bg-muted">
      <UContainer class="py-10 md:py-14">
        <TunnelPicker />
      </UContainer>
    </div>

    <UContainer class="py-16 md:py-24">
      <div class="overflow-hidden rounded-lg ring-1 ring-default">
      <UColorModeImage
        light="/screenshots/tunnels-light.webp"
        dark="/screenshots/tunnels-dark.webp"
        :alt="copy.screenshot"
        width="1600"
        height="900"
        class="-ml-[132px] h-auto w-[860px] max-w-none md:ml-0 md:w-full"
      />
      </div>
    </UContainer>

    <UContainer class="pb-20 md:pb-28">
      <h2 class="max-w-[20ch] text-balance text-3xl font-bold tracking-tight text-highlighted md:text-4xl">{{ copy.uses.title }}</h2>
      <div class="mt-10 divide-y divide-default border-y border-default">
        <div v-for="[title, text] in copy.uses.items" :key="title" class="grid gap-2 py-6 md:grid-cols-[1fr_1.6fr] md:gap-10">
          <h3 class="text-xl font-semibold text-highlighted">{{ title }}</h3>
          <p class="max-w-[60ch] text-toned">{{ text }}</p>
        </div>
      </div>
    </UContainer>

    <div class="bg-(--ink) text-zinc-300">
      <UContainer class="py-16 md:py-24">
        <h2 class="text-3xl font-bold tracking-tight text-white md:text-4xl">{{ copy.status.title }}</h2>
        <p class="mt-4 max-w-[56ch]">{{ copy.status.text }}</p>
        <div class="mt-10 grid gap-10 md:grid-cols-3">
          <div v-for="(column, index) in copy.status.columns" :key="column.name">
            <h3 class="border-b-2 pb-3 font-semibold text-white" :class="['border-(--color-signal-400)', 'border-zinc-500', 'border-dashed border-zinc-600'][index]">
              {{ column.name }}
            </h3>
            <ul class="mt-4 space-y-2.5">
              <li v-for="item in column.items" :key="item">{{ item }}</li>
            </ul>
          </div>
        </div>
        <NuxtLink :to="localePath('/project/roadmap')" class="mt-10 inline-block font-medium text-white underline underline-offset-4 hover:text-(--color-signal-300)">
          {{ copy.status.link }}
        </NuxtLink>
      </UContainer>
    </div>

    <UContainer class="grid gap-14 py-16 md:grid-cols-2 md:gap-20 md:py-24">
      <section>
        <h2 class="text-3xl font-bold tracking-tight text-highlighted">{{ copy.local.title }}</h2>
        <p class="mt-4 max-w-[56ch] text-toned">{{ copy.local.text }}</p>
        <p class="mt-4 max-w-[56ch] text-toned">{{ copy.local.note }}</p>
        <ULink :to="localePath('/operations/security')" class="mt-5 inline-block font-medium text-highlighted underline underline-offset-4">
          {{ copy.local.link }}
        </ULink>
      </section>
      <section class="min-w-0">
        <h2 class="text-3xl font-bold tracking-tight text-highlighted">{{ copy.closing.title }}</h2>
        <p class="mb-6 mt-4 text-toned">{{ copy.closing.text }}</p>
        <InstallCommand />
      </section>
    </UContainer>
  </div>
</template>
