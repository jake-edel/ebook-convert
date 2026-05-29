<script setup lang="ts">
defineProps<{ isLoading?: boolean; title?: string }>();
const emit = defineEmits<{ click: [] }>();
</script>

<template>
  <button
    class="close-btn"
    :title="title"
    :disabled="isLoading"
    @click="emit('click')"
  >
    <span v-if="isLoading" class="spinner" />
    <span v-else>✕</span>
  </button>
</template>

<style scoped>
.close-btn {
  width: 2.4rem;
  height: 2.4rem;
  padding: 0;
  background: transparent;
  color: var(--close-color, rgba(255, 255, 255, 0.4));
  border: none;
  border-radius: 6px;
  font-size: 1.3rem;
  line-height: 1;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition:
    color 0.15s,
    transform 0.15s;
}

.close-btn:hover:not(:disabled) {
  color: var(--close-color-active, rgba(255, 255, 255, 0.87));
  transform: scale(1.25);
}

.close-btn:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}

.spinner {
  display: inline-block;
  width: 1em;
  height: 1em;
  border: 2px solid
    color-mix(
      in srgb,
      var(--close-color-active, rgba(255, 255, 255, 0.87)) 30%,
      transparent
    );
  border-top-color: var(--close-color-active, rgba(255, 255, 255, 0.87));
  border-radius: 50%;
  animation: spin 0.7s linear infinite;
  will-change: transform;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
