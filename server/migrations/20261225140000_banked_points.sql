-- Points from finished chores that a cleanup deleted (Settings → Database). A person's
-- total is banked_points plus the points of their finished chores still in `chores`.
ALTER TABLE users ADD COLUMN banked_points INT NOT NULL DEFAULT 0;
