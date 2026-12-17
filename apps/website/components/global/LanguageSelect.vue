<script setup lang="ts">
const { locale, locales } = useI18n()
const switchLocalePath = useSwitchLocalePath()

const availableLocales = computed(() => {
    return locales.value as Array<{ code: string; name: string }>
})

const currentLocale = computed(() => {
    return availableLocales.value.find((i) => i.code === locale.value)
})
</script>

<template>
    <div class="relative group">
        <button
            class="flex items-center gap-x-2 px-3 py-2 text-sm font-medium text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-white transition-colors rounded-md hover:bg-gray-100 dark:hover:bg-gray-800">
            <span>{{ currentLocale?.code.toUpperCase() }}</span>
            <svg class="w-4 h-4 transition-transform group-hover:rotate-180" fill="none" stroke="currentColor"
                viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
            </svg>
        </button>

        <div
            class="absolute right-0 mt-2 bg-white dark:bg-gray-800 rounded-md shadow-lg opacity-0 invisible group-hover:opacity-100 group-hover:visible transition-all duration-200 z-10 border border-gray-200 dark:border-gray-700">
            <div class="py-1">
                <NuxtLink v-for="loc in availableLocales" :key="loc.code" :to="switchLocalePath(loc.code)"
                    :class="[
                        'block px-4 py-2 text-sm transition-colors',
                        locale === loc.code
                            ? 'bg-primary-50 dark:bg-primary-900/20 text-primary-600 dark:text-primary-400 font-medium'
                            : 'text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700'
                    ]">
                    {{ loc.name }}
                </NuxtLink>
            </div>
        </div>
    </div>
</template>
