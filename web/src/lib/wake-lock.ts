// Keeps the screen on: while a recipe is open (no locking with floury hands), and on the
// kitchen heads up display.
// Uses the browser's Screen Wake Lock. Android releases the lock whenever the page
// is hidden (switching apps, locking the phone), so ask again when it's shown.
// Where it isn't supported, the screen just sleeps as usual.
let lock: WakeLockSentinel | null = null;

async function request() {
  if (!('wakeLock' in navigator) || document.visibilityState !== 'visible') return;
  try {
    lock = await navigator.wakeLock.request('screen');
  } catch {
    lock = null; // e.g. battery saver is on: not worth bothering anyone about
  }
}

export function keepScreenOn() {
  request();
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible' && (!lock || lock.released)) request();
  });
}
