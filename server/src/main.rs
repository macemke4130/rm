// Entry point: load settings, connect to the database, start the web server.
mod auth;
mod bikes;
mod chores;
mod config;
mod cors;
mod db;
mod error;
mod events;
mod frequent;
mod lead;
mod locations;
mod parts;
mod recipes;
mod rich_text;
#[cfg(test)]
mod rich_text_tests;
mod rides;
mod routes;
mod shopping;
mod state;
mod storage;
mod transit;
mod user_settings;
mod users;
mod weather;

use state::AppState;

#[tokio::main]
async fn main() {
    // Reads .env into environment variables (does nothing on Heroku, which sets them itself).
    dotenvy::dotenv().ok();
    // HTTPS for outgoing requests (the UPC lookup) uses the same crypto library as the
    // rest of the server (ring), chosen once here. rustls marks ring "deprecated" to nudge
    // people towards aws-lc, a C library that's slower to build; ring is fine for this.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();

    let config = config::Config::from_env();
    let pool = db::connect(&config.database_url);
    db::migrate(&pool).await;

    let state = AppState {
        pool,
        // as_str() copies the text, so `config` stays whole for routes::router below.
        jwt_secret: config.jwt_secret.as_str().into(),
        timezone: config.timezone,
    };

    let address = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("could not bind port");

    println!("Listening on http://localhost:{}", config.port);
    axum::serve(listener, routes::router(state, &config))
        .await
        .expect("server stopped unexpectedly");
}
