// Shared pieces for putting parts on bikes, used by the ticket page and the bike page:
// - partPicker: search the inventory and choose stock that's free to use;
// - fateRows: for each part that will be replaced, ask what happened to it.
import { CONDITION_LABELS, groupByItem, loadParts, partLabel, stockDetails, typeLabel, type BikePart, type Condition, type Fate, type Part, type Position } from './parts';
import { loadBikes } from './types';
import './ticket-card.css'; // the which-end and which-stock styles live there

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = '', text = ''): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  element.className = className;
  element.textContent = text;
  return element;
}

/** "Which end? Front / Rear" for a part of a positioned type. */
export function whichEnd(part: Part, chosen: (position: Position) => void, cancel?: () => void) {
  const box = el('div', 'which-end');
  box.append(el('span', 'small', `${partLabel(part)}: which end?`));
  for (const position of ['front', 'rear'] as const) {
    const button = el('button', '', position === 'front' ? 'Front' : 'Rear');
    button.type = 'button';
    button.addEventListener('click', () => chosen(position));
    box.append(button);
  }
  if (cancel) {
    const back = el('button', 'quiet', 'Cancel');
    back.type = 'button';
    back.addEventListener('click', cancel);
    box.append(back);
  }
  return box;
}

/** Which stock row to use, when an item has more than one in stock. The bike owner's own
 *  stock is chosen to start with, then Communal, but any row can be picked. */
function rowChooser(rows: Part[], owner: string | undefined, chosen: (part: Part) => void, back: () => void) {
  const box = el('div', 'row-chooser');
  box.append(el('span', 'small', `${partLabel(rows[0])}: which stock?`));
  const preferred = rows.find((row) => row.owner === owner) ?? rows.find((row) => row.owner === 'Communal') ?? rows[0];
  const name = `stock-${rows[0].item_id}`;
  const radios = rows.map((row) => {
    const label = el('label', 'choice');
    const radio = el('input');
    radio.type = 'radio';
    radio.name = name;
    radio.checked = row === preferred;
    label.append(radio, ` ${stockDetails(row)} (${row.quantity})`);
    box.append(label);
    return radio;
  });
  const use = el('button', '', 'Use this');
  use.type = 'button';
  use.addEventListener('click', () => chosen(rows[radios.findIndex((radio) => radio.checked)]));
  const cancel = el('button', 'quiet', 'Back');
  cancel.type = 'button';
  cancel.addEventListener('click', back);
  box.append(use, cancel);
  return box;
}

/** A search box and the items in stock, each once; tapping one calls `chosen` with a stock
 *  row (asking which, if there are several, and front or rear if its type needs it).
 *  `bikeId` is the bike it's for: its owner's stock is suggested first. `addHref` is the
 *  "Not in the inventory?" link, which can bring the new stock back (see use-stock.ts). */
export function partPicker(chosen: (part: Part, position: Position | null) => void, addHref = '/bikes/add-item/', bikeId?: number) {
  const box = el('div', 'part-picker');
  const search = el('input');
  search.type = 'search';
  search.placeholder = 'Search the inventory';
  search.setAttribute('aria-label', 'Search the inventory');
  const list = el('ul', 'part-choices');
  const status = el('p', 'muted small', 'Loading…');
  const add = el('a', 'small', 'Not in the inventory? Add an item');
  add.href = addHref;
  box.append(search, status, list, add);
  let items: Part[][] = [];
  let owner: string | undefined;

  const pickEnd = (part: Part) => {
    if (!part.type_positioned) return chosen(part, null);
    list.replaceChildren(whichEnd(part, (position) => chosen(part, position), show));
  };

  function show() {
    const words = search.value.toLowerCase().split(/\s+/).filter(Boolean);
    const text = ([part]: Part[]) => [partLabel(part), part.type_name, part.part_number].join(' ').toLowerCase();
    const shown = items.filter((rows) => words.every((word) => text(rows).includes(word)));
    list.replaceChildren(...shown.slice(0, 30).map((rows) => {
      const row = el('li');
      const button = el('button', 'quiet');
      button.type = 'button';
      const stock = rows.reduce((sum, part) => sum + part.quantity, 0);
      const details = [rows[0].type_name, rows.length === 1 ? stockDetails(rows[0]) : '', `${stock} in stock`].filter(Boolean).join(' · ');
      button.append(el('strong', '', partLabel(rows[0])), el('span', 'muted small', ` ${details}`));
      button.addEventListener('click', () => {
        if (rows.length === 1) return pickEnd(rows[0]);
        list.replaceChildren(rowChooser(rows, owner, pickEnd, show));
      });
      row.append(button);
      return row;
    }));
    status.textContent = items.length === 0 ? 'Nothing in stock.' : shown.length === 0 ? 'No parts match.' : '';
  }

  search.addEventListener('input', show);
  Promise.all([loadParts(), bikeId ? loadBikes() : Promise.resolve([])])
    .then(([all, bikes]) => {
      owner = bikes.find((bike) => bike.id === bikeId)?.owner;
      items = groupByItem(all.filter((part) => part.quantity > 0));
      show();
    })
    .catch((e) => (status.textContent = (e as Error).message));
  return box;
}

/** One question per replaced part. `fates()` is null until every one is answered. */
export function fateRows(replaced: BikePart[]) {
  const box = el('div', 'fates');
  const selects = replaced.map((old) => {
    const label = el('label', 'fate');
    label.append(el('span', 'small', `${typeLabel(old.type_name, old.position)}: ${partLabel(old)} comes off. It goes…`));
    const select = el('select');
    select.append(new Option('Choose…', ''));
    const stock = document.createElement('optgroup');
    stock.label = 'Back into the inventory as';
    const conditions: Condition[] = ['good', 'fair', 'for_parts', 'new', 'unspecified'];
    stock.append(...conditions.map((condition) => new Option(CONDITION_LABELS[condition], condition)));
    select.append(stock, new Option('Thrown away', 'discarded'));
    label.append(select);
    box.append(label);
    return { old, select };
  });
  const fates = (): Fate[] | null =>
    selects.some(({ select }) => !select.value) ? null
      : selects.map(({ old, select }) => ({ bike_part_id: old.id, to: select.value as Fate['to'] }));
  return { box, fates };
}

/** The bike's current parts that these new parts would replace: same type, same end. */
export function replacedBy(current: BikePart[], incoming: { type_id: number | null; position: Position | null }[]) {
  return current.filter((part) => part.removed_at === null && part.type_id !== null &&
    incoming.some((item) => item.type_id === part.type_id && item.position === part.position));
}
