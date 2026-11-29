-- 013_imsak_dhuha_templates.sql — a template for Imsak and for Dhuha
-- (FEAT-0087, docs/11-prayer-and-azan.md §1 and §9).
--
-- Both are optional prayers, hidden in Settings ▸ Prayer until switched on, and
-- each needs the template row every prayer has: custom text, icon, picture,
-- accent and sound, with NULL meaning the built-in. Their default sound is the
-- short chime, not the Azan (docs/11-prayer-and-azan.md §9): neither is a call to
-- prayer. The key never changes with the UI language; renaming one would need a
-- migration.
INSERT INTO category (kind, prayer_key) VALUES
    ('prayer', 'imsak'),
    ('prayer', 'dhuha');
