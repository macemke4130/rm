// Registers this plugin's Kotlin code (in android/) with the app.
//
// The commands themselves (start, stop, status, settings) are written in Kotlin.
// The page calls them with invoke("plugin:background-location|start", ...) and
// Tauri passes them straight to Kotlin, so no Rust command functions are needed.
use tauri::{
    plugin::{Builder, TauriPlugin},
    Runtime,
};

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("background-location")
        .setup(|_app, _api| {
            // Only Android has a Kotlin side; elsewhere this plugin does nothing.
            #[cfg(target_os = "android")]
            _api.register_android_plugin(
                "com.lucasmace.backgroundlocation",
                "BackgroundLocationPlugin",
            )?;
            Ok(())
        })
        .build()
}
