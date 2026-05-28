# CLAUDE.md

## Purpose

This is a **blank scaffold** for building small native desktop applets on Linux, using Tauri (Rust backend) + Vue 3 (frontend) + TypeScript. It has no application logic yet — `src/App.vue` renders a bare "Hello World" and `src-tauri/src/lib.rs` has no commands registered. The intent is to use this as a starting point and build real functionality on top of it.

## File structure

```
index.html                      HTML entry point (Vite root)
src/
  main.ts                       Mounts the Vue app
  App.vue                       Root component — start here for UI
src-tauri/
  src/
    lib.rs                      All Tauri commands (Rust backend logic)
    main.rs                     Rust entry point (calls lib::run)
  tauri.conf.json               App metadata, window config, bundle settings
  capabilities/default.json     Permission grants for Tauri plugins
  Cargo.toml                    Rust dependencies
vite.config.ts                  Vite + Tauri plugin config
```

See README.md for full setup and prerequisite installation instructions.

## Dev server

```bash
npm run tauri dev
```

Frontend hot-reloads via Vite. Rust changes trigger a recompile (~10-30s).

## Build

```bash
npm run tauri build
```

## Architecture

- **Frontend**: Vue 3 SFCs with `<script setup>` and TypeScript. Entry: `src/App.vue`.
- **Backend**: Rust via Tauri. Commands defined in `src-tauri/src/lib.rs` with `#[tauri::command]`.
- **Bridge**: Call Rust from Vue using `invoke` from `@tauri-apps/api/core`.
- **Permissions**: Any new plugin permissions must be added to `src-tauri/capabilities/default.json`.

## Adding a Rust command

1. Define it in `src-tauri/src/lib.rs`:
```rust
#[tauri::command]
fn my_command() -> String { ... }
```
2. Register it in the `invoke_handler`:
```rust
.invoke_handler(tauri::generate_handler![my_command])
```
3. Call it from Vue:
```ts
import { invoke } from "@tauri-apps/api/core";
const result = await invoke("my_command");
```
