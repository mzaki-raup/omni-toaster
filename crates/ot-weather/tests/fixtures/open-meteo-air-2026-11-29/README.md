# Open-Meteo air-quality and visibility responses, captured 2026-11-29

Raw, unedited, from `https://air-quality-api.open-meteo.com/v1/air-quality` and
`https://api.open-meteo.com/v1/forecast` with `Invoke-WebRequest` (FEAT-0074,
ADR-025). The places are public cities — Kuala Lumpur, Kuching, Delhi — never a
user's own location. A change in the live shape means a new dated capture beside
these and a `docs/GOTCHAS.md` entry, not an edit of these files.

| File | Request (after the host's path) | Shows |
|---|---|---|
| `KL-air-quality.json` | `?latitude=3.14&longitude=101.69&current=pm2_5,pm10,european_aqi&timezone=GMT` | HTTP 200; PM2.5 **22.8 µg/m³**, EAQI 48 — clear of the 35 threshold, under drizzle |
| `Kuching-air-quality.json` | same, 1.55 / 110.34 | PM2.5 **4.2 µg/m³** — clean air |
| `Delhi-air-quality.json` | same, 28.61 / 77.21 | PM2.5 **72.6 µg/m³** — hazy, well over the threshold |
| `KL-visibility.json`, `Kuching-visibility.json`, `Delhi-visibility.json` | `…/v1/forecast?latitude=…&longitude=…&current=temperature_2m,weather_code,visibility&timezone=GMT` | Visibility 2,780 m in Kuala Lumpur's drizzle (code 55), 5,760 m in Kuching's drizzle (51) and **7,600 m under Delhi's clear code 0** — the reason visibility was rejected as a haze proxy: rain lowers it and haze does not |

The air-quality answer has `current_units` (`pm2_5` and `pm10` in `μg/m³`,
`european_aqi` in `EAQI`) and its own `utc_offset_seconds`; the request asks
`timezone=GMT` like the forecast's, so the answers are directly comparable. No
key, no account, and the same JSON-and-error shape as the forecast.
