<script setup lang="ts">
import { ref, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { log } from "../debug";

const props = defineProps<{ inputPath: string | null }>();
const kindlePath = ref<string | null>(null);

let unlisten: (() => void) | null = null;

onMounted(async () => {
  kindlePath.value = await invoke<string | null>("check_kindle");

  unlisten = await listen<string | null>("kindle-status", (event) => {
    kindlePath.value = event.payload;
  });
});

onUnmounted(() => {
  unlisten?.();
});

async function writeToKindle() {
  log(`write_to_kindle — source: ${props.inputPath}, kindlePath: ${kindlePath.value}`);
  try {
    await invoke("write_to_kindle", {
      source: props.inputPath,
      kindlePath: kindlePath.value,
    });
    log("write_to_kindle — success");
  } catch (err) {
    log(`write_to_kindle — error: ${err}`);
  }
}
</script>

<template>
  <button
    class="kindle-btn"
    :style="{ visibility: kindlePath && props.inputPath ? 'visible' : 'hidden' }"
    @click="writeToKindle"
  >
    Write to Kindle
  </button>
</template>

<style scoped>
.kindle-btn {
  padding: 0.5rem 2rem;
  background-color: #42b883;
  color: #1a1a1a;
  border: 1px solid transparent;
  border-radius: 8px;
  font-size: 1em;
  font-weight: 500;
  font-family: inherit;
  cursor: pointer;
  transition: background-color 0.2s;
}

.kindle-btn:hover {
  background-color: #33a06f;
}

.kindle-btn:focus,
.kindle-btn:focus-visible {
  outline: 4px auto -webkit-focus-ring-color;
}
</style>
