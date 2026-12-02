# OmniToaster — implementation checklist

States: `Completed` · `In-Progress` · `Pending`. Update a line only after the work is verified (checks pass and the feature was exercised in the running app), then commit and push.

The rows come from the Key Deliverables of each phase in `PROPOSAL.md` §13; the
exit criteria under each heading are that phase's own, and no row in a phase may
read `Completed` until they all hold. The work itself, by id, is in
[TASKS.md](TASKS.md).

Last updated: 2026-12-02

## Planning
> **Done when:** the scaffolding and the specifications describe OmniToaster and point only at files that exist; no reference to the HyperStack project remains.

| Item | State | Notes |
|---|---|---|
| Proposal reviewed and stakeholder questions answered | Completed | `PROPOSAL.md` §16; version 1.0, 2026-11-08 |
| Proposal structure repaired (section numbering, dangling references) | Completed | Duplicate §12–§14 renumbered to §15–§17; §15, §17, §18, §9.7 and one §10 reference resolved |
| Agent scaffolding realigned off HyperStack | Completed | `.claude/` — 33 files: 11 rewritten, 20 edited, `async-and-jobs.md` → `threads-and-scheduling.md` and `spec-tool.md` → `spec-area.md`, new `rules/i18n.md`. The phantom skills table is gone; the commands are the mechanism |
| Root documents and work ledger realigned | Completed | `CLAUDE.md`, `README.md`, `docs/TASKS.md`, `docs/CHECKLIST.md`, `docs/GOTCHAS.md`, `docs/CHANGELOG.md` |
| Numbered specifications written (`docs/01`–`docs/11`) | Completed | Includes the ADR log with ADR-001–012 |
| Per-area specifications written (`docs/specs/`) | Completed | `toast`, `reminders`, `weather`, `announcements`, `tray-and-settings`, `supervisor`, `updater` |
| CI workflows and scripts renamed to the OmniToaster asset contract | Completed | `.forgejo/`, `.github/`, `scripts/`; all YAML and all six scripts parse. Not executed — the workflows can only run on a push |
| Screenshot procedure written | Completed | `docs/screenshots/README.md`; no images yet, no code to photograph |
| Every cross-reference resolves | Completed | Repo-wide link check over every `*.md`: zero broken relative links. Marker grep clean apart from prose that deliberately names what was removed |

## Phase 0 — Foundation
> **Exit criteria:** the app starts in English and in Malay, writes a log, the locale key parity check passes, and CI is green.
>
> **All four hold as of 2026-11-08.** The app starts in English and in Malay
> and renders its startup errors in each; it writes a rotating log; the locale
> parity check passes, and now runs inside `--self-test` as well as in the unit
> tests; and CI is green. v0.1.0 and v0.2.0 are published and
> `scripts/verify-release.ps1` verifies them.
>
> One caveat that is not an exit criterion but should not be lost: BUG-0001 is
> open and `Blocked` on the owner — the forge intermittently stops creating
> workflow runs, which makes the mandated branch → CI green → merge flow
> unreliable rather than wrong.

| Item | State | Notes |
|---|---|---|
| Repository and `docs/` skeleton | Completed | `docs/` complete; the Cargo workspace and all eleven crates build — FEAT-0001 (thirteen today: `ot-net` and `ot-update` joined later) |
| `CLAUDE.md` | Completed | Realigned, and `.claude/rules/` has landed — every link resolves |
| Cargo workspace skeleton | Completed | FEAT-0001. 11 members, `cargo fmt`/`clippy -D warnings`/`test --locked -j 4`/`deny check` all green; `OmniToaster.exe` builds at 223 KB and prints its version; no dynamic CRT imports, so `+crt-static` is confirmed |
| CI skeleton | Completed | FEAT-0007. `ci.yml` green on every branch push that the forge dispatched; `release.yml` published v0.1.0 (run 14) and v0.2.0 (run 18), both verified by `scripts/verify-release.ps1`. BUG-0001 is **open** — the forge stops creating runs intermittently, three times on 2026-11-08 |
| App icon | Completed | FEAT-0010. Master plus seven generated sizes and a seven-entry `.ico`, embedded in the exe with its version metadata; small sizes sharpened and inspected visually |
| `--self-test` and the command line | Completed | FEAT-0006. Six checks, one flushed line each, name before verdict so an abort still names the dying check; `--help` in both languages; an unknown flag is named rather than ignored. 14 tests in the binary, 7 of them driving the real exe |
| Logging | Completed | FEAT-0003. `tracing` + `tracing-appender`, daily rotation, 14-day retention swept at startup, `--log-level` override; verified in the app |
| Panic hook | Completed | FEAT-0003. Crash report with version, OS, message, location and the last 200 log lines, data folder redacted; verified in the app with a debug-only `--panic-now` |
| Portable path resolution with writability check | Completed | FEAT-0002. `ot-core::paths`; 17 tests green; verified in the app both ways — the subtree appears under a scratch `--data-dir`, and a genuinely ACL-denied folder is reported with its OS cause, exits 1 and creates nothing |
| Fluent setup with both `.ftl` files | Completed | FEAT-0004. 16 tests including key parity, prefixes and the Malay fallback; both languages verified in the app |
| `fl!()` wired in | Completed | **Not as planned, and deliberately so:** `fl!` derives the catalogue filename from the crate name, which would rename the locale files away from `omni_toaster.ftl`. The loader is built with an explicit domain and the compile-time key check is replaced by the parity, prefix and casing tests — ADR-006 amendment, FEAT-0004 |
| Locale detection | Completed | FEAT-0004. `GetUserDefaultLocaleName` in `ot-platform`, the only `unsafe` in the workspace, scoped with a reason; `--lang` overrides it |
| Migration 001 | Completed | FEAT-0005. `ot-store` with bundled SQLite, WAL, foreign keys enforced, `STRICT` tables; 8 tests; verified in the app that the database appears and a second run does not re-migrate |

