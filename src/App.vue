<script setup lang="ts">
import { ref, nextTick } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import DropZone from "./components/DropZone.vue";
import ConvertControls from "./components/ConvertControls.vue";
import KindleControls from "./components/KindleControls.vue";
import DebugPanel from "./components/DebugPanel.vue";
import { DEBUG } from "./debug";

const inputPath = ref<string | null>(null);
const outputPath = ref<string | null>(null);
const converting = ref(false);

async function runConvert(format: string) {
  if (!inputPath.value) return;

  const fileName = inputPath.value.split("/").pop() ?? "output";
  const baseName = fileName.includes(".")
    ? fileName.slice(0, fileName.lastIndexOf("."))
    : fileName;

  const chosenPath = await save({
    defaultPath: `${baseName}.${format}`,
    filters: [{ name: "Ebook", extensions: [format] }],
  });

  if (!chosenPath) return;

  converting.value = true;
  await nextTick();
  try {
    await invoke<string>("convert_ebook", {
      input: inputPath.value,
      output: chosenPath,
    });
    outputPath.value = chosenPath;
  } finally {
    converting.value = false;
  }
}
</script>

<template>
  <main>
    <DropZone v-model="inputPath" />
    <ConvertControls
      :inputPath="inputPath"
      :converting="converting"
      @convert="runConvert"
    />
    <KindleControls :inputPath="inputPath" />
    <DebugPanel v-if="DEBUG" />
  </main>
</template>

<style>
*,
*::before,
*::after {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

body {
  font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
  font-size: 16px;
  font-weight: 400;
  line-height: 1.5;
  color: rgba(255, 255, 255, 0.87);
  background-color: #242424;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  display: flex;
  justify-content: center;
  align-items: center;
  height: 100vh;
}

main {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1.5rem;
  width: 100%;
  padding: 2rem;
}
</style>
