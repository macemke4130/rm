// Creates and checks JSON Web Tokens (the "you are logged in" pass).
use crate::error::AppError;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

// Phones should stay logged in, so tokens last a year (like the old server).
const ONE_YEAR_SECONDS: i64 = 60 * 60 * 24 * 365;

// The data stored inside a token.
#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: i32,     // "subject": the user id
    pub name: String, // "Risa" or "Mace"
    pub exp: i64,     // expiry time, seconds since 1970
}

pub fn create(user_id: i32, name: &str, secret: &str) -> Result<String, AppError> {
    let claims = Claims {
        sub: user_id,
        name: name.to_string(),
        exp: chrono::Utc::now().timestamp() + ONE_YEAR_SECONDS,
    };
    let key = EncodingKey::from_secret(secret.as_bytes());
    encode(&Header::default(), &claims, &key).map_err(|error| AppError::Internal(error.to_string()))
}

pub fn verify(token: &str, secret: &str) -> Result<Claims, AppError> {
    let key = DecodingKey::from_secret(secret.as_bytes());
    decode::<Claims>(token, &key, &Validation::default())
        .map(|data| data.claims)
        .map_err(|_| AppError::Unauthorized)
}
