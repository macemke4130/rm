-- Named statuses for repair tickets, editable on Bike shop → Settings → Statuses.
-- Each belongs to a stage, which is what the server's rules use: bike_tickets.status
-- stays the stage (open / in_progress / done), so the queue, "first tick starts work",
-- Done-by and alerts work as before. Only the built-in Done status has the done stage.
-- IF NOT EXISTS / INSERT IGNORE: a first attempt failed after these two steps (MySQL
-- can't roll back table changes), so this can finish what it started.
CREATE TABLE IF NOT EXISTS bike_statuses (
  id INT AUTO_INCREMENT PRIMARY KEY,
  name VARCHAR(40) NOT NULL,
  stage ENUM('open','in_progress','done') NOT NULL,
  position INT NOT NULL DEFAULT 0, -- order in menus (done-stage last regardless)
  builtin_stage ENUM('open','in_progress','done') NULL, -- set on the three built-ins only
  UNIQUE KEY bike_statuses_name (name),
  UNIQUE KEY bike_statuses_builtin (builtin_stage)
);

INSERT IGNORE INTO bike_statuses (name, stage, position, builtin_stage) VALUES
  ('Open', 'open', 1, 'open'),
  ('In progress', 'in_progress', 2, 'in_progress'),
  ('Done', 'done', 3, 'done');

-- A ticket's chosen status. NULL means the built-in status for its stage, so code that
-- only changes the stage (e.g. the first labor tick) stays correct by setting it to NULL.
ALTER TABLE bike_tickets
  ADD COLUMN status_id INT NULL,
  ADD CONSTRAINT bike_tickets_status_id FOREIGN KEY (status_id) REFERENCES bike_statuses (id);
