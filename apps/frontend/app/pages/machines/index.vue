<script setup lang="ts">
const { t } = useI18n()
const { machines, refresh } = useMachines()
const adding = ref(false)
const failed = ref(false)

useHead({ title: () => t('nav.machines') })
onMounted(() => refresh().catch(() => failed.value = true))
</script>

<template>
  <PageShell :title="t('nav.machines')">
    <template #actions>
      <UButton size="lg" icon="i-lucide-plus" @click="() => { adding = true }">{{ t('machines.add') }}</UButton>
    </template>
    <p v-if="failed" role="alert" class="font-medium text-error">{{ t('tunnels.unreachable') }}</p>
    <ul>
      <MachineRow v-for="machine in machines" :key="machine.id" :machine="machine" @install="adding = true" />
    </ul>
    <AddMachine v-model:open="adding" />
  </PageShell>
</template>
