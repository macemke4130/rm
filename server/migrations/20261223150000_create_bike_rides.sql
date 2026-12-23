-- Rides imported by pasting Strava's activities data (Bike shop -> Import rides), used to
-- work out each bike's distance. Only the fields we need are kept.
CREATE TABLE bike_rides (
  strava_id BIGINT PRIMARY KEY, -- Strava's activity id, so a ride imported twice counts once
  strava_bike_id BIGINT NOT NULL, -- Strava's number for the bike (linked to bikes.strava_bike_id)
  name VARCHAR(120) NOT NULL,
  sport_type VARCHAR(40) NOT NULL,
  distance_m INT NOT NULL,
  started_at DATETIME NOT NULL,
  imported_by ENUM('Risa','Mace') NOT NULL,
  INDEX bike_rides_bike (strava_bike_id, started_at)
);

-- A bike's distance = start_distance_m (copied from Strava's gear page, which already
-- includes every earlier ride) + rides that started after start_distance_at.
ALTER TABLE bikes
  ADD COLUMN strava_bike_id BIGINT NULL,
  ADD COLUMN start_distance_m INT NOT NULL DEFAULT 0,
  ADD COLUMN start_distance_at DATETIME NULL,
  ADD UNIQUE KEY bikes_strava_bike (strava_bike_id);