## Phase 1 — Shell
> **Exit criteria:** the tray works, the theme switches, autostart survives a
> reboot, and a language switch updates the tray and the settings window in
> under one second.
>
> **All four hold as of 2026-11-15.** The tray menu acts and a double-click on
> the icon opens Settings, with the settings window open *and* closed — the
> second was broken until BUG-0008, because a hidden window gets no frames and
> the app does everything in a frame. The three themes switch, System following
> Windows with the window open, title bar included (CR-0002). Start with Windows
> survived a reboot and a moved folder, checked by the owner. A language switch
> reaches the window in 2.4 ms and the tray menu within a second.

| Item | State | Notes |
|---|---|---|
| Single instance | Completed | FEAT-0011. Named mutex per role; proven across two real processes, not just within one |
| Start with Windows | Completed | FEAT-0012, FEAT-0014. Write, read-back and the moved-folder refresh verified against the real registry; the checkbox, a reboot and a moved folder checked by the owner |
| The three themes | Completed | FEAT-0013, CR-0002. Dark, Light and System; System follows the Windows setting within five seconds, and the title bar follows the theme |
| Settings window | Completed | FEAT-0014. The General pane and the status line, both languages, all three themes, default and minimum size. Closing it parks it off-screen rather than hiding it (BUG-0008) |
| Tray icon and menu | Completed | FEAT-0015, CR-0003, BUG-0008. Every item checked by the owner in both languages; double-click opens Settings; a killed run's icon is removed on the next start |
| Live language switch | Completed | FEAT-0016. The loader is swappable; the window follows in 2.4 ms, title bar included, and the tray menu within a second |

## Phase 2 — Toast Core
> **Exit criteria:** every shape renders correctly at 100, 150 and 200 percent DPI in both languages, with no overflow, and the preview matches the real toast.
>
> **Both hold as of 2026-11-14.** Every shape was checked by the owner at 100%,
> 150% and 200% through the real Windows setting in both languages, including
> a change of scaling with a toast on screen; the same sweep was run here with
> `--ui-scale`, and the layout tests hold it in the gate in English, Malay and
> a pseudo-locale (FEAT-0024). The preview is drawn by the same `Prefs::spec`,
> `render::frame` and `content::draw` as a real toast and was compared side by
> side. Two differences remain, both the cost of decisions the owner made on
> evidence: the Rectangle's shadow is Windows' own on a real toast and egui's
> nearest equivalent in the preview (CR-0006), and below 100% opacity the
> preview fades shape by shape where the real window fades as one, so a
> shadow under it reads slightly darker (CR-0005).

