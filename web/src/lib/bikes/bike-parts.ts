// The bike page's Parts section (components/BikeParts.astro). Installing straight from the
// inventory asks what happened to any part it replaces; Remove asks the same for one part.
// /bikes/bike/?id=3&install=7 opens with part 7 chosen (coming back from Add item).
import { api } from '../api';
import { fateRows, partPicker, replacedBy, whichEnd } from './part-ui';
import { CONDITION_LABELS, partDetails, partLabel, typeLabel, type BikePart, type Condition, type Part, type Position } from './parts';
import { loadBikes, miles, shortDate } from './types';

const params = new URLSearchParams(location.search);
const bikeId = Number(params.get('id'));
const $ = <T extends HTMLElement>(selector: string) => document.querySelector<T>(selector)!;
const status = $<HTMLParagraphElement>('#parts-status');
const installBox = $<HTMLDivElement>('#part-install');
let current: BikePart[] = [];
let distance = 0;

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, className = '', text = '') =>
  Object.assign(document.createElement(tag), { className, textContent: text });

/** "Installed Dec 24 by Mace · 85 mi on it" */
function life(part: BikePart) {
  const used = (part.removed_distance_m ?? distance) - part.installed_distance_m;
  const until = part.removed_at ? ` – ${shortDate(part.removed_at)}` : '';
  const where = part.removed_to === 'discarded' ? ' · thrown away' : part.removed_to ? ' · back in the inventory' : '';
  return `${shortDate(part.installed_at)}${until} · by ${part.installed_by}${used > 0 ? ` · ${miles(used)} on it` : ''}${where}`;
}

function row(part: BikePart) {
  const item = el('li');
  const top = el('div', 'top');
  const text = el('span');
  text.append(el('span', 'kind', typeLabel(part.type_name, part.position) ?? 'Part'), el('div', '', partLabel(part)));
  top.append(text);
  item.append(top, el('span', 'muted small', `${partDetails({ ...part, type_name: null })} · ${life(part)}`));
  if (!part.removed_at) top.append(removeButton(part, item));
  return item;
}

/** Remove: asks where it goes (back into the inventory in a condition, or thrown away). */
function removeButton(part: BikePart, item: HTMLElement) {
  const button = el('button', 'quiet', 'Remove');
  button.type = 'button';
  button.addEventListener('click', () => {
    const box = el('div', 'remove-box');
    const select = el('select');
    const conditions: Condition[] = ['good', 'fair', 'for_parts', 'new', 'unspecified'];
    select.append(...conditions.map((c) => new Option(`Back in stock: ${CONDITION_LABELS[c]}`, c)), new Option('Thrown away', 'discarded'));
    const confirm = el('button', '', 'Remove');
    confirm.type = 'button';
    confirm.addEventListener('click', () => change(() => api(`/api/bike-parts/${part.id}/remove`, { method: 'POST', body: { to: select.value } })));
    box.append(select, confirm);
    item.append(box);
    button.remove();
  });
  return button;
}

/** A part chosen from the inventory (and its end, if it needs one): ask about anything it
 *  replaces, then install. */
function confirmInstall(part: Part, position: Position | null) {
  if (part.type_positioned && !position) {
    return void installBox.replaceChildren(whichEnd(part, (end) => confirmInstall(part, end), () => installBox.replaceChildren()));
  }
  const fates = fateRows(replacedBy(current, [{ type_id: part.type_id, position }]));
  const install = el('button', '', `Install ${partLabel(part)}`);
  install.type = 'button';
  install.addEventListener('click', () => {
    const replaced = fates.fates();
    if (!replaced) return void (status.textContent = 'Choose what happens to the part that comes off.');
    change(() => api(`/api/bikes/${bikeId}/parts`, { method: 'POST', body: { part_id: part.id, position, replaced } }));
  });
  const cancel = el('button', 'quiet', 'Cancel');
  cancel.type = 'button';
  cancel.addEventListener('click', () => installBox.replaceChildren());
  const where = position ? ` · ${position === 'front' ? 'Front' : 'Rear'}` : '';
  installBox.replaceChildren(el('strong', '', partLabel(part)), el('span', 'muted small', partDetails(part) + where), fates.box, install, cancel);
}

$('#add-bike-part').addEventListener('click', () => {
  if (installBox.childElementCount) return void installBox.replaceChildren();
  installBox.replaceChildren(partPicker(confirmInstall, `/bikes/add-item/?install=${bikeId}`, bikeId));
});

async function change(call: () => Promise<unknown>) {
  try {
    await call();
    installBox.replaceChildren();
    status.textContent = '';
  } catch (e) {
    status.textContent = (e as Error).message;
  }
  load();
}

async function load() {
  const [parts, bikes] = await Promise.all([api<BikePart[]>(`/api/bikes/${bikeId}/parts`), loadBikes()]);
  distance = bikes.find((bike) => bike.id === bikeId)?.distance_m ?? 0;
  current = parts.filter((part) => !part.removed_at);
  const past = parts.filter((part) => part.removed_at);
  $('#current-parts').replaceChildren(...current.map(row));
  $('#past-list').replaceChildren(...past.map(row));
  $<HTMLElement>('#past-parts').hidden = past.length === 0;
  if (!current.length && !status.textContent) status.textContent = 'No parts recorded yet.';
  else if (current.length && status.textContent === 'No parts recorded yet.') status.textContent = '';
}

load()
  .then(async () => {
    if (!params.get('install')) return;
    confirmInstall(await api<Part>(`/api/parts/${params.get('install')}`), null);
    history.replaceState(null, '', `?id=${bikeId}`); // a refresh shouldn't ask again
  })
  .catch((e) => (status.textContent = (e as Error).message));
