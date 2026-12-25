-- The old Express app is retired, and both people log in with argon2 hashes
-- (users.password_hash), so the old plain text passwords are no longer needed.
ALTER TABLE users DROP COLUMN password;
