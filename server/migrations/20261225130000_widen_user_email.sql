-- Emails can now be changed on Settings: room for longer addresses (the old app allowed
-- 32 characters), and one account per email. The column's collation ignores case, so
-- "Me@x.com" and "me@x.com" count as the same address.
ALTER TABLE users MODIFY email_address VARCHAR(255) NOT NULL;
ALTER TABLE users ADD UNIQUE KEY users_email (email_address);
