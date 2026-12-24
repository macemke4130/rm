-- The bike shop's parts inventory, parts reserved on repair tickets, and which parts are
-- on which bike (with history). See CLAUDE.md "Parts inventory".

-- What kind of part it is. Installing a part on a bike replaces the bike's current part
-- of the same type ("Chain" replaces "Chain"). Editable on Bike shop settings.
CREATE TABLE part_types (
  id INT AUTO_INCREMENT PRIMARY KEY,
  name VARCHAR(60) NOT NULL,
  UNIQUE KEY part_types_name (name)
);

INSERT INTO part_types (name) VALUES
  ('Chain'), ('Cassette'), ('Chainring'), ('Crankset'), ('Bottom bracket'),
  ('Derailleur: Front'), ('Derailleur: Rear'), ('Shifter: Left'), ('Shifter: Right'),
  ('Brake: Front'), ('Brake: Rear'), ('Brake pads: Front'), ('Brake pads: Rear'),
  ('Rotor: Front'), ('Rotor: Rear'), ('Tire: Front'), ('Tire: Rear'),
  ('Tube: Front'), ('Tube: Rear'), ('Wheel: Front'), ('Wheel: Rear'),
  ('Saddle'), ('Seatpost'), ('Handlebar'), ('Stem'), ('Grips / bar tape'), ('Pedals'), ('Headset');

-- One row per kind of part held. quantity = how many are free to use: reserving one on a
-- ticket takes it out of quantity (ticket_parts), so a used-up part stays at 0 as a record.
-- ("condition" is a reserved word in MySQL, hence part_condition.)
CREATE TABLE parts (
  id INT AUTO_INCREMENT PRIMARY KEY,
  name VARCHAR(120) NOT NULL,
  brand VARCHAR(60) NULL,
  part_number VARCHAR(60) NULL,
  type_id INT NULL,
  upc VARCHAR(14) NULL,
  part_condition ENUM('new','good','fair','for_parts','unspecified') NOT NULL DEFAULT 'unspecified',
  owner ENUM('Mace','Risa','Communal') NOT NULL DEFAULT 'Communal',
  quantity INT NOT NULL DEFAULT 1,
  location VARCHAR(60) NULL,
  price_cents INT NULL,
  notes VARCHAR(500) NULL,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT parts_type FOREIGN KEY (type_id) REFERENCES part_types (id),
  INDEX parts_upc (upc)
);

-- A part reserved on a ticket (one row each). Marking the ticket Done installs it on the
-- bike (installed_at set, and a bike_parts row). Deleting the ticket returns unused ones.
CREATE TABLE ticket_parts (
  id INT AUTO_INCREMENT PRIMARY KEY,
  ticket_id INT NOT NULL,
  part_id INT NOT NULL,
  installed_at DATETIME NULL,
  CONSTRAINT ticket_parts_ticket FOREIGN KEY (ticket_id) REFERENCES bike_tickets (id) ON DELETE CASCADE,
  CONSTRAINT ticket_parts_part FOREIGN KEY (part_id) REFERENCES parts (id)
);

-- Parts on bikes, past and present. removed_at NULL = still on the bike. The bike's
-- distance is recorded at both ends, for "Chain: 1,240 mi".
CREATE TABLE bike_parts (
  id INT AUTO_INCREMENT PRIMARY KEY,
  bike_id INT NOT NULL,
  part_id INT NOT NULL,
  ticket_id INT NULL,
  installed_by ENUM('Risa','Mace') NOT NULL,
  installed_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  installed_distance_m INT NOT NULL DEFAULT 0,
  removed_at DATETIME NULL,
  removed_distance_m INT NULL,
  removed_to ENUM('inventory','discarded') NULL,
  CONSTRAINT bike_parts_bike FOREIGN KEY (bike_id) REFERENCES bikes (id),
  CONSTRAINT bike_parts_part FOREIGN KEY (part_id) REFERENCES parts (id),
  CONSTRAINT bike_parts_ticket FOREIGN KEY (ticket_id) REFERENCES bike_tickets (id) ON DELETE SET NULL,
  INDEX bike_parts_current (bike_id, removed_at)
);
