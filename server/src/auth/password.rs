// Checks a password against the account's argon2 hash (users.password_hash), and makes
// a hash for a new password (Settings → Change password).
use crate::error::AppError;
use crate::users::{self, User};
use argon2::password_hash::{rand_core::OsRng, PasswordHash, SaltString};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use sqlx::MySqlPool;

/// Returns the user if the email and password match, otherwise None.
pub async fn check(pool: &MySqlPool, email: &str, password: &str) -> Result<Option<User>, AppError> {
    let Some(user) = users::find_by_email(pool, email).await? else {
        return Ok(None);
    };
    Ok(matches(&user, password).then_some(user))
}

/// Whether this is the user's password.
pub fn matches(user: &User, password: &str) -> bool {
    user.password_hash.as_deref().is_some_and(|hash| verify(password, hash))
}

/// A new argon2 hash (with its own random salt) for storing.
pub fn hash(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| AppError::Internal(error.to_string()))
}

fn verify(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok()
}
