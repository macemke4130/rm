// Activity alerts: "Risa added Milk to the shopping list", shown on the other person's
// phone. The server records the events (GET /api/events); the plugin's background job
// checks every ~15 minutes and shows them, even with the app closed.
import { getToken } from './auth';
import { watchActivity } from './background';
import { notificationsAllowed } from './notifications';
import { inTauri } from './tauri';

const DONE_KEY = 'activityAlertsOn';

// Switches alerts on (with the current login) once notifications are allowed.
// Runs on page loads, but only does the work once per app session unless forced.
export async function ensureActivityAlerts(force = false) {
  if (!inTauri() || !getToken()) return;
  if (!force && sessionStorage.getItem(DONE_KEY)) return;
  if (!(await notificationsAllowed())) return;
  await watchActivity();
  sessionStorage.setItem(DONE_KEY, '1');
}
