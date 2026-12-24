// Looks up a scanned barcode with UPCitemdb's free trial service (no account; about 100
// lookups a day). It knows big brands better than small ones, so "not found" is normal:
// the page then lets you type the details, with the UPC filled in.
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// What the lookup found, for filling in the Add item form.
#[derive(Serialize, Default)]
pub struct Found {
    pub name: String,
    pub brand: Option<String>,
    pub part_number: Option<String>,
}

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    title: Option<String>,
    brand: Option<String>,
    model: Option<String>,
}

/// None when the service doesn't know the barcode. Err (a message for the page) when
/// the service can't be reached or has had too many lookups today.
pub async fn lookup(upc: &str) -> Result<Option<Found>, &'static str> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(8)).build().map_err(|_| UNAVAILABLE)?;
    // upc is digits only (checked by the route), so it's safe in the URL as is.
    let url = format!("https://api.upcitemdb.com/prod/trial/lookup?upc={upc}");
    let response = client.get(url).send().await.map_err(|_| UNAVAILABLE)?;
    match response.status().as_u16() {
        429 => return Err("The barcode service has had too many lookups today. Enter the details manually."),
        400 | 404 => return Ok(None), // e.g. INVALID_UPC
        status if status >= 300 => return Err(UNAVAILABLE),
        _ => {}
    }
    let reply: Reply = response.json().await.map_err(|_| UNAVAILABLE)?;
    // The service fills unknown fields with "N/A".
    let clean = |text: Option<String>| text.map(|text| text.trim().to_string()).filter(|text| !text.is_empty() && text != "N/A");
    Ok(reply.items.into_iter().next().and_then(|item| {
        let name: String = clean(item.title)?.chars().take(120).collect();
        Some(Found { name, brand: clean(item.brand), part_number: clean(item.model) })
    }))
}

const UNAVAILABLE: &str = "Couldn't reach the barcode service. Enter the details manually.";
