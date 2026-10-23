<script setup>
defineProps({
  title: { type: String, default: '' },
});

const emit = defineEmits(['close']);
</script>

<template>
  <Teleport to="body">
    <div class="modal-backdrop" @click.self="emit('close')">
      <div class="modal">
        <h3 class="modal-title">{{ title }}</h3>
        <slot />
        <div class="modal-actions">
          <slot name="actions" />
        </div>
      </div>
    </div>
  </Teleport>
</template>
