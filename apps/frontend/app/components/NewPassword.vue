<script setup lang="ts">
const password = defineModel<string>('password', { default: '' })
const confirmation = defineModel<string>('confirmation', { default: '' })
const { t } = useI18n()
</script>

<template>
  <UFormField :label="t('access.newPassword')" :help="t('access.passwordRule')">
    <PasswordInput v-model="password" size="xl" autocomplete="new-password" class="w-full" />
  </UFormField>
  <UFormField :label="t('access.confirmation')">
    <PasswordInput v-model="confirmation" size="xl" autocomplete="new-password" class="w-full" />
  </UFormField>
</template>
