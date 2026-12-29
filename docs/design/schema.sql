-- Design baseline for a new database only. Enable foreign keys on each connection.
PRAGMA foreign_keys = ON;
BEGIN IMMEDIATE;
CREATE TABLE host_group (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL UNIQUE CHECK(length(trim(name)) > 0)
) STRICT;
CREATE TABLE host (
  id TEXT PRIMARY KEY NOT NULL,
  group_id TEXT REFERENCES host_group(id) ON DELETE SET NULL,
  label TEXT NOT NULL CHECK(length(trim(label)) > 0),
  address TEXT NOT NULL CHECK(length(trim(address)) > 0),
  port INTEGER NOT NULL DEFAULT 22 CHECK(port BETWEEN 1 AND 65535),
  username TEXT NOT NULL CHECK(length(username) > 0),
  auth_method TEXT NOT NULL CHECK(auth_method IN ('password','key')),
  desktop_key_path TEXT CHECK(desktop_key_path IS NULL OR auth_method='key'),
  production INTEGER NOT NULL DEFAULT 0 CHECK(production IN (0,1)),
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision > 0)
) STRICT;
CREATE INDEX host_by_group ON host(group_id,label);
CREATE TABLE host_trust (
  address TEXT NOT NULL,
  port INTEGER NOT NULL CHECK(port BETWEEN 1 AND 65535),
  algorithm TEXT NOT NULL,
  public_key BLOB NOT NULL CHECK(length(public_key)>0),
  verified_ms INTEGER NOT NULL CHECK(verified_ms>=0),
  PRIMARY KEY(address,port)
) STRICT;
CREATE TABLE preferences (
  id INTEGER PRIMARY KEY CHECK(id=1),
  theme TEXT NOT NULL DEFAULT 'dark' CHECK(theme IN ('system','light','dark')),
  density TEXT NOT NULL DEFAULT 'normal' CHECK(density IN ('normal','compact')),
  terminal_theme TEXT NOT NULL DEFAULT 'auto',
  language TEXT NOT NULL DEFAULT 'zh-CN' CHECK(language IN ('zh-CN','en')),
  ui_size INTEGER NOT NULL DEFAULT 15 CHECK(ui_size BETWEEN 14 AND 18),
  terminal_size INTEGER NOT NULL DEFAULT 16 CHECK(terminal_size BETWEEN 12 AND 28)
) STRICT;
INSERT INTO preferences(id) VALUES(1);
CREATE TABLE pending_write (
  task_id TEXT PRIMARY KEY NOT NULL,
  started_ms INTEGER NOT NULL CHECK(started_ms>=0)
) STRICT;
PRAGMA user_version = 3;
COMMIT;