| Item | State | Notes |
|---|---|---|
| `ToastSpec`, limits enforced in the model | Completed | FEAT-0017. Every limit clamps on load, with a logged warning; the renderer takes a spec and nothing else |
| Borderless transparent always-on-top toast window | Completed | FEAT-0018. Out of the taskbar and Alt+Tab, never takes focus — checked by the owner over a full-screen application. Corners see-through on any driver through a window region (BUG-0007, ADR-015) |
| Shapes | Completed | FEAT-0019. Rectangle, rounded rectangle, pill; the side facing the screen edge is square and carries the accent bar (CR-0004) |
| Corner radius | Completed | 0–40 px; a pill's is half its height |
| Colours | Completed | Solid and gradient; text colour follows the toast's own background (BUG-0005) |
| Opacity | Completed | 70–100 %, fading the whole toast through the window's alpha (CR-0005) |
| Shadow | Completed | On or off; Windows' own, Rectangle only (CR-0006) |
| Header | Completed | FEAT-0020. Icon, title, app name, timestamp, each toggleable; each notification carries its own icon, image and accent |
| Text | Completed | Bold and italic for the body as a whole |
| Image | Completed | FEAT-0021, FEAT-0025. Magic-byte validation, pixel limit, a thumbnail cached under `cache/thumbs/`, and the picture library |
| Stacking | Completed | 1–5 visible, configurable gap — set in Settings ▸ Appearance and checked with five real toasts and a queue of two; the stack of five checked by the owner at 250% |
| DPI and multi-monitor positioning | Completed | FEAT-0022. Nine presets and a custom point; a chosen monitor, remembered by device path, falling back to the primary one when unplugged — checked by the owner on a second monitor |
| Ellipsis rules | Completed | Nothing overflows the toast; held by tests at three scales |
| The Settings preview | Completed | FEAT-0023. The same drawing code as a real toast; display duration (FEAT-0026), monitor, position and stacking set beside it |
| Malay length testing | Completed | FEAT-0024. Layout tests in English, Malay and a pseudo-locale at 100%, 150% and 200% |

## Phase 3 — Glass and Animations
> **Exit criteria:** each animation runs at 60 fps on reference hardware and falls back cleanly.
>
> **As of 2026-11-19, demonstrated on this machine, with three checks left to
> the owner.** *60 fps:* every in- and out-animation was counted from the log
> in a release build with three toasts on screen — the lowest of any run was
> shrink to tray out at 97 fps, every other effect 123 fps or more (FEAT-0031
> to FEAT-0034). This is the development machine; whether it is the reference
> hardware the criterion means is the owner's to say. *Falls back cleanly:*
> the frame-time fallback was forced (`--slow-frames`) and also triggered on its
> own in a loaded debug build: the toast finished as a fade where it was, the
> next one started as one, and the log named it (FEAT-0035). Reduce Motion in
> the app and `--reduce-motion` turn every effect into a fade. **Not made
> here:** Windows' own "Show animations" switch turned off and on (FEAT-0035),
> shrink to tray with the tray icon in the overflow (FEAT-0034), and any
> animation at real 150% display scaling (FEAT-0032, FEAT-0038) — each is a
> system setting this session does not change. The owner closed the rows
> they belong to on 2026-11-30 with these checks unmade.

| Item | State | Notes |
|---|---|---|
| Blur | Completed | FEAT-0030. Rectangle only (owner, 2026-11-18): the desktop blurred under 45 % of the toast's colour; the other shapes are greyed out with the reason |
| Acrylic | Completed | FEAT-0030. 60 %; `docs/screenshots/toast-glass.png` |
| Mica-like | Completed | FEAT-0030. 88 %; Windows 10 1809+. Checked on Windows 11 only — the solid fallback after a refusal was never needed here, and Windows 10 was not available |
| In animations | Completed | FEAT-0032 to FEAT-0034, FEAT-0036. All nine, each seen on screen, fired from Settings ▸ Animation ▸ Play, and placed inside the work area at every one of the nine positions; 123 fps or more in a release build with three toasts. Closed by the owner, 2026-11-30; not checked: real 150% scaling |
| Out animations | Completed | The nine mirrors, plus shrink to tray (97 fps or more). Closed by the owner, 2026-11-30; not checked: shrink to tray with the icon in the overflow |
| Reduced-motion fallback | Completed | FEAT-0035, FEAT-0036. Windows' setting is read every five seconds and stated in the pane; Reduce Motion and `--reduce-motion` fade every effect. Closed by the owner, 2026-11-30; not checked: Windows' own switch turned off and on |
| Frame-time fallbacks | Completed | FEAT-0035. Below 30 fps — the median of six frames — the toast finishes as a fade and the next starts as one, logged; forced and seen happen unforced |

## Phase 4 — Scheduler and Reminders
> **Exit criteria:** the scheduling tests pass, reminders fire within one second of target, and the date format is correct for each language.

