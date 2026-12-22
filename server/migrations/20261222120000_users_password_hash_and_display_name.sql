-- password_hash: filled in by the Rust server on each user's first login.
-- The old Express server keeps using the plain text `password` column until it is retired.
-- display_name: links a login to the names used in shopping_list.added_by / got_by.
ALTER TABLE users
  ADD COLUMN password_hash VARCHAR(255) NULL,
  ADD COLUMN display_name ENUM('Risa', 'Mace') NULL;
