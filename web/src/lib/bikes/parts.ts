// Parts inventory types, matching the Rust structs in server/src/parts/, and small helpers.
// An Item is the product (name, brand, model, type, UPC); a Part is one of its stock rows
// (condition, owner, quantity, price each, location), sent with its item's details.
import { api } from '../api';

export type Condition = 'new' | 'good' | 'fair' | 'for_parts' | 'unspecified';
export const CONDITION_LABELS: Record<Condition, string> = {
  new: 'New', good: 'Good', fair: 'Fair', for_parts: 'For parts', unspecified: 'Unspecified',
};
export const OWNERS = ['Mace', 'Risa', 'Communal'] as const;

/** Front or rear, for parts of a "positioned" type (tires, tubes, brakes, pads, rotors). */
export type Position = 'front' | 'rear';
export const POSITION_LABELS: Record<Position, string> = { front: 'Front', rear: 'Rear' };

/** "Tire (Rear)", or just "Chain". */
export const typeLabel = (type: string | null, position: string | null) =>
  type && position ? `${type} (${POSITION_LABELS[position as Position] ?? position})` : type;

export interface Part {
  id: number;
  item_id: number;
  name: string;
  brand: string | null;
  part_number: string | null;
  type_id: number | null;
  type_name: string | null;
  type_positioned: boolean | null; // its type needs front or rear when installed
  upc: string | null;
  condition: Condition;
  owner: string;
  quantity: number; // in stock (free to use)
  reserved: number; // on unfinished repair tickets
  reserved_ticket_id: number | null;
  location: string | null;
  price_cents: number | null;
  notes: string | null;
  on_bikes: { bike_id: number; bike: string; count: number }[]; // installed copies, by bike
}

export interface Item {
  id: number;
  name: string;
  brand: string | null;
  part_number: string | null;
  type_id: number | null;
  type_name: string | null;
  type_positioned: boolean | null;
  upc: string | null;
}

/** One of an item's copies on a bike now. */
export interface Installed {
  bike_part_id: number;
  bike_id: number;
  bike: string;
  position: Position | null;
  condition: Condition;
  owner: string;
  installed_by: string;
  installed_at: string;
  ticket_id: number | null;
}

/** GET /api/items/{id}: the item page. */
export interface ItemPage {
  item: Item;
  stock: Part[];
  installed: Installed[];
  average_price_cents: number | null; // per piece, over everything bought with a price
  bought_with_price: number;
}

/** POST /api/items and /api/items/{id}/stock: where the new stock went. */
export interface Added {
  item_id: number;
  part_id: number;
}

/** Stock rows grouped into their items, in the order given (the server sorts A to Z). */
export function groupByItem(parts: Part[]): Part[][] {
  const items = new Map<number, Part[]>();
  for (const part of parts) items.set(part.item_id, [...(items.get(part.item_id) ?? []), part]);
  return [...items.values()];
}

export const itemHref = (itemId: number, extra = '') => `/bikes/inventory/item/?id=${itemId}${extra}`;

export interface PartType {
  id: number;
  name: string;
  positioned: boolean;
  used: number;
}

/** A part reserved on (or installed from) a ticket. */
export interface TicketPart {
  id: number;
  ticket_id: number;
  part_id: number;
  name: string;
  brand: string | null;
  type_id: number | null;
  type_name: string | null;
  condition: Condition;
  owner: string;
  position: Position | null;
  installed_at: string | null;
}

/** A part on a bike, now (removed_at null) or in the past. */
export interface BikePart {
  id: number;
  part_id: number;
  name: string;
  brand: string | null;
  type_id: number | null;
  type_name: string | null;
  condition: Condition;
  owner: string;
  position: Position | null;
  ticket_id: number | null;
  installed_by: string;
  installed_at: string;
  installed_distance_m: number;
  removed_at: string | null;
  removed_distance_m: number | null;
  removed_to: 'inventory' | 'discarded' | null;
}

/** What happened to a part that came off: thrown away, or back in stock in a condition. */
export interface Fate {
  bike_part_id: number;
  to: 'discarded' | Condition;
}

export const loadParts = () => api<Part[]>('/api/parts');
export const loadPartTypes = () => api<PartType[]>('/api/part-types');

/** "Shimano Ultegra chain" (the brand is left out if the name already has it). */
export function partLabel(part: { name: string; brand: string | null }) {
  const { name, brand } = part;
  return brand && !name.toLowerCase().includes(brand.toLowerCase()) ? `${brand} ${name}` : name;
}

/** "Chain · New · Communal" */
export function partDetails(part: { type_name: string | null; condition: Condition; owner: string }) {
  return [part.type_name, CONDITION_LABELS[part.condition], part.owner].filter(Boolean).join(' · ');
}

/** "New · Mace · $34.99 · 📍 Bin 3": what tells one stock row from another. */
export function stockDetails(part: Pick<Part, 'condition' | 'owner' | 'price_cents' | 'location'>) {
  const price = part.price_cents != null && dollars(part.price_cents);
  return [CONDITION_LABELS[part.condition], part.owner, price, part.location && `📍 ${part.location}`].filter(Boolean).join(' · ');
}

export const dollars = (cents: number) => '$' + (cents / 100).toFixed(2);
