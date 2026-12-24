// Draws one repair ticket as a card. In lists (the repair queue, a bike's history) it's a
// summary with a "View" link; on the ticket's own
// page (pages/bikes/ticket.astro) it also has a Status menu (where a new status can be
// added, and choosing Done asks who did the work) plus Edit and Delete.
// Text is set with textContent; only the notes use innerHTML, because they're formatted
// HTML the server has already cleaned (server/src/rich_text.rs).
import { api } from '../api';
import { getName } from '../auth';
import { openExternal } from '../tauri';
import { bikeLabel, neededText, shortDate, STATUS_LABELS, type Bike, type BikeStatus, type Ticket } from './types';
import './ticket-card.css';

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = '', text = ''): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  element.className = className;
  element.textContent = text;
  return element;
}

function button(text: string, onClick: () => void, className = '') {
  const element = el('button', className, text);
  element.type = 'button';
  element.addEventListener('click', onClick);
  return element;
}

/** On the ticket's own page: show the buttons, with every status for the menu. */
export interface FullCard {
  statuses: BikeStatus[];
  deleted: () => void;
  /** The page's editable notes box, shown in place of the notes while the ticket isn't done. */
  notesEditor?: HTMLElement;
  /** The page's "Add labor" button and picker, shown under the labor list while the ticket isn't done. */
  laborAdder?: HTMLElement;
}

/** `changed` is called after any change, so the page can reload; `fail` shows an error.
 *  `view`: FullCard on the ticket's page; 'brief' in the repair queue (no notes, labor or
 *  parts, just a count of the labor); left out on a bike's history (everything but buttons). */
export function ticketCard(ticket: Ticket, bike: Bike | undefined, changed: () => void, fail: (message: string) => void, view?: FullCard | 'brief') {
  const full = typeof view === 'object' ? view : undefined;
  const card = el('article', `ticket status-${ticket.status}`);
  card.id = `ticket-${ticket.id}`; // so a link can jump to it
  // Runs an API call with the card's buttons disabled, then lets the page reload.
  const run = async (call: () => Promise<unknown>, after = changed) => {
    card.querySelectorAll('button, input').forEach((input) => ((input as HTMLButtonElement).disabled = true));
    try {
      await call();
    } catch (e) {
      fail((e as Error).message);
      return changed();
    }
    after();
  };

  const header = el('header');
  const title = el('a', 'bike', bike ? bikeLabel(bike) : 'Unknown bike');
  if (bike) title.href = `/bikes/bike/?id=${bike.id}`;
  // In lists the status is a pill; on the ticket's page the Status menu under the bike name shows it.
  const fullParts = full ? actions(ticket, run, full) : null;
  if (fullParts) {
    header.className = 'full';
    header.append(title, fullParts.status);
  } else {
    header.append(title, el('span', 'pill', ticket.status_name ?? STATUS_LABELS[ticket.status]));
  }
  card.append(header);

  const needed = neededText(ticket);
  if (needed) card.append(el('p', needed.startsWith('Overdue') ? 'needed overdue' : 'needed', needed));
  card.append(el('p', 'meta muted', `Requested by ${ticket.requested_by}, ${shortDate(ticket.created_at)}`));

  if (view === 'brief') {
    const done = ticket.labor.filter((item) => item.done_by).length;
    const count = ticket.labor.length;
    if (count) card.append(el('p', 'meta muted', `Labor: ${done} of ${count} done`));
  } else if (full?.notesEditor && ticket.status !== 'done') {
    card.append(full.notesEditor); // moved, not copied, so unsaved typing stays
  } else if (ticket.notes) {
    const notes = el('div', 'rich notes');
    notes.innerHTML = ticket.notes; // cleaned by the server
    notes.querySelectorAll('a').forEach((link) =>
      link.addEventListener('click', (event) => {
        event.preventDefault(); // in the app, a plain link would replace the page
        openExternal(link.href);
      }),
    );
    card.append(notes);
  }

  if (view !== 'brief') {
    card.append(laborList(ticket, run));
    if (full?.laborAdder && ticket.status !== 'done') card.append(full.laborAdder); // moved, not copied
    card.append(el('h3', '', 'Parts'), el('p', 'muted small', 'Parts will come from the shop inventory (not built yet).'));
  }
  if (fullParts) {
    card.append(fullParts.footer);
  } else {
    const footer = el('footer');
    const open = el('a', 'open', 'View');
    open.href = `/bikes/ticket/?id=${ticket.id}`;
    footer.append(el('span', 'muted small', ticket.status === 'done' ? doneText(ticket) : ''), open);
    card.append(footer);
  }
  return card;
}

