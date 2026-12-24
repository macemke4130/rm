-- Recipes: a title, an optional link to where it came from, and formatted instructions
-- (headings, lists, bold, italic, links), cleaned by the server before storing (rich_text.rs).
CREATE TABLE recipes (
  id INT AUTO_INCREMENT PRIMARY KEY,
  title VARCHAR(120) NOT NULL,
  source VARCHAR(500) NULL,
  body TEXT NULL, -- up to 64 KB; the server allows 60,000 characters
  added_by ENUM('Risa','Mace') NOT NULL,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  INDEX recipes_title (title)
);
