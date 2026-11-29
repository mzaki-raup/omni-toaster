-- 011_reminder_media.sql — a reminder's own picture, accent and sound
-- (FEAT-0086, docs/specs/reminders.md §9 and §10, docs/specs/toast.md §8.1).
--
-- A reminder's type has a template (a category row) that supplies its built-in
-- text and default picture; this is what the reminder itself chose on top of it.
-- NULL is the type's default. image_id and sound_id reference the same asset
-- table as a template's, so removing a library entry clears every reminder's
-- reference in the same statement and "in use" can see it.
ALTER TABLE reminder ADD COLUMN image_id TEXT REFERENCES asset(sha256) ON DELETE SET NULL;
ALTER TABLE reminder ADD COLUMN accent_color TEXT;
ALTER TABLE reminder ADD COLUMN sound_mode TEXT;
ALTER TABLE reminder ADD COLUMN sound_id TEXT REFERENCES asset(sha256) ON DELETE SET NULL;
