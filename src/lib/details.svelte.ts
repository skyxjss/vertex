// Which game the info window shows; any card can open it.
import type { Game } from './games';

export const details = $state<{ game?: Game }>({});
export const openDetails = (g: Game) => (details.game = g);
export const closeDetails = () => (details.game = undefined);
