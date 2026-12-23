<script setup lang="ts">
const model = defineModel<string>({ default: '' })
const { t } = useI18n()
const visible = ref(false)
defineOptions({ inheritAttrs: false })
</script>

<template>
  <UInput v-model="model" v-bind="$attrs" :type="visible ? 'text' : 'password'" :ui="{ trailing: 'pe-1' }">
    <template #trailing>
      <UButton
        color="neutral" variant="link" size="sm"
        :icon="visible ? 'i-lucide-eye-off' : 'i-lucide-eye'"
        :aria-label="visible ? t('password.hide') : t('password.show')"
        :aria-pressed="visible"
        @click="() => { visible = !visible }"
      />
    </template>
  </UInput>
</template>
