// Keeps the login token in localStorage (this also persists inside the Tauri app).
const TOKEN_KEY = 'token';
const NAME_KEY = 'name';

export const getToken = () => localStorage.getItem(TOKEN_KEY);
export const getName = () => localStorage.getItem(NAME_KEY);

export function saveLogin(token: string, name: string) {
  localStorage.setItem(TOKEN_KEY, token);
  localStorage.setItem(NAME_KEY, name);
}

export async function logout() {
  // In the app, also stop background sharing and alerts: they would keep using this login.
  if ('__TAURI_INTERNALS__' in window) {
    const { resetBackground } = await import('./background');
    await resetBackground().catch(() => {});
  }
  localStorage.removeItem(TOKEN_KEY);
  localStorage.removeItem(NAME_KEY);
  location.replace('/login');
}

// Sends logged-out visitors to the login page. Returns true if logged in.
export function requireLogin(): boolean {
  if (getToken()) return true;
  location.replace('/login');
  return false;
}
