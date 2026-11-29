# Open-Meteo wind responses, captured 2026-11-29

Raw, unedited, from `https://api.open-meteo.com/v1/forecast` with
`Invoke-WebRequest` (FEAT-0092, ADR-026). The places are public cities — Kuala
Lumpur, Kuching, Wellington and Chicago — never a user's own location. A change
in the live shape means a new dated capture beside these and a
`docs/GOTCHAS.md` entry, not an edit of these files.

| File | Request (after `…/v1/forecast?`) | Shows |
|---|---|---|
| `KL-wind.json` | `latitude=3.14&longitude=101.69&current=temperature_2m,weather_code,wind_speed_10m&hourly=temperature_2m&past_hours=6&forecast_hours=1&timezone=GMT` | code 3 (overcast), wind **1.4 km/h** — calm |
| `Kuching-wind.json` | same, 1.55 / 110.34 | code 51 (drizzle), wind **0.8 km/h** — the drizzle the new class names |
| `Wellington-wind.json` | same, -41.29 / 174.78 | code 0 (clear), wind **38.1 km/h** — a clear but windy sky, over the 30 km/h threshold |
| `Chicago-wind.json` | same, 41.88 / -87.63 | code 3 (overcast), wind **7.9 km/h** — calm |

`current_units.wind_speed_10m` is `km/h` in the default unit set; the app asks
for no unit override. Wind is part of the forecast answer the app already
fetches, so windy needs no second request — unlike haze, which is the
air-quality service's (ADR-025).
