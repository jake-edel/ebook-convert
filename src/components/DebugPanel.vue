<script setup lang="ts">
import { debugLog } from "../debug";
</script>

<template>
  <div class="debug-panel">
    <p class="debug-label">debug</p>
    <div class="debug-output">
      <p v-for="(msg, i) in debugLog" :key="i">{{ msg }}</p>
      <p v-if="debugLog.length === 0" class="debug-empty">no output yet</p>
    </div>
  </div>
</template>

<style scoped>
.debug-panel {
  width: 100%;
  max-width: 480px;
  background: #1a1a1a;
  border: 1px solid #3d3d3d;
  border-radius: 8px;
  padding: 0.75rem;
  font-family: monospace;
  font-size: 0.75rem;
}

.debug-label {
  color: rgba(255, 255, 255, 0.3);
  margin-bottom: 0.4rem;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  font-size: 0.65rem;
}

.debug-output {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
  max-height: 160px;
  overflow-y: auto;
}

.debug-output p {
  color: rgba(255, 255, 255, 0.7);
  word-break: break-all;
}

.debug-empty {
  color: rgba(255, 255, 255, 0.2);
}
</style>
