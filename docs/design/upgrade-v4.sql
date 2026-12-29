-- Keep the old table intact until every profile has passed the new constraints.
BEGIN IMMEDIATE;
CREATE TABLE host_v4 (
  id TEXT PRIMARY KEY NOT NULL,
  group_id TEXT REFERENCES host_group(id) ON DELETE SET NULL,
  label TEXT NOT NULL CHECK(length(trim(label)) > 0),
  address TEXT NOT NULL CHECK(length(trim(address)) > 0),
  port INTEGER NOT NULL DEFAULT 22 CHECK(port BETWEEN 1 AND 65535),
  username TEXT NOT NULL CHECK(length(username)>0),
  auth_method TEXT NOT NULL CHECK(auth_method IN ('password','key','agent')),
  desktop_key_path TEXT CHECK(desktop_key_path IS NULL OR auth_method='key'),
  agent_id TEXT CHECK((agent_id IS NOT NULL)=(auth_method='agent')),
  agent_label TEXT,
  production INTEGER NOT NULL DEFAULT 0 CHECK(production IN (0,1)),
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision > 0),
  pinned INTEGER NOT NULL DEFAULT 0 CHECK(pinned IN (0,1)),
  last_used INTEGER NOT NULL DEFAULT 0
) STRICT;
INSERT INTO host_v4(id,group_id,label,address,port,username,auth_method,desktop_key_path,production,revision)
SELECT id,group_id,label,address,port,username,auth_method,desktop_key_path,production,revision FROM host;
DROP TABLE host;
ALTER TABLE host_v4 RENAME TO host;
CREATE INDEX host_by_group ON host(group_id,label);
CREATE UNIQUE INDEX host_label ON host(label COLLATE NOCASE);
UPDATE preferences SET terminal_theme=replace(terminal_theme,'kumo-','ease-') WHERE terminal_theme IN ('kumo-light','kumo-dark');
PRAGMA user_version=4;
COMMIT;
