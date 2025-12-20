
# Create DATABASE
CREATE SCHEMA IF NOT EXISTS events;

CREATE TABLE events.tasks (
event_id   UUID PRIMARY KEY,
payload    TEXT NOT NULL,
event_type TEXT NOT NULL,
timestamp  BIGINT NOT NULL,
status     TEXT NOT NULL
);

CREATE INDEX idx_tasks_timestamp
ON events.tasks (timestamp);

CREATE INDEX idx_tasks_ts_event
ON events.tasks (timestamp, event_id);
