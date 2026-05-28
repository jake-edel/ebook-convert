<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from "vue";
import { getCurrentWebview } from "@tauri-apps/api/webview";

const props = defineProps<{ modelValue: string | null }>();
const emit = defineEmits<{
  "update:modelValue": [value: string | null];
}>();

const isDragging = ref(false);
const fileName = computed(() => props.modelValue?.split("/").pop() ?? null);

let unlistenDrop: (() => void) | null = null;

onMounted(async () => {
  unlistenDrop = await getCurrentWebview().onDragDropEvent((event) => {
    if (event.payload.type === "enter") {
      isDragging.value = true;
    } else if (event.payload.type === "leave") {
      isDragging.value = false;
    } else if (event.payload.type === "drop") {
      isDragging.value = false;
      const paths = event.payload.paths;
      if (paths.length > 0) emit("update:modelValue", paths[0]);
    }
  });
});

onUnmounted(() => {
  unlistenDrop?.();
});
</script>

<template>
  <div class="drop-zone" :class="{ dragging: isDragging, ready: !!modelValue }">
    <p v-if="!modelValue">Drop an ebook file here</p>
    <p v-else class="file-name">{{ fileName }}</p>
    <button v-if="modelValue" class="clear-btn" @click="emit('update:modelValue', null)">✕</button>
  </div>
</template>

<style scoped>
.drop-zone {
  position: relative;
  width: 100%;
  max-width: 480px;
  height: 180px;
  border: 2px dashed #3d3d3d;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  text-align: center;
  padding: 1rem;
  transition: border-color 0.2s, background 0.2s;
  color: rgba(255, 255, 255, 0.4);
}

.drop-zone.dragging {
  border-color: #42b883;
  background: rgba(66, 184, 131, 0.06);
  color: rgba(255, 255, 255, 0.87);
}

.drop-zone.ready {
  border-color: #42b883;
  color: rgba(255, 255, 255, 0.87);
}

.file-name {
  font-size: 0.85rem;
  word-break: break-all;
}

.clear-btn {
  position: absolute;
  top: 0.4rem;
  right: 0.4rem;
  width: 2.4rem;
  height: 2.4rem;
  padding: 0;
  background: transparent;
  color: rgba(255, 255, 255, 0.4);
  border: none;
  border-radius: 6px;
  font-size: 1.3rem;
  line-height: 1;
  cursor: pointer;
  transition: color 0.15s, transform 0.15s;
}

.clear-btn:hover {
  background-color: transparent;
  color: rgba(255, 255, 255, 0.87);
  transform: scale(1.25);
}
</style>
