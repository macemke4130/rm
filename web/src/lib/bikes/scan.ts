// Scans a product barcode with the phone's camera (Tauri's barcode-scanner plugin, in the
// app only; it needs app version 0.3.0 or later). Returns the number, or null if cancelled.
export async function scanUpc(): Promise<string | null> {
  const scanner = await import('@tauri-apps/plugin-barcode-scanner');
  // An older app (before 0.3.0) doesn't have the plugin, so this first call fails there.
  let permission = await scanner.checkPermissions().catch(() => {
    throw new Error('Scanning needs the newer phone app (0.3.0). Type the UPC instead, or Enter manually.');
  });
  if (permission !== 'granted') permission = await scanner.requestPermissions();
  if (permission !== 'granted') {
    // After "Don't allow", Android won't ask again: it has to be switched on in Settings.
    if (confirm('Scanning needs the camera. Open the app settings to allow it?')) await scanner.openAppSettings();
    return null;
  }
  try {
    const { Format } = scanner;
    const result = await scanner.scan({ formats: [Format.UPC_A, Format.UPC_E, Format.EAN13, Format.EAN8] });
    return normalize(result.content);
  } catch {
    return null; // cancelled (Back button)
  }
}

/** Digits only. A North American UPC read as a 13-digit EAN has a leading 0: drop it, so
 *  the same product always has the same number. */
export function normalize(code: string) {
  const digits = code.replace(/\D/g, '');
  return digits.length === 13 && digits.startsWith('0') ? digits.slice(1) : digits;
}
