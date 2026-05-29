<script setup lang="ts">
import { ref, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { log } from "../debug";
import LoadingButton from "./LoadingButton.vue";
import CloseButton from "./CloseButton.vue";

const props = defineProps<{ inputPath: string | null }>();
const kindlePath = ref<string | null>(null);
const writing = ref(false);
const ejecting = ref(false);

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
  log(
    `write_to_kindle — source: ${props.inputPath}, kindlePath: ${kindlePath.value}`,
  );
  writing.value = true;
  try {
    await Promise.all([
      invoke("write_to_kindle", {
        source: props.inputPath,
        kindlePath: kindlePath.value,
      }),
      new Promise((resolve) => setTimeout(resolve, 1000)),
    ]);
    log("write_to_kindle — success");
  } catch (err) {
    log(`write_to_kindle — error: ${err}`);
  } finally {
    writing.value = false;
  }
}

async function ejectKindle() {
  log(`eject_kindle — kindlePath: ${kindlePath.value}`);
  ejecting.value = true;
  try {
    await Promise.all([
      invoke("eject_kindle", { kindlePath: kindlePath.value }),
      new Promise((resolve) => setTimeout(resolve, 1000)),
    ]);
    log("eject_kindle — success");
  } catch (err) {
    log(`eject_kindle — error: ${err}`);
  } finally {
    ejecting.value = false;
  }
}
</script>

<template>
  <div
    class="kindle-controls"
    :style="{
      visibility: kindlePath && props.inputPath ? 'visible' : 'hidden',
    }"
  >
    <LoadingButton
      label="Write to Kindle"
      :isLoading="writing"
      @click="writeToKindle"
    />
    <CloseButton
      title="Eject Kindle"
      :isLoading="ejecting"
      @click="ejectKindle"
    />
  </div>
</template>

<style scoped>
.kindle-controls {
  display: flex;
  align-items: center;
  gap: 0.25rem;
}
</style>
