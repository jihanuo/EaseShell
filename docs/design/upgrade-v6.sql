BEGIN IMMEDIATE;
-- Only explicitly saved locations, layouts, snippets and user preferences.
CREATE TABLE workspace_item (
  id TEXT PRIMARY KEY,
  data TEXT NOT NULL CHECK(length(data) BETWEEN 1 AND 262144)
) STRICT;
PRAGMA user_version=6;
COMMIT;
