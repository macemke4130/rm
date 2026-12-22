// Settings read from environment variables.
use std::env;

pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
    pub web_dir: String,
    pub allowed_origins: Vec<String>,
    pub timezone: chrono_tz::Tz,
}

impl Config {
    pub fn from_env() -> Self {
        // Locally we use DATABASE_URL from .env; Heroku's JawsDB add-on sets JAWSDB_URL.
        let database_url = env::var("DATABASE_URL")
            .or_else(|_| env::var("JAWSDB_URL"))
            .expect("set DATABASE_URL (see .env.example)");

        let jwt_secret = env::var("JWT_SECRET").expect("set JWT_SECRET (see .env.example)");

        // Heroku tells us which port to use through PORT.
        let port = env::var("PORT")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(3000);

        // The built Astro site (`npm run build` in web/). Relative to where the server starts.
        let web_dir = env::var("WEB_DIR").unwrap_or_else(|_| "web/dist".to_string());

        // Comma-separated pages allowed to call the API from another address (see cors.rs).
        let allowed_origins = env::var("ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://tauri.localhost".to_string())
            .split(',')
            .map(|origin| origin.trim().to_string())
            .collect();

        // Home timezone (an IANA name), for chore due days. Defaults to US Central.
        let timezone = env::var("TIMEZONE")
            .unwrap_or_else(|_| "America/Chicago".to_string())
            .parse()
            .expect("TIMEZONE must be a name like America/Chicago");

        Self { database_url, jwt_secret, port, web_dir, allowed_origins, timezone }
    }
}
