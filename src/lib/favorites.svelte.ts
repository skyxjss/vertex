// Favoriten bleiben lokal (localStorage), bis es echte Konten gibt.
const KEY = 'vertex-favorites';

function load(): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(v) ? v.filter((x) => typeof x === 'string') : [];
  } catch {
    return [];
  }
}

const ids = $state<string[]>(load());

export const favorites = {
  has: (id: string) => ids.includes(id),
  toggle(id: string) {
    const i = ids.indexOf(id);
    if (i >= 0) ids.splice(i, 1);
    else ids.push(id);
    localStorage.setItem(KEY, JSON.stringify(ids));
  }
};
