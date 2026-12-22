-- What each person did ("Risa added Milk to the shopping list"), so the other person's
-- phone can show it as a notification. Rows older than 7 days are deleted as new ones
-- arrive, to stay well inside JawsDB's 5 MB limit.
CREATE TABLE events (
  id INT AUTO_INCREMENT PRIMARY KEY,
  user_id INT NOT NULL,
  message VARCHAR(255) NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY (user_id) REFERENCES users (id),
  INDEX events_created (created_at)
);
