<script setup lang="ts">
import type { ContentNavigationItem } from '@nuxt/content'

const navigation = inject<Ref<ContentNavigationItem[]>>('navigation')
const { localePath } = useDocusI18n()
const copy = useSiteCopy()
</script>

<template>
  <div>
    <UButton :to="localePath('/pricing')" color="neutral" variant="link" class="mb-4 px-0 sm:hidden">
      {{ copy.nav.pricing }}
    </UButton>
    <UContentNavigation highlight variant="link" :navigation="navigation" />
  </div>
</template>
