// Talks to our background-location plugin (Kotlin, in src-tauri/plugins/). Its job runs
// every ~15 minutes with the app closed, for location sharing and activity alerts.
// Only works inside the Android app; check inTauri() before calling.
import { invoke } from '@tauri-apps/api/core';
import { getToken } from './auth';

export interface BackgroundStatus {
  enabled: boolean; // background location sharing is switched on
  allTheTime: boolean; // Android location permission is "Allow all the time"
  alerts: boolean; // activity alerts are switched on
}

const call = (command: string, args?: Record<string, unknown>) =>
  invoke<BackgroundStatus>(`plugin:background-location|${command}`, args);

// The background job runs without this page, so hand it the login and server address:
// the Mac's address during development, otherwise the site this page came from (Heroku).
const login = () => ({ token: getToken(), apiUrl: import.meta.env.PUBLIC_API_URL || location.origin });

export const backgroundStatus = () => call('status');
export const startBackgroundSharing = () => call('start', login());
export const stopBackgroundSharing = () => call('stop');
export const watchActivity = () => call('watch', login());
export const resetBackground = () => call('reset'); // logging out: stop everything
export const openAppSettings = () => invoke('plugin:background-location|settings');
