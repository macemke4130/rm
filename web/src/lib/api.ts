// Small fetch wrapper: adds the login token, sends/reads JSON, turns errors into exceptions.
import { getToken, logout } from './auth';

// Empty means "same server as the page" (the laptop website). The Android app can't use
// that: Android drops request bodies sent to the app's own address, so its builds set
// PUBLIC_API_URL to the server's full address (see build commands in src-tauri/tauri.conf.json).
const BASE_URL = import.meta.env.PUBLIC_API_URL ?? '';

export async function api<T>(path: string, options: { method?: string; body?: unknown } = {}): Promise<T> {
  const token = getToken();
  const headers: Record<string, string> = {};
  if (token) headers.Authorization = `Bearer ${token}`;
  if (options.body !== undefined) headers['Content-Type'] = 'application/json';

  const response = await fetch(BASE_URL + path, {
    method: options.method ?? 'GET',
    headers,
    body: options.body === undefined ? undefined : JSON.stringify(options.body),
  });
  // Our server always answers in JSON, but errors from elsewhere (e.g. axum rejecting
  // a malformed body) can be plain text, so read text first and parse it if possible.
  const text = await response.text();
  let data: any = {};
  try {
    data = text ? JSON.parse(text) : {};
  } catch {
    data = { error: text };
  }

  // A saved token that the server rejects (expired, or the secret changed): log in again.
  if (response.status === 401 && token) logout();
  if (!response.ok) throw new Error(data.error || `Request failed (${response.status})`);
  return data as T;
}
