// Checks a password, upgrading old plain text passwords to argon2 hashes.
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

    let matches = match &user.password_hash {
        Some(hash) => verify(password, hash),
        // No hash yet: compare with the old plain text column, then store a hash
        // so this branch only ever runs once per user.
        None if user.password == password => {
            users::save_password_hash(pool, user.id, &hash(password)?).await?;
            true
        }
        None => false,
    };

    Ok(matches.then_some(user))
}

fn hash(password: &str) -> Result<String, AppError> {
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
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}
