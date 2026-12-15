PRAGMA foreign_keys=ON;
CREATE TABLE profiles (
 id TEXT PRIMARY KEY CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
 revision INTEGER NOT NULL CHECK(revision>=1),
 state TEXT NOT NULL CHECK(json_valid(state) AND json_type(state)='object'),
 updated_at TEXT NOT NULL,
 UNIQUE(id,revision)
) STRICT;
CREATE TABLE revisions (
 profile_id TEXT NOT NULL REFERENCES profiles(id),
 revision INTEGER NOT NULL CHECK(revision>=1),
 state TEXT NOT NULL CHECK(json_valid(state) AND json_type(state)='object'),
 source TEXT NOT NULL CHECK(source IN ('manual','pob','log','restore','backup')),
 evidence TEXT NOT NULL CHECK(length(evidence)<=256),
 observed_at TEXT NOT NULL,
 PRIMARY KEY(profile_id,revision)
) STRICT;
CREATE TABLE observations (
 profile_id TEXT NOT NULL REFERENCES profiles(id),
 event_id TEXT NOT NULL CHECK(length(event_id)=64 AND event_id NOT GLOB '*[^0-9a-f]*'),
 event TEXT NOT NULL CHECK(json_valid(event) AND json_type(event)='object'),
 disposition TEXT NOT NULL CHECK(disposition IN ('pending','applied','dismissed')),
 PRIMARY KEY(profile_id,event_id)
) STRICT;
PRAGMA user_version=1;
