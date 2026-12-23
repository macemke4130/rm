-- Bike shop: bikes, repair tickets, and the labor done on them.
-- A ticket is one visit to the "shop": some notes, an optional needed-by date, and
-- line items (labor tasks) that can be ticked off one at a time.

CREATE TABLE bikes (
  id INT AUTO_INCREMENT PRIMARY KEY,
  owner ENUM('Risa','Mace') NOT NULL,
  brand VARCHAR(60) NOT NULL,
  model VARCHAR(60) NOT NULL,
  year SMALLINT NULL,
  serial_number VARCHAR(60) NULL,
  nickname VARCHAR(60) NULL,
  color VARCHAR(40) NULL,
  -- Sold or retired bikes leave the lists but keep their history.
  retired BOOLEAN NOT NULL DEFAULT FALSE,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- The shared list of common labor tasks ("Lube chain"). New names typed on a ticket
-- are added here automatically, so they can be picked next time.
CREATE TABLE bike_tasks (
  id INT AUTO_INCREMENT PRIMARY KEY,
  name VARCHAR(80) NOT NULL,
  category VARCHAR(40) NULL,
  UNIQUE KEY bike_tasks_name (name)
);

CREATE TABLE bike_tickets (
  id INT AUTO_INCREMENT PRIMARY KEY,
  bike_id INT NOT NULL,
  status ENUM('open','in_progress','done') NOT NULL DEFAULT 'open',
  -- Small formatted text (bold, italic, lists, links), cleaned by the server.
  notes TEXT NULL,
  needed_by DATE NULL,
  requested_by ENUM('Risa','Mace') NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  done_by ENUM('Risa','Mace') NULL,
  done_at DATETIME NULL,
  FOREIGN KEY (bike_id) REFERENCES bikes (id),
  INDEX bike_tickets_status (status)
);

-- Labor line items on a ticket. done_by/done_at are set when ticked off.
CREATE TABLE bike_ticket_labor (
  id INT AUTO_INCREMENT PRIMARY KEY,
  ticket_id INT NOT NULL,
  task_id INT NOT NULL,
  note VARCHAR(255) NULL,
  done_by ENUM('Risa','Mace') NULL,
  done_at DATETIME NULL,
  FOREIGN KEY (ticket_id) REFERENCES bike_tickets (id) ON DELETE CASCADE,
  FOREIGN KEY (task_id) REFERENCES bike_tasks (id)
);

-- A few common tasks to start the list with.
INSERT INTO bike_tasks (name, category) VALUES
  ('Lube chain', 'Drivetrain'),
  ('Replace chain', 'Drivetrain'),
  ('Adjust shifting: Rear', 'Drivetrain'),
  ('Adjust shifting: Front', 'Drivetrain'),
  ('Replace brake pads: Front', 'Brakes'),
  ('Replace brake pads: Rear', 'Brakes'),
  ('Adjust brakes', 'Brakes'),
  ('Bleed brakes', 'Brakes'),
  ('Change tube: Front', 'Wheels & tires'),
  ('Change tube: Rear', 'Wheels & tires'),
  ('Replace tire: Front', 'Wheels & tires'),
  ('Replace tire: Rear', 'Wheels & tires'),
  ('True wheel', 'Wheels & tires'),
  ('Install grips', 'Cockpit'),
  ('Wrap bar tape', 'Cockpit'),
  ('Wash bike', 'General'),
  ('Safety check', 'General');
