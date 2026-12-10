# Vertex

A lightweight game launcher for Windows (Tauri + Rust + Svelte). Brings games from Steam, Epic and anywhere else together in one place.

## Development
```
npm install
npm run tauri dev
```

## Build
```
npm run tauri build
```
Output: `src-tauri/target/release/vertex.exe` and installers in `src-tauri/target/release/bundle/`.

## Changes
See [CHANGELOG.md](CHANGELOG.md).

## Roadmap
1. Scaffold + UI (dummy data) ✅
2. Game detection in Rust (Steam, Epic) ✅
3. Launching, covers, last played ✅
4. Manual entries ✅, installer ✅, controller support ✅, GOG, auto-update
