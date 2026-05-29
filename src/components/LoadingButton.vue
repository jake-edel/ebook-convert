<script setup lang="ts">
defineProps<{ label: string; isLoading: boolean }>();
const emit = defineEmits<{ click: [] }>();
</script>

<template>
  <button @click="emit('click')" :disabled="isLoading">
    <span v-if="isLoading" class="spinner" />
    <span v-else>{{ label }}</span>
  </button>
</template>

<style scoped>
button {
  min-width: 6rem;
  padding: 0.5rem 2rem;
  background-color: #42b883;
  color: #1a1a1a;
  border: 1px solid transparent;
  border-radius: 8px;
  font-size: 1em;
  font-weight: 500;
  font-family: inherit;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: background-color 0.2s;
}

button:hover:not(:disabled) {
  background-color: #33a06f;
}

button:disabled {
  cursor: not-allowed;
  opacity: 0.8;
}

button:focus,
button:focus-visible {
  outline: 4px auto -webkit-focus-ring-color;
}

.spinner {
  display: inline-block;
  width: 1em;
  height: 1em;
  border: 2px solid rgba(26, 26, 26, 0.3);
  border-top-color: #1a1a1a;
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