| Item | State | Notes |
|---|---|---|
| Reminder CRUD | Completed | FEAT-0039: the store side — create, read, list, update, delete, typed trigger and recurrence, unknown fields refused. FEAT-0046: the list and the editor, in the app in both languages, all three themes and the narrow window |
| Reminder list cards | Completed | FEAT-0085: each reminder is a card — title over the type and next time, in a raised rounded box with a clear gap between cards, the chosen one filled with the selection colour; long lines truncate so every card is one height, the two-column layout and narrow stacking are kept, and only the cards in view are laid out (a thousand tested). Chosen by the owner over separators. Seen in the app in English and Malay, wide and narrow, Dark, Light and System. |
| Reminder icon | Completed | FEAT-0091: each reminder's own header icon from the Icons or Images library, beside its picture, accent and sound; its type's template's icon comes before the app's own, removing the library entry clears it, "in use" counts it, and the fired toast wears it (migration 012). Seen in the app: Star chosen in the editor, saved, and on the fired toast; the Ikon row in Malay. |
| Offsets | Completed | 15 minutes to a week, or custom. FEAT-0040: the rule, tested — several per reminder, each its own fire, day offsets in calendar days. FEAT-0041's scheduler fires them; FEAT-0047: a 1-day offset fired in the app, its toast saying "1 day before" and the event's own time, in both languages |
| Recurrence | Completed | Once, daily, weekly, monthly, yearly, custom. FEAT-0040: every *N* of each, chosen weekdays, month ends and leap years, tested. FEAT-0041: a daily reminder fired in the app and moved to the next day. FEAT-0046: a weekly one (Monday and Thursday) made in the editor and fired |
| Snooze | Completed | 5 minutes to a day, or custom; max per fire. FEAT-0043: Snooze on the toast, Settings ▸ Reminders' Snooze section, the limit and its line — snoozed and returned in the app in English and Malay, the limit reached with a low limit set |
| Duration | Completed | 3–60 s, hover pauses. FEAT-0026 and BUG-0009 built it; FEAT-0044 checked that a reminder other than an Alarm keeps it — a Task left after its 8 s in the app |
| Persistent alarms | Completed | 10-minute cap on urgent types. FEAT-0044: an Alarm stays until acted on and is recorded missed at the cap; in the app, with the cap shortened to 30 s, it outlived a Task's 8 s and closed at 30 s. Azan joins it: FEAT-0058, a prayer's toast is persistent to the same cap |
| Missed-reminder handling | Completed | 1 h catch-up for Azan, 24 h for others. FEAT-0045: everything but Azan — listed in Settings ▸ Reminders with Snooze and Dismiss, older ones dropped and recorded, checked in the app in both languages. FEAT-0058: Azan's window, one hour and configurable; in the app a prayer 30 minutes late was listed at the restart and one 90 minutes late dropped with its log line |
| DST-safe scheduling | Completed | Recompute on resume and clock change. FEAT-0040: occurrences in the wall clock, gap and fold rules, tested in `America/New_York`. FEAT-0041: the queue rebuilt at midnight, on a clock jump, a zone change and a resume (Windows' events through `ot_platform::system_events`), each proved with simulated events. In the app (FEAT-0041) a reminder two minutes out fired 9 ms after its target and one edited while queued fired at its new time. Not checked: a real clock or time-zone change, which is a Windows setting; Malaysia has no DST, so the DST cases are tests only |
| Localized reminder types | Completed | Templates in both languages. FEAT-0042: twelve type keys with a name and a default text in both files, each fired in the app in English and Malay; Open lands on the reminder since FEAT-0046 |
| Shared date formatter | Completed | The only formatter in the workspace. FEAT-0047: Malay d/m/yyyy and 24-hour; English following Windows' date order and clock, with the user's Clock over both; offset and repeat phrases with plurals; a written table tested in both languages, and read in the app on the list, the editor and an offset fire's toast in both |
| Fatigue reminders | Completed | Eye break, posture, hydration, work-hour limit, each off until switched on. FEAT-0048: the defaults and the working day (midnight carries on, an hour away starts again, a restart within the hour keeps it), tested; each kind fired in the app with a short interval in English and Malay |
| Migration 003 | Completed | FEAT-0039. `003_locale_keys.sql` — `002` went to `002_asset_label.sql` in Phase 2. Tested fresh and on a version 2 database; in the app, a fresh folder and a v0.11.0-era one both read `user_version` 3 |

## Phase 5 — Location, Prayer and Azan
> **Exit criteria:** the parser passes the fixtures for three zones; live JAKIM times match the official portal on the same dates for at least three zones; the fallback chain passes with the network disabled; prayer labels match the reference table in both languages.
>
> **Met, 2026-11-26:** the parser reads the captured responses of SGR01, WLY01 and JHR01 and agrees with the portal's table (`tests/reference.rs`); a live fetch matched it for those three zones on the same five dates (run by hand, `--ignored`); the chain's tests pass with the network off, and the app was seen falling back to calculated and serving the cache offline; the label test reads the reference table in both languages. **Every row below is Completed as of 2026-11-30.** Jumu'ah is built (FEAT-0064), the pane was seen at 150% with `--ui-scale 1.5`, and the prayer toasts were seen on screen. The owner closed FEAT-0057, FEAT-0058, FEAT-0060, FEAT-0061 and CR-0008 with these checks unmade: the System theme with Windows' own setting toggled, the sound being heard, and a pause holding a prayer or its reminder back.

| Item | State | Notes |
|---|---|---|
| e-Solat verification spike | Completed | **First.** Three zones; result recorded in `docs/08-decisions.md`. FEAT-0049: SGR01, WLY01 and JHR01 on 2026-11-20 — the shape, every period, next month as a POST within a published year, the failure cases, Asar confirmed Shafi'i; ADR-018, raw responses kept as fixtures |
| Zone table | Completed | `data/jakim_zones.csv`, reviewed commits only. FEAT-0050: 60 zones from JAKIM's portal and 208 area points from GeoNames, the nearest area deciding; every state capital lands in its zone, outside Malaysia is refused, tested. Seen in the app with the zone picker (FEAT-0057) |
| JAKIM client | Completed | HTTPS, 10 s timeout, backoff 1/5/15 min, no polling. FEAT-0052: `ot_prayer::fetch` built and tested, live for SGR01, WLY01 and JHR01 over Windows TLS; in the app (FEAT-0058) a live fetch read the month for WLY01 with the log's fetch line, and with the network off the retries were logged at 60, 300 and 900 s. BUG-0023 (2026-12-01): no request crosses a year's end any more; in December, January is a second request. Seen live for WLY01 (December and January fetched) and SGR01 (January not yet published, looked for daily) |
| Parser with fixtures | Completed | `tests/fixtures/jakim_sample.json`. FEAT-0051: `ot_prayer::jakim::parse` reads all 30 November days of SGR01, WLY01 and JHR01 as captured, with 20 November's times matching e-Solat's; every broken day in the sample set aside with its reason, tested |
| Cache and migration 004 | Completed | `004_jakim.sql`. FEAT-0053: `ot_store::prayer` writes, reads and judges freshness, tested on a fresh and a version 3 database; in the app (FEAT-0058), after a real fetch, a restart with the network off showed the same times under the JAKIM source label and fetched nothing |
| Fallback chain | Completed | Cache → live → bundled → calculated → last known. FEAT-0055: `ot_prayer::chain` and the source label, with both languages' keys; tested with stubbed failures (network, HTTP 500, bad JSON, size, `NO_RECORD!`, empty cache, bundled present and absent). In the app, with the network off and nothing cached, the log showed the live failure and the calculated fallback and the Malay pane said so; with a fresh cache the label was the cached one; and JAKIM was back at the next start with the network on (FEAT-0058) |
| Location: detection with consent, and manual entry | Completed | FEAT-0056: `ot_prayer::location` (the rule, the two lookups, typed coordinates, rounding), `ot_store::location` and `[location] ip_consent`; the live lookup and search passed over Windows TLS. In the app: the consent card in English and Malay, naming ipapi.co; Not Now, then typed coordinates setting the place and the zone; Allow and the detected place to confirm (FEAT-0057); and a city search with a result chosen (FEAT-0072) |
| Zone selection UI | Completed | Detected zone shown for confirmation, always overridable. FEAT-0057: the Prayer pane with the detected zone, a searchable list of all 60 zones, the location card, the source, method and Asar controls and today's times with the source label; seen in the running app in English and Malay, in the dark and light themes, at 200% and in a narrow window, on a scratch data folder. The e-Solat failure was seen offline. Closed by the owner, 2026-11-30; not checked: the System theme with Windows' setting toggled |
| Calculated mode with Malaysia preset | Completed | Fajr 18.0° (not 20.0°: JAKIM's tables put that ten minutes early), Isha 18.0°, Asar Shafi'i. FEAT-0054: `ot_prayer::calculated` built; every time within three minutes of JAKIM's in SGR01, WLY01 and JHR01; the other presets match the adhan-js reference rows; in the app (FEAT-0057) Calculated was chosen and the times shown under the "approximate" label in English and Malay, with ISNA and Umm al-Qura each chosen in turn |
| Per-prayer templates | Completed | Audio, title, body, image, accent, style. FEAT-0059: title, message, accent and picture per prayer, with Use Default Text and Preview, seen in the app in English and Malay, and on a real fire: a planted prayer's toast carried its typed title and message and its own accent, a long title cut with an ellipsis. The sound is FEAT-0060; an icon and a picture from the libraries are FEAT-0088. A style of its own is FEAT-0097: the shape, radius, width, opacity, border, glass, shadow and background, only what the user changes being kept. Seen in the app: Fajr given a pill shape and a green background, its Preview, its real fire and the reminder ahead of it all wearing them, Dhuhr keeping the global style, Fajr following a change of the global opacity, and the global style back when the box is unticked; the section in English and Malay, Dark and Light, and a 592 px window |
| Audio playback | Completed | The full Azan is every called prayer's default (CR-0008), Subuh's for Fajr, the chime for Syuruk; the licence of the clips is unsettled. FEAT-0060: `ot-media` plays through `rodio` (ADR-022) on one thread; a prayer's sound is the chime, the full Azan, an imported clip or none; a clip is checked (size, magic bytes, a bounded decode) before it is copied in. In the app, Subuh's Azan started and stopped with its toast, as the log shows; a sound was later imported through the real file dialog (FEAT-0088). Closed by the owner, 2026-11-30; not checked: whether it is heard. BUG-0024 (2026-12-01): the output is opened anew for each clip, after the owner found every sound silent while a video streamed. BUG-0025 to BUG-0027 (2026-12-01): a clip is logged by kind and size, counts as playing from the moment it is asked for, and a sound asked for with no output is said in the status line |
| Pre-prayer reminders | Completed | FEAT-0061: optional per prayer, a lead of 1 to 120 minutes (10 by default), derived from the prayer's own time by the scheduler, so it moves with it; built-in text in both languages; skipped when late. Seen in the app firing ahead of a planted Asr, its toast in English and Malay. Closed by the owner, 2026-11-30; not checked: a pause holding it back |
| Reference check against the portal | Completed | FEAT-0063: `jakim_reference.csv`, 3 zones × 5 dates read from the portal's page on 2026-11-26; the captured responses and a live fetch both match it (the live one run by hand, `--ignored`). The page uses the same service, so this checks reading, not JAKIM. Bundled dataset left to the Phase 9 terms check |
| Prayer toast duration | Completed | FEAT-0090: one setting in Settings ▸ Prayer — Until Dismissed (the default, the persistent toast of before) or 3 to 60 seconds, clamped by the model — gives every prayer's toast its own duration, preview and real fire alike; a toast that dismisses itself leaves its Azan playing to its end, and Dismiss still stops it. Seen in the app. |
| Imsak and Dhuha notifications | Completed | FEAT-0087: both optional and off by default in Settings ▸ Prayer, each with a template of its own, the chime for its default sound and its name in both languages; they join the day's times in the order of the day only while switched on, the scheduler fires them with the same catch-up window, and their times are JAKIM's where JAKIM is the source or the calculation's own offsets (10 minutes before Fajr, 25 after Syuruk) otherwise. Seen in the app: both switched on, listed, and a test of each fired. |
| Dual prayer names | Completed | FEAT-0062: the six listed prayers show both names in both languages (Maghrib is one word in both); the reference table in `docs/10-i18n.md` is read by `crates/ot-i18n/tests/prayer_names.rs`. Seen in the Prayer pane in English and Malay. Jumaat (Jumu'ah) has its key (FEAT-0064) and a row in the table; its row was seen in the English pane, not in the Malay one |

## Phase 6 — Weather
> **Exit criteria:** a condition change triggers a toast in simulation, and offline mode shows the stale marker in both languages.

| Item | State | Notes |
|---|---|---|
| Open-Meteo service | Completed | No API key. FEAT-0065: the service verified live for three cities and recorded as ADR-023; `ot-weather` has the client and the strict reader, tested against captured answers and live; running in the app since FEAT-0069: polling, the cache, backoff and a toast on a change, seen with a simulated storm and against the live service. The free tier is non-commercial and wants attribution — the owner's call |
| Caching | Completed | TTL-based. FEAT-0067: `ot_store::weather` keeps the last answer for the saved place with its fetch time, a two-hour TTL, emptied when the place moves (since FEAT-0072, the weather place's own — `location` row 2, migration 009); no migration was needed for the cache itself (the table is migration 001's). In the app (FEAT-0069) a live answer was fetched and cached, a restart with the network off and the cache fresh asked for nothing, and with the cache made old the offline poll kept the last answer |
| Condition change detection | Completed | Condition change or temperature threshold. FEAT-0068: `ot_weather::detect` — two distinct readings, against the last class notified, a silent baseline, thresholds that fire at the boundary and once per spell, stale data never compared; tested. In the app (FEAT-0069) a simulated storm gave exactly one toast on the third look and none after, and a second run on the same folder said nothing, because the class told is remembered |
| Per-condition templates | Completed | FEAT-0070 and FEAT-0089: a template for each of the six conditions - title, message, accent, icon, picture and sound (silence, the short chime or your own clip), the last three from the libraries, saved from Settings ▸ Weather and used by the toast; migrations 008 and 010; the pane in English and Malay. FEAT-0089: the library icon, picture and sound chosen for Thunderstorm in English and Dark; the Preview toast and a simulated Clear to Storm change rendered the identical toast (byte-identical captures) and played the chosen clip. **Not seen:** Malay for the pickers, the upload dialog in this pane, and Light/System themes |
| Hazy weather | Completed | FEAT-0074: a seventh condition read from Open-Meteo's air-quality service — PM2.5 at or over 35 µg/m³, fog still winning — with its template row (migration 014), its `weather-hazy` key in both languages, its pane checkbox and the `hazy` built-in picture; the reading is cached beside the forecast and stale data never notifies as Hazy. Seen in the app: a simulated hazy reading gave exactly one "Hazy" toast and the pane showed Hazy with its checkbox. |
| Drizzle, downpour and windy | Completed | FEAT-0092: the rain class is split by its WMO code (drizzle 51–57, rain 61/63/66/80/81, downpour 65/67/82) and a clear or cloudy sky with the wind at or over 30 km/h is Windy, read from the forecast's `wind_speed_10m` and cached beside it (migration 015); three template rows, three keys in both languages (Drizzle / Hujan Renyai, Downpour / Hujan Lebat, Windy / Berangin) and the existing drizzle, downpour and windy pictures. Seen in the app: each simulated change gave one toast with its own word and picture, and the pane lists ten classes. |
| Weather code to Fluent key mapping | Completed | No API text displayed. FEAT-0066: `ot_weather::condition` maps all 29 documented codes to six classes and a generic one, with a `weather-` key each in both locale files; the names are listed in the Weather pane in English and Malay (FEAT-0070) |
| Offline stale marker | Completed | FEAT-0071: the current weather and its age on the Weather pane; older than its TTL it is marked not up to date, in both languages, seen offline with a planted old cache in English and Malay and absent on fresh data; stale data never notifies (tested) |

## Phase 7 — Time Announcements
> **Exit criteria:** announcements fire on schedule in the selected language or fall back with a visible hint, and quiet hours are respected.

| Item | State | Notes |
|---|---|---|
| Speech synthesis | Completed | FEAT-0093: `ot_platform::speech` through WinRT `SpeechSynthesizer`; the stream is read back as WAV bytes and played by `ot_media` as `Clip::Speech`, so speech and the Azan share one output (ADR-027) |
| Language-tag voice selection | Completed | FEAT-0093: `AllVoices`, never a hard-coded name — matching tag, then the other supported language with a visible notice, then none; tested against fake voice lists |
| Malay voice detection and fallback hint | Completed | FEAT-0093: no voice plays the chime with the setup hint (Settings ▸ Time & Language ▸ Speech) when the fallback is on; the notice is the pane's status line and the log, not a toast |
| Schedules | Completed | FEAT-0093: hourly, every 30, every 15, start and end of day with their own times, and up to 24 custom `HH:MM` times; next-fire tested across a day boundary, the engine wakes at least every 30 s |
| Quiet hours | Completed | FEAT-0093: a start and end crossing midnight, on the pane beside the voice; announcements inside it are dropped, and weather changes and ordinary reminders are held; Azan and alarms never are |
| Azan priority | Completed | FEAT-0093: an announcement is dropped while any clip is playing, never mixed; `may_speak` is the whole rule, tested |

## Phase 8 — Supervisor and Hardening
> **Exit criteria:** a forced panic is recovered and logged, a crash loop stops at the threshold, and the security review checklist is complete.

| Item | State | Notes |
|---|---|---|
| Watchdog supervisor | Completed | FEAT-0094: no flag is the supervisor, which spawns the same exe with `--worker` and the same arguments; a clean exit is Quit and ends both, a crash is restarted (`crates/omnitoaster/src/supervisor.rs`, ADR-027's neighbour ADR-005) |
| Crash-loop protection | Completed | FEAT-0094: sliding ten-minute window, five crashes inside it stop the restart with the `error-crash-loop` text naming the report folder; backoff 1, 2, 4, 8, 16 s; unit tests for the sequence and the window, CLI tests for a recovered crash |
| Crash reports | Completed | FEAT-0094: the Phase 0 panic hook plus `ot_core::logging::record_worker_crash` for non-panic exits — version, OS, exit, last 200 log lines, data root redacted, newest 20 kept, local only; seen in the app with four reports after one forced panic and ten after five |
| Log retention | Completed | Phase 0's `ot_core::logging`: daily files, 14-day sweep at startup, newest 20 crash reports; tested in `ot_core` |
| Security review of imports and external data | Completed | Phase 8, reviewed 2026-11-30: docs/06-security-and-privacy.md's new "Security review, Phase 8" table reads each guard and its test (picture magic/size/decode/path, audio caps, network caps, update signature and hashes, parameterized SQL, rounded coordinates, redacted reports); one accepted risk, the unsigned exe |

## Phase 9 — Packaging and Release
> **Exit criteria:** the clean-machine test passes in both languages; reviewer sign-off recorded; terms decision recorded; the release is published with the full asset set; and the updater moves a clean install from the previous release to the current one, refuses a manifest whose signature does not verify, and leaves `OmniToasterData/` intact.

| Item | State | Notes |
|---|---|---|
| Portable zip | Completed | FEAT-0008/FEAT-0078: `scripts/build-and-package.ps1` builds `OmniToaster-<version>-windows-x64.zip`; every release since v0.10.0 ships it (v0.33.1 has six assets) |
| Checksums | Completed | FEAT-0078: `SHA256SUMS.txt` in every release; the manifest's per-asset SHA-256 is what the updater verifies |
| Signing | Completed | FEAT-0078: rsign signature over `manifest.json` (`manifest.json.minisig`), verified before anything is replaced; **code signing** remains an open decision and an accepted risk in docs/06 |
| `manifest.json` | Completed | FEAT-0078: version, channel, tag, notes URL, data schema and the six assets with size and SHA-256; the updater reads only this |
| In-app updater | Completed | FEAT-0008/FEAT-0079/FEAT-0080: Settings ▸ Updates checks, downloads, verifies and stages; Restart to Finish swaps with rollback — exercised in the app and by the update-swap tests |
| Bilingual READMEs | Completed | `README.md` and `README.ms.md`, kept in step: every feature, screenshot and the attribution appear in both |
| Bilingual user guide | Completed | FEAT-0096: `docs/user-guide.md` and `docs/user-guide.ms.md` — install, first run, tray, reminders, prayer and Azan, weather, announcements and quiet hours, appearance, libraries, updates, your data and backup, troubleshooting, uninstalling, attribution; linked from both READMEs |
| Bilingual screenshots and GIFs | Completed | FEAT-0095/0096/0097: 31 images in `docs/screenshots/`, both languages for every pane except Libraries ▸ Audio (one language, its text is identical) and both languages for a weather-change toast and a prayer toast in its own style; the thirteen Settings shots were retaken on 2026-12-02 so each shows the current rail; the reserved tray-menu, Azan toast and flow GIFs are still listed as not captured in docs/screenshots/README.md |
| JAKIM terms check | Pending | Needs the owner: the terms decide whether the bundled dataset may ship; the live source, the bundled fallback and the calculated mode all exist and are labelled |
| Attribution in app and docs | Completed | FEAT-0067 and README: "Source: JAKIM e-Solat, fetched …" and the cached/offline/calculated labels in both languages; README's Attribution section names JAKIM and Open-Meteo |
| Malay translation review sign-off | Pending | Needs a named native speaker; every key exists in both languages and the parity test passes, but the wording has not been signed off |
| Clean-machine test, both languages | Pending | An exit criterion with no run behind it: no clean machine has been used. FEAT-0008's App box, written for it, was left open when the owner closed that item on 2026-12-01 |
| Updater against a real release | In-Progress | The owner's installed copy has found, downloaded, swapped and restarted on each new release with its data intact (FEAT-0008's notes), and a manifest whose signature does not verify is refused in the tests against a local server (FEAT-0078). Not made: a clean install of the previous release moved to the current one, and a tampered manifest refused through the running app |
