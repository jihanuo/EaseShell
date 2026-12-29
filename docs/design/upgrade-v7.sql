BEGIN IMMEDIATE;
-- Device preferences only. No clipboard data, terminal output or paths.
ALTER TABLE preferences ADD COLUMN behavior TEXT NOT NULL DEFAULT '{}' CHECK(length(behavior) BETWEEN 2 AND 4096);
PRAGMA user_version=7;
COMMIT;
