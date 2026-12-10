import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

// Eigene Titelleiste (decorations: false). Im Browser tun die Knöpfe nichts.
export const minimizeWindow = () => (isTauri() ? getCurrentWindow().minimize() : Promise.resolve());
export const closeWindow = () => (isTauri() ? getCurrentWindow().close() : Promise.resolve());
