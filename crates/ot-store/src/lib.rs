//! SQLite, the numbered migrations and the content-addressed asset store.
//!
//! Every statement is parameterized; no SQL is built by string concatenation
//! (`docs/06-security-and-privacy.md`). A shipped migration is never edited — a
//! correction is a new migration, because an edit changes the schema of
//! databases that have already applied it and the runner cannot notice.
//!
//! See `docs/05-data-model-and-storage.md` for the schema and
//! `docs/03-architecture.md` for where this crate sits.

pub mod assets;
pub mod builtin;
pub mod library;
pub mod location;
pub mod prayer;
pub mod reminders;
pub mod weather;

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension as _, params};

/// The migrations, in order, embedded so a portable exe carries its own schema.
///
/// The number is the `PRAGMA user_version` the migration takes the database to.
/// Adding one here is the whole of registering it.
const MIGRATIONS: &[(i64, &str, &str)] = &[
    (
        1,
        "001_init.sql",
        include_str!("../migrations/001_init.sql"),
    ),
    (
        2,
        "002_asset_label.sql",
        include_str!("../migrations/002_asset_label.sql"),
    ),
    (
        3,
        "003_locale_keys.sql",
        include_str!("../migrations/003_locale_keys.sql"),
    ),
    (
        4,
        "004_jakim.sql",
        include_str!("../migrations/004_jakim.sql"),
    ),
    (
        5,
        "005_prayer_templates.sql",
        include_str!("../migrations/005_prayer_templates.sql"),
    ),
    (
        6,
        "006_prayer_sound.sql",
        include_str!("../migrations/006_prayer_sound.sql"),
    ),
    (
        7,
        "007_jumuah.sql",
        include_str!("../migrations/007_jumuah.sql"),
    ),
    (
        8,
        "008_weather_templates.sql",
        include_str!("../migrations/008_weather_templates.sql"),
    ),
    (
        9,
        "009_weather_place.sql",
        include_str!("../migrations/009_weather_place.sql"),
    ),
    (
        10,
        "010_template_icon.sql",
        include_str!("../migrations/010_template_icon.sql"),
    ),
    (
        11,
        "011_reminder_media.sql",
        include_str!("../migrations/011_reminder_media.sql"),
    ),
    (
        12,
        "012_reminder_icon.sql",
        include_str!("../migrations/012_reminder_icon.sql"),
    ),
    (
        13,
        "013_imsak_dhuha_templates.sql",
        include_str!("../migrations/013_imsak_dhuha_templates.sql"),
    ),
    (
        14,
        "014_weather_haze.sql",
        include_str!("../migrations/014_weather_haze.sql"),
    ),
    (
        15,
        "015_weather_wind.sql",
        include_str!("../migrations/015_weather_wind.sql"),
    ),
];

/// The schema version this build migrates to: the last migration's number.
pub const SCHEMA_VERSION: i64 = 15;

/// The database file, relative to the data root.
const DB_RELATIVE_PATH: &str = "data/omnitoaster.db";

/// Why the store could not be opened or migrated.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("the database {} could not be opened: {source}", path.display())]
    Open {
        path: PathBuf,
        source: rusqlite::Error,
    },

    #[error("migration {number} ({name}) failed: {source}")]
    Migration {
        number: i64,
        name: &'static str,
        source: rusqlite::Error,
    },

    /// The database is newer than this build understands. Carrying on would
    /// risk writing data an older schema cannot represent, so the caller is
    /// expected to tell the user to update rather than to continue.
    #[error(
        "the database is at schema version {found} but this build only knows {known}; \
         update OmniToaster"
    )]
    FromTheFuture { found: i64, known: i64 },

    #[error("a query failed: {0}")]
    Query(#[from] rusqlite::Error),
}

/// An open database with its migrations applied.
///
/// `Debug` prints the schema version and nothing else: a `Connection` has no
/// useful debug form, and the contents are the user's reminders, which should
/// not reach a log line or a crash report by accident
/// (`docs/06-security-and-privacy.md`).
pub struct Store {
    conn: Connection,
}

impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Store")
            .field("schema_version", &self.schema_version().ok())
            .finish_non_exhaustive()
    }
}

impl Store {
    /// Open `<root>/data/omnitoaster.db`, applying any outstanding migrations.
    ///
    /// `root` is the resolved data root, so the caller has already proved the
    /// folder is writable (`ot_core::paths`).
    pub fn open(root: &Path) -> Result<Self, StoreError> {
        let path = root.join(DB_RELATIVE_PATH);
        let conn = Connection::open(&path).map_err(|source| StoreError::Open {
            path: path.clone(),
            source,
        })?;
        Self::from_connection(conn)
    }

    /// Open an in-memory database, for tests.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory().map_err(|source| StoreError::Open {
            path: PathBuf::from(":memory:"),
            source,
        })?;
        Self::from_connection(conn)
    }

    fn from_connection(conn: Connection) -> Result<Self, StoreError> {
        // WAL survives a crash better and lets the scheduler read while the UI
        // writes. Foreign keys are off by default in SQLite, which would make
        // every ON DELETE clause in the schema decorative.
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", true)?;
        // A crash mid-write should cost the last transaction, not the file.
        conn.pragma_update(None, "synchronous", "NORMAL")?;

        let mut store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    /// Apply every migration the database has not seen, each in its own
    /// transaction, and move `user_version` with it.
    fn migrate(&mut self) -> Result<(), StoreError> {
        let current: i64 = self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;

        let known = MIGRATIONS.last().map_or(0, |(number, _, _)| *number);
        if current > known {
            return Err(StoreError::FromTheFuture {
                found: current,
                known,
            });
        }

        for (number, name, sql) in MIGRATIONS {
            if *number <= current {
                continue;
            }

            let tx = self.conn.transaction()?;
            tx.execute_batch(sql)
                .map_err(|source| StoreError::Migration {
                    number: *number,
                    name,
                    source,
                })?;
            // `pragma_update` cannot be parameterized — SQLite does not accept
            // a binding for a pragma value — so the number is formatted in.
            // It comes from this file's own constant table, never from input.
            tx.pragma_update(None, "user_version", *number)?;
            tx.commit()?;

            tracing::info!(migration = number, name, "applied migration");
        }

        Ok(())
    }

    /// The schema version the database is at.
    pub fn schema_version(&self) -> Result<i64, StoreError> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?)
    }

    /// Read a settings value.
    ///
    /// `settings.toml` is the source of truth for configuration; this table
    /// mirrors only what the scheduler must read inside a transaction
    /// (ADR-007).
    pub fn setting(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Write a settings value, replacing any previous one.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// The underlying connection, for the crates that own their own tables.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_schema_version_is_the_last_migrations_number() {
        assert_eq!(MIGRATIONS.last().map(|m| m.0), Some(SCHEMA_VERSION));
    }

    #[test]
    fn a_fresh_database_migrates_to_the_latest_version() {
        let store = Store::open_in_memory().expect("opens");
        assert_eq!(store.schema_version().expect("version"), 15);
    }

    #[test]
    fn every_table_the_spec_names_exists() {
        let store = Store::open_in_memory().expect("opens");
        let mut stmt = store
            .connection()
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .expect("prepare");
        let tables: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .expect("query")
            .filter_map(Result::ok)
            .collect();

        for expected in [
            "asset",
            "category",
            "location",
            "notification_log",
            "reminder",
            "settings",
            "snooze_log",
            "weather_cache",
            "jakim_prayer_cache",
        ] {
            assert!(
                tables.iter().any(|t| t == expected),
                "{expected} is missing; tables are {tables:?}"
            );
        }
    }

    #[test]
    fn migrating_twice_is_a_no_op() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");

        {
            let store = Store::open(dir.path()).expect("first open");
            store.set_setting("theme", "dark").expect("write");
            assert_eq!(store.schema_version().expect("version"), 15);
        }

        // Re-opening must not re-run 001 — which would fail on the existing
        // tables — and must leave the data alone.
        let store = Store::open(dir.path()).expect("second open");
        assert_eq!(store.schema_version().expect("version"), 15);
        assert_eq!(
            store.setting("theme").expect("read").as_deref(),
            Some("dark"),
            "re-opening must not touch existing data"
        );
    }

    #[test]
    fn a_version_1_database_gains_the_label_and_keeps_its_rows() {
        // The existing-database half of the migration test: a file built by
        // 001 alone, with an asset in it, opened by this build.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 1 file");
            conn.execute_batch(MIGRATIONS[0].2).expect("001");
            conn.pragma_update(None, "user_version", 1i64)
                .expect("version 1");
            conn.execute(
                "INSERT INTO asset (sha256, kind, relative_path, bytes, created_at) \
                 VALUES ('abc', 'image', 'assets/abc.png', 3, '2026-11-10')",
                [],
            )
            .expect("an old row");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let label: String = store
            .connection()
            .query_row("SELECT label FROM asset WHERE sha256 = 'abc'", [], |row| {
                row.get(0)
            })
            .expect("the old row is still there");
        assert_eq!(label, "", "an old row gets an empty label, not a failure");
    }

    #[test]
    fn a_version_2_database_gains_the_keys_and_keeps_its_rows() {
        // 003 on an existing database: a file built by 001 and 002, as
        // v0.11.0 left it, with a template and a reminder in it.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 2 file");
            conn.execute_batch(MIGRATIONS[0].2).expect("001");
            conn.execute_batch(MIGRATIONS[1].2).expect("002");
            conn.pragma_update(None, "user_version", 2i64)
                .expect("version 2");
            conn.execute(
                "INSERT INTO category (id, kind, custom_title) VALUES (1, 'prayer', 'Subuh')",
                [],
            )
            .expect("an old template");
            conn.execute(
                "INSERT INTO reminder (id, title, trigger_type, trigger_json, created_at, updated_at) \
                 VALUES (1, 'Old', 'at', '{}', '2026-11-10', '2026-11-10')",
                [],
            )
            .expect("an old reminder");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let conn = store.connection();

        let (title, key, lang): (String, Option<String>, Option<String>) = conn
            .query_row(
                "SELECT custom_title, prayer_key, authored_lang FROM category WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .expect("the old template is still there");
        assert_eq!((title.as_str(), key, lang), ("Subuh", None, None));

        let lang: Option<String> = conn
            .query_row(
                "SELECT authored_lang FROM reminder WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .expect("the old reminder is still there");
        assert_eq!(lang, None);

        // The built-in types arrived next to it, not over it.
        let types: i64 = conn
            .query_row(
                "SELECT count(*) FROM category WHERE kind = 'reminder' AND type_key IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .expect("count");
        assert_eq!(types, 12);
    }

    #[test]
    fn a_version_3_database_gains_the_prayer_cache_and_keeps_its_rows() {
        // 004 on an existing database: a file built by 001 to 003, as v0.12.0
        // left it, with a reminder in it.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 3 file");
            for migration in &MIGRATIONS[..3] {
                conn.execute_batch(migration.2)
                    .expect("an earlier migration");
            }
            conn.pragma_update(None, "user_version", 3i64)
                .expect("version 3");
            conn.execute(
                "INSERT INTO reminder (id, title, trigger_type, trigger_json, created_at, updated_at) \
                 VALUES (1, 'Old', 'at', '{}', '2026-11-10', '2026-11-10')",
                [],
            )
            .expect("an old reminder");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let conn = store.connection();
        let title: String = conn
            .query_row("SELECT title FROM reminder WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("the old reminder is still there");
        assert_eq!(title, "Old");
        let cached: i64 = conn
            .query_row("SELECT count(*) FROM jakim_prayer_cache", [], |row| {
                row.get(0)
            })
            .expect("the cache table exists and is empty");
        assert_eq!(cached, 0);
    }

    #[test]
    fn a_version_8_database_gives_the_weather_a_copy_of_the_prayer_place_and_its_cache() {
        // 009 on an existing database (FEAT-0072): the file as v0.19.0 left it, with a
        // prayer place and the weather cached for it.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 8 file");
            for migration in &MIGRATIONS[..8] {
                conn.execute_batch(migration.2)
                    .expect("an earlier migration");
            }
            conn.pragma_update(None, "user_version", 8i64)
                .expect("version 8");
            conn.execute(
                "INSERT INTO location (id, name, lat, lon, tz, country_code, source, updated_at)                  VALUES (1, 'Kuala Lumpur', 3.15, 101.69, 'Asia/Kuala_Lumpur', 'MY', 'manual', '2026-11-26T00:00:00Z')",
                [],
            )
            .expect("a prayer place");
            conn.execute(
                "INSERT INTO weather_cache (location_id, fetched_at, payload_json)                  VALUES (1, '2026-11-26T01:00:00Z', '{}')",
                [],
            )
            .expect("cached weather");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let prayer = store.location().expect("reads").expect("the prayer place");
        let weather = store
            .weather_location()
            .expect("reads")
            .expect("the weather place");
        assert_eq!(prayer.name, "Kuala Lumpur");
        assert_eq!(
            (weather.name.as_str(), weather.latitude, weather.longitude),
            ("Kuala Lumpur", 3.15, 101.69),
            "the weather place starts as a copy"
        );
        assert!(
            store.weather().expect("reads").is_some(),
            "the cached weather moved to the weather place and was kept"
        );
    }

    #[test]
    fn a_version_9_database_gains_the_icon_column_and_keeps_its_templates() {
        // 010 on an existing database (FEAT-0088): the file as v0.22.0 left it, with a
        // prayer's template that already names a picture.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 9 file");
            for migration in &MIGRATIONS[..9] {
                conn.execute_batch(migration.2)
                    .expect("an earlier migration");
            }
            conn.pragma_update(None, "user_version", 9i64)
                .expect("version 9");
            conn.execute(
                "INSERT INTO asset (sha256, kind, relative_path, bytes, created_at, label) \
                 VALUES ('aa', 'image', 'assets/aa.png', 1, '2026-11-28T00:00:00Z', 'Mosque')",
                [],
            )
            .expect("a picture");
            conn.execute(
                "UPDATE category SET custom_title = 'Subuh', image_id = 'aa' WHERE prayer_key = 'fajr'",
                [],
            )
            .expect("a customised template");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let fajr = store
            .template_for_prayer("fajr")
            .expect("reads")
            .expect("there");
        assert_eq!(fajr.custom_title.as_deref(), Some("Subuh"), "kept");
        assert_eq!(fajr.image.as_deref(), Some("assets/aa.png"), "kept");
        assert_eq!(fajr.icon, None, "and no icon until one is chosen");
    }

    #[test]
    fn a_version_10_database_gains_the_reminder_media_and_keeps_its_reminders() {
        // 011 on an existing database (FEAT-0086): the file as v0.24.0 left it, with a
        // reminder of its own.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 10 file");
            for migration in &MIGRATIONS[..10] {
                conn.execute_batch(migration.2)
                    .expect("an earlier migration");
            }
            conn.pragma_update(None, "user_version", 10i64)
                .expect("version 10");
            conn.execute(
                "INSERT INTO reminder (id, title, authored_lang, trigger_type, trigger_json, \
                 created_at, updated_at) \
                 VALUES (5, 'Bayar bil', 'ms-MY', 'at', \
                 '{\"kind\":\"at\",\"at\":\"2026-12-25T09:00:00\"}', \
                 'now', 'now')",
                [],
            )
            .expect("a reminder");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let reminder = store.reminder(5).expect("reads").expect("kept");
        assert_eq!(reminder.draft.title, "Bayar bil", "kept");
        assert_eq!(
            reminder.draft.image, None,
            "and no picture until one is chosen"
        );
        assert_eq!(reminder.draft.sound_mode, None, "and silence");
    }

    #[test]
    fn a_version_11_database_gains_the_reminder_icon_and_keeps_its_reminder() {
        // 012 on an existing database (FEAT-0091): the file as v0.26.0 left it, its
        // reminder with a picture, an accent and a sound of its own.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 11 file");
            for migration in &MIGRATIONS[..11] {
                conn.execute_batch(migration.2)
                    .expect("an earlier migration");
            }
            conn.pragma_update(None, "user_version", 11i64)
                .expect("version 11");
            conn.execute(
                "INSERT INTO asset (sha256, kind, relative_path, bytes, created_at) \
                 VALUES ('abc', 'image', 'assets/bill.png', 10, 'now')",
                [],
            )
            .expect("an asset");
            conn.execute(
                "INSERT INTO reminder (id, title, authored_lang, image_id, accent_color, \
                 sound_mode, trigger_type, trigger_json, created_at, updated_at) \
                 VALUES (5, 'Bayar bil', 'ms-MY', 'abc', '#112233', 'chime', 'at', \
                 ?1, 'now', 'now')",
                [r#"{"kind":"at","at":"2026-12-25T09:00:00"}"#],
            )
            .expect("a reminder");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let reminder = store.reminder(5).expect("reads").expect("kept");
        assert_eq!(reminder.draft.title, "Bayar bil", "kept");
        assert_eq!(
            reminder.draft.image.as_deref(),
            Some("assets/bill.png"),
            "its picture is kept"
        );
        assert_eq!(
            reminder.draft.accent_color.as_deref(),
            Some("#112233"),
            "its accent is kept"
        );
        assert_eq!(
            reminder.draft.sound_mode.as_deref(),
            Some("chime"),
            "its sound is kept"
        );
        assert_eq!(
            reminder.draft.icon, None,
            "and the type's icon until one is chosen"
        );
    }

    #[test]
    fn a_version_12_database_gains_an_imsak_and_a_dhuha_template_and_keeps_its_own() {
        // 013 on an existing database (FEAT-0087): the file as v0.28.0 left it, its
        // Fajr template carrying the user's own title.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 12 file");
            for migration in &MIGRATIONS[..12] {
                conn.execute_batch(migration.2)
                    .expect("an earlier migration");
            }
            conn.pragma_update(None, "user_version", 12i64)
                .expect("version 12");
            conn.execute(
                "UPDATE category SET custom_title = 'Bangun Subuh' WHERE prayer_key = 'fajr'",
                [],
            )
            .expect("a template of the user's");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let fajr = store
            .template_for_prayer("fajr")
            .expect("reads")
            .expect("there");
        assert_eq!(fajr.custom_title.as_deref(), Some("Bangun Subuh"), "kept");
        for prayer in ["imsak", "dhuha"] {
            let template = store
                .template_for_prayer(prayer)
                .expect("reads")
                .unwrap_or_else(|| panic!("{prayer} has no template"));
            assert_eq!(template.custom_title, None, "{prayer}: the built-in text");
            assert_eq!(template.sound_mode, None, "{prayer}: the default sound");
        }
    }

    #[test]
    fn a_version_13_database_gains_haze_and_keeps_its_fog_template_and_cache() {
        // 014 on an existing database (FEAT-0074): the file as v0.29.0 left it, its
        // Fog template carrying the user's own title and a cached answer.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 13 file");
            for migration in &MIGRATIONS[..13] {
                conn.execute_batch(migration.2)
                    .expect("an earlier migration");
            }
            conn.pragma_update(None, "user_version", 13i64)
                .expect("version 13");
            conn.execute(
                "UPDATE category SET custom_title = 'Kabut tebal' WHERE weather_key = 'fog'",
                [],
            )
            .expect("a template of the user's");
            conn.execute(
                "INSERT INTO location (id, name, lat, lon, tz, source, updated_at)                  VALUES (2, 'Kuala Lumpur', 3.14, 101.69, 'Asia/Kuala_Lumpur', 'manual', 'now')",
                [],
            )
            .expect("the weather place");
            conn.execute(
                "INSERT INTO weather_cache (location_id, fetched_at, payload_json)                  VALUES (2, '2026-11-29T10:00:00Z', '   ')",
                [],
            )
            .expect("a cached answer");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let fog = store
            .template_for_weather("fog")
            .expect("reads")
            .expect("there");
        assert_eq!(fog.custom_title.as_deref(), Some("Kabut tebal"), "kept");
        let hazy = store
            .template_for_weather("hazy")
            .expect("reads")
            .expect("a hazy template");
        assert_eq!(hazy.custom_title, None, "the built-in text");
        let cached = store.weather().expect("reads").expect("the cache is kept");
        assert_eq!(cached.payload_json, "   ");
        assert_eq!(cached.pm2_5, None, "and no reading until one is fetched");
    }

    #[test]
    fn a_version_14_database_gains_the_three_new_weather_classes_and_keeps_its_cache() {
        // 015 on an existing database (FEAT-0092): the file as v0.30.0 left it, its
        // hazily template's text and a cached answer with its PM2.5.
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        {
            let conn =
                Connection::open(dir.path().join(DB_RELATIVE_PATH)).expect("a version 14 file");
            for migration in &MIGRATIONS[..14] {
                conn.execute_batch(migration.2)
                    .expect("an earlier migration");
            }
            conn.pragma_update(None, "user_version", 14i64)
                .expect("version 14");
            conn.execute(
                "UPDATE category SET custom_title = 'Jerebu tebal' WHERE weather_key = 'hazy'",
                [],
            )
            .expect("a template of the user's");
            conn.execute(
                "INSERT INTO location (id, name, lat, lon, tz, source, updated_at)                  VALUES (2, 'Kuala Lumpur', 3.14, 101.69, 'Asia/Kuala_Lumpur', 'manual', 'now')",
                [],
            )
            .expect("the weather place");
            conn.execute(
                "INSERT INTO weather_cache (location_id, fetched_at, payload_json, pm2_5)                  VALUES (2, '2026-11-29T10:00:00Z', '{}', 22.8)",
                [],
            )
            .expect("a cached answer");
        }

        let store = Store::open(dir.path()).expect("migrates");
        assert_eq!(store.schema_version().expect("version"), 15);
        let hazy = store
            .template_for_weather("hazy")
            .expect("reads")
            .expect("there");
        assert_eq!(hazy.custom_title.as_deref(), Some("Jerebu tebal"), "kept");
        for class in ["drizzle", "downpour", "windy"] {
            let template = store
                .template_for_weather(class)
                .expect("reads")
                .unwrap_or_else(|| panic!("{class} has no template"));
            assert_eq!(template.custom_title, None, "{class}: the built-in text");
        }
        let cached = store.weather().expect("reads").expect("the cache is kept");
        assert_eq!(cached.pm2_5, Some(22.8));
        assert_eq!(cached.wind_kmh, None, "and no wind until one is fetched");
    }

    #[test]
    fn a_fresh_database_has_no_weather_place_until_a_place_is_saved() {
        let store = Store::open_in_memory().expect("opens");
        assert_eq!(store.weather_location().expect("reads"), None);
        assert_eq!(store.location().expect("reads"), None);
    }

    #[test]
    fn a_fresh_database_has_every_built_in_reminder_type_once() {
        let store = Store::open_in_memory().expect("opens");
        let mut stmt = store
            .connection()
            .prepare(
                "SELECT type_key FROM category WHERE kind = 'reminder' \
                 AND custom_title IS NULL AND custom_body IS NULL ORDER BY id",
            )
            .expect("prepare");
        let keys: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows");
        assert_eq!(
            keys,
            [
                "reminder-event",
                "reminder-task",
                "reminder-anniversary",
                "reminder-fatigue-eye",
                "reminder-fatigue-posture",
                "reminder-fatigue-hydration",
                "reminder-fatigue-work-hours",
                "reminder-timer",
                "reminder-alarm",
                "reminder-payment",
                "reminder-appointment",
                "reminder-custom",
            ]
        );

        // A key is one template: a second row with it is refused.
        let duplicate = store.connection().execute(
            "INSERT INTO category (kind, type_key) VALUES ('reminder', 'reminder-alarm')",
            [],
        );
        assert!(duplicate.is_err(), "a second reminder-alarm template");
    }

    #[test]
    fn a_settings_value_round_trips_and_overwrites() {
        let store = Store::open_in_memory().expect("opens");

        assert_eq!(store.setting("language").expect("read"), None);

        store.set_setting("language", "ms-MY").expect("write");
        assert_eq!(
            store.setting("language").expect("read").as_deref(),
            Some("ms-MY")
        );

        store.set_setting("language", "en-US").expect("overwrite");
        assert_eq!(
            store.setting("language").expect("read").as_deref(),
            Some("en-US"),
            "a second write should replace, not duplicate or fail"
        );
    }

    #[test]
    fn a_database_from_the_future_is_refused_rather_than_used() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("data")).expect("mkdir");
        let path = dir.path().join(DB_RELATIVE_PATH);

        {
            let conn = Connection::open(&path).expect("open");
            conn.pragma_update(None, "user_version", 99i64)
                .expect("set version");
        }

        let error = Store::open(dir.path()).expect_err("must refuse");
        assert!(
            matches!(
                error,
                StoreError::FromTheFuture {
                    found: 99,
                    known: 15
                }
            ),
            "got {error:?}"
        );
        // The message has to tell the user what to do about it.
        assert!(error.to_string().contains("update"), "{error}");
    }

    #[test]
    fn foreign_keys_are_enforced() {
        // Without `PRAGMA foreign_keys = ON` every ON DELETE clause in the
        // schema is decorative, and SQLite defaults it off.
        let store = Store::open_in_memory().expect("opens");
        let result = store.connection().execute(
            "INSERT INTO snooze_log (reminder_id, snoozed_until, count) VALUES (?1, ?2, ?3)",
            params![424242, "2026-11-08T13:00:00+08:00", 1],
        );
        assert!(
            result.is_err(),
            "a snooze for a reminder that does not exist should be refused"
        );
    }

    #[test]
    fn deleting_a_reminder_cascades_to_its_snoozes() {
        let store = Store::open_in_memory().expect("opens");
        let conn = store.connection();

        conn.execute(
            "INSERT INTO reminder (id, title, trigger_type, trigger_json, created_at, updated_at) \
             VALUES (1, ?1, 'at', '{}', ?2, ?2)",
            params!["Pay the bill", "2026-11-08T13:00:00+08:00"],
        )
        .expect("insert reminder");
        conn.execute(
            "INSERT INTO snooze_log (reminder_id, snoozed_until, count) VALUES (1, ?1, 1)",
            params!["2026-11-08T14:00:00+08:00"],
        )
        .expect("insert snooze");

        conn.execute("DELETE FROM reminder WHERE id = 1", [])
            .expect("delete");

        let remaining: i64 = conn
            .query_row("SELECT count(*) FROM snooze_log", [], |row| row.get(0))
            .expect("count");
        assert_eq!(remaining, 0, "the snooze row should have gone with it");
    }

    #[test]
    fn strict_tables_reject_a_wrong_type() {
        // The schema declares STRICT, which is the difference between a typo
        // being caught and a text value living in an INTEGER column for ever.
        let store = Store::open_in_memory().expect("opens");
        let result = store.connection().execute(
            "INSERT INTO asset (sha256, kind, relative_path, bytes, created_at) \
             VALUES ('abc', 'image', 'assets/images/abc.png', 'not a number', ?1)",
            params!["2026-11-08T13:00:00+08:00"],
        );
        assert!(
            result.is_err(),
            "STRICT should reject a text value in bytes"
        );
    }
}
