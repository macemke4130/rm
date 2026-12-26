// The heads up display's chores tile: the next few unfinished chores, soonest first, from
// GET /api/chores (already in that order). Overdue ones are marked in orange with 🔥.
import { api } from '../api';
import { dayKey, groupOf, WEEKDAYS, type Chore } from '../chores';
import './chores.css';

const SHOWN = 5;
const el = (tag: string, className: string, text = '') => Object.assign(document.createElement(tag), { className, textContent: text });

export const loadChores = () => api<Chore[]>('/api/chores');

/** "Overdue", "Today", "Tomorrow", then the weekday for this week, else the date. */
function when(chore: Chore): string {
  const group = groupOf(chore);
  if (group !== 'upcoming') return group === 'overdue' ? 'Overdue' : 'Today';
  const due = new Date(chore.date_due!);
  const tomorrow = new Date();
  tomorrow.setDate(tomorrow.getDate() + 1);
  if (dayKey(due) === dayKey(tomorrow)) return 'Tomorrow';
  const days = (due.getTime() - Date.now()) / 86_400_000;
  return days < 6 ? WEEKDAYS[due.getDay()] : due.toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
}

export function drawChores(box: HTMLElement, chores: Chore[]) {
  if (chores.length === 0) return box.replaceChildren(el('p', 'muted', 'Nothing to do 🎉'));
  const list = el('ul', 'hud-chores');
  for (const chore of chores.slice(0, SHOWN)) {
    const item = el('li', groupOf(chore));
    item.append(el('span', 'name', chore.chore_name), el('span', 'when nowrap', when(chore)));
    list.append(item);
  }
  box.replaceChildren(list);
  if (chores.length > SHOWN) box.append(el('p', 'muted more-chores', `+${chores.length - SHOWN} more`));
}
