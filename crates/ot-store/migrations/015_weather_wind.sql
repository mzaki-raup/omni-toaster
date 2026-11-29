-- 015_weather_wind.sql — drizzle, downpour and windy weather (FEAT-0092, ADR-026).
--
-- The rain class is split: WMO drizzle is its own condition, the heavy rain and
-- violent shower codes another, and the rest rain. Windy has no weather code
-- either — it is the wind reading, kept beside the cached forecast so the pane
-- can say Windy offline, exactly as the PM2.5 of migration 014 is.
ALTER TABLE weather_cache ADD COLUMN wind_kmh REAL;

-- A template for each of the three new classes, seeded empty like the others:
-- NULL text, accent, picture and sound mean the built-in in the active language.
INSERT INTO category (kind, weather_key) VALUES
    ('weather', 'drizzle'),
    ('weather', 'downpour'),
    ('weather', 'windy');
