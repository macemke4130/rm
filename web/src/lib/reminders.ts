// Chore reminders, scheduled on the phone so they arrive even offline or with the app
// closed. Each time this runs it clears the old ones and schedules the next 7 mornings:
// one "due today" and one "overdue" notification per morning, at 7am.
import { cancel } from '@tauri-apps/plugin-notification';
import { api } from './api';
import { getToken } from './auth';
import { dayKey, type Chore } from './chores';
import { notificationsAllowed, notifyAt } from './notifications';
import { inTauri } from './tauri';
import { scheduleBikeReminders } from './bikes/reminders';

const REMINDER_HOUR = 7;
const DAYS_AHEAD = 7;
// Fixed ids, so each run replaces the previous run's notifications instead of adding more.
const DUE_ID = 2000;
const OVERDUE_ID = 3000;
const LAST_RUN_KEY = 'remindersScheduledAt';

const names = (chores: Chore[]) => chores.map((chore) => chore.chore_name).join(', ');

export async function scheduleChoreReminders(chores?: Chore[]) {
  if (!inTauri() || !getToken() || !(await notificationsAllowed())) return;
  const list = chores ?? (await api<Chore[]>('/api/chores'));
  const offsets = [...Array(DAYS_AHEAD + 1).keys()]; // 0 = today
  await cancel(offsets.flatMap((day) => [DUE_ID + day, OVERDUE_ID + day]));

  for (const day of offsets) {
    const morning = new Date();
    morning.setDate(morning.getDate() + day);
    morning.setHours(REMINDER_HOUR, 0, 0, 0);
    if (morning.getTime() <= Date.now()) continue; // today's 7am has already passed

    const key = dayKey(morning);
    const due = list.filter((chore) => chore.date_due && dayKey(chore.date_due) === key);
    const overdue = list.filter((chore) => chore.date_due && dayKey(chore.date_due) < key);
    if (due.length) notifyAt(morning, 'Chores due today', names(due), DUE_ID + day);
    if (overdue.length) {
      const title = `🔥 ${overdue.length} overdue chore${overdue.length === 1 ? '' : 's'}`;
      notifyAt(morning, title, names(overdue), OVERDUE_ID + day);
    }
  }
  localStorage.setItem(LAST_RUN_KEY, String(Date.now()));
}

// Called on every page load: re-schedules chore (and bike) reminders at most every 30 minutes, so opening the
// app keeps reminders up to date without doing the work on every tap.
export function refreshRemindersIfStale() {
  const lastRun = Number(localStorage.getItem(LAST_RUN_KEY) ?? 0);
  if (Date.now() - lastRun > 30 * 60_000) {
    scheduleChoreReminders().catch(() => {});
    scheduleBikeReminders().catch(() => {}); // only does anything if turned on in Settings
  }
}
