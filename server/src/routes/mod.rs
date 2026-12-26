// Maps URLs to handler functions. Each handler lives in its own file.
mod account;
mod bike_distance;
mod bike_labor;
mod bike_labor_note;
mod bike_parts;
mod bike_statuses;
mod bike_tasks;
mod bike_ticket_actions;
mod bike_tickets;
mod bikes;
mod chore_actions;
mod chore_defer;
mod chores;
mod events;
mod frequent;
mod frequent_done;
mod health;
mod hud;
mod locations;
mod login;
mod me;
mod part_types;
mod item_stock;
mod items;
mod lead_message;
mod parts;
mod recipes;
mod rides;
mod shopping;
mod shopping_bulk;
mod shopping_edit;
mod storage;
mod ticket_parts;
mod upc;
mod user_settings;
mod web_files;

use crate::{config::Config, cors, state::AppState};
use axum::{routing::delete, routing::get, routing::post, routing::put, Router};

pub fn router(state: AppState, config: &Config) -> Router {
    Router::new()
        .route("/health", get(health::check))
        .route("/health/db", get(health::check_db))
        .route("/api/login", post(login::login))
        .route("/api/me", get(me::me))
        .route("/api/shopping", get(shopping::list).post(shopping::add))
        .route("/api/shopping/got", post(shopping::got))
        .route("/api/shopping/bulk", post(shopping_bulk::add))
        .route("/api/shopping/{id}", put(shopping_edit::update).delete(shopping_edit::delete))
        .route("/api/chores", get(chores::list).post(chores::add))
        .route("/api/chores/points", get(chore_actions::totals))
        .route("/api/chores/{id}", delete(chores::delete).put(chore_actions::update))
        .route("/api/chores/{id}/done", post(chore_actions::done))
        .route("/api/chores/{id}/defer", post(chore_defer::post))
        .route("/api/frequent-chores", get(frequent::list).post(frequent::add))
        .route("/api/frequent-chores/{id}", put(frequent::update).delete(frequent::delete))
        .route("/api/frequent-chores/{id}/done", post(frequent_done::done))
        .route("/api/frequent-done/{id}", delete(frequent_done::undo))
        .route("/api/account", get(account::get))
        .route("/api/account/email", put(account::email))
        .route("/api/account/password", put(account::change_password))
        .route("/api/lead-alerts/{id}", post(lead_message::send))
        .route("/api/hud/trains", get(hud::trains))
        .route("/api/hud/weather", get(hud::weather))
        .route("/api/settings", get(user_settings::get).put(user_settings::put))
        .route("/api/events", get(events::list))
        .route("/api/bikes", get(bikes::list).post(bikes::add))
        .route("/api/bikes/{id}", put(bikes::update).delete(bikes::delete))
        .route("/api/bikes/{id}/tickets", get(bike_tickets::history))
        .route("/api/bikes/{id}/distance", put(bike_distance::save))
        .route("/api/bikes/{id}/rides", get(bike_distance::rides))
        .route("/api/rides/import", post(rides::import))
        .route("/api/rides/unlinked", get(rides::unlinked))
        .route("/api/rides/last-year", get(rides::last_year))
        .route("/api/bikes/{id}/parts", get(bike_parts::list).post(bike_parts::add))
        .route("/api/bike-parts/{id}/remove", post(bike_parts::remove))
        .route("/api/parts", get(parts::list))
        .route("/api/parts/{id}", get(parts::one).put(parts::update).delete(parts::delete))
        .route("/api/items", post(item_stock::add))
        .route("/api/items/{id}", get(items::one).put(items::update).delete(items::delete))
        .route("/api/items/{id}/stock", post(item_stock::add_stock))
        .route("/api/items/{id}/merge", post(item_stock::merge))
        .route("/api/part-types", get(part_types::list).post(part_types::add))
        .route("/api/part-types/{id}", put(part_types::rename).delete(part_types::delete))
        .route("/api/upc/{code}", get(upc::lookup))
        .route("/api/bike-tickets/{id}/parts", post(ticket_parts::add))
        .route("/api/ticket-parts/{id}", delete(ticket_parts::remove))
        .route("/api/bike-tasks", get(bike_tasks::list).post(bike_tasks::save))
        .route("/api/bike-tasks/{id}", put(bike_tasks::update).delete(bike_tasks::delete))
        .route("/api/bike-statuses", get(bike_statuses::list).post(bike_statuses::add))
        .route("/api/bike-statuses/order", post(bike_statuses::reorder))
        .route("/api/bike-statuses/{id}", put(bike_statuses::update).delete(bike_statuses::delete))
        .route("/api/bike-tickets", get(bike_tickets::queue).post(bike_tickets::create))
        .route("/api/bike-tickets/{id}", get(bike_tickets::one).put(bike_tickets::update).delete(bike_tickets::delete))
        .route("/api/bike-tickets/{id}/status", post(bike_ticket_actions::set_status))
        .route("/api/bike-tickets/{id}/labor", post(bike_labor::add))
        .route("/api/bike-labor/{id}", post(bike_labor::tick).delete(bike_labor::remove))
        .route("/api/bike-labor/{id}/note", put(bike_labor_note::set))
        .route("/api/recipes", get(recipes::list).post(recipes::add))
        .route("/api/recipes/{id}", get(recipes::one).put(recipes::update).delete(recipes::delete))
        .route("/api/storage", get(storage::usage))
        .route("/api/cleanup/{which}", post(storage::run))
        .route("/api/location", post(locations::report))
        .route("/api/locations", get(locations::latest))
        // Any other URL is a file from the web interface (e.g. / or /login).
        .fallback_service(web_files::service(&config.web_dir))
        .layer(cors::layer(&config.allowed_origins))
        .with_state(state)
}
