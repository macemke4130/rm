// Fills in a tile's count bubble with the number of tickets in the repair queue (open
// or in progress). Used by the Bike shop tile at home and the Repair queue tile.
import { api } from '../api';
import { getToken } from '../auth';
import type { Ticket } from './types';

async function show(badgeId: string) {
  const count = (await api<Ticket[]>('/api/bike-tickets')).length;
  const badge = document.querySelector<HTMLSpanElement>(`#${badgeId}`)!;
  badge.textContent = String(count);
  badge.hidden = count === 0;
  badge.setAttribute('aria-label', `${count} in the repair queue`);
}

export function showQueueCount(badgeId: string) {
  if (getToken()) show(badgeId).catch(() => {}); // no bubble if it can't load
  // Coming back to the page with the Back button can show a saved copy: count again.
  addEventListener('pageshow', (event) => event.persisted && getToken() && show(badgeId).catch(() => {}));
}