const doneText = (ticket: Ticket) => `Done by ${ticket.done_by ?? '?'}${ticket.done_at ? `, ${shortDate(ticket.done_at)}` : ''}`;

function laborList(ticket: Ticket, run: Run) {
  const section = el('div');
  section.append(el('h3', '', 'Labor'));
  if (!ticket.labor.length) section.append(el('p', 'muted small', 'No labor listed.'));
  const list = el('ul', 'labor');
  for (const item of ticket.labor) {
    const row = el('li', item.done_by ? 'done' : '');
    const label = el('label');
    const box = el('input');
    box.type = 'checkbox';
    box.checked = Boolean(item.done_by);
    box.disabled = ticket.status === 'done';
    box.addEventListener('change', () =>
      run(() => api(`/api/bike-labor/${item.id}`, { method: 'POST', body: { done: box.checked } })),
    );
    label.append(box, el('span', 'task', item.name));
    row.append(label);
    if (item.note) row.append(el('span', 'note muted', item.note));
    if (item.done_by && item.done_at) row.append(el('span', 'note muted', `✓ ${item.done_by}, ${shortDate(item.done_at)}`));
    list.append(row);
  }
  section.append(list);
  return section;
}

type Run = (call: () => Promise<unknown>, after?: () => void) => void;

const NEW_STATUS = 'new';

function actions(ticket: Ticket, run: Run, full: FullCard) {
  const footer = el('footer');
  const setStatus = (status_id: number, done_by?: string, notify = true) =>
    run(() => api(`/api/bike-tickets/${ticket.id}/status`, { method: 'POST', body: { status_id, done_by, notify } }));

  // The Status menu. Done asks who did the work first (like finishing a chore).
  const menuLabel = el('label', 'status-menu');
  const menu = el('select');
  menu.append(...full.statuses.map((status) => new Option(status.name, String(status.id))));
  menu.append(new Option('＋ New status…', NEW_STATUS));
  const current = () => String(ticket.status_id ?? '');
  menu.value = current();
  menuLabel.append(el('span', 'muted small', 'Status'), menu);

  const doneBy = doneByPanel(() => (menu.value = current()), (by, notify) => setStatus(Number(menu.value), by, notify));
  menu.addEventListener('change', async () => {
    if (menu.value === NEW_STATUS) return addStatus(menu, current, (id) => setStatus(id));
    const chosen = full.statuses.find((status) => String(status.id) === menu.value);
    if (chosen?.stage === 'done') return void (doneBy.hidden = false);
    if (chosen) setStatus(chosen.id);
  });

  const buttons = el('span', 'buttons');
  if (ticket.status === 'done') {
    buttons.append(el('span', 'muted small', `${doneText(ticket)}. Choose another status to reopen it.`));
  } else {
    const edit = el('a', 'edit', 'Edit');
    edit.href = `/bikes/request/?id=${ticket.id}`;
    const remove = button('Delete', () => {
      if (confirm('Delete this ticket?')) run(() => api(`/api/bike-tickets/${ticket.id}`, { method: 'DELETE' }), full.deleted);
    }, 'quiet');
    buttons.append(edit, remove);
  }
  footer.append(buttons);
  // The menu and its "Done by" question go in the header, under the bike name.
  const status = el('div', 'status-block');
  status.append(menuLabel, doneBy);
  return { status, footer };
}

/** "Done by: Me / <other>", with the notification checkbox. */
function doneByPanel(cancel: () => void, finish: (by: string, notify: boolean) => void) {
  const me = getName() ?? '';
  const other = me === 'Mace' ? 'Risa' : 'Mace';
  const panel = el('span', 'buttons done-by');
  panel.hidden = true;
  const notify = el('input');
  notify.type = 'checkbox';
  notify.checked = true;
  const notifyLabel = el('label', 'notify small');
  notifyLabel.append(notify, ' Send notification of finished bike');
  panel.append(el('span', 'muted small', 'Done by'), button('Me', () => finish(me, notify.checked)), button(other, () => finish(other, notify.checked)));
  panel.append(button('Cancel', () => ((panel.hidden = true), cancel()), 'quiet'), notifyLabel);
  return panel;
}

/** "＋ New status…": asks for a name, adds it (as in progress; the Statuses page can change that), and uses it. */
async function addStatus(menu: HTMLSelectElement, current: () => string, use: (id: number) => void) {
  const name = prompt('New status, e.g. Waiting for parts')?.trim();
  menu.value = current();
  if (!name) return;
  try {
    const list = await api<BikeStatus[]>('/api/bike-statuses', { method: 'POST', body: { name, stage: 'in_progress' } });
    const added = list.find((status) => status.name.toLowerCase() === name.toLowerCase());
    if (added) use(added.id);
  } catch (e) {
    alert((e as Error).message);
  }
}
