import { reactive } from "vue";

// Comment out to disable debug panel:
// export const DEBUG = true;
export const DEBUG = false;

export const debugLog = reactive<string[]>([]);

export function log(msg: string) {
  if (!DEBUG) return;
  debugLog.push(`[${new Date().toLocaleTimeString()}] ${msg}`);
}
