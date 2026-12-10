import { invoke, isTauri } from '@tauri-apps/api/core';

export interface Gpu {
  name: string;
  vramBytes?: number;
}

export interface Disk {
  name: string;
  mount: string;
  kind: string; // "SSD", "HDD" or ""
  totalBytes: number;
  freeBytes: number;
}

export interface SystemInfo {
  os: string;
  hostname: string;
  uptimeSecs: number;
  cpu: string;
  cores: number;
  threads: number;
  memoryBytes: number;
  gpus: Gpu[];
  disks: Disk[];
}

export interface Usage {
  cpuPercent: number;
  memoryUsedBytes: number;
  memoryTotalBytes: number;
}

const GB = 1024 ** 3;

// Beispielwerte für den Browser (npm run dev ohne Tauri).
const dummyInfo: SystemInfo = {
  os: 'Windows 11 Pro',
  hostname: 'DESKTOP',
  uptimeSecs: 5 * 3600 + 23 * 60,
  cpu: 'Example 8-Core Processor',
  cores: 8,
  threads: 16,
  memoryBytes: 32 * GB,
  gpus: [{ name: 'Example Graphics Card', vramBytes: 12 * GB }],
  disks: [
    { name: 'System', mount: 'C:\\', kind: 'SSD', totalBytes: 1000 * GB, freeBytes: 320 * GB },
    { name: 'Games', mount: 'D:\\', kind: 'SSD', totalBytes: 2000 * GB, freeBytes: 1100 * GB }
  ]
};

export const loadSystemInfo = (): Promise<SystemInfo> =>
  isTauri() ? invoke<SystemInfo>('system_info') : Promise.resolve(dummyInfo);

export const loadUsage = (): Promise<Usage> =>
  isTauri()
    ? invoke<Usage>('system_usage')
    : Promise.resolve({
        cpuPercent: 12 + Math.random() * 20,
        memoryUsedBytes: (11 + Math.random()) * GB,
        memoryTotalBytes: dummyInfo.memoryBytes
      });

export const formatUptime = (s: number) => {
  const d = Math.floor(s / 86400);
  const h = Math.floor((s % 86400) / 3600);
  const m = Math.floor((s % 3600) / 60);
  return d ? `${d} d ${h} h` : h ? `${h} h ${m} min` : `${m} min`;
};
