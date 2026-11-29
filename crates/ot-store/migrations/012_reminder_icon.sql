-- 012_reminder_icon.sql — a reminder's own header icon (FEAT-0091,
-- docs/specs/reminders.md §9 and §10, docs/specs/toast.md §8.1).
--
-- 011 gave a reminder its own picture, accent and sound; this is the fourth:
-- an icon for the toast's header, from the libraries like a template's icon
-- (010). NULL is the type's icon, then the app's own. It references the same
-- `asset` table, so removing an entry clears every reminder's reference in the
-- same statement, and "in use" can see it.
ALTER TABLE reminder ADD COLUMN icon_id TEXT REFERENCES asset(sha256) ON DELETE SET NULL;
