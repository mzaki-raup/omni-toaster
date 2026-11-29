-- 014_weather_haze.sql — hazy weather (FEAT-0074, docs/specs/weather.md §4 and
-- §5, ADR-025).
--
-- Haze is a seventh condition with no WMO weather code: it is the PM2.5 from
-- Open-Meteo's air-quality service, at or over the threshold. The reading is
-- kept beside the cached forecast so the Weather pane can still say "Hazy"
-- offline, and a row with no reading is no information, never haze.
ALTER TABLE weather_cache ADD COLUMN pm2_5 REAL;

-- The condition's own template row, sealed empty like the six of migration 008's
-- kind: NULL title, message, accent, picture and sound mean the built-in text
-- and picture in the active language. weather_key exists since migration 003.
INSERT INTO category (kind, weather_key) VALUES ('weather', 'hazy');
