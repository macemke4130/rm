-- Some parts go on the front or the rear (tires, tubes, brakes, pads, rotors). Instead of
-- one type per end, these types are marked `positioned`: installing one asks Front or Rear,
-- and a part only replaces the part of the same type at the same end.
ALTER TABLE part_types ADD COLUMN positioned BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE ticket_parts ADD COLUMN position ENUM('front','rear') NULL;
ALTER TABLE bike_parts ADD COLUMN position ENUM('front','rear') NULL;

-- Merge each Front/Rear pair of the starting types into one positioned type. Anything
-- already reserved or installed keeps its end. If a pair was renamed or deleted on the
-- Part types page, its variables are NULL and these statements change nothing.
SET @f = (SELECT id FROM part_types WHERE name = 'Brake: Front'), @r = (SELECT id FROM part_types WHERE name = 'Brake: Rear');
UPDATE ticket_parts t JOIN parts p ON p.id = t.part_id SET t.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE bike_parts b JOIN parts p ON p.id = b.part_id SET b.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE parts SET type_id = @f WHERE type_id = @r;
DELETE FROM part_types WHERE id = @r;
UPDATE part_types SET name = 'Brake', positioned = TRUE WHERE id = @f;

SET @f = (SELECT id FROM part_types WHERE name = 'Brake pads: Front'), @r = (SELECT id FROM part_types WHERE name = 'Brake pads: Rear');
UPDATE ticket_parts t JOIN parts p ON p.id = t.part_id SET t.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE bike_parts b JOIN parts p ON p.id = b.part_id SET b.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE parts SET type_id = @f WHERE type_id = @r;
DELETE FROM part_types WHERE id = @r;
UPDATE part_types SET name = 'Brake pads', positioned = TRUE WHERE id = @f;

SET @f = (SELECT id FROM part_types WHERE name = 'Rotor: Front'), @r = (SELECT id FROM part_types WHERE name = 'Rotor: Rear');
UPDATE ticket_parts t JOIN parts p ON p.id = t.part_id SET t.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE bike_parts b JOIN parts p ON p.id = b.part_id SET b.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE parts SET type_id = @f WHERE type_id = @r;
DELETE FROM part_types WHERE id = @r;
UPDATE part_types SET name = 'Brake rotor', positioned = TRUE WHERE id = @f;

SET @f = (SELECT id FROM part_types WHERE name = 'Tire: Front'), @r = (SELECT id FROM part_types WHERE name = 'Tire: Rear');
UPDATE ticket_parts t JOIN parts p ON p.id = t.part_id SET t.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE bike_parts b JOIN parts p ON p.id = b.part_id SET b.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE parts SET type_id = @f WHERE type_id = @r;
DELETE FROM part_types WHERE id = @r;
UPDATE part_types SET name = 'Tire', positioned = TRUE WHERE id = @f;

SET @f = (SELECT id FROM part_types WHERE name = 'Tube: Front'), @r = (SELECT id FROM part_types WHERE name = 'Tube: Rear');
UPDATE ticket_parts t JOIN parts p ON p.id = t.part_id SET t.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE bike_parts b JOIN parts p ON p.id = b.part_id SET b.position = IF(p.type_id = @f, 'front', 'rear') WHERE p.type_id IN (@f, @r);
UPDATE parts SET type_id = @f WHERE type_id = @r;
DELETE FROM part_types WHERE id = @r;
UPDATE part_types SET name = 'Tube', positioned = TRUE WHERE id = @f;
