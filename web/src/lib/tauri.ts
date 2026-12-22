// True inside the Android app, false in a normal browser (the laptop website).
export const inTauri = () => '__TAURI_INTERNALS__' in window;

// Opens a link outside the app. Inside the app a plain link would replace our
// page with no way back, so ask Android to open it (e.g. in Google Maps).
export async function openExternal(url: string) {
  if (inTauri()) {
    const { openUrl } = await import('@tauri-apps/plugin-opener');
    await openUrl(url);
  } else {
    window.open(url, '_blank', 'noopener');
  }
}
