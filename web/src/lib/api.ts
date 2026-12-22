// Small fetch wrapper: adds the login token, sends/reads JSON, turns errors into exceptions.
import { getToken, logout } from './auth';

// Empty means "same server as the page". The Tauri app will set this to the Heroku URL.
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
  const data = await response.json().catch(() => ({}));

  // A saved token that the server rejects (expired, or the secret changed): log in again.
  if (response.status === 401 && token) logout();
  if (!response.ok) throw new Error(data.error ?? `Request failed (${response.status})`);
  return data as T;
}
