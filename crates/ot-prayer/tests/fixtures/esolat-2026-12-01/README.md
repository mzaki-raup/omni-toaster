# e-Solat responses, captured 2026-12-01

What e-Solat does with a `period=duration` range at the year's end, in both of
its states on the same day ([ADR-018](../../../../../docs/08-decisions.md)'s
amendment, BUG-0023). Kept exactly as the server sent them. Captured at 15:32
Malaysian time from
`https://www.e-solat.gov.my/index.php?r=esolatApi/takwimsolat&period=duration`
with `User-Agent: OmniToaster/0.34.0`, the dates in a POST body.

| File | Request | Answer |
|---|---|---|
| `WLY01-duration-across-year-http500-body.txt` | `zone=WLY01`, `datestart=2026-12-01&dateend=2027-01-31` | **500**, `Content-Type: application/json`, an HTML body — January 2027 is published for this zone |
| `WLY01-duration-january.json` | `zone=WLY01`, `datestart=2027-01-01&dateend=2027-01-31` | 200, `OK!`, 1–31 January 2027 |
| `SGR01-duration-across-year-stops-at-31-december.json` | `zone=SGR01`, `datestart=2026-12-01&dateend=2027-01-31` | 200, `OK!`, 1–31 December 2026 only — January 2027 is not published for this zone |
| `SGR01-duration-january-no-record.json` | `zone=SGR01`, `datestart=2027-01-01&dateend=2027-01-31` | 200, `status: "NO_RECORD!"` |

The same day, `JHR01`, `KDH01`, `PNG01`, `SBH07` and `SWK08` answered a request
for 1–2 January 2027 with days, as `WLY01` did; those answers were not kept.
`WLY01` answered 1–31 December 2026 alone with 31 days, and
`2026-12-01`–`2027-01-01` and `2026-12-20`–`2027-01-10` with HTTP 500 too.

Do not edit these files. When the live format changes, capture a new dated
folder beside this one and record the change in `docs/GOTCHAS.md` under
"Prayer Times and JAKIM".
