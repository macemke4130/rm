// Adding a part from a ticket or a bike page ("Not in the inventory? Add an item") passes
// ?ticket=12 or ?install=3 through Add item and the item page. Once stock is chosen or added,
// useStock() reserves it on that ticket or goes back to the bike to install it.
import { api } from '../api';
import { whichEnd } from './part-ui';
import type { Part, Position } from './parts';

const params = new URLSearchParams(location.search);
export const ticketId = params.get('ticket');
export const installOn = params.get('install');
/** "&ticket=12", to keep the flow going on the next page. */
export const flowSuffix = ticketId ? `&ticket=${ticketId}` : installOn ? `&install=${installOn}` : '';
/** "the repair ticket" / "the bike", for the page's hint, or null outside a flow. */
export const flowTarget = ticketId ? 'the repair ticket' : installOn ? 'the bike' : null;

/** Puts this stock to use. A positioned part on a ticket first asks which end, in `box`. */
export async function useStock(part: Part, box: HTMLElement, position: Position | null = null): Promise<void> {
  if (installOn) return location.replace(`/bikes/bike/?id=${installOn}&install=${part.id}`); // the bike page asks the end
  if (!ticketId) return;
  if (part.type_positioned && !position) return void box.replaceChildren(whichEnd(part, (end) => useStock(part, box, end)));
  await api(`/api/bike-tickets/${ticketId}/parts`, { method: 'POST', body: { part_id: part.id, position } });
  location.replace(`/bikes/ticket/?id=${ticketId}`);
}
