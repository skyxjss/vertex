# Vertex

Lightweight game launcher für Windows (Tauri + Rust + Svelte). Bündelt Spiele aus Steam, Epic u. a. in einem Menü.

## Entwicklung
```
npm install
npm run tauri dev
```

## Build
```
npm run tauri build
```
Ergebnis: `src-tauri/target/release/vertex.exe` und Installer unter `src-tauri/target/release/bundle/`.

## Änderungen
Siehe [CHANGELOG.md](CHANGELOG.md).

## Roadmap
1. Grundgerüst + UI (Dummy-Daten) ✅
2. Spiele-Erkennung in Rust (Steam, Epic) ✅
3. Starten, Cover, Last Played ✅
4. Manuelle Einträge ✅, Installer ✅, GOG, Auto-Update
