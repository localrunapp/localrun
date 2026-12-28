<script setup lang="ts">
const { t, locale, locales, setLocale } = useI18n()
const route = useRoute()
const colorMode = useColorMode()
const { signOut } = useSession()

const links = computed(() => [
  { to: '/', label: t('nav.tunnels') },
  { to: '/machines', label: t('nav.machines') },
  { to: '/logs', label: t('nav.logs') },
  { to: '/settings', label: t('nav.settings') },
])

const split = computed(() => route.path === '/')
const actionClass = computed(() => split.value ? 'lg:text-on-internet lg:hover:bg-on-internet/10 lg:focus-visible:ring-on-internet' : '')
const otherLocale = computed(() => locales.value.find(({ code }) => code !== locale.value)!)
const isDark = computed(() => colorMode.value === 'dark')

function isCurrent(path: string) {
  return path === '/' ? route.path === '/' : route.path.startsWith(path)
}
</script>

<template>
  <div class="min-h-dvh bg-machine" :class="{ split }">
    <header class="flex flex-wrap items-center gap-x-5 px-4 py-3 xl:gap-x-8 sm:px-6 lg:h-16 lg:py-0">
      <NuxtLink to="/" :aria-label="t('nav.home')" class="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-primary">
        <BrandMark />
      </NuxtLink>

      <nav :aria-label="t('nav.label')" class="order-last -mx-1 flex w-full gap-5 overflow-x-auto px-1 pt-3 lg:order-none lg:w-auto lg:gap-3 lg:pt-0 xl:gap-5">
        <NuxtLink
          v-for="link in links"
          :key="link.to"
          :to="link.to"
          :aria-current="isCurrent(link.to) ? 'page' : undefined"
          class="border-b-4 py-1 font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
          :class="isCurrent(link.to) ? 'border-primary text-highlighted' : 'border-transparent text-toned hover:text-highlighted'"
        >
          {{ link.label }}
        </NuxtLink>
      </nav>

      <div class="ml-auto flex items-center gap-1">
        <UButton
          color="neutral" variant="ghost" class="uppercase" :class="actionClass"
          :aria-label="otherLocale.name" :lang="otherLocale.code" @click="setLocale(otherLocale.code)"
        >
          {{ otherLocale.code }}
        </UButton>
        <UButton
          color="neutral" variant="ghost" :class="actionClass"
          :icon="isDark ? 'i-lucide-sun' : 'i-lucide-moon'"
          :aria-label="isDark ? t('nav.light') : t('nav.dark')"
          @click="() => { colorMode.preference = isDark ? 'light' : 'dark' }"
        />
        <UButton
          color="neutral" variant="ghost" icon="i-lucide-log-out" :class="actionClass"
          :aria-label="t('nav.signOut')" @click="signOut"
        />
      </div>
    </header>

    <main>
      <slot />
    </main>
  </div>
</template>
