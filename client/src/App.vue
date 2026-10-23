<script setup>
import { RouterView } from 'vue-router';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
</script>

<template>
  <RouterView v-slot="{ Component }">
    <Transition name="fade" mode="out-in">
      <component :is="Component" />
    </Transition>
  </RouterView>
  <ConfirmDialog />
</template>
