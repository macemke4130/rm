// Talks to our background-location plugin (Kotlin, in src-tauri/plugins/).
// Only works inside the Android app; check inTauri() before calling.
import { invoke } from '@tauri-apps/api/core';
import { getToken } from './auth';

export interface BackgroundStatus {
  enabled: boolean; // background sharing is switched on
  allTheTime: boolean; // Android location permission is "Allow all the time"
}

const call = (command: string, args?: Record<string, unknown>) =>
  invoke<BackgroundStatus>(`plugin:background-location|${command}`, args);

export const backgroundStatus = () => call('status');
export const stopBackgroundSharing = () => call('stop');
export const openAppSettings = () => invoke('plugin:background-location|settings');

// The background job runs without this page, so hand it the login and server address:
// the Mac's address during development, otherwise the site this page came from (Heroku).
export function startBackgroundSharing() {
  const apiUrl = import.meta.env.PUBLIC_API_URL || location.origin;
  return call('start', { token: getToken(), apiUrl });
}
