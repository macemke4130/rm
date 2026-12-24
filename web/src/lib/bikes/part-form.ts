// Logic for the inventory form (components/bikes/PartForm.astro). Four jobs:
// - newItem: an item and its first stock (Add item)           POST /api/items
// - editItem: an item's details, for every row (item page)     PUT  /api/items/{id}
// - addStock: more of an item (item page)                      POST /api/items/{id}/stock
// - editStock: one stock row, with Delete (item page)          PUT  /api/parts/{id}
import { api } from '../api';
import { getName } from '../auth';
import { loadPartTypes, loadParts, type Added, type Item, type Part } from './parts';

type Job = 'newItem' | 'editItem' | 'addStock' | 'editStock';
const form = document.querySelector<HTMLFormElement>('#part-form')!;
const error = document.querySelector<HTMLParagraphElement>('#part-error')!;
const field = (name: string) => form.elements.namedItem(name) as HTMLInputElement;
const show = (selector: string, visible: boolean) => (document.querySelector<HTMLElement>(selector)!.hidden = !visible);
let job: Job = 'newItem';
let id: number | null = null; // the item (editItem, addStock) or stock row (editStock)
let saved: (added: Added | null, job: Job) => void = () => {};

/** The page decides what happens after saving (`added` is null after an edit). */
export const onPartSaved = (handler: typeof saved) => (saved = handler);
export const hidePartForm = () => (form.hidden = true);

function open(next: Job, nextId: number | null, heading: string, submit: string) {
  job = next;
  id = nextId;
  const item = job === 'newItem' || job === 'editItem';
  const stock = job !== 'editItem';
  show('#item-fields', item);
  show('#stock-fields', stock);
  show('#merge-hint', job !== 'editStock');
  show('#part-delete', job === 'editItem' || job === 'editStock');
  // Hidden fields mustn't block saving with `required`.
  field('name').required = item;
  field('quantity').required = stock;
  document.querySelector('#part-heading')!.textContent = heading;
  document.querySelector('#part-submit')!.textContent = submit;
  document.querySelector('#part-delete')!.textContent = job === 'editItem' ? 'Delete item' : 'Delete this stock';
  error.textContent = '';
  form.hidden = false;
  form.scrollIntoView({ block: 'nearest' });
  (item && !field('name').value ? field('name') : stock ? field('condition') : field('type_id')).focus();
}

function fillItem(item: Partial<Item>) {
  for (const name of ['name', 'brand', 'part_number', 'upc'] as const) field(name).value = item[name] ?? '';
  field('type_id').value = item.type_id ? String(item.type_id) : '';
}

function fillStock(part: Partial<Part>) {
  field('condition').value = part.condition ?? 'unspecified';
  // New stock belongs to whoever is adding it; change it to Communal for shared parts.
  field('owner').value = part.owner ?? getName() ?? 'Communal';
  field('quantity').value = String(part.quantity ?? 1);
  field('price').value = part.price_cents != null ? (part.price_cents / 100).toFixed(2) : '';
  field('location').value = part.location ?? '';
  field('notes').value = part.notes ?? '';
}

export function newItem(item: Partial<Item>, stock: Partial<Part> = {}) {
  fillItem(item);
  fillStock(stock);
  open('newItem', null, '', 'Add to inventory');
}
export function editItem(item: Item) {
  fillItem(item);
  open('editItem', item.id, 'Edit details', 'Save details');
}
export function addStock(itemId: number, stock: Partial<Part> = {}) {
  fillStock({ condition: 'new', ...stock });
  open('addStock', itemId, 'Add stock', 'Add stock');
}
export function editStock(part: Part) {
  fillStock(part);
  open('editStock', part.id, 'Edit stock', 'Save');
}

// The type menu and the location suggestions come from the server.
async function loadChoices() {
  const [types, parts] = await Promise.all([loadPartTypes(), loadParts()]);
  const select = field('type_id') as unknown as HTMLSelectElement;
  const chosen = select.value;
  select.replaceChildren(new Option('None', ''), ...types.map((type) => new Option(type.name, String(type.id))));
  select.value = chosen;
  const locations = [...new Set(parts.map((part) => part.location).filter(Boolean))] as string[];
  document.querySelector('#part-locations')!.replaceChildren(...locations.sort().map((place) => new Option(place)));
}

const text = (name: string) => field(name).value.trim() || null;
const itemBody = () => ({
  name: field('name').value, brand: text('brand'), part_number: text('part_number'),
  upc: text('upc')?.replace(/\s/g, '') ?? null, type_id: Number(field('type_id').value) || null,
});
function stockBody() {
  const price = text('price');
  return {
    condition: field('condition').value, owner: field('owner').value, quantity: Number(field('quantity').value),
    location: text('location'), notes: text('notes'),
    price_cents: price === null ? null : Math.round(Number(price.replace('$', '')) * 100),
  };
}

form.addEventListener('submit', async (event) => {
  event.preventDefault();
  const stock = stockBody();
  if (job !== 'editItem' && Number.isNaN(stock.price_cents)) return void (error.textContent = 'Price should be a number, like 34.99');
  try {
    if (job === 'newItem') return saved(await api<Added>('/api/items', { method: 'POST', body: { item: itemBody(), stock } }), job);
    if (job === 'addStock') return saved(await api<Added>(`/api/items/${id}/stock`, { method: 'POST', body: stock }), job);
    if (job === 'editItem') await api(`/api/items/${id}`, { method: 'PUT', body: itemBody() });
    else await api(`/api/parts/${id}`, { method: 'PUT', body: stock });
    saved(null, job);
  } catch (e) {
    error.textContent = (e as Error).message;
  }
});

document.querySelector('#part-cancel')!.addEventListener('click', () => (job === 'newItem' ? location.reload() : hidePartForm()));

document.querySelector('#part-delete')!.addEventListener('click', async () => {
  const what = job === 'editItem' ? `“${field('name').value}” and all its stock` : 'this stock row';
  if (!confirm(`Delete ${what}? This can't be undone.`)) return;
  try {
    await api(job === 'editItem' ? `/api/items/${id}` : `/api/parts/${id}`, { method: 'DELETE' });
    // Deleting an item's last row deletes the item too; the item page handles that.
    if (job === 'editItem') location.replace('/bikes/inventory/');
    else saved(null, job);
  } catch (e) {
    error.textContent = (e as Error).message;
  }
});

loadChoices().catch(() => {});
