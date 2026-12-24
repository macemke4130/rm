// A ticket's Parts section. Parts are reserved from the inventory ("On repair ticket")
// and installed on the bike when the ticket is marked Done. On the ticket's own page
// (`editable`) parts can be added with "＋ Add part" and reserved ones removed.
import { api } from '../api';
import { partPicker } from './part-ui';
import { partDetails, partLabel, typeLabel, type Position } from './parts';
import type { Ticket } from './types';

type Run = (call: () => Promise<unknown>, after?: () => void) => void;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = '', text = ''): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  element.className = className;
  element.textContent = text;
  return element;
}

export function partsSection(ticket: Ticket, run: Run, editable: boolean) {
  const section = el('div', 'ticket-parts');
  section.append(el('h3', '', 'Parts'));
  if (!ticket.parts.length) section.append(el('p', 'muted small', 'No parts.'));
  const list = el('ul', 'labor');
  for (const part of ticket.parts) {
    const row = el('li');
    const line = el('span', 'part-line');
    line.append(el('span', 'task', partLabel(part)));
    const state = part.installed_at ? 'Installed' : 'Reserved, installed when done';
    const details = partDetails({ ...part, type_name: typeLabel(part.type_name, part.position) });
    row.append(line, el('span', 'note muted', `${details} · ${state}`));
    if (editable && !part.installed_at && ticket.status !== 'done') {
      const remove = el('button', 'quiet', 'Remove');
      remove.type = 'button';
      remove.addEventListener('click', () => run(() => api(`/api/ticket-parts/${part.id}`, { method: 'DELETE' })));
      line.append(remove);
    }
    list.append(row);
  }
  section.append(list);
  if (editable && ticket.status !== 'done') section.append(adder(ticket, run));
  return section;
}

/** "＋ Add part": opens the inventory picker; choosing a part reserves one on the ticket. */
function adder(ticket: Ticket, run: Run) {
  const box = el('div', 'part-adder');
  const toggle = el('button', 'secondary', '＋ Add part');
  toggle.type = 'button';
  let picker: HTMLElement | null = null;
  toggle.addEventListener('click', () => {
    if (picker) return void (picker.remove(), (picker = null), (toggle.textContent = '＋ Add part'));
    const reserve = (part: { id: number }, position: Position | null) =>
      run(() => api(`/api/bike-tickets/${ticket.id}/parts`, { method: 'POST', body: { part_id: part.id, position } }));
    picker = partPicker(reserve, `/bikes/add-item/?ticket=${ticket.id}`, ticket.bike_id);
    box.append(picker);
    toggle.textContent = 'Close';
  });
  box.append(toggle);
  return box;
}
