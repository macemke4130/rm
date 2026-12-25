-- Frequent chores: an always-there menu of things done too often to schedule ("Dishes",
-- "Laundry"). Each tap is saved as an ordinary finished row in `chores` (so the points
-- totals include it), pointing back here with `frequent_id`.
-- Only additive changes: the old app shares `chores`, `events` and `users`.
CREATE TABLE frequent_chores (
  id INT AUTO_INCREMENT PRIMARY KEY,
  name VARCHAR(64) NOT NULL,
  points SMALLINT NOT NULL DEFAULT 10,
  notes VARCHAR(1000) NULL,
  added_by ENUM('Risa', 'Mace') NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY frequent_chores_name (name)
);

-- Deleting a menu item keeps its finished rows (they're points); they just lose the link.
ALTER TABLE chores ADD COLUMN frequent_id INT NULL;
ALTER TABLE chores ADD CONSTRAINT chores_frequent FOREIGN KEY (frequent_id) REFERENCES frequent_chores (id) ON DELETE SET NULL;

-- Frequent chore alerts are opt-in per person (Settings), so events say which they are.
ALTER TABLE events ADD COLUMN frequent BOOLEAN NOT NULL DEFAULT FALSE;

-- Per-person settings kept on the server (the phone's background job asks the server
-- for alerts, so the server has to know who wants which).
CREATE TABLE user_settings (
  user_id INT PRIMARY KEY,
  frequent_alerts BOOLEAN NOT NULL DEFAULT FALSE,
  FOREIGN KEY (user_id) REFERENCES users (id)
);
