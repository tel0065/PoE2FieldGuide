-- Version 1 to 2. Run only inside the storage migration transaction.
CREATE TABLE planner_snapshots (
 key TEXT PRIMARY KEY CHECK(length(key)=64 AND key NOT GLOB '*[^0-9a-f]*'),
 payload TEXT NOT NULL CHECK(json_valid(payload) AND json_type(payload)='object')
) STRICT;
ALTER TABLE profiles ADD COLUMN planner_key TEXT REFERENCES planner_snapshots(key);
ALTER TABLE revisions ADD COLUMN planner_key TEXT REFERENCES planner_snapshots(key);
