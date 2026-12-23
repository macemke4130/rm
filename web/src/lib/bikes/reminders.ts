// 7am phone reminders for bike work with a needed-by date. Opt in, on the Settings page.
// Like chore reminders: the next 7 mornings are scheduled ahead (ids 4000 + day, so
// each run replaces the last), and rescheduled when the queue changes or the app opens.
import { cancel } from '@tauri-apps/plugin-notification';
import { api } from '../api';
import { getToken } from '../auth';
import { dayKey } from '../chores';
import { notificationsAllowed, notifyAt } from '../notifications';
import { inTauri } from '../tauri';
import { bikeLabel, loadBikes, type Ticket } from './types';

const SETTING_KEY = 'bikeReminders';
const FIRST_ID = 4000;
const DAYS_AHEAD = 7;

export const bikeRemindersOn = () => localStorage.getItem(SETTING_KEY) === 'on';

export async function setBikeReminders(on: boolean) {
  localStorage.setItem(SETTING_KEY, on ? 'on' : 'off');
  await scheduleBikeReminders();
}

export async function scheduleBikeReminders(queue?: Ticket[]) {
  if (!inTauri() || !getToken() || !(await notificationsAllowed())) return;
  const offsets = [...Array(DAYS_AHEAD + 1).keys()]; // 0 = today
  await cancel(offsets.map((day) => FIRST_ID + day));
  if (!bikeRemindersOn()) return;

  const [tickets, bikes] = await Promise.all([queue ?? api<Ticket[]>('/api/bike-tickets'), loadBikes()]);
  const label = (ticket: Ticket) => {
    const bike = bikes.find((bike) => bike.id === ticket.bike_id);
    return bike ? bikeLabel(bike) : 'a bike';
  };
  for (const day of offsets) {
    const morning = new Date();
    morning.setDate(morning.getDate() + day);
    morning.setHours(7, 0, 0, 0);
    if (morning.getTime() <= Date.now()) continue; // today's 7am has already passed

    // Due that day, or earlier and still not done.
    const due = tickets.filter((ticket) => ticket.needed_by && ticket.needed_by <= dayKey(morning));
    if (due.length) notifyAt(morning, '🚲 Bike work needed', due.map(label).join(', '), FIRST_ID + day);
  }
}
