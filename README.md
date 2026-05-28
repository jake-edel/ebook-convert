# tauri-app

A minimal Tauri + Vue 3 + TypeScript scaffold for building small Linux native applets.

## Prerequisites

### System dependencies (Ubuntu/Debian)
```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

### Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Node (v18+)
Install via [nvm](https://github.com/nvm-sh/nvm) or your package manager of choice.

### Tauri CLI
```bash
cargo install tauri-cli
```

## Install

```bash
npm install
```

## Development

```bash
npm run tauri dev
```

Starts the Vite dev server and launches the app with hot reload.

## Build

```bash
npm run tauri build
```

Produces a release binary and installer packages in `src-tauri/target/release/bundle/`.

## Project structure

```
src/               Vue frontend
src-tauri/
  src/lib.rs       Tauri commands (Rust backend)
  tauri.conf.json  App configuration
  capabilities/    Permission definitions
index.html         HTML entry point
```
