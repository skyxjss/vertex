// Which game the info window shows; any card can open it.
import type { Game } from './games';

export const details = $state<{ game?: Game }>({});
export const openDetails = (g: Game) => (details.game = g);
export const closeDetails = () => (details.game = undefined);

/** Set by the page: reload the installed games after one was added, edited or removed. */
export const library = { reload: () => {} };

/** Add/edit window for own games: `edit` set = edit that game, else add a new one. */
export const editor = $state<{ open: boolean; edit?: Game }>({ open: false });
export const openEditor = (edit?: Game) => {
  editor.edit = edit;
  editor.open = true;
};
export const closeEditor = () => {
  editor.open = false;
  editor.edit = undefined;
};
