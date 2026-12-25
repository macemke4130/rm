-- "You just lost the lead" alerts. When someone passes the chore points leader, the
-- person passed gets an alert with an optional message from the new leader.

-- Events now come in kinds, each with its own opt-out: plain activity, frequent chores,
-- and lead changes. `kind` replaces the `frequent` flag.
ALTER TABLE events ADD COLUMN kind ENUM('activity', 'frequent', 'lead') NOT NULL DEFAULT 'activity';
UPDATE events SET kind = 'frequent' WHERE frequent;
ALTER TABLE events DROP COLUMN frequent;
-- A lead alert waits (up to 5 minutes) for the new leader's message; phones don't get
-- an event until this time has passed or it's cleared.
ALTER TABLE events ADD COLUMN hold_until TIMESTAMP NULL;

-- Lead alerts are on unless turned off; the last message is offered again next time.
ALTER TABLE user_settings ADD COLUMN lead_alerts BOOLEAN NOT NULL DEFAULT TRUE;
ALTER TABLE user_settings ADD COLUMN lead_message VARCHAR(200) NULL;

-- Who last led (NULL: nobody yet, or tied from the start). Kept, rather than worked out,
-- so passing through a tie still counts as passing the leader. One row.
CREATE TABLE chore_lead (
  id TINYINT PRIMARY KEY,
  leader ENUM('Risa', 'Mace') NULL
);
INSERT INTO chore_lead (id, leader)
SELECT 1, CASE WHEN mace > risa THEN 'Mace' WHEN risa > mace THEN 'Risa' END FROM (
  SELECT
    (SELECT COALESCE(SUM(banked_points), 0) FROM users WHERE display_name = 'Mace')
      + (SELECT COALESCE(SUM(points), 0) FROM chores WHERE done_by = 'Mace') AS mace,
    (SELECT COALESCE(SUM(banked_points), 0) FROM users WHERE display_name = 'Risa')
      + (SELECT COALESCE(SUM(points), 0) FROM chores WHERE done_by = 'Risa') AS risa
) totals;
