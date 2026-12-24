// Entry point: load settings, connect to the database, start the web server.
mod auth;
mod bikes;
mod chores;
mod config;
mod cors;
mod db;
mod error;
mod events;
mod locations;
mod recipes;
mod rich_text;
#[cfg(test)]
mod rich_text_tests;
mod rides;
mod routes;
mod shopping;
mod state;
mod storage;
mod users;

use state::AppState;

#[tokio::main]
async fn main() {
    // Reads .env into environment variables (does nothing on Heroku, which sets them itself).
    dotenvy::dotenv().ok();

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
