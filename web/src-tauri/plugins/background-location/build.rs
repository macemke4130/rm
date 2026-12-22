// Tells Tauri which commands exist (so it can generate permissions like
// "allow-start") and where the Android project lives.
const COMMANDS: &[&str] = &["start", "stop", "status", "settings", "watch", "reset"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .build();
}
