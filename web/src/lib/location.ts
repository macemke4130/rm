// Gets this device's position and sends it to the server.
import { api } from './api';
import { inTauri } from './tauri';

interface Fix {
  latitude: number;
  longitude: number;
  accuracy_m: number | null;
}

const toFix = (coords: { latitude: number; longitude: number; accuracy?: number | null }): Fix => ({
  latitude: coords.latitude,
  longitude: coords.longitude,
  accuracy_m: coords.accuracy ?? null,
});

// In the app: Tauri's plugin, which shows Android's permission prompt the first time.
async function fromPhone(): Promise<Fix> {
  const geo = await import('@tauri-apps/plugin-geolocation');
  let permission = await geo.checkPermissions();
  if (permission.location !== 'granted') permission = await geo.requestPermissions(['location']);
  if (permission.location !== 'granted') throw new Error('Location permission was not given.');
  const position = await geo.getCurrentPosition({ enableHighAccuracy: true, timeout: 20000, maximumAge: 60000 });
  return toFix(position.coords);
}

// In a browser: the standard web API, which shows the browser's own prompt.
function fromBrowser(): Promise<Fix> {
  return new Promise((resolve, reject) =>
    navigator.geolocation.getCurrentPosition(
      (position) => resolve(toFix(position.coords)),
      (error) => reject(new Error(error.message)),
      { enableHighAccuracy: true, timeout: 20000, maximumAge: 60000 },
    ),
  );
}

export async function shareLocationNow() {
  const fix = inTauri() ? await fromPhone() : await fromBrowser();
  await api('/api/location', { method: 'POST', body: fix });
}
