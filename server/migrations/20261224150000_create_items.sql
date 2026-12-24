-- Items: the product (name, brand, model/part number, type, UPC), shared by all its stock.
-- The parts table becomes stock rows of an item: condition, owner, quantity, price each,
-- location and notes. One UPC = one item. Rows sharing a UPC are grouped into one item;
-- rows without a UPC get an item each (the item page can merge duplicates).
CREATE TABLE items (
  id INT AUTO_INCREMENT PRIMARY KEY,
  name VARCHAR(120) NOT NULL,
  brand VARCHAR(60) NULL,
  part_number VARCHAR(60) NULL,
  type_id INT NULL,
  upc VARCHAR(14) NULL,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  from_part_id INT NULL, -- only used below, to link rows without a UPC; dropped at the end
  CONSTRAINT items_type FOREIGN KEY (type_id) REFERENCES part_types (id),
  UNIQUE KEY items_upc (upc)
);

-- One item per UPC, with the details of the oldest row that has it.
INSERT INTO items (name, brand, part_number, type_id, upc)
  SELECT p.name, p.brand, p.part_number, p.type_id, p.upc FROM parts p
  WHERE p.upc IS NOT NULL AND p.id = (SELECT MIN(q.id) FROM parts q WHERE q.upc = p.upc);
-- One item per row without a UPC.
INSERT INTO items (name, brand, part_number, type_id, from_part_id)
  SELECT p.name, p.brand, p.part_number, p.type_id, p.id FROM parts p WHERE p.upc IS NULL;

ALTER TABLE parts ADD COLUMN item_id INT NULL;
UPDATE parts p JOIN items i ON i.upc = p.upc SET p.item_id = i.id WHERE p.upc IS NOT NULL;
UPDATE parts p JOIN items i ON i.from_part_id = p.id SET p.item_id = i.id WHERE p.upc IS NULL;

-- The product details now live on the item.
-- (One change per statement: MySQL only allows some foreign key changes together.)
ALTER TABLE parts DROP FOREIGN KEY parts_type;
ALTER TABLE parts MODIFY item_id INT NOT NULL;
ALTER TABLE parts ADD CONSTRAINT parts_item FOREIGN KEY (item_id) REFERENCES items (id);
ALTER TABLE parts
  DROP INDEX parts_upc,
  DROP COLUMN name, DROP COLUMN brand, DROP COLUMN part_number, DROP COLUMN type_id, DROP COLUMN upc;
ALTER TABLE items DROP COLUMN from_part_id;
