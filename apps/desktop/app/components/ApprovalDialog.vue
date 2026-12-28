<script setup lang="ts">
const { t } = useI18n()
const { approvals, answer } = useApprovals()
const current = computed(() => approvals.value[0])
</script>

<template>
  <UModal
    :open="Boolean(current)" :dismissible="false" :close="false"
    :title="t('approval.title', { app: current?.app })"
    :description="t('approval.text')"
  >
    <template v-if="current" #body>
      <p class="font-mono text-highlighted [overflow-wrap:anywhere]">localhost:{{ current.port }} → {{ current.host ?? t('approval.random') }}</p>
      <div class="mt-5 flex justify-end gap-2">
        <UButton color="neutral" variant="outline" :label="t('approval.deny')" @click="() => answer(current!.id, false)" />
        <UButton :label="t('details.publish')" @click="() => answer(current!.id, true)" />
      </div>
    </template>
  </UModal>
</template>
