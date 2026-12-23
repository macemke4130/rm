// Draws one repair ticket as a card, with its buttons. Used by the repair queue and by a
// bike's history page. Text is set with textContent; only the notes use innerHTML, because
// they're formatted HTML the server has already cleaned (server/src/bikes/notes.rs).
import { api } from '../api';
import { getName } from '../auth';
import { openExternal } from '../tauri';
import { bikeLabel, neededText, shortDate, STATUS_LABELS, type Bike, type Ticket } from './types';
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

/** `changed` is called after any change, so the page can reload; `fail` shows an error. */
export function ticketCard(ticket: Ticket, bike: Bike | undefined, changed: () => void, fail: (message: string) => void) {
  const card = el('article', `ticket status-${ticket.status}`);
  card.id = `ticket-${ticket.id}`; // so a link can jump to it
  // Runs an API call with the card's buttons disabled, then lets the page reload.
  const run = async (call: () => Promise<unknown>) => {
    card.querySelectorAll('button, input').forEach((input) => ((input as HTMLButtonElement).disabled = true));
    try {
      await call();
    } catch (e) {
      fail((e as Error).message);
    }
    changed();
  };

  const header = el('header');
  const title = el('a', 'bike', bike ? bikeLabel(bike) : 'Unknown bike');
  if (bike) title.href = `/bikes/bike/?id=${bike.id}`;
  header.append(title, el('span', 'pill', STATUS_LABELS[ticket.status]));
  card.append(header);

  const needed = neededText(ticket);
  if (needed) card.append(el('p', needed.startsWith('Overdue') ? 'needed overdue' : 'needed', needed));
  card.append(el('p', 'meta muted', `Requested by ${ticket.requested_by}, ${shortDate(ticket.created_at)}`));

  if (ticket.notes) {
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

  card.append(laborList(ticket, run), el('h3', '', 'Parts'), el('p', 'muted small', 'Parts will come from the shop inventory (not built yet).'));
  card.append(actions(ticket, run));
  return card;
}

function laborList(ticket: Ticket, run: (call: () => Promise<unknown>) => void) {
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

function actions(ticket: Ticket, run: (call: () => Promise<unknown>) => void) {
  const footer = el('footer');
  const setStatus = (status: string, done_by?: string, notify = true) =>
    run(() => api(`/api/bike-tickets/${ticket.id}/status`, { method: 'POST', body: { status, done_by, notify } }));

  if (ticket.status === 'done') {
    const when = ticket.done_at ? `, ${shortDate(ticket.done_at)}` : '';
    footer.append(el('span', 'muted small', `Done by ${ticket.done_by ?? '?'}${when}`), button('Reopen', () => setStatus('open'), 'quiet'));
    return footer;
  }

  // "Done" asks who did the work, like finishing a chore.
  const me = getName() ?? '';
  const other = me === 'Mace' ? 'Risa' : 'Mace';
  const main = el('span', 'buttons');
  const doneBy = el('span', 'buttons');
  doneBy.hidden = true;
  const notify = el('input');
  notify.type = 'checkbox';
  notify.checked = true;
  const notifyLabel = el('label', 'notify small');
  notifyLabel.append(notify, ' Send notification of finished bike');
  const finish = (by: string) => setStatus('done', by, notify.checked);
  doneBy.append(el('span', 'muted small', 'Done by'), button('Me', () => finish(me)), button(other, () => finish(other)));
  doneBy.append(button('Cancel', () => ((doneBy.hidden = true), (main.hidden = false)), 'quiet'), notifyLabel);

  if (ticket.status === 'open') main.append(button('Start', () => setStatus('in_progress'), 'secondary'));
  main.append(button('Done', () => ((main.hidden = true), (doneBy.hidden = false))));
  const edit = el('a', 'edit', 'Edit');
  edit.href = `/bikes/request/?id=${ticket.id}`;
  main.append(edit);
  main.append(
    button('Delete', () => {
      if (confirm('Delete this ticket?')) run(() => api(`/api/bike-tickets/${ticket.id}`, { method: 'DELETE' }));
    }, 'quiet'),
  );
  footer.append(main, doneBy);
  return footer;
}
