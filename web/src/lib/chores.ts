// Chore types and helpers shared by the chores page and the reminders.
// Mirrors Chore in server/src/chores/mod.rs.
export interface Chore {
  id: number;
  chore_name: string;
  notes: string | null;
  points: number;
  kind: 'once' | 'weekly' | 'hours';
  weekday?: number; // weekly: 0 = Sunday
  every_hours?: number; // hours: e.g. 48 = every 2 days
  date_due: string | null;
  added_by: string;
  last_done_by: string | null; // who finished the previous occurrence, and when
  last_done_at: string | null;
}

export type ChoreGroup = 'overdue' | 'today' | 'upcoming';

export const WEEKDAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];

// "2027-01-09" for a date at home. These strings sort and compare like dates.
export const dayKey = (date: Date | string) => new Date(date).toLocaleDateString('en-CA');

export function groupOf(chore: Chore, today = dayKey(new Date())): ChoreGroup {
  if (!chore.date_due) return 'today';
  const due = dayKey(chore.date_due);
  return due < today ? 'overdue' : due === today ? 'today' : 'upcoming';
}

export function describeRepeat(chore: Chore): string {
  if (chore.kind === 'weekly') return `Every ${WEEKDAYS[chore.weekday ?? 0]}`;
  if (chore.kind === 'once') return 'One-time';
  const hours = chore.every_hours ?? 0;
  if (hours % 168 === 0) return hours === 168 ? 'Every week' : `Every ${hours / 168} weeks`;
  if (hours % 24 === 0) return hours === 24 ? 'Every day' : `Every ${hours / 24} days`;
  return `Every ${hours} hours`;
}

const dateFormat = new Intl.DateTimeFormat(undefined, { weekday: 'short', month: 'short', day: 'numeric' });

export function dueText(chore: Chore, group: ChoreGroup): string {
  if (!chore.date_due || group === 'today') return 'Due today';
  const date = dateFormat.format(new Date(chore.date_due));
  return group === 'overdue' ? `Was due ${date}` : `Due ${date}`;
}

/** A frequent chore (always on the menu; mirrors FrequentChore in server/src/frequent/mod.rs). */
export interface FrequentChore {
  id: number;
  name: string;
  points: number;
  notes: string | null;
  uses: number; // all-time taps; the menu is most used first
  last_done_at: string | null;
  last_done_by: string | null;
  mace_week: number; // taps in the last 7 days
  risa_week: number;
  my_last_at: string | null; // my last tap: each person can do each one once an hour
}

/** When I can do this frequent chore again, or null if now. */
export function againAt(chore: FrequentChore): Date | null {
  if (!chore.my_last_at) return null;
  const at = new Date(new Date(chore.my_last_at).getTime() + 3_600_000);
  return at.getTime() > Date.now() ? at : null;
}

/** Makes a chore card open for editing when tapped anywhere but its buttons (or with
 *  Enter/Space when focused, for keyboards). */
export function editOnTap(card: HTMLElement, edit: () => void) {
  card.tabIndex = 0;
  card.setAttribute('aria-label', `Edit ${card.querySelector('.name')?.textContent ?? 'chore'}`);
  card.addEventListener('click', (event) => {
    if (!(event.target as Element).closest('button, .done-by')) edit(); // not while asking who did it
  });
  card.addEventListener('keydown', (event) => {
    if (event.target === card && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      edit();
    }
  });
}

// Tells the list, the points and the reminders to refresh after any change.
export const choresChanged = () => document.dispatchEvent(new Event('chores-changed'));
