// Phone notifications through Tauri's notification plugin. Only works inside the
// app; check inTauri() before calling. Scheduled notifications are kept by Android,
// so they still appear if the app is closed, the phone is offline, or it restarts.
import { isPermissionGranted, requestPermission, Schedule, sendNotification } from '@tauri-apps/plugin-notification';

// Asks Android for permission the first time (Android 13+ shows a prompt).
export async function ensureNotificationPermission(): Promise<boolean> {
  if (await isPermissionGranted()) return true;
  return (await requestPermission()) === 'granted';
}

export const notificationsAllowed = () => isPermissionGranted();

export function notifyNow(title: string, body?: string) {
  sendNotification({ title, body });
}

// `id` lets a later call replace or cancel this notification (a 32-bit integer).
export function notifyAt(date: Date, title: string, body?: string, id?: number) {
  // allowWhileIdle: fire even if the phone is in deep battery-saving sleep.
  sendNotification({ id, title, body, schedule: Schedule.at(date, false, true) });
}
