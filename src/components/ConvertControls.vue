<script setup lang="ts">
import { ref } from "vue";
import LoadingButton from "./LoadingButton.vue";

defineProps<{ inputPath: string | null; converting: boolean }>();
const emit = defineEmits<{ convert: [format: string] }>();

const outputFormat = ref("azw3");
const OUTPUT_FORMATS = [
  "azw3",
  "mobi",
  "epub",
  "pdf",
  "docx",
  "txt",
  "fb2",
  "html",
  "rtf",
];
</script>

<template>
  <div
    class="controls"
    :style="{ visibility: inputPath ? 'visible' : 'hidden' }"
  >
    <select v-model="outputFormat" :disabled="converting">
      <option v-for="fmt in OUTPUT_FORMATS" :key="fmt" :value="fmt">
        {{ fmt }}
      </option>
    </select>
    <LoadingButton
      label="Convert"
      :isLoading="converting"
      @click="emit('convert', outputFormat)"
    />
  </div>
</template>

<style scoped>
.controls {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

select {
  padding: 0.5rem 0.75rem;
  padding-right: 2rem;
  background-color: #2f2f2f;
  color: rgba(255, 255, 255, 0.87);
  border: 1px solid #3d3d3d;
  border-radius: 8px;
  font-size: 1em;
  font-family: inherit;
  cursor: pointer;
  appearance: none;
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 12 12'%3E%3Cpath fill='rgba(255,255,255,0.4)' d='M6 8L1 3h10z'/%3E%3C/svg%3E");
  background-repeat: no-repeat;
  background-position: right 0.6rem center;
  transition: border-color 0.2s;
}

select:hover:not(:disabled),
select:focus:not(:disabled) {
  border-color: #42b883;
  outline: none;
}

select:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>
