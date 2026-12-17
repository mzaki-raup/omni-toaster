# OmniToaster — work ledger

Every unit of work has an **id**, lives under exactly one **task version**, and
carries its own **checklist**.

```
/dev-task v0.0.1       every item under that task version
/dev-task FEAT-0001    that one item, and nothing else
```

## Task versions are not app versions

A heading here is **my own batch label** — a bag of work I want done together.
It is not the application's release number, it does not have to match it, and
nothing in this file moves `[workspace.package] version`. The app's number is
decided by the release pipeline from the Conventional Commit types, whatever this file is called.

So `## v0.0.1` here means "task batch v0.0.1". A batch may ship across two
app releases, or three batches may ship in one. Where it is worth recording
which release carried a batch, the heading gets a `> **Shipped in:**` note
after the fact.

Companion files, and what each is for:

| File | Holds |
|---|---|
| **TASKS.md** (this file) | what is to be done, by id and by task version, with its checklist |
| `CHANGELOG.md` | what was done, one line per change, under Unreleased until the app releases |
| `CHECKLIST.md` | how far the roadmap phases have got |

---

## Format

### Ids

`FEAT-0001` · `BUG-0001` · `CR-0001` — four digits, allocated once, **never
reused and never renumbered**, because commits, branches and `CHANGELOG` lines
point at them.

| Prefix | Means |
|---|---|
| `FEAT` | new capability the user can see |
| `BUG` | behaviour that contradicts its spec or crashes |
| `CR` | change request: a deliberate change to existing behaviour that is neither new capability nor a defect (a changed default, a renamed label, a tightened guard, a dropped option) |

The next free number per prefix:

```bash
grep -oE '^### (FEAT|BUG|CR)-[0-9]{4}' TASKS.md | sort | tail -5
```

### Task version headings

```
  ## v0.7.1 — Planned
  > **Shipped in:** app v0.3.0, 2026-11-04
```

(Indented here only so this example isn't itself matched as a heading — real
headings start at column 0.)

- The label is mine to choose: `v0.7.1`, `v3`, `sprint-11`, `2026-11`. One
  token, no spaces. Keep one style across the file so sorting stays sane.
- Status is `Planned`, `In-Progress`, or `Done <YYYY-MM-DD>` — "done" meaning
  every item in the batch is `Completed`, not that the app released. A
  reconstructed batch whose finish date nobody recorded says `Done` with no
  date rather than inventing one.
- The optional `> **Shipped in:**` line records which app release carried the
  batch, filled in afterwards. The task version is **never** renamed to match
  the app's number, and `[workspace.package] version` is never edited by hand.
- Unscheduled work sits under `## Backlog`. An item belongs to exactly one
  heading; moving it means moving the whole `###` block.

### An item

```markdown
  ### FEAT-0012 · Mica-like glass on the toast window
  - **State:** Pending · **Spec:** docs/specs/toast.md · **Phase:** 3
  - **Branch:** feat/phase-3-glass
  - **Depends on:** FEAT-0011
  - [ ] <step>
  - [ ] <step>
  - [ ] Test: <what it asserts>
  - [ ] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
  - [ ] App: `--data-dir ./tmp-data` — <what to click>
  - [ ] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
  - **Notes:** <anything that would otherwise be lost>
```

Rules that keep the file honest:

- **State** is `Pending`, `In-Progress`, `Completed` or `Blocked` — the same
  vocabulary as `CHECKLIST.md`, plus `Blocked`. `Completed` only once every box
  is ticked, with one exception: when I close something with boxes still open,
  the boxes **stay open** and the heading or the item's **Notes** says I closed
  it and what went unchecked. The State is my call; the boxes are the record of
  what was actually verified, and nothing may tick them on my say-so.
- The last four boxes (**Test**, **Gate**, **App**, **Docs**) are on every
  item **that is still to be done**. A box is ticked only when that check
  actually ran and passed. A check that cannot be made on this machine (no
  server here) is left unticked with the reason in **Notes** — never ticked
  optimistically.
- `Blocked` always has a reason in **Notes**.
- **Depends on** names ids. A batch runs dependencies first.
- `BUG` items get a reproducing test before the fix, so their **Test** box is
  the first thing that goes green.
- Optional fields: **Spec** (the document in `docs/` that the item must match —
  a numbered spec such as `docs/11-prayer-and-azan.md` or an area spec such as
  `docs/specs/toast.md`), **Phase** (`0`–`9`, the delivery phases of
  `PROPOSAL.md` §13), **Branch**, **Depends on**, **Source**
  (where the request came from), **Kind** (`major`, on the items that moved the
  minor digit) and **Verified** (what the `Completed` claim rests on).

### Commits

Reference the id in the footer so history maps back to the ledger:

```
fix(ot-prayer): keep the zone selection across a failed fetch

Refs: BUG-0003

```
### Latest Vacant/Free Task

```
Version : v0.5.1
Features : FEAT-0098
Bugs : BUG-0031
Change Request : CR-0010
```

---

## v0.9.0 — Done

The owner's request of 2026-11-29: a notification for drizzle, downpour and windy
weather too — three words the rain class and the sky alone had folded together.
Branch `feat/weather-classes`.

### FEAT-0092 · Drizzle, downpour and windy weather, each with its own notification
- **State:** Completed · **Spec:** docs/specs/weather.md §4 · §5 · §12 · ADR-026
- **Branch:** feat/weather-classes
- **Source:** the owner, 2026-11-29, asking for a notification for these weathers also: Drizzle, downpour and windy
- [x] Tell drizzle from rain from a downpour, and name windy weather, each as its own condition with its own notification — the rain class is split by the WMO code the answer already gives: **Drizzle** 51, 53, 55, 56, 57; **Rain** 61, 63, 66, 80, 81; **Downpour** 65, 67, 82. **Windy** has no code, so it is a clear or cloudy sky with `wind_speed_10m` at or over `WINDY_KMH` (30 km/h, just under Beaufort 5); rain, snow, storms and fog keep their class whatever the wind, and a hazy sky stays Hazy
- [x] Give each one its key in both languages, its template row, its checkbox and its built-in picture — `weather-drizzle` (Hujan Renyai), `weather-downpour` (Hujan Lebat) and `weather-windy` (Berangin) in both catalogues; migration 015 seeds the three `category` rows and adds `weather_cache.wind_kmh`, so Windy survives offline like Hazy; the pane, `WEATHER_CLASSES` and `Condition::ALL` list ten, and the drizzle, downpour and windy pictures already shipped
- [x] Verify the wind reading and record the thresholds, as FEAT-0065 did — captured 2026-11-29 in `crates/ot-weather/tests/fixtures/open-meteo-wind-2026-11-29/`: Kuala Lumpur 1.4 km/h (overcast), Kuching 0.8 under code 51, Chicago 7.9 (overcast) and Wellington **38.1 under a clear code 0** — the clear windy sky Windy names; **ADR-026** records the split, the 30 km/h threshold and that wind comes in the same forecast request (no second request, unlike haze)
- [x] Test: the split mapping for every documented code, wind at and either side of 30 km/h, wind never changing rain/snow/storm/fog and haze winning over windy, the captured answers reading 38.1 / 1.4 and the older answer reading none, the request asking for `wind_speed_10m`, a simulated drizzle/downpour/windy change told once on its second sighting with the pane snapshot agreeing, the three toasts' words and pictures in both languages, the ten-class settings order, and a v14 → v15 migration keeping a user's Hazy template and cached reading while adding the three rows and the column
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with no OmniToaster copy running: fmt and clippy clean, 720 tests, deny's four passes, and "6 checks, all ok"
- [x] App: `--data-dir ./tmp-data` — simulate a drizzle, a downpour and a windy reading, each giving exactly one toast with its own word and picture, and see them listed in the Weather pane — scratch `--data-dir`, the debug build restarted with `--simulate-weather 51`, then `--simulate-weather 65`, then `--simulate-weather 0 --simulate-wind 40`: each logged exactly one `a weather change became a toast` — Clear→Drizzle, Drizzle→Downpour, Downpour→Windy (the last class persists in the store between runs, as designed) — and each capture showed its own word and picture: `Drizzle / The weather changed from Clear to Drizzle.` over the drizzle picture, `Downpour / … from Drizzle to Downpour.` over the downpour one and `Windy / … from Downpour to Windy.` over the windy one. The Weather pane's Tell Me When It Becomes listed all ten classes with Windy, Drizzle and Downpour ticked. **Not made:** a real windy day in the app (the live answers are the fixtures; Wellington's 38.1 km/h is the one over the threshold), a real drizzle or downpour fetch (same), Malay toasts (the words are tested in both catalogues; the pane was English), and Light and System themes.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/specs/weather.md §4 (the class list), §5 (rain is three words, wind is not a sky), §8 (the column), §12 (the wind threshold) and What is implemented · **ADR-026** · docs/05 (migration 015) · both READMEs (the condition list) · CHANGELOG · CHECKLIST; GOTCHAS: nothing new
- **Notes:** A deliberate change of behaviour: a drizzle day no longer says ‘Rain’. The old Rain picture stays the downpour one, which is what rain usually looks like in the app's photographs. The wind costs no extra request — it is a reading in the forecast answer already fetched — and the 30 km/h threshold is recorded as an open question in §12 for the owner to tune. An answer captured before the wind was asked for has none, and no wind is no information, never a calm day. **Released:** v0.31.0 on 2026-11-29 - release run 145 on `310babc` green with the six assets on Forgejo (`bea37cd`), and the GitHub mirror published its own v0.31.0 from the same commit.

### FEAT-0093 · Time announcements: the spoken time, its voice and quiet hours
- **State:** Completed · **Spec:** docs/specs/announcements.md §3 · §4 · §5 · §6 · §7 · §8 · ADR-027
- **Branch:** feat/announcements
- **Source:** Phase 7 of the roadmap (docs/07-roadmap.md), PROPOSAL.md §6.5 and §8.11: speak the time aloud on a schedule, and keep quiet hours
- [x] Speak the time aloud in the app's language on a schedule — hourly, every 30 or 15 minutes, start or end of day with their own times, or up to 24 custom HH:MM times; the engine works the next wall-clock time out in the PC's zone, wakes at least every 30 s, and a late one is dropped, not caught up
- [x] Pick the voice from Windows' own list, never a hard-coded name — `ot_platform::speech` through the WinRT SpeechSynthesizer: `AllVoices` for the list, `SynthesizeTextToStreamAsync` read back as WAV bytes and played by `ot_media` as `Clip::Speech`, so speech and the Azan share one output (ADR-027); the matching voice, then the other supported language with a visible notice, or the chime with the setup hint
- [x] Build the words from the shared formatter in both languages — `announce-time` and `announce-time-with-date`, with the 12/24-hour choice and an optional date; a new `format_date` was added to `ot-i18n` so the date is a date, not a datetime
- [x] Quiet hours: a start and an end crossing midnight, on the Announcements pane beside the voice; an announcement inside them is dropped, not queued, and weather changes and ordinary reminders are held — the Azan and every Alarm are never suppressed. Azan priority: an announcement is dropped while any clip is playing, never mixed
- [x] Settings ▸ Announcements with the switch, schedule, custom times, clock, date, voice list with its state, chime fallback, Speak Now and the quiet-hours block; verified in the running app
- [x] Test: schedule times and the next fire across a day boundary, quiet hours crossing midnight, voice selection against fake lists (matching tag, same language, other language, none), the spoken text in both languages with and without the date, `may_speak`, the settings' defaults and round-trip, and the threads' existing tests
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with no OmniToaster copy running: fmt and clippy clean, 729 tests, deny clean and "6 checks, all ok"
- [x] App: `--data-dir ./tmp-data` — scratch `--data-dir`, the debug build in English with `schedule = custom`; **Speak Now** logged `the time is spoken voice=Microsoft David` and `the announcement is spoken text="It is now 21:25."`, with the pane's voice line saying `Microsoft David speaks the app's language.` A **custom time 21:28** then fired on its own — `the time is spoken voice=Microsoft David` and `the announcement is spoken text="It is now 21:28."` — the schedule path, not just the button. **Quiet hours 21:21–21:26** held a 21:24 fire with `an announcement came during quiet hours and was not spoken`, and the pane showed `Held: quiet hours.` In **Bahasa Melayu** (no Malay voice installed), the pane said `Tiada suara untuk bahasa aplikasi; Microsoft David akan menyebutnya dalam bahasa satu lagi.`, and **Sebut Sekarang** logged `no voice for the active language; the announcement is spoken in the other one voice=Microsoft David language=en-US` with `text="Sekarang pukul 21:28."`, the status line repeating `Tiada suara untuk bahasa ini; Microsoft David menyebutnya.` — the Malay template and the wrong-language fallback, both visible. **Not made:** an Azan playing while an announcement was due (the drop is unit-tested through `may_speak` and the drain, not seen live), an announcement with a Malay voice installed (this machine has none), and the audio heard by ear (the log says it played; the room was not the check).
- [x] Docs: spec (as-built notes in §3, §4, §8, §11 and What is implemented) · **ADR-027** · docs/04 (the pane) · both READMEs · CHANGELOG · CHECKLIST (Phase 7 rows) · GOTCHAS: nothing new
- **Notes:** The spec's §3 put announcements in the scheduler's queue; an announcement has no history, no snooze and no catch-up, so it runs in its own small engine and the spec records why. Quiet hours live on the Announcements pane because there is no Settings ▸ Notifications pane yet; the spec's §8 says so. No schema change, so no migration. The owner may want the 30 ⋅ 22:00–06:00 defaults and the wind-like thresholds tunable later. **Released:** v0.32.0 on 2026-11-29 — release run 148 on `c99acb2` green with the six assets on Forgejo, and the GitHub mirror published its own v0.32.0 from the same commit.


### BUG-0020 · The chosen voice is ignored: the announcement always uses David

- **State:** Completed · **Spec:** docs/specs/announcements.md §5 · §8 · ADR-027
- **Branch:** fix/announcement-voice
- **Source:** the owner, 2026-11-29: “why i select other voice than david, it still use david voice for the announcement?”
- **Cause:** two, together. The engine never looked at the stored `voice` at all: `speak_now` always called `choose_voice` by language, so the settings pane saved a choice nothing read. And `SettingsWindow::save` told the engine the settings had changed **before** writing the file, so even a fixed engine could read the old voice; the Test path then used the settings the loop had read before the change.
- [x] The chosen voice speaks: `announcement::resolve_voice` returns the stored voice when it is installed (its own deliberate choice, even in another language), else the language's order; `speak_now` uses it, so the pane, the status line and the log all name the voice that actually read it
- [x] A chosen voice that Windows no longer has falls back to the automatic order and says so in the pane (new `announce-voice-missing` key in both languages); the pane's line under the list is about the voice that will speak, not the automatic one when a choice is set
- [x] The race is gone: `save` writes the file first and only then tells the engine, and the Test path re-reads the settings before speaking
- [x] Test: `a_chosen_voice_wins_over_the_language_order_and_a_missing_one_falls_back` (choice wins over language, a missing id falls back, an automatic fallback still reports itself as a fallback)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with no OmniToaster copy running: fmt and clippy clean, 730 tests, deny clean and "6 checks, all ok"
- [x] App: `--data-dir ./tmp-data` — the debug build's Announcements pane lists Automatic, Microsoft David, Microsoft Zira and Microsoft Mark (en-US). Choosing **Microsoft Zira** and pressing Speak Now logged `the time is spoken voice=Microsoft Zira` and the status line said `Spoken by Microsoft Zira.`, the pane's line reading `Microsoft Zira speaks the app's language.`; choosing **Automatic** again and speaking logged `voice=Microsoft David`. **Not made:** a chosen voice in another language (only English voices on this machine — except the Malay fallback, which the FEAT-0093 check covered), and an uninstalled-voice fallback in the pane (unit-tested through `resolve_voice`).
- [x] Docs: spec §5 (the explicit choice, as built) · CHANGELOG · GOTCHAS (a saved setting the reader never read, and a change signal before the write) · this item
- **Notes:** English voices here are David, Zira and Mark; no Malay voice, so the wrong-language fallback is exercised too. A deliberate pick in another language is not logged as the “wrong language” fallback: it is the user's choice, and the pane names it. **Released:** v0.32.1 on 2026-11-29 — release run 151 on `1f2e8be` green with the six assets on Forgejo, and the GitHub mirror published its own v0.32.1 from the same commit.


### FEAT-0094 · The watchdog supervisor, crash reports and the Phase 8 security review

- **State:** Completed · **Spec:** docs/specs/supervisor.md §3 · §4 · §5 · §6 · docs/06-security-and-privacy.md · ADR-005
- **Branch:** feat/supervisor
- **Source:** Phase 8 of the roadmap (docs/07-roadmap.md): a forced panic is recovered and logged, a crash loop stops at the threshold, and the security review checklist is complete
- [x] Two roles, one exe: with no flag the process is the supervisor, which takes the supervisor mutex and spawns the same exe with `--worker` and every argument it was given, so `--data-dir` (and the debug flags) reach the worker across a restart; a clean exit is Quit and the supervisor follows it out; a second launch still bows out on the supervisor mutex
- [x] Restart policy: a non-zero or signalled worker exit is a crash — recorded, then restarted after 1, 2, 4, 8, 16 s; a sliding ten-minute window stops it after five, with the `error-crash-loop` text naming the report folder (a message box in a release build, the console when there is one) and the supervisor exits; the crash counter is tested for both a loop and five crashes spread over hours
- [x] Crash reports: the Phase 0 panic hook, plus `ot_core::logging::record_worker_crash` for a non-panic exit — version, host, exit status, the last 200 log lines, the data root redacted; the newest 20 kept; no reminder titles, coordinates or user paths
- [x] Log retention: the existing daily files and 14-day sweep are covered by `ot_core`'s tests and stay as they were
- [x] Security review of imports and external data: a pass over every untrusted input reading the guard and its test — picture magic bytes/size/canonicalization/bounded decode, audio caps, HTTPS and response caps, update signature and hashes, parameterized SQL, rounded coordinates, redacted reports; recorded as a table in docs/06, one accepted risk (unsigned exe)
- [x] Debug checks: `--panic-now` panics every worker start for the crash loop; `--panic-once <marker>` panics only the first start so recovery can be watched; neither is in a release build
- [x] Test: backoff sequence and sliding window unit tests; CLI tests that a clean exit follows the worker, and that a crashed worker is restarted with the same `--data-dir`, its panic report kept and the restart logged; the CLI's app-starting tests now share one lock so the per-session instance mutex cannot make them race
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with no OmniToaster copy running: fmt and clippy clean, 736 tests, deny clean and "6 checks, all ok"
- [x] App: `--data-dir` in a scratch folder — scratch `--data-dir` with the debug build: **`--panic-once <marker> --data-dir D:\Temp\sup-check\data`** panicked the first worker — `panic: OmniToaster crash report` in the log, a `logs/crash/<time>.txt` panic report and a `supervisor-<time>.txt` worker-crash report — and the supervisor restarted it a second later (two processes alive, the Settings window back): a forced panic recovered and logged. Then **`--panic-now`** crashed five workers in a row: restarts waited 1, 2, 4 and 8 s, then `the worker crashed too often; the supervisor stops crashes=5` and `OmniToaster stopped restarting after repeated crashes. The crash reports are in D:\Temp\sup-loop\data\logs\crash.`, the supervisor gone and ten reports kept (five panic, five supervisor). **Not made:** the release build's message box (this debug build has a console, so the text went to stderr; the key parity test covers the localization), a tray Quit in the running app (the CLI test covers a clean exit and the supervisor following it), and the 14-day log sweep (the `ot_core` tests cover it).
- [x] Docs: supervisor spec (What is implemented) · docs/06 (the review table) · docs/03 (already described the design; it is now true) · CHECKLIST Phase 8 rows · CHANGELOG · GOTCHAS: nothing new
- **Notes:** The branch's CI did not run (BUG-0001 occurrence 6: two pushes and a `workflow_dispatch` created no run while the runner was mid-job for another repository), so this merged on the local gate under the path docs/09 now documents, with the release run on `main` as the check. The release build's message box cannot appear in this headless check because the debug build writes to its attached console; the text was seen on stderr and the localized key is tested by key parity. The supervisor's own log lines are in the same file as the worker's, which is what makes one log tail enough for the report. **Released:** v0.33.1 on 2026-11-30 — release run 160 planned it from the branch's own history, and both forges now publish v0.33.1 with the six assets; the earlier v0.33.0 release and tag were withdrawn after the release-commit race now filed as BUG-0021. The branch CI never ran (BUG-0001 occurrence 6) and the first two release attempts failed on the new CLI test, which compared an 8.3 temp spelling with the app's canonical one — fixed forward in `8ff05a8` and then in the release tree.


### BUG-0021 · A release can be published with its commit missing from main, and a re-pushed tag republishes

- **State:** Completed · **Spec:** docs/09-ci-cd-and-releases.md · **Phase:** 8 · **Branch:** fix/release-guards
- **Source:** the v0.33.x release churn, 2026-11-30
- **What happened:** the release run published the tag and the six assets, but its `chore(release)` push was lost because `main` had moved while the job ran (a test-only fix landed): the released commit was beside main, not on it. Then moving the v0.33.0 tag to the equivalent main commit made the tag push trigger a second publish of the *older* version, so the forge's newest release by date was the withdrawn one. The state was repaired by hand: v0.33.0's release and tag were deleted on both forges, v0.33.1 (whose commit now has `main` in its ancestry through a merge) is the only release of the batch, and both forges publish the same v0.33.1 with the same assets.
- [x] Understand and repair the state: v0.33.0 release and tag withdrawn on both forges; v0.33.1 kept, its commit merged into `main`, version 0.33.1 in the tree
- [x] Guard the workflow: the planning step refuses a newest tag that is not an ancestor of HEAD, the push step checks both pushes' exit codes and then proves the branch tip from `git ls-remote`, and the GitHub job fetches `main` and refuses a tag whose commit it cannot reach — so a lost push or an orphan tag fails the run instead of publishing
- [x] Guard the tag path: the plan step stops on an orphan newest tag *before* the republish branch can plan that older version again, which is the only path that produced the duplicate; a normal tag push has no release workflow on Forgejo (branches only) and the GitHub job's ancestor guard covers a mirrored one
- [x] Docs: docs/09 records the incident and all three guards (with the exit-code lesson) · GOTCHAS entry for `git merge-base --is-ancestor` and unchecked `git push` · this item
- **Notes:** Both forges were consistent again by the end (v0.33.1, same assets, `main` containing the released commit), which is what the hand repair was for. The guards were exercised against three throwaway repositories: a tag on the branch passes, a tag on a side commit is refused, and an unpushed HEAD is refused by the remote-tip check. The workflow files keep their YAML parse check in the local gate. **Verified in production (v0.33.2):** the release run 164 published; a second, duplicate dispatch run 165 was stopped before publishing when its push lost the race, which is the guard doing its job; the tag v0.33.1 is an ancestor of main so the plan guard passed. **Released:** v0.33.2, release run 164 on `07fe37c`, six assets on both forges. The branch CI not running is BUG-0001, still Blocked on the forge's dispatch.


### FEAT-0095 · Phase 9 close-out: the two missing pane screenshots and a truthful checklist
- **State:** Completed · **Spec:** docs/CHECKLIST.md Phase 9 · docs/screenshots/README.md · docs/04-ui-design.md
- **Branch:** feat/phase9-close
- **Source:** Phase 9's checklist, where the packaging rows still said Pending long after the pipeline shipped and the pane set was missing Weather and Announcements
- [x] Capture the two panes that shipped after the screenshot set was made, in both languages, on a scratch data folder, then say why Settings ▸ Weather shows no place (the first run has none, so notifications are off) and what the Announcements pane shows (the voice Windows found, and quiet hours): `settings-weather.png`, `settings-weather-ms.png`, `settings-announcements.png`, `settings-announcements-ms.png`, 896 × 599, Dark, debug build — added to both READMEs and to docs/screenshots/README.md
- [x] Tell the truth in the Phase 9 checklist: portable zip, checksums, signing, manifest, in-app updater, bilingual READMEs, attribution and screenshots are Completed with their evidence; the user guide, the JAKIM terms decision and the Malay review are the three left, each with what it needs named
- [x] Note the one reservation that remains honest: code signing is an accepted risk (docs/06), and the tray-menu, Azan/weather toast and flow GIFs are still listed as not captured in docs/screenshots/README.md
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with no OmniToaster copy running: fmt and clippy clean, 736 tests, deny clean and "6 checks, all ok"
- [x] App: the images themselves are the app check — captured from the running debug build, both languages, on a scratch `--data-dir`: Weather (English, no place set, notifications off; Malay, scrolled to the ten classes) and Announcements (English with Microsoft David found; Malay with the wrong-language notice because no Malay voice is installed), all Dark at 896 × 599
- [x] Docs: both READMEs (the two panes' paragraphs and their images) · docs/screenshots/README.md (status, table) · CHECKLIST Phase 9 · CHANGELOG · this item
- **Notes:** The screenshots are not stale for FEAT-0084's rail rename (they were taken now), unlike most of the older pane captures; that is said in docs/screenshots/README.md rather than silently fixed, because retaking all of them is a separate job. **Released:** v0.33.2 on 2026-11-30 — release run 164 published it with the six assets on Forgejo and the mirror published the same tag; the branch's own check, run 163, was created only after the merge and passed on the same tree.


### FEAT-0096 · The bilingual user guide, and a weather-change toast in both languages
- **State:** Completed · **Spec:** docs/CHECKLIST.md Phase 9 · docs/screenshots/README.md
- **Branch:** docs/user-guide
- **Source:** Phase 9's remaining item — the READMEs were the guide, and no separate step-by-step one existed in either language
- [x] Write `docs/user-guide.md` and `docs/user-guide.ms.md` in step with each other: install and portable mode, first run, the tray menu, reminders (including missed ones and their history), prayer times and Azan (source labels, offline data, calculated mode), weather (place, intervals, classes, haze and wind), time announcements (schedules, voices and their fallbacks, quiet hours), appearance and animation, libraries, updates, the data folder and backup, troubleshooting, uninstalling, and licence and attribution
- [x] Link the guide from the top of both READMEs, in each language
- [x] Capture a weather-change toast in both languages for the screenshot set — `weather-toast.png` (Drizzle) and `weather-toast-ms.png` (Hujan Renyai), 360 × 152, Dark, from a debug build on a scratch `--data-dir` with `--simulate-weather 51` — and put them in both READMEs and docs/screenshots/README.md
- [x] Tell the Phase 9 checklist the truth: the user guide is Completed, and the screenshot row now says 27 images and names what is still reserved
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with no OmniToaster copy running: fmt and clippy clean, 736 tests, deny clean and "6 checks, all ok"
- [x] App: the toast images are the app check — captured from the running debug build on a scratch `--data-dir`, twice: English `Drizzle / The weather changed from Clear to Drizzle.` and Malay `Hujan Renyai / Cuaca berubah daripada Cerah kepada Hujan Renyai.`, both 360 × 152 on Dark, both with the drizzle picture; the guide's wording follows panes and labels that were on screen during the phase's checks
- [x] Docs: both READMEs · docs/screenshots/README.md · CHECKLIST · CHANGELOG · this item
- **Notes:** The guide is written against this app, not aspirational: every step names a pane that exists and a label the app shows. The Malay text still needs a named native speaker's review (the separate Phase 9 sign-off row), as does the whole Malay translation; the parity test proves the keys exist, not that the words are right. **No release:** docs and images only — release run 168 on `333762b` was a green no-op and the GitHub CI on the same merge passed.


## v0.8.0 — Done 2026-11-29

The owner's list of 2026-11-27: toast polish, then Libraries (icons, images, audio) and
everything that picks from them. FEAT-0084 comes first for FEAT-0086, FEAT-0088 and
FEAT-0089; the toast items and the Prayer items are independent of it. Branch
`batch/v0.8.0`.

### FEAT-0082 · A small gap between the app icon and the title in a toast's header
- **State:** Completed · **Spec:** docs/specs/toast.md
- **Branch:** batch/v0.8.0
- **Source:** the owner's list of 2026-11-27
- [x] The header's icon and its title are set apart by a small, scaled gap, in every shape and at every size; the title still truncates rather than overflowing — `TITLE_GAP` of 12 points beside the old 8 (`ICON_GAP`, which the app name and the body image still use); the title still truncates
- [x] Test: the layout of the header with a long Malay title: nothing overflows and the gap is the shared constant, not a literal — the constant is larger than the other gaps and below the icon's side. **Weak:** it checks the constant, not a measured position; the real-font layout tests of the header (98 in `ot-toast`) still pass
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · `cargo test --workspace --locked -j 4 --no-fail-fast` · deny · self-test, with the owner's installed copy closed
- [x] App: `--data-dir ./tmp-data` — fire a test toast in each shape, English and Malay; the title no longer touches the icon — a weather and a prayer toast fired from their panes on a scratch folder, English and Dark: the title sits clear of the icon. **Not made:** Malay, the other shapes and themes, and a side-by-side with the old 8-point gap
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/specs/toast.md §4 and §8 · docs/11 · docs/specs/weather.md · CHANGELOG; README, CHECKLIST and GOTCHAS: nothing
- **Notes:** The owner's words: "In All Toast Notification -> Notification Title; add a gap slightly between the apps icon and the title."

### FEAT-0083 · A toast's bottom line is its location: the prayer's, and the weather's
- **State:** Completed · **Spec:** docs/specs/toast.md §8 · docs/11-prayer-and-azan.md · docs/specs/weather.md
- **Branch:** batch/v0.8.0
- **Source:** the owner's list of 2026-11-27
- [x] A prayer toast drops the source status line at the bottom and shows the prayer's location there, in the same font colour; the place line under the details goes. **Revised on the owner's word:** the line is the name, the zone code and the coordinates, on two rows — `prayer_spec` no longer takes a source note; its note is the place (`place_note`); the body is the template's or the built-in text only; `prayer_before_spec` the same
- [x] A weather toast moves its place to the bottom line the same way — `weather_spec`'s note is the place
- [x] The Prayer pane's preview and the real toast stay identical (one `ToastSpec`) — both callers in the window build the spec the same way; the fire/preview test asserts equality
- [x] Test: `ToastSpec` for a prayer and for a weather toast: the bottom line is the place, there is no source line and no place under the text; a toast with no place has no bottom line — `ToastSpec` for prayer, pre-prayer and weather (now the two-row `place_line`, with a test that two rows at 10 points measure within a point of the 26-point button row): the bottom line is the place, the body has none; none or blank means no bottom line; a long name is cut at 30; a user's own body is unchanged
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · `cargo test --workspace --locked -j 4 --no-fail-fast` · deny · self-test, with the owner's installed copy closed
- [x] App: a weather preview toast and a prayer preview toast on a scratch folder with a searched place, Kuching, Sarawak (zone SWK08): each ends with two dim rows beside Dismiss — "Kuching, Sarawak (SWK08)" over "1.55, 110.33" on the prayer toast, the name over the coordinates on the weather one — with no source label and nothing under the message. English and Dark only. **Not made:** Malay, a long name on screen, a typed-coordinates place on screen (unit test only), and the reminder ahead of a prayer
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/specs/toast.md §4 and §8 · docs/11 · docs/specs/weather.md · CHANGELOG; README, CHECKLIST and GOTCHAS: nothing
- **Notes:** Supersedes FEAT-0075's placement (the place beneath the text). The source label stays in Settings ▸ Prayer's status, which is where it was always a fact about the times.

### FEAT-0084 · Libraries: icons, images and audio, uploaded once and picked anywhere
- **State:** Completed · **Spec:** docs/specs/toast.md §8.1 · docs/06-security-and-privacy.md · docs/04-ui-design.md
- **Branch:** feat/libraries
- **Source:** the owner's list of 2026-11-27
- [x] Settings ▸ Picture Library becomes Libraries with three kinds — Icons, Images and Audio — in both languages — `settings-section-pictures`'s text is now Libraries / Pustaka (the key is unchanged); three buttons choose Images, Icons or Audio; every other mention of the old name was searched for (GOTCHAS)
- [x] Audio: the user uploads a sound (MP3, WAV and the formats the spec allows) with a name of their own; it is checked by magic bytes and size, copied in under a content-hashed name, and decoded with a bound, like every import — one import path, `ot_ui::audio_import`, shared with the Prayer pane's own sound upload; a name from the file's stem, editable; Play Sound, Stop and Remove per row; WAV, MP3 and Ogg only (the spec's formats)
- [x] Icons: a library kind of their own, from 16 × 16 to 256 × 256 px, checked and stored the same way — `assets::import_icon`: 16 to 256 on each side, read from the header before any copy
- [x] A shared picker (a dropdown of the library's entries) that any pane can use, with the built-in choices listed first — **Moved to FEAT-0088** (with the advisor's reasoning: a component with no caller cannot be checked in the app). The Appearance icon picker still lists Images, so nothing that worked as an icon stopped
- [x] A migration for the audio and icon kinds if the schema needs one — **none needed**: `asset.kind` has no CHECK constraint and `label` and `sound_id` already exist
- [x] Test: the import checks for audio and icons: size, magic bytes, traversal, content-hashed relative path, bounded decode, the icon size range; the library lists, renames and removes, and refuses to remove what is in use — 7 store tests (icon range with nothing left behind, three lists, one file across kinds, a used sound asks first, the answer names the other library), 3 library-thread tests, 2 audio import tests, the key coverage in both languages; **not covered by a layout test:** the Libraries pane lives inside the window, so its Malay and narrow layout was looked at in the app instead
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · `cargo test --workspace --locked -j 4 --no-fail-fast` · deny · self-test, with no OmniToaster copy running
- [x] App: `--data-dir ./tmp-data` — upload a sound and an icon, name them, see them listed; remove one that is in use and be told — scratch `--data-dir`, real file dialog: an icon uploaded and named from its file; an 8 × 8 icon refused with the size rule in red; two sounds uploaded (one with a very long name) and listed; a fake MP3 refused by its bytes; the same sound again answered "already in the Audio library"; a picture already in Icons offered to Images answered "already in the Icons library, as icon32"; Remove on a sound Fajr uses (set by SQL, since no pane can pick a library sound until FEAT-0088) asked first and named the templates. Malay at 570 px wide fits. **Not made:** Play Sound heard (only that the button is there), Remove Anyway in the app (thread test only), Light and System themes, and 150–200% DPI
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec §8.1 rewritten (it said the opposite) · 04 · both READMEs · screenshots (three retaken or new; the rest recorded as stale, and retaken on 2026-12-02 with the three, thirteen pictures in all — `docs/screenshots/README.md`) · CHANGELOG · GOTCHAS
- **Notes:** The first of the batch: FEAT-0086, FEAT-0088 and FEAT-0089 pick from these libraries. Audio is the one new media kind and goes through `.claude/rules/security.md`'s import path in full.

### FEAT-0085 · Settings ▸ Reminders: the list of reminders in structure, with separators or cards
- **State:** Completed · **Spec:** docs/specs/reminders.md §10 · docs/04-ui-design.md
- **Branch:** feat/reminder-cards
- **Source:** the owner's list of 2026-11-27
- [x] Each reminder in the list is a card, or a row with a horizontal separator, whichever reads better at 100–200% and in Malay; chosen and shown to the owner before it is kept — **the owner chose cards**; each card holds the title in the body face over the type and next time in the dim colour, in a raised rounded box with an 8-point corner, filled with the selection colour when chosen, outlined in the accent with a pointing hand when hovered, and a clear 10-point gap between cards
- [x] The two-column layout of FEAT-0073 is kept, and a long list still lays out only the rows in view — the cards fill the list column, the narrow window still stacks the list over the form, and `show_rows` still draws only the cards in view
- [x] Test: the layout test with long titles in both languages; a thousand reminders still lay out only what is in view — the layout test now carries a long English title and a long Malay one through every width, language and scale; the thousand-row test counts the titles actually laid out (a title is a Label now, so it reads the accesskit value rather than the label) and still caps at 12; the two-column and selection tests pass through the cards
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with the owner's installed copy closed so the single-instance tests could take their name: fmt and clippy clean, 699 tests, deny's four passes, and "6 checks, all ok"
- [x] App: `--data-dir ./tmp-data` — the list with several reminders, English and Malay, narrow and wide, all three themes — scratch `--data-dir` with five planted reminders (short, long Malay and long English titles), English and Malay, wide (896 px, two columns) and narrow (620 px, the list stacked above the form), Dark, Light and System: each reminder a card with a clear gap, long titles truncated, the chosen card filled with the selection colour and its form showing it. **Not made:** a hover outline captured (the pointer is in the code, not in these stills), 100–200% display scaling on screen (the layout test covers scales), a thousand reminders in the app (the test covers it), and System resolving differently from Dark on this machine (it resolved to Dark)
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/specs/reminders.md §10 · docs/04 · both READMEs · CHANGELOG · CHECKLIST · GOTCHAS · docs/screenshots/README.md; `settings-reminders.png` and `settings-reminders-ms.png` retaken (896 × 780, Dark, debug build, scratch `--data-dir`, two reminders with the first open, the cards and their gap)
- **Notes:** The owner chose cards, then asked for "a gap between card in reminder list". A card's height is fixed because a long title or detail truncates on one line; that is what keeps the list's scroll maths cheap with a thousand reminders. **Released:** v0.27.0 on 2026-11-29 - release run 132 on `ba7b95e` green with the six assets on Forgejo (`527e072`), and the GitHub mirror published its own v0.27.0 from the same commit.

### FEAT-0086 · A reminder's own image, sound and accent colour, from the libraries
- **State:** Completed · **Spec:** docs/specs/reminders.md · docs/specs/toast.md §8
- **Branch:** feat/reminder-media
- **Depends on:** FEAT-0084
- **Source:** the owner's list of 2026-11-27
- [x] The reminder editor has an Image and a Sound dropdown filled from the Images and Audio libraries (built-in choices first) and an accent colour of its own — Picture, Accent and Sound rows in the editor on the shared `library_picker`, with "Upload a New ..." last; the picture lists the Images library with the type's built-in picture as the empty choice, and the sound lists silence, the short chime, then the Audio library; migration 011 adds `reminder.image_id`, `accent_color`, `sound_mode` and `sound_id`; the Libraries pane's in-use question counts a reminder, and its message says whatever uses an entry falls back to its default
- [x] The toast built for the reminder uses them; empty means the type's default — `reminder_toast::content` takes the reminder's own picture and accent first, then its type's template's, then the built-in picture and the global accent; `reminder_toast::clip_for` takes its own sound, then the template's, then silence, and it stops with the toast
- [x] Test: a reminder saved with an image, a sound and an accent reads back and builds a `ToastSpec` that carries them; a removed library entry falls back to the default and says so — a store round-trip on create and update, `content()` precedence and `clip_for` for each mode, the editor's draft round-trip, and a removed entry clearing the reference while the in-use question still names the reminder; mutation checks on the toast's picture and the store's image column, each caught; the version-10 database upgrades with its reminders kept
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with the owner's installed copy closed so the single-instance tests could take their name: fmt and clippy clean, 698 tests, deny's four passes, and "6 checks, all ok"
- [x] App: `--data-dir ./tmp-data` — make a reminder with an uploaded sound and image and its own accent; fire it — scratch `--data-dir` with the debug build, English, Dark: a "Team meeting" Custom reminder given the library's "Blue meeting picture", a ticked accent (#3b9eff) and the library's "Long bell ding" in their own rows; saved for 10:12; the log has `reminder fired ... late_ms=12`, `a reminder fire became a toast`, and `playing a clip clip=File(.../assets/t86bell.wav)`; the captured toast showed the blue picture beside the text, the app's own header icon and Snooze/Dismiss. **Not made:** hearing the sound, an accent visibly different from the global default (the default blue swatch was kept), the "Upload a New ..." dialog in this editor (the same picker and importer FEAT-0088 checked), Malay and Light/System themes, and clicking the Libraries pane's in-use question (tested)
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/specs/reminders.md §9, §10 and "What is implemented" · docs/specs/toast.md §8.1 · docs/05 (the reminder's columns and migration 011) · both READMEs · CHANGELOG; CHECKLIST and GOTCHAS: nothing new
- **Notes:** The third of the batch's Libraries pickers, and the only one on a notification rather than on a type's template: the picture, accent and sound override what the reminder's type gives, and an empty choice is that type. The sound is silent by default, as every reminder was before it. Its stop on dismissal is the same `sounding` set the prayer's and weather's use **Released:** v0.25.0 on 2026-11-29 - release run 125 on `a7ccabb` green with the six assets on Forgejo (`d08026b`), and the GitHub mirror published its own v0.25.0 from the same commit.

### FEAT-0087 · Prayer notifications for Imsak and Dhuha
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §1, §8 and §9
- **Branch:** feat/imsak-dhuha
- **Source:** the owner's list of 2026-11-27
- [x] Imsak and Dhuha can be switched on in Settings ▸ Prayer, each with its own template and a default sound (the chime, not the Azan, for both), and appear in the day's times — `[prayer] notify_imsak` and `notify_dhuha`, off by default, two checkboxes in Notifications; migration 013 gives each a `category` template row; the day's list shows them only while switched on, Imsak before Fajr and Dhuha after Syuruk; `PrayerSettings::enabled_prayers` puts all nine keys in the order of the day, and `ot_ui::prayer::default_sound` gives both the chime
- [x] The scheduler fires them like the other prayers, with the catch-up window; Dhuha's time comes from the source or the calculation as the spec says — the service maps JAKIM's own imsak and dhuha keys through, and the calculated day derives them from Fajr and Syuruk by JAKIM's offsets (ten minutes before, twenty-five after: spec §8, amended from "not calculated"), each `None` exactly when its base is; the scheduler fires them through the same managed rows and lists a missed one inside the Azan window
- [x] Test: both prayers' times for JAKIM and calculated sources, the scheduler's fire times and catch-up for each, and the key parity of their names in both languages — the calculated day carries all eight in order and the offsets hold on all 30 JAKIM days of SGR01; a chain test proves the calculated resolution has all eight; the scheduler fires Imsak then Dhuha at their instants and lists a missed Dhuha inside the hour, dropping it past it; the settings' order, the pane's conditional list and the 9-row name table (both languages) are tested
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with no OmniToaster copy running: fmt and clippy clean, 705 tests, deny's four passes, and "6 checks, all ok"
- [x] App: `--data-dir ./tmp-data` — turn both on, see them in today's times and fire a test of each — scratch `--data-dir` with a manual place (Kuala Lumpur, 3.14/101.69) and the source set to Calculated: the Notifications block showed the four checkboxes in the day's order (Imsak, Syuruk, Dhuha, Jumu'ah); Imsak and Dhuha were ticked and the file read `notify_imsak = true` / `notify_dhuha = true`; Today's Prayer Times then had eight rows with Imsak 5:39 (Fajr 5:49 minus ten) and Dhuha 7:28 (Syuruk 7:03 plus twenty-five); unticking Dhuha removed its row at once and ticking it again brought it back; a Preview Toast of each fired, 'Imsak / It is time for Imsak.' over the pre-dawn masjid and 'Dhuha / It is time for Dhuha.' over the mid-morning one, each with its template's Sound defaulting to Short Chime; in Malay the labels read 'Beritahu untuk Imsak (Penamat Sahur)' and 'Beritahu untuk Dhuha (Solat Sunat Pagi)' and the list is Imsak, Subuh (Fajr), Syuruk (Sunrise), Dhuha, Zohor (Dhuhr), Asar (Asar), Maghrib, Isyak (Isha). **Not made:** a real fire at a real prayer time (the scheduler tests fire both at their instants and list a missed Dhuha), JAKIM's own published imsak and dhuha in the app (the tests use the captured fixture), a pre-prayer reminder for either (not asked for), and Light and System themes
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/11-prayer-and-azan.md §1, §5, §8, §9 (what was "not calculated" now says how the calculated pair is derived) · docs/05 (migration 013) · docs/10 (the name table's two new rows) · both READMEs · CHANGELOG · CHECKLIST; GOTCHAS: nothing new
- **Notes:** The owner's list said Dhuha's time "comes from the source or the calculation as the spec says"; the spec said calculated mode gives six instants and that Imsak and Dhuha are JAKIM's own, so the spec was amended: the calculated day derives them by JAKIM's own observed offsets, and where JAKIM is the source its own published times are used. Neither is a call to prayer, so both default to the short chime (CR-0008). **Released:** v0.29.0 on 2026-11-29 - release run 138 on `7a4997f` green with the six assets on Forgejo (`bed1147`), and the GitHub mirror published its own v0.29.0 from the same commit.

### FEAT-0088 · Each prayer's own icon, image and sound, from the libraries
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §8
- **Branch:** feat/prayer-pickers
- **Depends on:** FEAT-0084
- **Source:** the owner's list of 2026-11-27
- [x] A shared dropdown picker over the libraries (the built-in choices first, "Upload a New …" last), moved here from FEAT-0084 so it has a caller; an icon column on `category` with its migration, so an icon can be "in use" — `ot_ui::library_picker` (a kittest test clicks a built-in, an entry and Upload); migration 010 adds `category.icon_id`, tested on a version-9 database that has a customised template; `templates_using` and Remove see icons
- [x] Each prayer's template gets an Icon, an Image and a Sound dropdown from the libraries, not only the built-in picture; empty means the built-in — Icon, Picture and Sound dropdowns in Settings ▸ Prayer; the sound is one dropdown (Short Chime, Full Azan, Silent, then the Audio library), and the old Choose Audio File path and its keys are gone. The individual built-in pictures are not offered (they have no `asset` row)
- [x] Test: a template saved with a library icon, image and sound reads back and builds a `ToastSpec` that carries them; the preview matches the real toast — a template saved with an icon, image and sound reads back and builds a `ToastSpec` carrying them for the fire, the pre-prayer reminder and the Preview (equal); mutation-checked by dropping the icon from the spec; an upload is chosen in its own dropdown and dropped for another prayer; the layout test with the new rows and a very long Malay sound name
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · `cargo test --workspace --locked -j 4 --no-fail-fast` · deny · self-test, with no OmniToaster copy running
- [x] App: `--data-dir ./tmp-data` — choose an uploaded icon, image and sound for one prayer; the Preview and a real fire agree — scratch `--data-dir`, real file dialog: an icon, a picture and a sound each uploaded **from their own dropdown** and chosen at once by name (the sound as "ding", straight away); Save Template; Preview Toast showed the red icon in the header and the orange picture; reopened, the template read back all three; Malay shows the built-ins first and the upload last. **Not made:** a real prayer fire (no debug path; the equality test covers it), hearing the sound, Remove-while-chosen in the app, Light and System themes
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/11 (Template pickers) · docs/05 (migration 010) · toast spec §8.1 · both READMEs · CHANGELOG · GOTCHAS; screenshots: none retaken (the README has no Prayer-template screenshot beyond the whole-pane one, which is listed as stale in `docs/screenshots/README.md`)

### FEAT-0089 · Each weather condition's own icon, image and sound, from the libraries
- **State:** Completed · **Spec:** docs/specs/weather.md §6
- **Branch:** feat/weather-pickers
- **Depends on:** FEAT-0084
- **Source:** the owner's list of 2026-11-27
- [x] Each condition's template gets the same Icon, Image and Sound dropdowns, not only the built-in picture — Icon, Picture and Sound dropdowns in Settings ▸ Weather on the shared `library_picker`; the icon lists Icons then Images, the picture the Images, and the sound lists Silent, Short Chime then the Audio library (the Azan stays the Prayer's); "Upload a New …" is last in each and the upload is chosen at once; `set_weather_template` writes `icon_id` and `sound_id` with the other columns
- [x] Test: as FEAT-0088 for a weather template — a template saved with a library icon, image and sound reads back and builds a `weather_spec` carrying them for the fire and the Preview (equal); the toast's header icon, body picture and the clip its template plays (`weather_pane::clip_for`: silence, the chime, the library clip, a missing clip as the chime); an upload is chosen in its own dropdown and dropped for another condition; mutation checks on the spec's icon and the store's icon column, each caught; the layout test with the new rows and a long Malay sound name
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with the owner's installed copy closed so the single-instance tests could take their name: fmt and clippy clean, 693 tests, deny's four passes, and "6 checks, all ok"
- [x] App: `--data-dir ./tmp-data` — choose them for one condition; the Preview and a simulated change of weather agree — scratch `--data-dir` with the debug build, English, Dark: the Thunderstorm template's Icon, Picture and Sound chosen from library entries in their own dropdowns (App Icon -> "Red storm mark", "Orange storm picture", "Ding ding"); Save Template; Preview Toast showed the red icon in the header and the orange picture, and the log says `playing a clip clip=File(.../assets/t89ding.wav)`; relaunched with `--simulate-weather 95`, the change Clear to Storm fired the same toast - its capture is byte-identical to the Preview's - and the same clip played. **Not made:** hearing the sound, the "Upload a New ..." dialog in this pane (the same picker and importer FEAT-0088 checked in the Prayer pane), Malay and Light/System themes, and a clip removed from the library while chosen
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/specs/weather.md §6 and "What is implemented" · both READMEs · CHANGELOG · CHECKLIST · GOTCHAS; screenshots: none retaken (the README has no Weather-pane screenshot)
- **Notes:** The last of the batch's three Libraries pickers: FEAT-0086 carries the same rows to the reminder editor. **Released:** v0.24.0 on 2026-11-29 - release run 122 on `c883e31` green with the six assets on Forgejo (`f5b677d`), and the GitHub mirror published its own v0.24.0 from the same commit.

### FEAT-0090 · How long a prayer toast stays before it dismisses itself
- **State:** Completed · **Spec:** docs/specs/toast.md · docs/11-prayer-and-azan.md
- **Branch:** feat/prayer-toast-duration
- **Source:** the owner's list of 2026-11-27
- [x] One setting in Settings ▸ Prayer for how long every prayer toast stays before it dismisses itself, within the enforced minimum and maximum, overriding the general duration for prayer toasts only; the current behaviour is the default — **Prayer Toast Duration** in the Notifications block: Until Dismissed (the default, the persistent toast of before, capped at ten minutes) or 5 to 60 seconds; `PrayerSettings::toast_duration()` brings a hand-edited value into the model's 3–60 s range, and `ot_toast::spec::DURATION_SECS` clamps it again in the spec builder
- [x] Hovering still pauses the countdown — the model's countdown is unchanged; a non-persistent toast's hover pause is the shared behaviour
- [x] Test: the setting reads, clamps and builds a prayer `ToastSpec` with that duration while a reminder toast keeps the general one — `toast_duration()` for 0, 2, 8 and 500; `prayer_spec` persistent by default, timed with the chosen seconds, clamped at 3 and 60, Dismiss only; a reminder spec keeps the general 12 s; mutation-checked by forcing the timed prayer toast persistent, caught
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with the owner's installed copy closed so the single-instance tests could take their name: fmt and clippy clean, 699 tests, deny's four passes, and "6 checks, all ok"
- [x] App: `--data-dir ./tmp-data` — set a short duration; a prayer test toast goes away by itself, and an Azan with its sound still plays to its end — scratch `--data-dir` with the debug build, English, Dark: Settings ▸ Prayer's Prayer Toast Duration taken from "Until Dismissed" to "5 seconds" (the file then reads `[prayer] toast_seconds = 5`); Preview Toast with the Fajr template's default Full Azan: the toast appeared (captured) and eight seconds later no toast window was left — it dismissed itself instead of staying to the ten-minute cap — and the log has `playing a clip clip=AzanSubuh` with no `the clip was stopped` after the toast closed, so the Azan kept playing. **Not made:** hearing the sound, pressing Dismiss on a self-dismissing toast (the stop is in the button path, tested by construction, not clicked), the default's ten-minute cap in the app, hover pause (the model's, unchanged and tested in `ot-toast`), Malay and Light/System themes
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/specs/toast.md §6 · docs/11-prayer-and-azan.md §9 (the toast and the sound) · both READMEs · CHANGELOG · CHECKLIST; GOTCHAS: nothing new
- **Notes:** The owner chose one duration for all prayer toasts, not one per prayer. **Interpretation of "the current behaviour is the default":** Until Dismissed keeps the persistent, ten-minute-capped toast of FEAT-0058; a chosen duration makes it an ordinary timed toast. A toast that dismisses itself leaves its Azan playing (the window tracks it separately from the toasts whose sound stops with them), and pressing Dismiss still stops the clip **Released:** v0.26.0 on 2026-11-29 - release run 129 on `c7d5185` green with the six assets on Forgejo (`d60de21`), and the GitHub mirror published its own v0.26.0 from the same commit.

### FEAT-0091 · A reminder's own header icon, from the libraries
- **State:** Completed · **Spec:** docs/specs/reminders.md §9 and §10 · docs/specs/toast.md §8.1
- **Branch:** feat/reminder-icon
- **Source:** the owner's request of 2026-11-29: "make for each reminder also can have own icon"
- [x] Each reminder can choose its own header icon — an icon or an image from the libraries — on top of its type's template's, then the app's own; migration 012 adds `reminder.icon_id`, the store saves and reads it, removing a library entry clears it, and "in use" sees it
- [x] The editor has an Icon row beside the picture, accent and sound rows, with Upload a New Icon, and the toast wears the icon (its own, then its type's, then the app's)
- [x] Test: the store round-trips the icon and clears it with its entry, a reminder's icon counts as in use, the editor round-trips it, and the toast prefers the reminder's own over its type's; mutation-checked by dropping the toast's precedence and by making the update write no icon, both caught
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with no OmniToaster copy running: fmt and clippy clean, 700 tests, deny's four passes, and "6 checks, all ok"
- [ ] App: `--data-dir ./tmp-data` — choose an icon for a reminder, save, and see it in the editor and on the toast — scratch `--data-dir` with an icon library entry (a 32 x 32 PNG named Star, inserted as the importer would) and one reminder: the editor's new Icon row showed App Icon, its dropdown listed App Icon, Star and Upload a New Icon, Star was chosen and Save wrote `icon_id = 'star-sha'`; the editor then showed Star with "Your settings are saved", and the reminder fired with the toast's header wearing Star (`a reminder fire became a toast`). Malay: the row reads Ikon, Star. **Not made:** uploading an icon from the dialog inside the reminder editor (the same importer as the prayer pane, whose upload tests already cover it), the type-template fallback and the app-icon fallback in the running app (unit-tested), and Light and System themes
- [x] Docs: spec · toast spec · docs/05 · READMEs · CHANGELOG · TASKS · CHECKLIST · GOTCHAS — docs/specs/reminders.md §9 and §10 · docs/specs/toast.md §8.1 (the icon sentence) · docs/05 (the reminder columns and migration 012) · both READMEs · CHANGELOG · CHECKLIST · docs/screenshots/README.md; settings-reminders.png and settings-reminders-ms.png retaken with the Icon row; GOTCHAS: nothing new
- **Notes:** The owner's earlier reminder media (FEAT-0086) gave each reminder a picture, accent and sound; the templates' icons were FEAT-0088's. This row mirrors the prayer and weather editors: Icons first, then Images, because a header takes either; no new Fluent strings. **Released:** v0.28.0 on 2026-11-29 - release run 135 on `87744bc` green with the six assets on Forgejo (`3f6c99f`), and the GitHub mirror published its own v0.28.0 from the same commit.

## v0.7.1 — Done

A patch off `main` while FEAT-0072 is open, on `fix/window-icon`.

### BUG-0018 · The Settings window and its taskbar button show eframe's "e", not the app's icon
- **State:** Completed · **Spec:** docs/04-ui-design.md
- **Branch:** fix/window-icon
- **Source:** the owner: "Why is the apps icon not follow the icon that I gave before? The icon not showing in the apps and taskbar"
- [x] Establish the cause: the exe's file icon and the tray icon come from the resource `build.rs` embeds, but the Settings window is an eframe window and nothing called `ViewportBuilder::with_icon`, so Windows shows eframe's default "e" in the title bar and on the taskbar button (visible in the screenshots taken for FEAT-0080)
- [x] Test: `the_settings_window_carries_the_apps_own_icon_not_eframes_default` fails (the viewport has no icon) before the fix and passes after it: a 256 × 256 RGBA icon that is not blank
- [x] Fix: `window_viewport()` hands the window the 256-pixel master of the icon set, decoded with `image` (PNG only, already in the tree)
- [x] Gate: fmt · clippy -D warnings · `cargo test --workspace --locked -j 4 --no-fail-fast` · deny check · --self-test — all passed once the owner's installed copy (which holds the single-instance names) was closed
- [x] App: debug build on a scratch `--data-dir`: the Settings window's title bar shows the app's icon where it showed the "e". **Not made:** the taskbar button, which uses the same window icon but was not captured (a desktop grab would show other apps)
- [x] Docs: CHANGELOG · TASKS; GOTCHAS: nothing new
- **Notes:** The toast windows have no taskbar button and were not changed.

## v0.7.2 — Done 2026-11-29

A patch off `main` while v0.8.0's items wait, on `fix/bug-0019-update-chain-flake`.

### BUG-0019 · The release's Tests step fails on the update chain's replayed-release test
- **State:** Completed · **Spec:** docs/09-ci-cd-and-releases.md · docs/specs/updater.md
- **Branch:** fix/bug-0019-update-chain-flake
- **Source:** release run 116 on `main` (`7bbad21`) failed twice at the Tests step, both attempts on `chain::an_old_signed_release_replayed_as_the_latest_is_not_newer` with `left: Err(Network("timeout: global"))`; the same code had passed CI on `feat/prayer-pickers` (run 115)
- **Verified:** the new test fails on the old server (a five-second read timeout on the second connection) and passes on the new one; `cargo test -p ot-update --lib` 0 failures in 30 runs after
- [x] Establish the cause: the chain tests' HTTP server accepted one connection at a time and, after answering, read from it until the client closed; a pooled keep-alive connection the client held for a moment blocked the accept loop, so the test's third request waited out the agent's ten-second timeout. The test makes three requests where the others make one or two
- [x] Test: a client that asks and then holds its connection open must not stop a second connection being answered — `the_test_server_answers_a_new_connection_while_an_earlier_one_is_still_open` fails on the old server (read timeout after five seconds) and passes on the new one
- [x] Fix: one thread per accepted connection (`serve_on`/`answer`), and `release_of` binds its listener once instead of a probe port it drops and takes again; the file's two copies of the server become one
- [x] Gate: fmt · clippy -D warnings · `cargo test --workspace --locked -j 4` · deny check · --self-test — all passed, with the owner's installed copy closed so the single-instance tests could take their name: fmt and clippy clean, 688 tests, deny's four passes (two duplicate-crate warnings only), and "6 checks, all ok"
- [x] App: not applicable — test code only
- [x] Docs: CHANGELOG · GOTCHAS · TASKS
- **Notes:** v0.23.0 waited on this: `main` had the prayer pickers merged and the release had published nothing. The failure was in the release job, not the check job, so a green check run on the branch is not the proof — the release run that follows the merge is. **Verified by the release:** merging to `main` (`5557070`) ran release 118 green on 2026-11-29 at 08:37 local, publishing v0.23.0 (commit `a525130`) with all six assets on Forgejo; the GitHub mirror's Release workflow then published its own v0.23.0.

## v0.7.0 — Done 2026-11-30

The in-app updater (FEAT-0008's scope, split into steps), on `feat/updater`. The
owner's request, 2026-11-27: update from GitHub for a copy downloaded from GitHub and
from git.zacx.net for one downloaded from there (ADR-024, modelled on the sibling
`lock-screen`'s updater). FEAT-0008 is superseded by FEAT-0077 to FEAT-0081.

### FEAT-0077 · The update source and the check: which forge, and is there a newer release
- **State:** Completed · **Spec:** docs/specs/updater.md §3.1 · ADR-024
- **Branch:** feat/updater
- **Depends on:** CR-0009
- [x] `ot-update`: the repository baked at build time through `OMNITOASTER_RELEASE_REPO` (the release script sets it), the latest-release API derived for GitHub and for a Forgejo, a malformed value refused — `source.rs`; `scripts/build-and-package.ps1` sets the variable before the build; `build.rs` rebuilds on a change
- [x] The release read in the one shape both forges answer; versions compared by semver; stable releases only; a release lacking the manifest, its signature or the exe is "not installable" — `release.rs`; both captured answers (2026-11-27) read to the same version and the three assets
- [x] `check::Client`: one blocking attempt, cancellable, size-capped, HTTPS only, named failures; the live check against both forges, `#[ignore]`d — `check.rs`; the live test run by hand against git.zacx.net and github.com and passed
- [x] Test: both forges' real answers parsed from fixtures; semver ordering; drafts, prereleases and broken answers; the client against a local server (offer, up to date, not installable, 404, 503, a broken body, the cap, a cancel, unreachable); the repository parser's refusals; a build with nothing set reads the Forgejo — 20 tests and the live one; the source tests also pass with a GitHub repository baked in (`OMNITOASTER_RELEASE_REPO` set)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test **Close-out, 2026-11-30:** the gate ran green over this code with FEAT-0079 and FEAT-0080 (fmt, clippy, the workspace tests, deny, self-test), and CI run 102 passed on the branch.
- [x] App: `--data-dir ./tmp-data` — not applicable on its own — nothing in the app uses it until FEAT-0080's pane **Close-out, 2026-11-30:** FEAT-0080's pane uses it: Check Now against git.zacx.net answered "You have the latest version (0.18.0)" on 2026-11-27, and `verify-release.ps1` found each forge's own update source in its v0.19.0 exe (FEAT-0081).
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS **Close-out, 2026-11-30:** ADR-024, `docs/specs/updater.md` §3.1, `docs/09`, `docs/03` and the CHANGELOG were written with the item; README came with FEAT-0080.
- **Notes:** Tried: a release exe built with `scripts/build-and-package.ps1 -RepoUrl https://github.com/mzaki-raup/omni-toaster` carried **neither** repository string, because nothing links `ot-update` yet and the linker drops it. So "the exe reads its own forge" is **not yet shown**; FEAT-0081 shows it once the pane (FEAT-0080) links the crate, by finding the string in each forge's exe. Also found: `.claude/rules/build-and-run.md` says to run the packaging script with `-Version 0.0.0-local`, which the script refuses (it wants a release version, and then that the binary reports the same one), so a local dry run needs a build at the version the script is given.

### FEAT-0078 · Verifying and downloading: the signed manifest, the hash, the staged file
- **State:** Completed · **Spec:** docs/specs/updater.md §3 · §4 · §6 · docs/06-security-and-privacy.md
- **Branch:** feat/updater
- **Depends on:** FEAT-0077
- [x] Fetch `manifest.json` and `manifest.json.minisig` from the release's assets; verify the minisign signature against the public key embedded in the exe (`keys/minisign.pub`) **before** reading the manifest; fail closed — `Client::verified_manifest`; `verify::verify_manifest` with `minisign-verify`, the key embedded with `include_str!`; **the real v0.18.0 manifest and signature verify against it**
- [x] Compare the manifest's version with the release's and the running one; refuse a manifest older than the running version — the release's version, newer than the running one, and `min_supported_version`; a replayed old release is `NotNewer`
- [x] Download `OmniToaster.exe` into `OmniToasterData/cache/update/` with the manifest's size as the cap; check its SHA-256 against the manifest; delete it on any mismatch — `Downloader::download`: chunked, cancel between chunks, abandoned past the manifest's size, renamed only on matching length and digest, deleted otherwise
- [x] Stage it beside the running exe as `OmniToaster.exe.new` only when the folder is writable; otherwise say so and offer the manual zip — `stage` through a `.part` name with the digest re-checked; `NotWritable` instead of a crash; the running exe is never touched
- [x] Test: a tampered manifest is rejected and nothing downloads; a corrupted download is rejected and deleted; an oversize answer is abandoned; a read-only folder says so — 17 more tests (46 in all): the real signature, a one-byte tamper, another key, garbage keys and signatures, a signed non-manifest, the whole chain against a local server with a throwaway key, each attack above; **the signature check and the digest check were each broken on purpose and caught (4 tests and 1)**
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — download and verify a real release into `cache/update/` without installing. **Made, with the owner's say-so (2026-11-27):** `a_live_release_verifies_downloads_and_stages_from_both_forges` — against **both** forges, the real v0.18.0 manifest's signature verified with the key embedded in the crate, the real `OmniToaster.exe` (about 16 MB each, different digests, each from its own forge) was downloaded and held to its signed size and SHA-256, and staged beside a stand-in in a scratch folder (deleted); nothing was run or installed. Found on the way: the test first used a pretend running version of 0.0.1, which the check rightly refused as too old to update in place (the release needs at least 0.1.0) — so that guard works against a real manifest; the test now uses 0.1.0. **Not made:** the pane, the swap and a restart, which are FEAT-0079 and FEAT-0080 **Close-out, 2026-11-30:** the parts not made were other items' and are done: the pane (FEAT-0080) and the swap (FEAT-0079).
- [x] Docs: ADR-024's update · `docs/specs/updater.md` §3.2 · CHANGELOG; README and GOTCHAS: nothing yet

### FEAT-0079 · The swap: an update helper replaces the exe, restarts, and rolls back
- **State:** Completed · **Spec:** docs/specs/updater.md §5 · docs/specs/supervisor.md
- **Branch:** feat/updater
- **Depends on:** FEAT-0078
- [x] The worker asks the supervisor to apply the staged file; the supervisor stops the worker, renames the exe to `.old`, renames `.new` into place and starts the new worker — built as an update helper (`--apply-update`), not the supervisor, which does not exist until Phase 8: spec §3.3; the worker does not yet ask — FEAT-0080 starts it
- [x] A new worker that does not report its version in time is rolled back: `.old` restored, the worker restarted, the user told — 30 s confirmation (`cache/update/confirmed`); `.failed` kept, `.old` restored, old program restarted, `rolled-back` note. The user is told in FEAT-0080
- [x] `.old` is deleted on the first successful run; the data folder is untouched throughout — by the new program after start-up; `OmniToasterData/` only gains `cache/update/`
- [x] Test: the swap and the rollback sequences against throwaway files; the data folder byte-identical — 12 `swap` unit tests with fake processes plus 4 integration tests with real copies of the exe (swap and confirm, will-not-start, wrong version, nothing staged)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — update a copy in place from a real release and watch it restart on the new version; then a deliberately broken one rolls back — two real exe copies in a scratch folder: the helper swapped the staged one in, the new one started with the original arguments and confirmed. Not made: from a real release, because nothing in the app triggers it yet (FEAT-0080)
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec §3.3 · CHANGELOG; README and GOTCHAS: the `--` separator needed whitelisting in the option check; nothing else

### FEAT-0080 · Settings ▸ Updates: version, source, Check Now, and Install
- **State:** Completed · **Spec:** docs/specs/updater.md §7 · docs/04-ui-design.md
- **Branch:** feat/updater
- **Depends on:** FEAT-0077, FEAT-0078
- [x] The pane: the running version, which source this copy uses (shown, not editable), Check Now, the last check and its result, the release notes link, and an install button with what will be installed — `update_pane`: version, source, Check Now, last check, Release Notes link, Download and Install, Cancel and Restart to Finish; spec §3.4
- [x] Automatic checking on or off (a daily check at most, off by default until decided); the whole check can be turned off, which sends nothing — `[updates] enabled` (default on) and `automatic` (default off); a day at most through `cache/update/last-check`; off sends nothing
- [x] Every string a Fluent key in both languages; empty, checking, up to date, available, not installable and failed states each say something; Malay at its longest — `update-*` and `settings-section-updates` in both files; every state has a sentence; the layout test holds the longest states at 100–200%, narrow and pseudo-locale
- [x] Test: the layout test with the pane; the states; the service checks off the UI thread and cancels — 8 service tests (off sends nothing — broken on purpose and caught; automatic on, off and once a day; progress; cancel; drop cancels), 4 pane state tests, the layout test with six pane states, and a both-languages text test; the check runs on a thread and cancels
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — Check Now against both forges' builds; the pane in English and Malay, all three themes, narrow — debug build on a scratch `--data-dir`: the pane in English and Bahasa Melayu, narrow (570 px), Check Now against git.zacx.net → "You have the latest version (0.18.0)". **Not made:** Light and System themes (the pane uses only theme tokens), GitHub's build (the source is baked at build time), and Download and Install through the real window, since no newer release exists to offer
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec §3.4 · 04-ui-design · both READMEs with two screenshots · CHANGELOG; CHECKLIST and GOTCHAS: nothing to add

### FEAT-0081 · The release pipeline proves the baked source
- **State:** Completed · **Spec:** docs/09-ci-cd-and-releases.md · scripts/verify-release.ps1
- **Branch:** feat/updater
- **Depends on:** FEAT-0077
- [x] `scripts/verify-release.ps1` checks that the published exe was built for the forge it was published on (its baked repository string is in the file) — the exe must contain `[omnitoaster-update-source=<server>/<repo>]` (written by `ot-update`'s `build.rs`); the manifest's notes link and every asset link must start with the forge's address. `-SkipBakedSource` for releases before v0.19.0
- [x] Both workflows pass `-RepoUrl` as before; a test or step fails a release whose exe names the wrong forge — both already end with `verify-release.ps1` with the forge's `-Server` and `-Repository`, so a wrong-forge exe fails the job; no workflow change was needed. The first version searched for the bare address and passed a GitHub exe on the Forgejo (the default repository is in every build): GOTCHAS
- [x] Document the two exes' differing digests and manifests — docs/09 "Which forge a copy updates from": two exes, two digests, two manifests, one key
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test; a unit test ties the marker to the repository the build reads
- [x] App: `--data-dir ./tmp-data` — run the verify script against a published release on each forge — real dry-run packages of both forges with `build-and-package.ps1 -RepoUrl`: the digests differ, each exe carries exactly its own marker, and the check passes the matching pairs and fails both crossed ones. Then run against the published **v0.19.0** on each forge (2026-11-27): `verify-release.ps1 -Tag v0.19.0` passed on git.zacx.net and on GitHub, each exe carrying its own forge's marker, and `--version` and `--self-test` passed on both
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/09 · CHANGELOG · GOTCHAS; README: nothing, release internals; the dry-run version in two rules files corrected

### CR-0009 · The HTTP agent and the cancel flag are shared, in `ot-net`
- **State:** Completed · **Spec:** docs/08-decisions.md ADR-019 · ADR-023 · docs/03-architecture.md
- **Branch:** feat/updater
- **Source:** ADR-023's consequence: "if a third service needs them they belong in a shared place" — the updater is the third
- [x] `crates/ot-net`: `agent(https_only)`, `agent_with_timeout`, `Cancel`, `TIMEOUT`; no policy and no answers read
- [x] `ot-prayer` and `ot-weather` re-export `Cancel` and call `ot_net::agent`; their own tests and every call site unchanged
- [x] Test: the cancel's clones share it; the agent builds with and without HTTPS forced; the prayer and weather suites pass as they were
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: not applicable — no behaviour changed
- [x] Docs: ADR-023's update · `docs/03-architecture.md` · CHANGELOG
- **Notes:** A refactor of working code, which the rules forbid unless something needs it; the updater needs it, and ADR-023 said so in advance.

---

## v0.6.1 — Done 2026-11-30

Requests from the owner on 2026-11-26, while Phase 6 was being built. They are
separate pieces of work and are filed apart so each can be taken, reviewed and
shipped on its own.

### FEAT-0072 · The weather has its own place, searched and chosen in the Weather pane
- **State:** Completed · **Spec:** docs/specs/weather.md §9 · docs/11-prayer-and-azan.md §6
- **Branch:** feat/weather-place
- **Depends on:** FEAT-0056, FEAT-0070
- **Source:** the owner: "Allow weather location to be choose/search/select by user"; chose **its own place**, not a shared one
- [x] A weather place of its own, stored apart from the prayer place (a new row or table, with a migration); it starts as a copy of the prayer place and is then independent — `location` row 2 with migration 009 (a copy of row 1 for an existing database; a fresh one gets it with the first prayer place); no new table, since the table has no constraint on `id`
- [x] The Weather pane's place row becomes the Prayer pane's controls: search by city (Open-Meteo geocoding, as FEAT-0056), typed coordinates, and the result list, with the consent the search already has — the Prayer pane's search and coordinates are now one shared `place_picker`, used by both panes; the IP consent and detection stay in Prayer
- [x] The service and the cache use the weather place; changing it empties the cache and re-baselines the detector, as FEAT-0067 does for the prayer place — the service, the pane and the toast name read row 2; the store empties the cache and `weather.notified` on a moved place, the engine drops its detector, and a fetch that finishes after the move is dropped (a test saves a new place from inside a fake fetch)
- [x] Test: a weather place saved and read back apart from the prayer place; the service asks for the weather place's coordinates; changing it empties the cache; the layout test with the new controls in Malay — migration 009 on a version-8 database and on a fresh one; a weather place saved apart from the prayer place; the cache emptied by a weather move and kept by a prayer move (FEAT-0067's old test is now two); the service asks for the weather place; fresh baseline; the dropped-fetch race; the layout test with the picker open and long results; mutation checks on the re-baseline and the cache clearing, each caught
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests with `--no-fail-fast` · deny · self-test, with the owner's installed copy closed
- [x] App: `--data-dir ./tmp-data` — search a city in Settings ▸ Weather, choose it, see the current weather for it while Prayer keeps its own place — scratch `--data-dir`: Prayer set by coordinates 3.15, 101.69; Weather began as a copy of it (Cloudy, 26 °C); a city search for Kuching listed results; choosing Kuching, Sarawak showed Cloudy, 27 °C for it while Prayer kept 3.15, 101.69 and its own zone. English, Dark only. **Not made:** Malay and the other themes, a narrow window, and a screenshot of the new controls (the Weather pane has none in the README yet)
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec · 05 · both READMEs (text; no screenshot exists for this pane) · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** The city search sends the typed text and the IP address to Open-Meteo (ADR-021); `docs/06` already lists it.

### FEAT-0073 · Settings ▸ Reminders as two columns: the list, and the details
- **State:** Completed · **Spec:** docs/specs/tray-and-settings.md · docs/specs/reminders.md · docs/04-ui-design.md
- **Branch:** feat/reminders-two-columns
- **Depends on:** FEAT-0043, FEAT-0046
- **Source:** the owner: "revamp the reminder list and config. Make a 2 column. Left column is the Reminder Title Lists, while the right column is the reminder setting details. New reminder reuse the empty form of reminder setting details"
- [x] The reminder titles in a column on the left, the chosen one's editor on the right; choosing a title opens its details — `reminders::list_and_details`: the list on the left (each title with when it fires, virtualised, 14 rows in view then it scrolls) and the form and history on the right; choosing a title opens it
- [x] New Reminder selects an empty form in the same right-hand editor (one form, reused), rather than a separate one — the pane always has a form (`editor` is a blank `Editor::new_at` when none is chosen), so New Reminder and Cancel empty the same one; an untouched blank form shows no empty-title error and its Save is disabled
- [x] The missed list, history, fatigue section and snooze settings keep their place and still work — the missed list stays above both columns, the history is under the form, and the fatigue and snooze settings stay below, full width; the editor code was reused unchanged apart from the blank-form message
- [x] Narrow window: the columns stack or the list collapses, nothing overlaps (`.claude/rules/ui.md`); both languages at the longest Malay title — under 640 points the list stacks above the form; the layout test runs the pane at the default and the narrow width, at three scales, in both languages and the pseudo-locale
- [x] Test: the layout test and the reminders-pane tests for the new arrangement, including choosing, creating and deleting from the list — three new kittest tests (wide: the form's Title is right of the list's titles; narrow: the list is above the form; choosing, New Reminder and Cancel each report) with the threshold broken on purpose and caught, the layout test, and the existing delete/clear/thousand-row tests
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — create, choose, edit and delete reminders in the two columns, in both languages and all three themes, narrow and wide. **Made (debug build, scratch folder, 1100, 896 and 700 pixels wide):** two reminders created through the form with New Reminder, each appearing in the left column; choosing one fills the form and its history; the window at 700 pixels stacks the list above the form; Malay at 896 pixels, the longest "when" line fits after the list was widened. **Not made:** the Light and System themes, 150% and 200% scaling by eye, deleting from the list in the app, and a list long enough to scroll in the app (the thousand-row test covers the cost)
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — `docs/specs/reminders.md` · both READMEs' captions and both screenshots retaken · screenshots README · CHANGELOG; GOTCHAS: nothing new
- **Notes:** A UI rework of a pane that already has tests and a layout test; the editor itself (FEAT-0045, FEAT-0046) should be reused, not rewritten.

### FEAT-0074 · Hazy weather, from an air-quality or visibility reading
- **State:** Completed · **Spec:** docs/specs/weather.md §4 · §5 · §12 · ADR-025
- **Branch:** feat/weather-haze
- **Depends on:** FEAT-0065, FEAT-0066
- **Source:** the owner: "Add hazy weather to notify user too"; chose an **air-quality or visibility reading** as the source
- [x] Verify the source first, as FEAT-0065 did: Open-Meteo has no haze weather code, so check its air-quality service (and visibility) live for a few places, keep the answers as fixtures, and record the choice and the haze threshold as an ADR — captured 2026-11-29 for Kuala Lumpur (PM2.5 22.8 µg/m³, visibility 2,780 m in drizzle), Kuching (4.2, 5,760 m) and Delhi (72.6, 7,600 m under a clear code): visibility is no proxy — rain lowers it and haze does not — so PM2.5 it is; **ADR-025** records 35 µg/m³ (the WHO's 24-hour interim target 4, the US "unhealthy for sensitive groups" edge) and that fog wins; fixtures in `crates/ot-weather/tests/fixtures/open-meteo-air-2026-11-29/`
- [x] A seventh condition, Hazy, with its `weather-hazy` key in both languages (Hazy / Jerebu), its template row (migration 014), its pane checkbox (the class list drives the pane; `WEATHER_CLASSES` now has seven) and its built-in picture (the `hazy` one that already shipped)
- [x] The service asks for the extra reading, and the detector treats haze like any condition: two readings, never from stale data; fog still wins when it is fog — `ot_weather::air` parses `current.pm2_5` and holds the threshold, `condition::with_air` folds it in (fog first), the service makes the second request on each poll, keeps a failed one as no information, and caches the reading in `weather_cache.pm2_5`; `--simulate-pm25` feeds a fake air reading
- [x] Test: haze classified from the reading at and either side of the threshold, fog preferred, the keys in both catalogues, a change to Hazy told once — 35.0 is haze and 34.9 is not; a clear code with 50 µg/m³ fires Hazy once on its second sighting, fog 45 with 80 µg/m³ is Fog; the captured answers read 22.8 / 4.2 / 72.6, and the air request is a request of its own; the simulated air gives one change on the third look and the pane's snapshot says Hazy; the migration test keeps a v13 Fog template and cached answer and gains the hazy row
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — all passed with no OmniToaster copy running: fmt and clippy clean, 714 tests, deny's four passes, and "6 checks, all ok"
- [x] App: `--data-dir ./tmp-data` — simulate a hazy reading and see exactly one toast; the Weather pane lists Hazy — scratch `--data-dir`, the debug build started with `--simulate-weather 0 --simulate-pm25 80`: the service read a clear sky with no particles, then the same sky at 80 µg/m³, and the log has exactly one `a weather change became a toast change=Condition { from: Clear, to: Hazy }`; a toast capture shows "Hazy / The weather changed from Clear to Hazy." over the hazy picture with Dismiss only (four captures were the one toast as it stayed), and the Weather pane's Current Weather read "Hazy, 28 °C, updated just now" with "Tell Me When It Becomes" listing seven classes and Hazy ticked. **Not made:** a real air-quality request from the running app (the client is tested against a local server with the captured Delhi answer, and the live answers are the fixtures), the toast in Malay (the keys are tested in both catalogues, the pane was English only here), Light and System themes, and Hazy shown from the cache after a restart (the store round-trip and migration tests cover the column).
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — docs/specs/weather.md §4 (the class list), §5 (haze is not a sky), §8 (the column), §12 (the threshold question) and What is implemented · **ADR-025** · docs/05 (migration 014) · both READMEs (the condition list and the air-quality attribution) · CHANGELOG · CHECKLIST; GOTCHAS: nothing new
- **Notes:** A second request per poll (two at the 30-minute default, about 2,900 a day, inside the free tier's 10,000) and a threshold the owner may want to tune, recorded as an open question in the spec. Visibility was recorded and rejected: it is a symptom of rain and fog too, and Delhi's hazy sky still reported 7.6 km. **Released:** v0.30.0 on 2026-11-29 - release run 142 on `179ae1a` green with the six assets on Forgejo (`30d5d6b`), and the GitHub mirror published its own v0.30.0 from the same commit.

### FEAT-0075 · The weather toast names the place
- **State:** Completed · **Spec:** docs/specs/weather.md §4 · docs/specs/toast.md
- **Branch:** feat/place-on-toasts
- **Depends on:** FEAT-0069
- **Source:** the owner: "In weather toast, display also the location of the weather"
- [x] The toast shows the weather place's name (the note line, or in the body), in both languages, for a condition change and a temperature move — `weather_spec` adds it as the body's last line (not the note, which is one line beside Dismiss); the service reads the saved place's name with each change, the preview uses the pane's; a simulation has none
- [x] Test: the spec for a change carries the place's name; a long place name is cut with an ellipsis, not the toast's own text — the line under the built-in and a user's own message, none for no or a blank place, a long name cut at 30 characters; `Engine::place_name` with and without a place
- [x] Gate: fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — a simulated change shows the place on the toast. **Made:** a debug build with `--simulate-weather 95` still gave exactly one weather toast, and a planted Asr's reminder still registered; nothing broke. Not made: the toast on screen — the capture helper cannot see a toast — so the place line's fit is from the body's row arithmetic (three rows by default), not seen. Left open for that **Close-out, 2026-11-30:** still open. The place line was seen on a weather **Preview** toast on 2026-11-27 (FEAT-0083), and today's simulated storm fired its toast (the log), but its capture was skipped because another window lay over that part of the screen. Left: see the simulated toast itself. **Seen, 2026-11-30 (second pass):** a debug build on a scratch folder with a hand-set Kuala Lumpur as the weather place and `--simulate-weather 95`: the toast "Thunderstorm" / "The weather changed from Clear to Thunderstorm." was captured on screen ending "Kuala Lumpur" over "3.15, 101.69" beside Dismiss, with the storm picture and nothing cut.
- [x] Docs: `docs/specs/toast.md` §8 · spec · CHANGELOG; README and CHECKLIST: nothing; GOTCHAS: nothing new
- **Notes:** After FEAT-0072 it is the weather place's name; until then, the saved place's.

### FEAT-0076 · The prayer toast names the place
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §9 · docs/specs/toast.md §8
- **Branch:** feat/place-on-toasts
- **Depends on:** FEAT-0059
- **Source:** the owner: "In prayer toast, display also the location of the time prayer"
- [x] A prayer's toast, and the pre-prayer reminder's, show the place the times are for (its name, and the JAKIM zone when there is one), beside the source label — `prayer_service::place_label` and `Note::Place`; the zone code only when the times are JAKIM's, fresh or cached, never for calculated ones; the preview and the fire share `prayer_spec`
- [x] Test: the prayer spec carries the place; a long name is cut with an ellipsis; the preview and the real toast stay the same function's output — `place_label` for JAKIM, cached, calculated, no zone, no place, a blank name; a service pass reports "Shah Alam (SGR01)"; the prayer, its reminder and the preview toasts end in the place
- [x] Gate: fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — fire a prayer from a planted time and see the place on it. Not made: the toast on screen (the capture helper cannot see a toast), so the fit is from the row arithmetic. Left open for that **Close-out, 2026-11-30:** Fajr planted four minutes ahead (offline, a fetched WLY01 cache, a hand-set Kuala Lumpur): the reminder two minutes before and the prayer's own toast were both captured on screen, each ending "Kuala Lumpur (WLY01)" over "3.15, 101.69" beside Dismiss, in English and in Malay ("Tutup"). Since FEAT-0083 the place is the bottom line, not beneath the text.
- [x] Docs: `docs/specs/toast.md` §8 · spec · CHANGELOG; README and CHECKLIST: nothing; GOTCHAS: nothing new
- **Notes:** The prayer toast already carries the source label as its note; the place goes beside it.

### CR-0008 · The Azan is the default sound for every prayer, Subuh's for Fajr
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §9 · ADR-022 · assets/README.md
- **Branch:** cr/cr-0008-azan-default
- **Depends on:** FEAT-0060
- **Source:** the owner: "All Prayer call is same using azan wav/mp3, except subuh/fajr, use azan subuh wav/mp3"; chose to do it **now**
- [x] A prayer with no sound of its own plays the full Azan — `azan.mp3` for every prayer but Fajr, and `azan-subuh.mp3` for Fajr — instead of the short chime; the chime stays a choice — `prayer::default_sound` and `clip_for`; **Syuruk is the exception and keeps the chime** — it is the sunrise, not a call to prayer; Jumu'ah plays the Azan; the Settings pane shows the default as selected and stores it as nothing
- [x] Existing templates are not rewritten: a template that never chose a sound (a NULL sound mode) follows the new default; one that chose the chime or silence keeps it — NULL follows the new default. **A template that had the chime chosen before this change also stored NULL** (the chime was the default, so it was never written down), so it cannot be told apart and now plays the Azan until the user picks the chime again; recorded in ADR-022
- [x] Test: `clip_for` for each prayer with no template and with a NULL sound; a chosen sound still wins — `clip_for` for every prayer with nothing chosen, with each choice, and Subuh's for Fajr; the pane's `SoundMode::parse` for the default, a choice and an unknown mode
- [x] The licence of the Azan clips is still unsettled (Phase 9's terms check): record that this default ships them, in `assets/README.md` and the ADR, and decide before a release that this should stand — ADR-022's update, `assets/README.md` and spec §9 say a release plays the clips unsettled; **the owner decides before a release that this should stand**
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [ ] App: `--data-dir ./tmp-data` — a prayer fires and plays the Azan (Subuh's for Fajr), and stops on dismiss. **Made:** a debug build offline with Asr planted four minutes ahead and no sound chosen: the pre-prayer reminder fired two minutes before without a sound, and at Asr itself the log shows `playing a clip clip=Azan` (the full Azan, where it was the chime before). **Not made:** hearing it (only the owner can), Fajr's `AzanSubuh` in the app (the time was Asr; `clip_for` is tested for Fajr), the Settings sound dropdown showing Full Azan on a fresh template, and the Syuruk chime in the app. Left open for these **Close-out, 2026-11-30:** a fresh Fajr template shows Full Azan in its Sound dropdown. A planted Fajr fired, but this machine had no audio output at the time (`no audio output could be opened`), so `AzanSubuh` in the app is **still not made**; nor are the Syuruk chime in the app and hearing it. The toast still appeared, so a missing device does not stop a prayer.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — ADR-022 update · spec §9 · `assets/README.md` · CHANGELOG · CHECKLIST; README: nothing; GOTCHAS: nothing new
- **Notes:** A change of a documented default (ADR-022 chose the chime so that a release would not play an unsettled-licence clip unasked): the owner chose to proceed, which this item records. **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: hearing the Azan; Fajr's `AzanSubuh` playing in the app (the machine had no audio output on the day); the Syuruk chime in the app.

---

## v0.6.0 — Done 2026-11-30

Phase 6, Weather, on `feat/phase-6-weather` (`docs/07-roadmap.md`,
`docs/specs/weather.md`). Like Phase 5, it starts by looking at the service:
Open-Meteo is verified before anything is built on its shape. The exit criteria:
a condition change triggers a toast in simulation, and offline mode shows the
stale marker in both languages.

### BUG-0017 · "The data folder is not writable" when two threads resolve it at once
- **State:** Completed · **Spec:** docs/06-security-and-privacy.md (writability check)
- **Branch:** feat/phase-6-weather
- **Source:** found running FEAT-0069: with the weather service started beside the prayer service, the app logged "the settings could not be read … is not writable: Access is denied" and fell back to the defaults
- **Verified:** the new test failed on the old code (about 840 of 1,600 resolves from eight threads) and passes on the fix, 10 runs in 10; the app then read its settings and polled
- [x] Establish the cause: `probe_writable` wrote and deleted one fixed file, `.omnitoaster-write-probe`, so concurrent callers collided
- [x] Test: `many_threads_resolving_at_once_do_not_trip_over_each_others_probe`, written first and seen to fail
- [x] Fix: a probe name unique per call (process id and a counter)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: the real weather mode and the simulation both read their settings
- [x] Docs: CHANGELOG · GOTCHAS · TASKS
- **Notes:** This may also explain the one unexplained failure of `ot-ui`'s `prayer::tests::the_controller_saves_and_reads_a_place_and_resolves_off_the_calling_thread` noted under FEAT-0065, whose controller threads resolve the same folder; that is a likely cause, not a proven one.

### FEAT-0065 · The Open-Meteo verification spike and its client
- **State:** Completed · **Spec:** docs/specs/weather.md §3 · ADR-009 · ADR-011 · **Phase:** 6
- **Branch:** feat/phase-6-weather
- [x] The request and the response verified live for a few places and the fields the app needs (current weather code, temperature, the hourly series for a threshold), the raw responses kept as fixtures with a note of how each was captured — Kuala Lumpur, Kuching and London on 2026-11-26, plus the history request, a 400 and the empty-200 case; raw files and a README in `crates/ot-weather/tests/fixtures/open-meteo-2026-11-26/`
- [x] Recorded as an ADR, and `docs/specs/weather.md` §3 and §12 updated to the verified shape — ADR-023, and `docs/specs/weather.md` §3 and "What is implemented"; §12's open questions are for FEAT-0068
- [x] `ot-weather`: one blocking `ureq` attempt on a worker thread, HTTPS only, ten-second timeout, a response size cap, coordinates rounded before they are sent, cancellable, never a panic on a truncated, empty or malformed body — `fetch::Client` and `observation::parse`; the agent and `Cancel` are second copies of the prayer crate's (ADR-023 says why)
- [x] Test: the parser against the fixtures and against broken bodies; the rounding; cancel stops the work; a live fetch, not run when Open-Meteo is unreachable — 19 tests, plus the live one run by hand with `--ignored` against three cities; broken bodies, the empty 200, the size cap, the rounding and a cancel that sends nothing are each tested
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — not applicable on its own — exercised through the service (FEAT-0069) — not applicable on its own, as the item says — the service runs in the app with FEAT-0069
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — ADR-023 · spec · CHANGELOG · CHECKLIST · two GOTCHAS entries; README: nothing user-visible yet
- **Notes:** The free API is non-commercial and asks for credit (ADR-023): the owner decides before a release relying on weather. `weather_cache` is already in migration 001. **One unexplained failure:** during this item's gate `ot-ui`'s `prayer::tests::the_controller_saves_and_reads_a_place_and_resolves_off_the_calling_thread` failed once in a workspace run (its message was not captured) and then passed alone 15 times and in three more workspace runs. It is not in code this item touched; it is a flake not yet localised, and is recorded here rather than dismissed.

### FEAT-0066 · Weather codes, condition classes and their Fluent keys
- **State:** Completed · **Spec:** docs/specs/weather.md §4 · §5 · docs/10-i18n.md · **Phase:** 6
- **Branch:** feat/phase-6-weather
- **Depends on:** FEAT-0065
- [x] Every documented Open-Meteo code maps to one of the six classes: clear · cloudy · rain · storm · snow · fog; an unknown code maps to the generic class and is logged — `classify` in `ot-weather/src/condition.rs`; 29 codes, the unknown case logs a warning
- [x] A Fluent key for each class and the generic one under `weather-`, in both files, with the name in both languages; no API text is ever displayed — seven keys, `weather-clear` … `weather-unknown`, in both files, with translator comments; Malay: Cerah, Berawan, Hujan, Ribut petir, Salji, Kabus, Keadaan tidak jelas
- [x] Test: every documented code maps; an unknown one maps to the generic class and logs; the keys exist in both locale files — 5 tests: every documented code to its class, distinct keys, the keys with text in both locale files, an unknown code logs and a known one does not
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — the names appear in the Weather pane (FEAT-0070), in both languages. Not made: nothing shows the names until the Weather pane (FEAT-0070), which carries this check **Close-out, 2026-11-30:** the Weather pane lists the condition names in English and Malay (FEAT-0070's check; the English list seen again today with Windy among them).
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec "What is implemented" · CHANGELOG · CHECKLIST; README and GOTCHAS: nothing yet

### FEAT-0067 · The weather cache and migration 008
- **State:** Completed · **Spec:** docs/specs/weather.md §7 · §8 · docs/05-data-model-and-storage.md · **Phase:** 6
- **Branch:** feat/phase-6-weather
- **Depends on:** FEAT-0065
- [x] Migration 008: `weather_cache (location_id, fetched_at, payload_json)`; the store writes and reads the last response and says how old it is — **no migration was needed:** `weather_cache` has been in migration 001 since Phase 0, with exactly these columns; `Store::write_weather`, `weather` and `clear_weather` and `CachedWeather::age` are new, in `ot-store/src/weather.rs`
- [x] A TTL after which cached data counts as stale; deleting the cache costs a refetch, never correctness — `DEFAULT_TTL` of two hours and `is_stale(now, ttl)`; emptied when the saved place's coordinates change
- [x] Test: a round trip, a TTL expiry, migrations on a fresh and an existing database, the file landing where it should — 7 tests: a round trip and replacement, age and the TTL boundary exactly, a clock that went back, it needs a saved place, emptying, moving the place empties it and saving the same place again does not (mutation-checked), a damaged time reads as no cache, and a restart with the file in the data folder and nothing beside it. Migrations on a fresh and an existing database: nothing changed, the existing tests stand
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — the cached weather survives a restart with the network off (FEAT-0069). Not made: nothing in the app writes the cache until the service (FEAT-0069), which carries this check **Close-out, 2026-11-30:** FEAT-0069's check made it: a live answer was fetched and cached, and a restart offline with the fresh cache asked for nothing.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec "What is implemented" · `05` · CHANGELOG · CHECKLIST; README and GOTCHAS: nothing yet

### FEAT-0068 · Change detection: condition changes and temperature thresholds
- **State:** Completed · **Spec:** docs/specs/weather.md §4 · §12 · **Phase:** 6
- **Branch:** feat/phase-6-weather
- **Depends on:** FEAT-0066
- [x] A class change fires once, and only when it persists across two consecutive polls; the last notified class is what is compared against, not the last observed — `Detector::observe`; a silent baseline for the first reading; a reading repeating the previous `at` is not a second sighting
- [x] A temperature move beyond a set delta in a window — a drop of 5 °C within 3 hours, by default — fires at the boundary and not inside it — `Threshold` (direction, delta, window), `default_fall()` is 5 °C in 3 hours; exactly the delta fires; once per spell, re-armed when the move falls under the delta
- [x] Stale data never produces a change; a change is only ever derived from a fresh response — `observe(.., fresh: false, ..)` changes nothing, not even a pending sighting
- [x] Test: one toast for a change, none for flapping between two classes, the threshold at and just inside its boundary, stale data silent. Open question 1 (two polls or a time-in-class) answered or left, and said so — 17 tests; the boundary and the repeated-reading guard were each broken on purpose and caught; open question 1 answered in the spec (two distinct readings)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — a simulated change produces exactly one toast (FEAT-0069). Not made: nothing in the app uses the detector until the service (FEAT-0069), which carries this check **Close-out, 2026-11-30:** FEAT-0069's check made it (exactly one toast on the third look, none after), and today's `--simulate-weather 95` runs logged one `a weather change became a toast` each; a repeat on the same folder said nothing, because the class told is remembered.
- [x] Docs: spec §12 answered and "What is implemented" · CHANGELOG · CHECKLIST; README and GOTCHAS: nothing yet

### FEAT-0069 · The weather service: polling, the toast and the simulation
- **State:** Completed · **Spec:** docs/specs/weather.md §3 · §4 · §7 · docs/03-architecture.md · **Phase:** 6
- **Branch:** feat/phase-6-weather
- **Depends on:** FEAT-0065, FEAT-0067, FEAT-0068
- [x] A worker thread polls every 30 minutes (configurable, 15 at least), with the retry backoff, no tighter loop; weather off stops all outbound requests; cancel really stops it — `weather_service::{Engine, Service}`; `[weather]` settings (`enabled` off by default, `poll_minutes` 15 to 240, thresholds, `notify_classes`); retry 1, 5, 15 minutes; cancel on drop; the last class told is kept in the store
- [x] A change becomes a toast built from a `ToastSpec` by the one function the preview uses, with the condition's template (FEAT-0070) or the built-in text — `reminder_toast::weather_spec` from the `Change`, built-in text in both languages and the condition's picture; the per-condition template is FEAT-0070's
- [x] A way to simulate a condition change without waiting for the weather (a developer-only argument or setting), because that is the exit criterion — debug-only `--simulate-weather <code>`
- [x] Test: the service against a stubbed fetch — a change fires once, stale and failed fetches fire nothing and keep the last data, weather off makes no request — 13 engine tests (off and no-place fetch nothing, a baseline, the interval, a change once, a class not chosen, a threshold, backoff, stale judged by age, stale never fed, a restart, cancel, the simulation) plus 3 toast tests and the settings test
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — simulate a condition change and watch the toast appear; turn the network off and see it keep the last data and not notify. **Made (debug build, scratch folder):** with `--simulate-weather 95` the log shows clear, then two storms, and exactly one `a weather change became a toast change=Condition { from: Clear, to: Storm }` on the third look, none after; with weather on against the live service for a hand-set place, the answer was fetched, cached (the row is in the database) and `weather.notified` kept; restarted offline with a fresh cache, nothing was asked; with the cache made old, the offline poll failed and logged "keeping the last answer". **Not made:** the toast's pixels (the capture helper cannot see a toast), a pause holding it back, and the Malay text on screen (the strings are tested)
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec · CHANGELOG · CHECKLIST · GOTCHAS (BUG-0017); README: nothing user-visible until the pane

### FEAT-0070 · Settings ▸ Weather: the pane and the per-condition templates
- **State:** Completed · **Spec:** docs/specs/weather.md §6 · §9 · docs/04-ui-design.md · docs/specs/toast.md §8 · **Phase:** 6
- **Branch:** feat/phase-6-weather
- **Depends on:** FEAT-0066, FEAT-0069
- [x] The pane: enable, the place (shared with Prayer), the poll interval, which condition changes notify, the thresholds, and a template per condition (title, message, accent, picture, sound) with Use Default Text and Preview — `ot_ui::weather_pane`, the seventh section; templates are `category` rows (migration 008, the column from 003); sound is silent or the short chime, and the Prayer's Azan and own-clip import are not offered
- [x] Every string a Fluent key in both files; Malay laid out at its longest; empty, loading and error states that say something; the checkboxes on one middle line — 21 new keys in both files; the generic template words reuse the Prayer's `prayer-template-*` and `prayer-sound-*`; the layout test now draws the pane with the longest Malay text and passes; the checkboxes use the shared one-middle-line row
- [x] Test: the layout test with the pane in the Malay and pseudo-locale, the templates saved and read back, the defaults — the layout test, a store test (seeded, saved, cleared, trimmed), two pane tests (the threads read the place and a template; a save reaches the store), a toast test (a template wins, blank falls back), a service test (the template of the condition a change is to), the settings test with the thresholds brought into range
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [ ] App: `--data-dir ./tmp-data` — both languages, all three themes, the narrow window, 100% and 200% scaling; change a template and fire it. **Made (debug build, scratch folder, 1080p):** the pane in English and Malay, no clipping; the enable checkbox saved `[weather] enabled = true`; a typed title saved to the store with its language; the place shows. Found and fixed: the message hint read "from Clear to Clear". **Not made:** the toast Preview's pixels, a library picture and a colour chosen, the System theme, 150% and 200% scaling, the narrow window by eye (the layout test covers a narrow width), and the Weather pane in the Light theme. Left open for these **Close-out, 2026-11-30:** the pane seen in Light, in System (Windows set to dark), at 570 px wide (labels above fields, nothing cut), at 150% and 200% (`--ui-scale`); a library icon, picture and sound on a weather Preview and on a simulated change are FEAT-0089's check. **Left:** a custom accent colour on a weather toast, and System with Windows switched to light. **Second pass, 2026-11-30:** the Thunderstorm template's accent set to `#00c853` (in the store's row, not with the pane's colour picker) and a storm simulated: the real toast's accent bar was that green, pixel for pixel, where the run before it with no accent of its own had the global blue. **Left:** only System with Windows switched to light, which is the owner's to toggle.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec · README and README.ms (the stale "next phases" sentence is corrected) · CHANGELOG · CHECKLIST; screenshots wait for the phase's finish; GOTCHAS: nothing new
- **Notes:** **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: the System theme with Windows switched to light.

### FEAT-0071 · The offline stale marker
- **State:** Completed · **Spec:** docs/specs/weather.md §7 · docs/10-i18n.md · **Phase:** 6
- **Branch:** feat/phase-6-weather
- **Depends on:** FEAT-0067, FEAT-0070
- [x] Offline, the cached data is shown marked stale, with how old it is, in both languages; fresh data carries no marker — `weather_pane::now_block` from the service's `Snapshot`; fresh data says when it was updated and carries no marker; aged past its TTL it says "Not up to date: showing the weather from … ago" in the accent colour; judged when drawn
- [x] Test: the stale message in both catalogues with its age; stale data does not notify — `tests/weather_stale.rs` (the age and the marker in both languages, the keys in both catalogues), `Snapshot::is_stale` between passes, and FEAT-0069's "stale data never feeds the detector"
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — disconnect the network and see the marker in English and Malay — Phase 6's second exit criterion — debug build offline with a planted 5-hour-old cache: the English pane read "Cloudy, 26 °C" and "Not up to date: showing the weather from 5 hours ago.", the Malay one "Berawan, 26 °C" and "Tidak terkini: memaparkan cuaca dari 5 jam lalu."; with a 6-minute-old cache "Updated 6 minutes ago." and no marker. Not seen: the Light theme, 150% scaling and the narrow window by eye
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec · CHANGELOG · CHECKLIST; README already describes the pane; GOTCHAS: nothing new

---

## v0.5.0 — Done 2026-11-30

Phase 5, Location, Prayer and Azan, on `feat/phase-5-prayer`
(`docs/07-roadmap.md`). The spike ran first (FEAT-0049, ADR-018); everything
after it is built on the shape it found. The exit criteria: the parser passes
the fixtures for three zones; live JAKIM times match the official portal on the
same dates for at least three zones; the fallback chain passes with the network
disabled; prayer labels match the reference table in both languages.

### FEAT-0049 · The e-Solat verification spike
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §2 · §12 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Verified:** live requests to e-Solat on 2026-11-20, the responses kept as fixtures, ADR-018
- [x] The endpoint and its response for three zones — SGR01, WLY01, JHR01, `period=month`, all 200 `OK!`
- [x] Every period, the next-month request and the failure cases — `today`, `week`, `month`, `year`; `duration` as a POST, only within a published year; `NO_RECORD!` as 200 with an object; HTML errors for malformed requests, one labelled `application/json`
- [x] Asar's madhab re-confirmed — Shafi'i in all three zones, a minute or two after the calculation, ~55 minutes before Hanafi
- [x] The raw responses kept, unedited, in `crates/ot-prayer/tests/fixtures/esolat-2026-11-20/` with a note of how each was captured
- [x] Recorded as ADR-018; `docs/11-prayer-and-azan.md` §2, §4, §8 and §12 updated to the verified shape
- [x] Docs: spec · CHANGELOG · CHECKLIST (README: nothing user-visible)
- **Notes:** A spike writes no code, so there is no Test, Gate or App box; its record is the ADR and the fixtures. Surprises the spec had not guessed: `HH:MM:SS` times, Malay month abbreviations (`Ogos` is four letters), a status field that says "no data" inside an HTTP 200, and no data at all for a year JAKIM has not published — a gap every December.

### FEAT-0050 · The JAKIM zone table
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §3 · docs/05-data-model-and-storage.md · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0049
- [x] `data/jakim_zones.csv`: every zone code, its state, its areas in both languages, a representative latitude and longitude — with its source noted in `docs/CHANGELOG.md` — 60 zones as JAKIM's portal lists them, with English forms; the coordinates are a point per area in `data/jakim_zone_points.csv` (208, from GeoNames), not one per zone
- [x] Nearest-zone lookup from coordinates, and the Malaysia check (a bounding box and the geolocation result's country code); outside Malaysia is refused for JAKIM — `ot_prayer::zones::{nearest, in_malaysia, detect}`
- [x] Embedded in the exe; changed only through a reviewed commit — `include_str!`, parsed once
- [x] Test: every row parses and every code is unique; each state capital maps to its expected zone family; coordinates outside Malaysia are refused; every code the spike used is present — 8 tests in `zones.rs`, the 16 state and territory capitals and three neighbouring Selangor towns among them
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (362 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — not applicable on its own — exercised through the zone picker (FEAT-0057) — Phase-5 finish check, 2026-11-26, debug build, scratch `--data-dir`: a place typed by hand (3.14, 101.69) gave the detected zone WLY01 · Kuala Lumpur, Putrajaya in the Prayer pane
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** The owner chose (2026-11-20) GeoNames for the coordinates (CC BY 4.0, credited in both READMEs; the app's own credit comes with Settings ▸ Prayer, FEAT-0057) and English names that translate only the joining words. Design change, in the spec, `05-data-model`, `PROPOSAL.md` and `03-architecture` in this commit: the zone table is embedded data, not a `jakim_zones` database table, and has a point per area rather than one per zone — one centre per zone would put Petaling Jaya in Kuala Lumpur. Not placed, for want of a GeoNames entry: Lojing, Belum, Temanggong, Terusan, Balong, Meludam and SWK09's Kampung Patarikan — SWK09 is chosen, never detected. Boundary errors remain (Cyberjaya, in Sepang, is nearer Putrajaya); the confirmation step is the guard. The Malay names are JAKIM's own; the English forms want the native speaker's review with the rest of the translations before Phase 9. In-Progress until FEAT-0057's app check.

### FEAT-0051 · The JAKIM parser, against the fixtures
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §2 · ADR-018 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0049
- [x] `ot-prayer` parses the verified shape: `status` `OK!` with a `prayerTime` array; `NO_RECORD!` as "no data"; anything else an error — `ot_prayer::jakim::parse` → `Response::{Days, NoRecord}` or `ParseError::{TooLarge, NotJson, Status, Shape}`
- [x] Dates with Malay and English month abbreviations; times `HH:MM:SS` and `HH:MM`, read as `Asia/Kuala_Lumpur`; a missing or malformed field invalidates its whole day; unknown fields ignored — plus an impossible date and times out of order, added to the spec
- [x] A 256 KB cap before parsing; JSON whatever the content type says; no `unwrap`
- [x] `tests/fixtures/jakim_sample.json` built from the spike's captures, plus the malformed cases — four good days and eight broken ones, one per rule
- [x] Test: the three zones' fixtures parse to the expected times; `Ogos` and `Dis` dates; a missing field, a malformed time and an unknown extra field; `NO_RECORD!`; the HTML body with a JSON content type; the size cap; times read as UTC+8 with the PC in another zone — 9 tests in `jakim.rs`; the UTC+8 test checks the instant against UTC, so the PC's zone cannot enter it, but the PC's zone was not actually changed (a system setting)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 371 passed
- [x] App: `--data-dir ./tmp-data` — not applicable on its own — exercised through the fetch running in the app (FEAT-0058) — Phase-5 finish check, 2026-11-26, debug build, scratch `--data-dir`: WLY01's times fetched live and shown in the pane — 5:51 am, 7:01 am, 1:03 pm, 4:26 pm, 7:01 pm, 8:14 pm — the same as the portal's table for 26 November
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — README unchanged (nothing visible yet); no new gotcha
- **Notes:** This item carries the exit criterion "the parser passes the fixtures for three zones" — met. Spec addition in this commit: a day whose times are out of order is set aside, as is an impossible date. In-Progress until the fetch runs in the app (FEAT-0058).

### FEAT-0052 · The JAKIM client
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §4 · ADR-002 · ADR-018 · ADR-019 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0051
- [x] Blocking `ureq` on a worker thread, HTTPS only, 10-second timeout, `User-Agent: OmniToaster/<version>` — the dependency recorded in an ADR and admitted by `cargo deny` — ADR-019: `ureq` 3.5.2 over Windows TLS (`native-tls-no-default`, provider and platform root store set explicitly); `deny check` ok
- [x] One POST `period=duration` from today to the end of next month, stopping at 31 December when next year is unpublished — the client asks for the whole range and e-Solat stops it at 31 December itself (probed 2026-11-26); `Fetched::cut_short` shows it, so nothing predicts which year is published. Spec §4 changed to say so
- [x] Weekly, on a zone change and when the cache lacks today; retry 1, 5 and 15 minutes, then the next scheduled check; daily while the year's end leaves a gap; no polling loop — the schedule is `next_after_success` and `next_after_failure`, pure functions the scheduler calls; "on a zone change" and "cache lacks today" are the scheduler's and the cache's triggers (FEAT-0053, FEAT-0059)
- [x] Cancellable: closing Settings mid-fetch stops the work, not only its result — bounded, not instant: stopped before it sends and its result dropped before delivery, the 10 s timeout bounding the rest, and the worker has no path to the cache (ADR-019, spec §4)
- [x] Test: the request built from a zone and a date range; the backoff sequence; cancel stopping a fetch; the year-end range; a live fetch for three zones, not run when e-Solat is unreachable — 12 tests in `fetch.rs` against a local server (request, user-agent, 500, HTML, `NO_RECORD!`, wrong zone, closed port, size cap, plain HTTP refused, cancel before and in flight); the live test is `#[ignore]` and passed for SGR01, WLY01 and JHR01 in 0.46 s with `-- --ignored`
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — `deny` needed `cargo update -p url` (RUSTSEC-2026-0592, not reached; same bump as BUG-0014 on `main`)
- [x] App: `--data-dir ./tmp-data` — choose a zone and see times arrive, and the log's fetch line; with the network off, see the retry schedule in the log — not made: nothing in the app calls the client yet. There is no zone setting (FEAT-0057) and no fetch loop yet, and a debug flag only for this check was not added. The check moves to FEAT-0058, which now carries it. The live test above exercised the real service over the real TLS stack, not the app — Phase-5 finish check, 2026-11-26, debug build, scratch `--data-dir`: the live fetch read 36 days for WLY01 and the log has the fetch line; with the network off the first retry (`retry_in_secs=60`) is logged; the 5- and 15-minute steps are tested, not waited for
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — ADR-019 written; README unchanged (nothing visible yet); three GOTCHAS entries under "Weather and HTTP"; `deny.toml`'s `openssl-sys` reason reworded
- **Notes:** The live test is `#[ignore = "needs e-Solat"]`, run explicitly, so an unreachable e-Solat is a failure you chose to run, never a silent pass. A Linux build of the workspace is not supported by ADR-019: `native-tls` would pull in `openssl-sys` there, and `deny` and CI check only Windows. In-Progress until FEAT-0058 makes the App check.
### FEAT-0053 · The prayer cache and migration 004
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §4 · docs/05-data-model-and-storage.md · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0051
- [x] `004_jakim.sql`: `jakim_prayer_cache` (zone, date, the eight times, source `api` or `bundled`, fetched at) — **no `jakim_zones` table**: the zone table is embedded data since FEAT-0050, and the spec already says so
- [x] Write a fetched range, read a zone's day, and tell whether the cache is fresh (under 30 days, and has today) — `Store::{write_prayer_days, prayer_day, prayer_freshness}` in `ot_store::prayer`, over plain `CachedDay` values the binary converts to and from `ot_prayer`'s, since service crates do not depend on each other
- [x] Test: the migration on a fresh and on a version 3 database; a range round trip; freshness at its edges; a re-fetch replacing a corrected day — 6 tests in `prayer.rs` and the version 3 upgrade test; 29 days 23 hours fresh, exactly 30 days stale, a clock set back fresh, a damaged row an error; the five version pins in `lib.rs` moved from 3 to 4
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (390 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — the fetched times survive a restart with the network off — not made: nothing in the app writes the cache yet. The check moves to FEAT-0058 with the fetch loop — Phase-5 finish check, 2026-11-26, debug build, scratch `--data-dir`: after the live fetch, the app was stopped and started again with the network off; the log says `fresh cache` and nothing was fetched
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — `05-data-model` says how the table is used; README unchanged (nothing visible); no new gotcha
- **Notes:** Not built, because nothing asks for it yet: a range read for the scheduler (FEAT-0058 adds it when it needs one) and pruning of old months (the spec keeps "the current and next month"; at about 365 rows a zone a year it is not urgent). In-Progress until FEAT-0058's app check.
### FEAT-0054 · Calculated mode and its presets
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §8 · ADR-008 · ADR-020 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0049
- [x] Local calculation with presets: Muslim World League (the default outside Malaysia), ISNA, Umm al-Qura, and "Malaysia (JAKIM angles, approximate)" — the library chosen in an ADR — ADR-020: `adhan` 0.2.0. **The Malaysia preset is Fajr 18.0° and Isha 18.0°, not the 20.0° and 18.0° this item first said:** JAKIM's own tables put 20.0° ten minutes early. The owner chose 18.0° on 2026-11-26; spec §8, `PROPOSAL.md` and both READMEs changed in this commit
- [x] Asar: Shafi'i (default) or Hanafi, a visible setting — `Asr::{Shafii, Hanafi}`, Shafi'i the default; the setting's control is Settings ▸ Prayer (FEAT-0057)
- [x] Labelled "approximate" when the zone is in Malaysia and the source is not JAKIM — `is_approximate(preset, in_malaysia)`, true for the Malaysia preset anywhere and any preset in Malaysia; the visible label and its Fluent keys come with the source label (FEAT-0055)
- [x] Test: each preset against published reference times within a minute or two; the Malaysia preset against the spike's three zones; Shafi'i against Hanafi — 6 tests in `calculated.rs`: the three zones × 30 days × 6 times all within 3 minutes of JAKIM; 60 reference rows for the other three presets (UTC readings exact to the minute) in both Asar schools, east and west of Greenwich; Hanafi 50–60 minutes after Shafi'i with only Asar moving; a polar day with no sunrise. The reference rows are **adhan-js output**, not an independent timetable, so they check our wiring and not the crate's astronomy; two mutations (no day placement, Fajr at 20°) each fail the tests
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (396 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — switch the source to Calculated and see the times and the label change, in both languages — not made: there is no source setting or prayer pane yet (FEAT-0057), and nothing calls calculated mode. The check moves to FEAT-0057 — Phase-5 finish check, 2026-11-26, debug build, scratch `--data-dir`: with the network off and the cache emptied the times are calculated (05:48, 07:02, 13:00, 16:24, 18:59, 20:13 against the portal's 05:51 … 20:14) and the Malay pane labels them "Dikira (sandaran, anggaran)"; the Method and Asar controls are in the pane in both languages
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec §8 as built, ADR-020, two GOTCHAS entries, both READMEs' angle
- **Notes:** Not built: Imsak and Dhuha (JAKIM's own), JAKIM's one-to-three-minute precautions (a fitted guess; "approximate" stays true), and the chosen place and time zone for an overseas location (FEAT-0056 gives the place). In-Progress until FEAT-0057's app check.
### FEAT-0055 · The fallback chain and the source label
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §7 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0052, FEAT-0053, FEAT-0054
- [x] Fresh cache → live fetch → bundled (only if FEAT-0063's terms check allows, else skipped) → Calculated, labelled "Calculated (fallback)" → nothing: one error toast a day and the last known times — `ot_prayer::chain::Chain::resolve`; one step added to the spec's order, a cache row past its 30 days used before the bundled data, with its fetch time shown (spec §7, 2b); the toast rule is `should_toast`, the toast itself is FEAT-0058's
- [x] Each step logged; the source label always visible, in both languages, with "Source: JAKIM e-Solat" and the last fetch time — each step logs through `tracing`; `Source` and seven Fluent keys in both files; "visible" is the UI's, in Settings ▸ Prayer (FEAT-0057) and the toast (FEAT-0059)
- [x] Test: the chain with the network disabled, HTTP 500, bad JSON, an empty cache, `NO_RECORD!` at the year's end, bundled present and absent — each with its expected label — 14 tests in `chain.rs` against stub cache, fetch and bundled data: each failure (network, 500, bad JSON, too large, `NO_RECORD!`) with an empty cache ends at "Calculated (fallback)"; bundled present, missing the date and absent; a stale cache row; Auto abroad and Calculated by choice are not fallbacks; a polar day is nothing; both locale files hold every label key. Two mutations (Auto inverted, the fresh-cache step off) each fail it
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (410 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — with the network off, see the label fall back and say so; back on, see JAKIM return — not made: the chain is not wired into the app (the `Cache` adapter over the store and the fetch loop are FEAT-0058). The failures were stubbed, not a real disconnected network. Phase-5 finish check, 2026-11-26, debug build, scratch `--data-dir`. **Made:** the network off with nothing cached, the log shows the live failure and `calculated fallback=true`, and the Malay pane says so; offline with a fresh cache, the label is the cached one. **Not made:** JAKIM returning when the network comes back. Left open for this **Close-out, 2026-11-30:** JAKIM returning was seen with FEAT-0058 ("JAKIM back at the next start"), which carried it.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec §7 as built and its added step; README unchanged (nothing visible yet); no new gotcha
- **Notes:** This item carries the exit criterion "the fallback chain passes with the network disabled" — met with stubs for the chain's logic; the real-network-off check is FEAT-0058's App box. The Malay label text wants the native speaker's review with the rest (docs/10-i18n.md). In-Progress until FEAT-0058.
### FEAT-0056 · Location: detection with consent, and manual entry
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §6 · docs/06-security-and-privacy.md · ADR-021 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0050
- [x] A consent prompt on first use before any IP lookup; the lookup once a day, cached; the service recorded in an ADR, HTTPS, rounded coordinates only — ADR-021: ipapi.co, chosen by the owner on 2026-11-26. The consent is `[location] ip_consent` in `settings.toml`, and `Lookup::detect` makes no request without it; the saved `location` row is the daily cache. **The prompt itself is UI and moves to FEAT-0057**
- [x] Manual entry by city or coordinates; the detected place always shown for confirmation — `Lookup::search` (Open-Meteo geocoding) and `from_coordinates`; inside Malaysia the zone is `Asia/Kuala_Lumpur`, elsewhere the PC's own, for the user to confirm (accepted by the owner). The entry controls and the confirmation are FEAT-0057's
- [x] Stored locally; sent only to the prayer, weather and geolocation services — `ot_store::location` and `ot-core`'s setting; `docs/06` lists what each service receives
- [x] Test: no lookup without consent; the daily cache; the rounding; a manual location overriding the detected one — 9 tests in `location.rs` (a local server sees no request without consent; the rule at 23:59 and at 24 hours; a manual place stands whatever its age; rounding; the IP is not kept; bad, oversized and refused answers; the search text encoded; coordinates in and out of Malaysia), 5 in `ot-store`, 1 in `ot-core`; two mutations (the consent guard off, unset consent looking up) each fail. The live lookup and search, `-- --ignored`, passed over Windows TLS and printed nothing: the answer is the owner's own place
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (425 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — first run: the consent prompt in both languages; decline and enter a city; accept and see the detected place to confirm — not made: there is no Prayer pane or prompt yet; FEAT-0057 carries it. Phase-5 finish check, 2026-11-26, debug build, scratch `--data-dir`. **Made:** on a fresh folder the English pane asks whether to look the place up from the internet address, naming ipapi.co; Not Now opens the city and coordinates fields; typing coordinates sets the place and the zone. **Not made:** the prompt in Malay, Allow (it needs the network, which the check ran without), and a city search. Left open for these **Close-out, 2026-11-30:** on a fresh folder in Malay the card asks "Kesan lokasi anda daripada alamat internet anda?", names ipapi.co and offers Benarkan and Bukan Sekarang; Allow and the detected place were seen with FEAT-0057, and a city search (Kuching, five results, one chosen) on 2026-11-27 with FEAT-0072.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec §6 as built, ADR-021, `05` and `06`, both READMEs; no new gotcha
- **Notes:** Not built: an offline city search (the embedded Malaysian places could serve one), and a coordinate-to-zone lookup abroad. The saved place is not yet read by anything: the zone, the chain and the scheduler use it from FEAT-0057 and FEAT-0058. In-Progress until FEAT-0057's app check.
### FEAT-0057 · Settings ▸ Prayer: source and zone
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §1 · §3 · §6 · docs/04-ui-design.md · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0050, FEAT-0055, FEAT-0056
- [x] The location (FEAT-0056): the first-run consent prompt before any IP lookup, in both languages, with Allow and Not Now; the detected place shown for confirmation with the zone; city search results and a coordinates field; the PC's zone shown for confirmation when the coordinates are outside Malaysia; the answer saved as `[location] ip_consent` — inline in the pane, not a popup (spec §6). Seen in the app: the card, Not Now, a city search and picking a result, and Allow, which found a place and proposed its zone. The coordinates field and the PC-zone note were laid out by the layout test but not used in the app
- [x] Source: Auto · JAKIM · Calculated; JAKIM abroad allowed with a chosen zone and a warning — Auto and Calculated seen in the app, with the zone block and the method controls showing and hiding. The two JAKIM warnings are tested in `plan` and laid out by the layout test, not seen in the app
- [x] "Detected zone: SGR01 · Gombak, Hulu Langat, Sepang, Petaling · Selangor. Change zone?" and a searchable zone list showing the code and both languages' names — seen in the app in English and Malay, with a search for "kuala" and the long Sabah areas wrapping
- [x] The day's times with the source label and the last fetch time; empty, loading and error states that each say something — the times for SGR01 from a live JAKIM fetch, then calculated, in both languages; the label and the times follow a language switch at once (the clock too, 24-hour in Malay); the saved copy served after a restart. The loading and "no prayer times" states exist but were not seen in the app
- [x] Test: the layout test in English, Malay and the pseudo-locale at 100–200%, with the longest zone names; the zone search — the pane, with a place abroad, the longest zone text, long results, every error and the consent card, in `tests/layout.rs` at 348 and 668 px; shown to fail on the checkbox bug it found (98 overflows) and pass with the fix; `zones::search` has its own test; and a test that every key the pane uses is in both locale files
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (442 passed) · deny check · --self-test
- [ ] App: `--data-dir ./tmp-data` — pick a zone, change it, see the times follow — both languages, all three themes, the narrow window; first run: the consent prompt, decline and enter a city, accept and see the detected place to confirm; and switch the source to Calculated, choose each preset and Asar school, and see the times and the "approximate" label change — the check FEAT-0054 is waiting on. **Made:** the consent card, Not Now and a city, Allow and the detected place; typed coordinates abroad, with the note that the zone was taken from this PC; the zone list, its search and picking a zone, with JAKIM chosen abroad (both warnings) and then the live times; Auto and Calculated with the label and the times; Hanafi and the Malaysia method; English and Malay; the dark and light themes; 100%, 200% (`--ui-scale 2`) and a 580 px window. **Not made:** the System theme with Windows' setting toggled (a system setting); 150% in the app (the layout test has it); choosing ISNA or Umm al-Qura (the list was seen, not those two chosen); an e-Solat failure with the network really off (FEAT-0058). Left open for the owner's own check. Phase-5 finish check: the consent prompt, Not Now, the typed coordinates and the zone were seen (FEAT-0056's note), and the whole pane in English and Malay. **Still not made:** the System theme with Windows' setting toggled and 150% scaling, both of which mean changing a Windows setting; and the e-Solat failure was seen offline, not with the portal itself failing **Close-out, 2026-11-30:** ISNA chosen (Fajr 6:02 am, Isha 8:01 pm) and Umm al-Qura chosen (Fajr 5:47 am, Isha 8:30 pm), each under "Calculated (approximate)"; the pane at 150% (`--ui-scale 1.5`) with nothing clipped. **Left:** only the System theme with Windows' own setting toggled, which is the owner's to do.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec §6 and `04`, CHANGELOG, CHECKLIST and four GOTCHAS entries done; **the README screenshots of this pane were taken at the phase's finish (`settings-prayer.png`, `settings-prayer-ms.png`; no GIF)** (docs-and-release rule 3), taken with a manual city, never a detected one **Close-out, 2026-11-30:** every part named here is recorded as done.
- **After the advisor's review:** Auto with an old chosen zone and a place abroad no longer asks JAKIM — the place decides whether it is Malaysia, and a chosen zone counts only with no place (a test failed first); `Chain::resolve` checks the cancel flag before it writes the cache (ADR-019 note, spec §4); the zone rows are formatted once per query and language; and a test shows that closing the window cancels and the next draw resolves again.
- **Notes:** Fixed on the way, each by looking at the app: a button squeezed to a letter a line, a checkbox label that ran past the pane in Malay at 200%, a zone list that shrank near the bottom of the pane, a time-zone note that was stored and never drawn, and a Method dropdown that hid its fourth entry. The pane shows six prayers with both names in each language — "Fajr (Subuh)" in English and "Subuh (Fajr)" in Malay; FEAT-0062 keeps the rest of the dual-name work, and Imsak and Dhuha stay hidden until they can be switched on. The `StoreCache` adapter that FEAT-0058 had is here. Nothing outside the pane reads the saved place or the chosen zone yet: the scheduler and the tray tooltip are FEAT-0058. **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: the System theme with Windows' own setting toggled.
### FEAT-0058 · Prayer times in the scheduler
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §9 · docs/specs/reminders.md §6 · §8 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0055
- [x] The fetch loop (FEAT-0052's client): a worker runs `ot_prayer::fetch` weekly, on a zone change and when the cache lacks today, and waits as `next_after_success` and `next_after_failure` say — 1, 5 and 15 minutes, then the next check, daily across the year's end — with no polling loop and a cancel when Settings closes; each attempt's outcome is logged — `ot_ui::prayer_service`: a fetch when the cache lacks today or the stored next check has come, 1/5/15-minute retries, daily across the year's end, no polling, cancelled when the window closes; seen in the app: `fetched prayer times … next_in_hours=168`, and with the process's HTTPS proxy dead, failures at 06:39:52, 06:40:52 and 06:45:52 with `retry_in_secs` 60, 300 and 900, then JAKIM back at the next start
- [x] The binary's side of the chain (FEAT-0055): the error toast shown when `Resolution::Nothing` and `should_toast` allows, and the last known times kept (the `Cache` over the store is `ot_ui::prayer::StoreCache`, built in FEAT-0057) — the error toast once a day (`should_toast`, remembered across restarts; seen in the log on a first run with no place), and the last times kept when a pass finds nothing (tested)
- [x] The location and the day, in the background: re-detect the place once a day when the user has consented (spec §6 — the pane only does it while Settings ▸ Prayer is open), and resolve the day without the pane being open, so the cache and the tray tooltip stay current — the service re-detects a day-old detected place with consent and never a manual one (tested; not seen in the app), and resolves the day with no pane open (seen)
- [x] Each day's times become fires, converted from `Asia/Kuala_Lumpur` whatever the PC's zone; rebuilt at midnight, after a fetch, a zone or a location change — tested with the PC in New York, after new times, midnight and a zone change; seen: a planted Maghrib fired 2 ms after its target and became a toast
- [x] Azan before Alarm before everything else; never suppressed by a pause (tray-and-settings §4) or quiet hours; persistent up to the 10-minute cap — tested: the queue order and the one-hour window; the toast is persistent to the cap, Dismiss only, at the front; `pause_suppresses` is tested. Quiet hours do not exist yet. The pause was not tried in the app
- [x] The 1-hour catch-up window for a missed Azan, configurable — the part of FEAT-0045 that waited for Azan — tested at both edges and configurable; seen: at a restart a prayer 30 minutes late was listed missed and one 90 minutes late dropped with its log line. Closes FEAT-0045's box
- [x] Five prayers, plus Syuruk and Jumu'ah optional; Imsak and Dhuha hidden until enabled — Syuruk is optional (`notify_syuruk`, a checkbox in Notifications) and Imsak and Dhuha are not offered; Jumu'ah is FEAT-0064
- [x] Test: fires at the fetched times with the PC in another zone; the rebuild triggers; Azan first in the queue; a pause not suppressing it; a missed Azan inside and outside the hour — 7 scheduler tests, 1 store test, 9 service tests, 3 window tests; mutations of the rank, never-done and the retry wait each fail a test
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · 466 tests · deny · self-test, re-run on the committed state
- [ ] App: `--data-dir ./tmp-data` — with a zone chosen, see the day's times arrive and the log's fetch line, the next prayer fire on time (or a near time from a planted day), during a pause too; with the network off, see the retry schedule (1, 5, 15 minutes) in the log, and the cached times still there after a restart, and the source label fall back and say so, then JAKIM return when the network is back — the check FEAT-0051, FEAT-0052 and FEAT-0053 are waiting on. **Made, on scratch folders:** the day's times arriving with the log's fetch line; a planted prayer firing on time; the retry schedule 60, 300 and 900 s with the proxy dead; the pane's "Calculated (fallback, approximate)" label meanwhile; JAKIM back at the next start; a missed prayer listed and an older one dropped at a restart. **Not made:** the pause in the app (a tray menu click), and the cached times surviving a restart with the network off after a successful fetch (the planted cache stood in) **Close-out, 2026-11-30:** after a real fetch (32 days for WLY01), a restart offline showed the same times under "Source: JAKIM e-Solat, fetched 30/11/2026 at 1:02 pm". **Left:** only the pause, which is a tray menu click.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec §9 as built, CHANGELOG, CHECKLIST, two GOTCHAS entries and one on `HTTPS_PROXY`; README unchanged (the Prayer section already describes notifications)
- **Notes:** Closing this also closes FEAT-0045's open box. **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: a pause holding a prayer back in the app (a tray menu click).
- **Progress (scheduler layer, committed):** `Trigger::Prayer` and `Store::sync_prayer_reminders` (one managed row per enabled prayer, hidden from the reminders list); in `ot_sched`, `Command::{PrayerTimes, EnablePrayers, SetAzanWindow}` (so `Command` is no longer `Copy`), prayer times held in the core and queued, a prayer never done, the Azan > Alarm > rest tie-break, and the one-hour Azan window; 7 scheduler tests and 1 store test, with two mutations (the rank, never-done) failing them. **Not built yet:** the background service (fetch loop, resolve, daily re-detect), sending the times to the scheduler, the prayer toast and the pause exemption, the error toast, the Syuruk and Azan-window settings, and the app check; every box above stays open.
- **Progress (service and window, committed):** `ot_ui::prayer_service` (an engine of one testable pass plus a thread: fetch when the cache lacks today or the stored next check has come, 1/5/15-minute retries then the next check, daily across the year's end, the daily re-detect with consent, the day's and tomorrow's times to the scheduler, the error toast once a day), `[prayer] notify_syuruk` and `azan_window_minutes` with controls in a new Notifications block, the prayer toast (persistent, Dismiss only, to the front), the pause exemption, the missed list naming the prayer, rows synced at startup. 9 service tests, 3 window tests; the gate was green at 466 tests before a one-line clippy fix, and clippy was re-run clean. **Seen in the app on a scratch folder:** the log's `fetched prayer times zone=SGR01 … next_in_hours=168`, `prayer times received prayers=5 times=10`; a planted Maghrib fired at its target, 2 ms late, and became a toast; with the HTTPS proxy of that one process pointed at a dead port, `failures=1 retry_in_secs=60` and the pane reading "Calculated (fallback, approximate)". **Not yet seen:** the 5- and 15-minute retries in the log (a monitor was still running), JAKIM returning when the network is back, the pause exemption in the app, a missed prayer at a restart, and the full gate re-run after the last edits. No boxes are ticked. Not built: the tray tooltip's next prayer, Jumu'ah.
- **Left:** Jumu'ah, the tray tooltip's next prayer, and the pause check in the app; the box with them stays open and so does the item.
### FEAT-0059 · Per-prayer templates and their toasts
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §9 · docs/specs/toast.md §8 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0058
- [x] A template per prayer, seeded with its `prayer_key`: title, body, image, accent and style, with defaults in both languages — migration 005; title, message, accent and picture; the built-in text and the masjid picture of that prayer are the defaults, in both languages; the per-prayer **style** override is not built
- [x] The toast built by the shared function; the source label on it — `reminder_toast::prayer_spec`, with the day's source label as the note; the label appears once the service has a source, so a preview with no place has none
- [x] Test: every prayer key in both catalogues; a template's own text winning over the default; the toast built the same for preview and fire — 3 store tests, 3 builder tests (a template's own text winning in both languages, the same toast for fire and preview, every prayer's built-in picture), the key test and the layout test with the editor at its fullest; the layout test found a dropdown that grew to its label and was fixed
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test, run on the final state
- [x] App: `--data-dir ./tmp-data` — edit a prayer's template, fire it, see the toast follow, in both languages. **Made:** a title and message typed, saved and previewed, the toast showing them with the Subuh masjid picture and Dismiss only; then in Malay, my English text unchanged in the fields and, after Guna Teks Lalai, the built-in Malay toast "Subuh (Fajr)" / "Masuk waktu Subuh (Fajr)." with "Tutup" and the 24-hour clock. **Not made:** a custom accent or a library picture chosen, a long typed title clipped (the layout test cannot see it), and a real fire with a template (the planted-time path, built by the same function). Left open for these **Close-out, 2026-11-30:** a real fire with a template: the planted Fajr's toast showed the typed title and message and its own orange accent; a library icon and picture were seen on the Preview (FEAT-0088). **Left:** a long typed title on a real toast. **Seen, 2026-11-30 (second pass):** Asr planted four minutes ahead with a 90-character title and an 85-character message on its template (put in the store's row, in English, with the app in Malay): the real toast showed the title on one row cut with an ellipsis ("Asr at the neighbourhood…") clear of "OmniToaster · 15:06", the whole message on three rows beside the masjid picture, then "Kuala Lumpur (WLY01)" over "3.15, 101.69" and Tutup; the text stayed English, as typed text does.
- [x] Docs: spec toast.md §8 as built · README and README.ms · CHANGELOG · CHECKLIST · GOTCHAS (two entries) — screenshots wait for the phase's finish
- **Progress (store and builder, committed):** migration 005 seeds a template per prayer (`prayer_key`, nothing of the user's in it); `Store::{template_for_prayer, set_prayer_template, link_prayer_templates}` (saving nothing is "Use Default Text"); each prayer's managed reminder carries its template; `reminder_toast::prayer_spec` builds the toast from the template (own title, message, picture and accent, each falling back to the built-in text, the masjid picture for the prayer and the global accent) with the day's source label as its note, and the fire uses it. 3 store tests, 3 builder tests; gate green at 472. **Not built yet:** the editor in Settings ▸ Prayer (title, message, accent, picture, Use Default Text, Preview), its strings, the layout test for it, per-prayer style, and the app check; every box above stays open.
### FEAT-0060 · Audio playback: the Azan and the chime
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §9 · docs/06-security-and-privacy.md · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0059
- [x] `ot-media` plays audio through `rodio` (an ADR); full Azan or a short chime per prayer; stop with the toast — ADR-022; `ot_media::Player`; the sound is chosen per prayer in the template editor; it stops with the toast (`drive_toasts`)
- [x] Importing an audio file goes through the import rules: size, magic bytes, a hashed copy, a bounded decode — `ot_media::audio::check` then `ot_store::assets::store_audio`; refused files never reach the folder (tested)
- [x] The default Azan only where its licence allows (`assets/README.md`) — the Azan clips are embedded but the default for a prayer is the short chime, so the full Azan is a choice; the licence is Phase 9's terms check (`assets/README.md`)
- [x] Test: the format check by magic bytes; the size limit; a corrupt file refused with a message; playback started and stopped — 8 `ot-media` tests, 1 store test, 2 controller tests (the clip a prayer plays; a chosen clip checked and copied, a fake refused) and the key test; the player test plays the chime or reports no device
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · 483 tests · deny · self-test
- [ ] App: `--data-dir ./tmp-data` — an Azan toast plays its audio and stops when dismissed; import a clip; both languages. **Made:** Full Azan chosen for Fajr, saved and previewed: the log shows `playing a clip clip=AzanSubuh` with no device error, and `the clip was stopped` eleven seconds later when the toast was dismissed. **Not made:** hearing it (only the owner can), the file dialog and an import through it (a Windows dialog the harness does not drive; the import is tested with a real clip), and Malay. Left open for these **Close-out, 2026-11-30:** a sound was imported through the real file dialog from the Prayer pane's own dropdown and chosen at once (FEAT-0088, 2026-11-28), and the Sound dropdown was seen in Malay. **Left:** only hearing it, which is the owner's; this machine had no audio output today.
- [x] Docs: spec `11` §9 · `assets/README.md` · CHANGELOG · CHECKLIST · GOTCHAS (three entries); README already lists per-prayer audio
- **Notes:** Audio output cannot be confirmed by a test; the App box is the check. **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: hearing the audio.
- **Progress (ot-media, committed):** ADR-022; `ot_media::audio::check` (20 MB before reading, format by magic bytes, a bounded decode of the whole clip up to ten minutes, a Fluent key per refusal) and `ot_media::Player` (one thread, one device opened on the first clip, a new clip replaces the old, a missing device reported not panicked), with the stand-in chime and the two Azan clips embedded; 8 tests. **Not built yet:** the store side of an imported clip (`store_audio`, a sound mode per prayer), the editor controls, playing on a prayer's fire and stopping when it is dismissed, and the app check; every box above stays open.
### FEAT-0061 · Pre-prayer reminders
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §9 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0058
- [x] Optional per prayer: a reminder so many minutes before (10 by default), its own template text in both languages — `Trigger::PrayerBefore`, `[prayer] pre_prayer` + `pre_prayer_minutes`, a checkbox per prayer and a minutes field in Notifications; the text is the built-in `prayer-before-body` in both languages — a custom per-prayer pre-prayer template is not built (the prayer's own template stays the prayer's)
- [x] Test: the reminder's time from the prayer's; it moves when the prayer's time does — 3 scheduler tests (derived time and the offset it carries; moves with the prayer's time and the lead, and removed when off; a late one skipped, not listed), the settings test, and a service test that the choice is sent once
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [ ] App: `--data-dir ./tmp-data` — turn on a pre-prayer reminder and see it fire ahead of the prayer. **Made:** with Asr planted four minutes ahead (offline, a manual Kuala Lumpur place, lead 2) the log shows `a pre-prayer reminder became a toast prayer=asr minutes=2` at exactly two minutes before (07:27:00 and again on a second run), then `a prayer became a toast` at Asr itself; Settings > Prayer > Notifications shows the minutes field and a checkbox per prayer, with Asr ticked and 2 read back from the settings file. **Not made:** the toast's pixels (the capture helper only sees the settings window, so what the toast looks like, and its Malay text, were not seen), a pause holding it back in the app, and the Malay pane. Left open for these **Close-out, 2026-11-30:** the reminder's toast seen on screen in English ("Fajr (Subuh) is in 2 minutes.") and Malay ("Subuh (Fajr) dalam 2 minit."), with the masjid picture, the place line and Dismiss or Tutup. **Left:** the pause (a tray click) and the Notifications section in Malay. **Second pass, 2026-11-30:** the Notifications section seen in Malay (Pemberitahuan): the four "Beritahu …" checkboxes, "Tempoh Solat Terlepas (Minit)", "Tempoh Toast Solat", "Ingatkan Sebelum (Minit)" reading 2, and Subuh (Fajr) to Isyak (Isha) with Asar (Asr) ticked, every label whole and each checkbox level with its text; the reminder then fired at 15:04 for a 15:06 Asr ("Asar (Asr) dalam 2 minit."). **Left:** only a pause holding it back, which needs a tray click.
- [x] Docs: spec `11` §9 · CHANGELOG · CHECKLIST · README already lists the pre-prayer reminder; GOTCHAS: nothing new
- **Notes:** **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: a pause holding the reminder back (a tray click).
### FEAT-0062 · Dual prayer names
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §10 · docs/10-i18n.md · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0059
- [x] Settings shows both names — "Subuh (Fajr)", "Zohor (Dhuhr)", "Asar (Asr)", "Isyak (Isha)", "Syuruk (Sunrise)", "Jumaat (Jumu'ah)" — in both languages; the identifiers never change — already built with FEAT-0057 (`prayer-name-*` keys); Jumaat (Jumu'ah) is not listed because Jumu'ah is not built, so that name is unchecked
- [x] The reference table in `docs/10-i18n.md` is the one the test reads — `docs/10-i18n.md` now has the table with the real keys; the test reads it
- [x] Test: every prayer's label against the reference table in both languages — `crates/ot-i18n/tests/prayer_names.rs`, six rows in both languages; a wrong cell in the table fails it (mutation-checked)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — the prayer rows in English and Malay — Prayer pane in Malay: the notification checkboxes read Subuh (Fajr), Syuruk (Sunrise), Zohor (Dhuhr), Asar (Asr), Maghrib, Isyak (Isha); in English earlier: Fajr (Subuh), Dhuhr (Zohor), Asr (Asar), Maghrib, Isha (Isyak). The Malay pre-prayer controls (FEAT-0061) fit too
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — `docs/10-i18n.md` table · CHANGELOG · CHECKLIST; README already says prayer names show in both languages
- **Notes:** This item carries the exit criterion "prayer labels match the reference table in both languages". Left open: Jumaat (Jumu'ah) once Jumu'ah is built. **Close-out, 2026-11-30:** FEAT-0064 built it, and `prayer-name-jumuah` is "Jumu'ah (Jumaat)" in English and "Jumaat (Jumu'ah)" in Malay.
### FEAT-0063 · The live reference check against the portal
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §11 · **Phase:** 5
- **Branch:** feat/phase-5-prayer
- **Depends on:** FEAT-0051, FEAT-0052
- [x] `tests/fixtures/jakim_reference.csv`: SGR01, WLY01 and JHR01 × five dates, captured by hand from the official portal's page with the capture date recorded — at `crates/ot-prayer/tests/fixtures/`; read in the built-in browser from the portal's page, captured 2026-11-26
- [x] A test comparing a live fetch against it, not run when e-Solat is unreachable — `a_live_fetch_matches_the_portal_for_three_zones`, `#[ignore]` as the other live test is; it passed when run with `--ignored`
- [x] The bundled-dataset question (spec §5) answered or left to the Phase 9 terms check, and said so — left to the Phase 9 terms check; spec §5 says so
- [x] Test: the parsed fixtures and a live fetch against the captured table, three zones × five dates — `tests/reference.rs`: the captured responses (every run) and a live fetch against the table, 3 zones × 5 dates; a changed cell fails both (mutation-checked)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — fmt · clippy · tests · deny · self-test
- [x] App: `--data-dir ./tmp-data` — not applicable — the reference test is the check — not applicable, as the item says; the reference test is the check
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — spec §5 and §11 · CHANGELOG · CHECKLIST; README needs nothing; no GOTCHAS entry
- **Notes:** This item carries the exit criterion "live JAKIM times match the official portal on the same dates for at least three zones". The portal page must be read by hand or in a browser the owner approves.

### FEAT-0064 · Jumu'ah, the Friday prayer
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §9 · **Phase:** 5
- **Branch:** feat/jumuah
- **Depends on:** FEAT-0058, FEAT-0062
- **Source:** the open box in FEAT-0058, "Jumu'ah optional"; the owner chose that it **replaces** Dhuhr on Fridays
- [x] `[prayer] notify_jumuah`, off by default; the key `jumuah` in `enabled_prayers` after Dhuhr
- [x] Migration 007: a template row for `jumuah`; schema version 7
- [x] The service sends Dhuhr's time as `jumuah` on a Friday in the place's zone when it is on, as `dhuhr` otherwise
- [x] Its name in both languages, its checkbox, its template, its pre-prayer reminder, the reference table row
- [x] Test: the service swaps Dhuhr for Jumu'ah on the Friday and not the Saturday, and not when off; the scheduler fires `jumuah` as a prayer like the others; the settings test; the migration and name tests
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: scratch folder, offline, Jumu'ah and its reminder on: the log says `prayers=6` (the Friday's Jumu'ah beside Dhuhr), the store has the `jumuah` prayer row and its `prayer_before` row, and the Prayer pane shows "Notify for Jumu'ah (Replaces Dhuhr on Fridays)" and "Jumu'ah (Jumaat)" ticked under Remind Before
- [x] Docs: spec §9 · `10-i18n.md` table · CHANGELOG · CHECKLIST
- **Notes:** Not seen in the app: Jumu'ah's own toast and its reminder firing, since the check ran on a Thursday; the Malay pane; the template editor with Jumu'ah chosen.

### BUG-0015 · Checkboxes in Settings ▸ Prayer sit lower than their labels
- **State:** Completed · **Spec:** docs/04-ui-design.md · `.claude/rules/ui.md` (one middle line)
- **Branch:** feat/phase-5-prayer
- **Source:** the owner: "some of the checkbox and label not vertical middle align"
- **Verified:** in the running app the Notifications checkboxes (Sunrise, the five Remind Before rows) and Use a Custom Accent Colour now sit on their labels' middle line; the other panes' checkboxes (Reminders' fatigue rows, Appearance, Animation, General) were looked at and already did
- [x] Establish the cause: `wrapped_checkbox` used `horizontal_top`, and an earlier `labelled_row` had raised the pane's `interact_size.y` to a field's height, so the box was that tall while the label hung from the top
- [x] Fix: the row opens as tall as a field, centred (`prayer_pane.rs`)
- [ ] Test: none — the layout test measures overflow, not alignment; found and checked by looking at the app
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: Prayer pane, English, with Sunrise and Asr ticked
- [x] Docs: CHANGELOG · TASKS
- **Notes:** A multi-line Malay label centres the box on its first line only. Not checked: Malay and 150% scaling after the fix.

### BUG-0016 · `the_worker_is_not_blocked_by_the_supervisor` fails now and then
- **State:** Completed · **Spec:** docs/specs/supervisor.md §3
- **Branch:** fix/bug-0016-single-instance-flake
- **Source:** the release workflow for the Phase 5 merge failed its Tests step on this test (`got Err(AlreadyRunning)`), though the same code had passed CI on the branch
- **Verified:** 3 failed runs in 60 of `cargo test -p ot-platform --lib single_instance` before; 0 in 100 after
- [x] Establish the cause: two tests claim the supervisor's name at the same moment on different test threads, and the claim is process-wide, so one's claim lands inside the other's. Not a defect of the claim itself
- [x] Test: the existing tests, repeated until it fails (3 in 60), then until it does not (0 in 100)
- [x] Fix: the two tests that claim a role take one lock first (test code only)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: not applicable — test code only
- [x] Docs: CHANGELOG · GOTCHAS · TASKS
- **Notes:** The Phase 5 merge's release (ef29e58) failed on this and published nothing; the next push to `main` releases it.

## v0.4.1 — Done

A patch off `main` while Phase 5 is open, on `fix/bug-0013-console`.

### BUG-0013 · The release exe opens a console window behind the tray icon
- **State:** Completed · **Spec:** docs/specs/supervisor.md §7
- **Branch:** fix/bug-0013-console
- **Source:** the owner, running the release exe: "there is a console running background"
- **Verified:** the release exe's PE `Subsystem` is 2, it left no `conhost` child and kept its Settings window, `--version` still reaches a redirect, `--version` printed in a terminal, and a data folder that cannot be created showed a message box
- [x] Establish the cause: no `windows_subsystem` anywhere, so the exe was linked as a console program — `Subsystem` 3 in both the debug and the release file
- [x] Test: `tests/subsystem.rs` reads the field from the built exe — it failed on a release build first (3, expected 2), then passed
- [x] `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`; `ot_platform::console::attach` joins the parent's console only when standard output is missing, and never replaces a handle that is there; `console::report` shows a message box when there is no console, used for the startup failures and "already running"
- [x] CI: both `ci.yml` files fail when the release exe's `Subsystem` is not 2 — written, not yet seen run
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (356 passed) · deny check · --self-test
- [x] App: the release exe on a scratch folder — started with no `conhost` child and its Settings window; `--version` through `Start-Process -RedirectStandardOutput` (as the packaging script reads it) printed `OmniToaster 0.12.0`; `--self-test` passed; `--version` in the Terminal panel printed; `--data-dir` under a file, started with no handles, showed a message box titled OmniToaster with the whole error
- [x] Docs: spec · CHANGELOG · GOTCHAS — no README change, nothing the user reads there changed
- **Notes:** The message box is English or Malay as the startup error is, since `report` shows the text it is given. Not checked: a double click from Explorer itself, and the Malay text in the box. The `url` bump below rode on this branch because the gate was red without it.

### BUG-0014 · `cargo deny` fails on RUSTSEC-2026-0592 in `url` 2.5.8
- **State:** Completed · **Spec:** docs/06-security-and-privacy.md
- **Branch:** fix/bug-0013-console
- **Source:** `cargo deny check` went red on a branch with no change to dependencies — the case the testing rules describe
- **Verified:** `cargo deny check` — advisories, bans, licenses and sources ok — and `cargo build --workspace --locked`
- [x] Establish whether the code reaches the vulnerable path. **It does not:** `url` arrives only through `webbrowser`, from `egui-winit`'s link opening, and nothing in the repository calls `Url::origin()` or opens a URL a user can supply. The bump was taken anyway
- [x] `cargo update -p url`: `url` 2.5.8 → 2.5.9 and `form_urlencoded` 1.2.2 → 1.2.3, nothing else
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: not applicable — no behaviour changed
- [x] Docs: CHANGELOG · TASKS
- **Notes:** No release shipped exposed to this in a way that mattered.

## v0.4.0 — Done

> **Shipped in:** app v0.12.0, 2026-11-20 — all but FEAT-0045's Azan window, which FEAT-0058 closes

Phase 4, Scheduler and Reminders, on `feat/phase-4-scheduler`
(`docs/07-roadmap.md`). CR-0007 runs first, so the scheduler is built on the
date library it will keep.

### CR-0007 · Move off `chrono`, which is unmaintained, before the scheduler is built on it
- **State:** Completed · **Spec:** docs/08-decisions.md (ADR-017) · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Verified:** the gate, the bundled-zone test, the toast timestamp and the pause in the running app in both languages
- **Source:** `cargo deny check`, 2026-11-17: RUSTSEC-2026-0543, "chrono is unmaintained", no safe upgrade; the advisory names `jiff` and `time`
- [x] Choose the replacement in an ADR (ADR-017, accepted 2026-11-19: `jiff` 1.0.1, IANA zones bundled for Windows, DST-safe civil arithmetic, MIT or Unlicense) — time zones (Asia/Kuala_Lumpur for JAKIM, `docs/11-prayer-and-azan.md`), DST arithmetic for the scheduler, and what `ot-i18n`'s formatter needs
- [x] Replace it in `ot-core` (logging, pause), `ot-i18n` (the formatter), `ot-ui` and the self-test, with the formatter's tests unchanged and passing — the formatter takes a `jiff::civil::DateTime`, a pause holds a `jiff::Timestamp` shown in the system zone; `chrono` has left `Cargo.lock`
- [x] Remove RUSTSEC-2026-0543 from `deny.toml`'s ignore list
- [x] Test: the formatter's tests in both languages, 12- and 24-hour, UTC+8; the pause timer — the existing tests, moved to `jiff` with their assertions unchanged (the pause's now at a fixed UTC+8 rather than the machine's zone), plus `malaysian_time_resolves_from_the_bundled_zone_database`
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (260 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — the toast timestamp and the pause-until time in both languages
- [x] Docs: ADR · README (requirements) · CHANGELOG
- **Notes:** App, checked 2026-11-19 at 07:14–07:16 local time (UTC+8): the Appearance preview's timestamp read "7:14 am" in English and "07:15" in Malay; For 30 Minutes chosen from OmniToaster's own tray menu (by script, through its icon on the taskbar) at 07:15:45 and 07:16:03 made the status line read "Notifications are paused until 7:45 am." and "Pemberitahuan dijeda sehingga 07:46." README: neither README names the date library, so nothing to change; `PROPOSAL.md` §4's stack row now says `jiff`. Ignored in `deny.toml` until then, with the reason: it is not a vulnerability and today `chrono` parses no input from outside the app. Before Phase 4 because the scheduler and the prayer times are where a date library becomes hard to replace.

### FEAT-0039 · Migration 003 and the reminder store
- **State:** Completed · **Spec:** docs/05-data-model-and-storage.md · docs/specs/reminders.md §9 · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** CR-0007
- **Verified:** the gate, the migration on a fresh and a version 2 database in tests and in the app
- [x] `003_locale_keys.sql`: the `category` key columns, `authored_lang` on `reminder`, the built-in type keys — never editing `001` or `002` — `prayer_key`, `weather_key`, `type_key` (one template per key), `authored_lang` on `category` and `reminder` (`en-US`/`ms-MY` only), and a template row for each of the twelve built-in reminder type keys
- [x] `ot-store` reminders: create, read, list, update, delete, parameterized only; `trigger_json` and `recurrence_json` typed in Rust, unknown fields rejected; `next_fire_at` written by the scheduler only — `ot_store::reminders`; an edit clears `next_fire_at`, and only `set_next_fire_at` writes it
- [x] `snooze_log` and `notification_log` writes; `notification_log` pruned at 90 days on start
- [x] `--self-test` migrates to 3 — it now checks for exactly `ot_store::SCHEMA_VERSION`
- [x] Test: `003` on a fresh database and on one at version 2; CRUD round-trip; a malformed `trigger_json` refused; delete cascades to `snooze_log`; pruning keeps 89 days and drops 91
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (272 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — create the database fresh and from a v0.11.0 copy; `--self-test`; the database's `user_version` reads 3
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, checked 2026-11-19 at 12:40 local time: the debug worker started on a fresh scratch folder (window "Settings") and on a copy of a version 2 database that this morning's build had made (window "Tetapan"); the log shows 001–003 applied to the fresh one and only 003 to the copy, and both read `user_version` 3 with twelve `reminder-` templates; `--self-test` on the migrated copy passed. README: nothing user-visible changed — both still say reminders are the next phase. New dependency `serde_json` 1.0.154 (with `zmij`), added to `PROPOSAL.md` §4's serialization row; `cargo deny check` passes. The image-library test's hand-picked template id moved from 7 to 107, past the seeded rows (GOTCHAS, Storage and Migrations)

### FEAT-0040 · Recurrence and offsets, in the local wall clock
- **State:** Completed · **Spec:** docs/specs/reminders.md §4 · §7 · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** CR-0007
- [x] Pure functions in `ot-sched`: the next occurrence after an instant for once, daily, weekly (chosen weekdays), monthly, yearly and every *N* of each, computed in the local wall clock — `ot_sched::recurrence::next_fire`, which also folds in the offsets and returns the first fire strictly after the instant
- [x] Offsets before: 1 week, 2 days, 1 day, 1 hour, 15 minutes, custom minutes/hours/days — several per reminder, each its own fire — plus the time itself; minutes and hours as elapsed time, days and weeks as calendar days; two fires at one instant are one
- [x] The 31st and 29 February fall on the month's last day; a wall-clock time a DST gap skips fires at the gap's end, and one a DST fold repeats fires once
- [x] Test: every kind across month ends and leap years; "every day at 07:00" stays 07:00 across both DST transitions in a zone that has them (Malaysia has none); several offsets each fire once; every *N* from a start date — 14 tests in `recurrence.rs`, DST in `America/New_York`
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (286 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — not applicable on its own — exercised through FEAT-0041's queue in the app: a daily reminder fired 7 ms after its target and its next fire time moved to the same time tomorrow
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** Malaysia has no DST, so the DST cases are proved in tests with a zone that has them, never on this machine's clock. The App box was ticked on 2026-11-19 at 14:12 local time, with FEAT-0041's app check: a daily reminder written into a scratch database fired at 06:12:30Z, 7 ms late, and the row's `next_fire_at` became `2026-11-20T06:12:30.000Z`. Spec §4 now says an offset reminder also fires at its own time and that same-instant fires are one; §7 states the gap and fold rules. README: nothing user-visible yet.

### FEAT-0041 · The scheduler thread
- **State:** Completed · **Spec:** docs/specs/reminders.md §7 · §12 · docs/03-architecture.md · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** FEAT-0039, FEAT-0040
- [x] One named thread owning a queue keyed on each reminder's next fire time, stored and not recomputed per frame — `ot_sched::scheduler`, the thread `scheduler`; each fire time is written to `next_fire_at`
- [x] A condition variable with a bounded timeout, re-reading the wall clock on every wake — never a long sleep — the wait is `recv_timeout` on the command channel (std's `mpsc`, crossbeam's implementation), at most 30 s and never past midnight
- [x] Recompute after an edit, midnight, a clock change, a time-zone change and a system resume; the three Windows events come through an `ot-platform` interface — `ot_platform::system_events`: a hidden top-level window for `WM_TIMECHANGE` and `WM_POWERBROADCAST` resume; the thread also catches a clock jump itself (wall against monotonic clock) and re-reads the zone on every wake
- [x] Fire events to the UI over a bounded channel drained at frame start — a fired reminder is never dropped; edits come back the same way — 64 fires; a full channel holds them and retries every 100 ms; `Command::Changed` / `Removed` / `Recompute` come back on the command channel
- [x] Fires within one second of target
- [x] Test: the queue orders and fires; a simulated resume and a simulated clock jump recompute rather than trust the queue; a full channel holds the fire rather than dropping it; fire latency under one second in a timed test — 14 tests in `scheduler.rs`, one in `system_events.rs`, one in the store
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (302 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — a reminder two minutes out fires on time, measured from the log's fire line against its target; a reminder edited while queued fires at its new time
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** Changing the system clock or time zone is a system setting this session does not change; those paths are proved with simulated events — a test posts `WM_TIMECHANGE` and a resume to the watcher's own window, and the core tests drive a clock jump and a zone change — and the owner's check of the real events is **not made**. App, 2026-11-19, debug worker with the debug-only `--test-reminder` (no editor until FEAT-0046): created at 06:07:18Z for 06:09:18.890Z, the log's "reminder fired" line read 06:09:18.900Z, `late_ms=9`, and the UI drained it 84 ms later; `--test-reminder 60,90` queued one for 06:10:46Z and moved it ten seconds in, and nothing fired at 06:10:46 — it fired at 06:11:16.345Z, `late_ms=13`. Both one-offs ended `done` with no next time. A fire reaches the UI and is logged; the toast it becomes is FEAT-0042, so README has nothing new to show. A once reminder that has fired its last is marked `done` (new `Store::set_status`), so a clock set back cannot fire it again; a clock jumped forward fires each skipped reminder once — listing them is FEAT-0045.

### FEAT-0042 · Reminder types and their toasts
- **State:** Completed · **Spec:** docs/specs/reminders.md §3 · docs/specs/toast.md §8 · docs/10-i18n.md · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** FEAT-0041
- [x] The eleven types, each a stable key with its default template in both languages (`reminder-` keys, with translator comments); user titles stored as typed, with `authored_lang` — twelve keys (Fatigue is four), `ot_store::reminders::REMINDER_TYPES`, each `reminder-<type>` (the name) and `reminder-<type>-body` (the default text) in both files
- [x] One function builds a `ToastSpec` from a reminder and its template, used by the preview and the scheduler alike (ui.md) — `ot_ui::reminder_toast::content`, then `Prefs::spec`; the editor's preview (FEAT-0046) calls the same
- [x] Open works (shows the reminder in Settings); every fire is written to `notification_log` — `shown`, `dismissed`, `opened`, and `missed` during a pause; Open lands on the reminder in Settings ▸ Reminders since FEAT-0046
- [x] Priority when two want the screen: Alarm before everything else (Azan and announcements come with Phases 5 and 7) — `Toasts::push_first`: an Alarm waits ahead of the queue and displaces nothing already on screen
- [x] Test: every type key in both catalogues; a reminder's toast built the same way for preview and fire; the user's title untouched in both languages; the log row per fire — `reminder_toast.rs` (6), the scheduler's fire payload and `Record` command, `Store::template` and `history`, the queue jump in `viewport.rs`
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (314 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — a reminder of each type fires, in English and Malay, Dark and Light; Open lands on it — the last part with FEAT-0046's check: Buka on a Malay reminder's toast opened Peringatan with that reminder in the editor
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, 2026-11-19 from 17:09 local time, debug worker on scratch folders, twelve reminders (one per type) written into the database due at one instant, four toasts on screen at a time, captured by their own window rects: in English Dark and Malay Light every type showed its name and default text in that language, the Malay-typed "Bayar bil TNB / Sebelum 25hb" and the English-typed "Dentist" stayed as typed in both, Alarm, Timer, Appointment and Event showed their pictures, and the Alarm (ninth in) led the second wave ahead of the four fired before it. All fired 15 ms late; the history had twelve `shown` rows. A toast keeps its own style and does not follow the window's theme (the renderer's rule since Phase 2), so Light shows the same toast as Dark. With Settings closed (parked at -32000), Open on one toast brought it back to 338,338 and Dismiss closed the other; the history read `shown`, `shown`, `opened`, `dismissed`. **Not made:** Open landing on the reminder, which needs Settings ▸ Reminders (FEAT-0046) — the App box and the Open box stay open until then; and a fire during a pause, which needs the tray menu clicked — the `missed` path is in code, not exercised. README: Open's new behaviour in both; nothing else a user can reach yet, since creating a reminder needs FEAT-0046.

### FEAT-0043 · Snooze, with its limit
- **State:** Completed · **Spec:** docs/specs/reminders.md §5 · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** FEAT-0042
- [x] Snooze on the toast: 5 minutes, 15 minutes, 1 hour, 1 day, custom; the default chosen in Settings — the owner chose (2026-11-19) one press of Snooze for the length chosen in the new Settings ▸ Reminders (Snooze Length: the four presets or Custom, 1 minute to a week; 15 minutes by default) rather than a menu on the toast
- [x] At most 10 snoozes per reminder by default, then the toast offers only Dismiss and says so; each recorded in `snooze_log` with its count — Snooze Limit 1 to 50, counted per fire (spec §5); at the limit the row is Dismiss and `toast-snooze-limit`; the scheduler also refuses a snooze at the limit
- [x] Test: the limit enforced and recorded; the eleventh snooze refused; a snoozed reminder's next fire time; the count survives a restart — four scheduler tests (return and count, refusal past the limit, restart, a recurring reminder starting again at zero), the toast at the limit in both languages, the note fitting beside Dismiss on every shape at 100–200%, Snooze enabled only on a reminder's toast, the settings round trip and clamp, the store's `latest_snooze`, and the Reminders controls in the layout test
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (322 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — snooze a toast, see it return; reach the limit (with a low limit set) and read the toast's line, in both languages
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, 2026-11-19 from 17:46 local time, debug worker on scratch folders with a 1-minute custom snooze. English Dark, limit 2: the reminder fired 10 ms late; Snooze brought it back a minute later (15 ms late, count 1) and again (5 ms late, count 2), and the second return showed only Dismiss beside "No more snoozes for this reminder."; Dismiss closed it. `snooze_log` held counts 1 and 2, the history read shown, snoozed, shown, snoozed, shown, dismissed, and the reminder ended `done`. Malay Light, limit 1: one return, with Tutup beside "Tiada lagi tundaan untuk peringatan ini." whole on one line. Settings ▸ Reminders looked at in English Dark and Malay Light at full width and Malay Dark at the 560 px minimum, where the labels stack above their fields; System mode was not looked at separately (it draws the Dark or Light palette, both seen), and 150% and 200% are held by the layout test, not looked at on screen. README: the Actions line, the scheduling paragraph and the new `settings-reminders.png` / `-ms.png` in both. The spec's "per reminder" is now explicitly per fire: taken literally, a daily reminder could never be snoozed again after its tenth snooze.

### FEAT-0044 · Persistent alarms and the display duration
- **State:** Completed · **Spec:** docs/specs/reminders.md · docs/specs/toast.md §6 · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** FEAT-0042
- [x] Alarm and the other urgent types stay until acted on, capped at 10 minutes, then logged as missed — Alarm is the one urgent reminder type (Azan is Phase 5); `reminder_toast::spec` makes its toast persistent at `PERSISTENT_CAP_SECS`, and a persistent reminder toast that leaves untouched writes `missed`
- [x] Every other type keeps the 3–60 s display duration and hover pause Phase 2 and 3 built
- [x] Test: an alarm outlives its display duration and closes at the cap; a normal reminder does not — `viewport.rs` (a persistent toast against a 60 s one, at 61 s, 599.999 s and 600 s) and `reminder_toast.rs` (Alarm persistent at the cap and surviving clamping; Task, Timer and Appointment not)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (324 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — an alarm left alone stays up, then goes at the cap (cap shortened for the check)
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, 2026-11-19 at 18:35 local time, debug worker with the new debug-only `--alarm-cap 30` and an 8 s display duration: an Alarm ("Wake up") and a Task fired together, 12 ms late; at 28 s only the Alarm was on screen, at 42 s still, and it closed 30.7 s after appearing (the cap plus its animations), logging "an alarm closed at its cap"; the history read Wake up shown, Water the plants shown, Wake up missed. Hover pausing an alarm's countdown is the same code as every toast's (Phase 2) and was not looked at again. GOTCHAS: nothing new went wrong. The Duration row of the CHECKLIST is mostly Phase 2's (FEAT-0026) and BUG-0009's; this item adds the alarm exception.

### FEAT-0045 · Missed reminders
- **State:** Completed · **Spec:** docs/specs/reminders.md §6 · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** FEAT-0041
- [x] At start, reminders whose time passed while the PC was off or asleep are listed — not fired all at once — with Dismiss and Snooze — a fire more than a minute late is missed; one toast says so and its Open lands on Settings ▸ Reminders' Missed Reminders, each row with Snooze and Dismiss; a recurring reminder is listed once, at its latest occurrence
- [x] Catch-up windows: 1 hour for Azan, 24 hours for everything else, both configurable; older ones dropped with a log line and a `missed` row — the 24-hour window is done and configurable (Catch-Up Window (Hours), 1 to 168); Azan's one-hour window waits for Azan (Phase 5), since nothing fires an Azan before then
- [x] Test: inside the window listed, outside dropped and logged, at both window edges; the list after a simulated resume — seven scheduler tests: a reminder due while the app was off listed at the next start, the one-minute edge both sides, the window edge both sides (24 h listed, 24 h + 1 ms dropped with its row), a shorter window, a resume listing two, and a clock jumped three days listing the latest and dropping the rest as one row; the missed list in the layout test with a long Malay title
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (329 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — quit the app, let a reminder's time pass, start it again: the list shows it; dismiss and snooze from the list, in both languages
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, 2026-11-19 from 22:06 local time, debug worker on scratch folders, with a 1-minute snooze. Each language: a first run stored next fire times for two reminders and quit before either; a third reminder was planted with a stored time 30 hours old; the second run started over a minute after both times. English Dark: the 30-hour one was dropped ("missed fires older than the catch-up window were dropped", a `missed` row); one "Missed Reminders" toast came up with Snooze greyed; its Open showed Settings ▸ Reminders with both listed and "Due 19/11/2026 at 10:07 pm"; Dismiss on one wrote `dismissed`, Snooze on the other wrote `snoozed` and it came back as a toast a minute later, 14 ms late. Malay Light: the same, with "Peringatan Terlepas", "Tunda" and "Tutup", ending on "Tiada peringatan yang terlepas."; the Malay due line read "Sepatutnya pada … pada 22:15" and became "Sepatutnya { $time }". The first row layout centred the due text in a layout that took the whole scroll height — caught on screen, not by the layout test (GOTCHAS); the due text now has its own row. The pane was looked at again in English Dark, Malay Dark and Malay at 560 px; the README screenshots were retaken. In-Progress only for Azan's window.
- **Closed by FEAT-0058:** Azan's one-hour window is in the scheduler (`azan_window`, `Command::SetAzanWindow`, `[prayer] azan_window_minutes`), tested at both edges and seen in the app.
### FEAT-0046 · Settings ▸ Reminders
- **State:** Completed · **Spec:** docs/04-ui-design.md · docs/specs/reminders.md §10 · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** FEAT-0042, FEAT-0043
- [x] The list, with an empty state in a sentence, and the editor: title, body, type, date and time (the shared date and time fields), offsets, recurrence, snooze default — the list with loading and empty states; `ot_ui::fields::date_field` / `time_field`; the snooze default is the pane's Snooze section, one length for every reminder (a per-reminder length would need a column and is not built)
- [x] Validation in the user's language, said where the field is; deleting a reminder and clearing history guarded by a confirmation — an empty title and a time that would never fire, under Title and Time; Delete and Clear History ask inline with Keep It
- [x] Every label a Fluent key in both files, laid out for the longest Malay string; Title Case labels, sentence-case hints
- [x] Test: the layout test lays the pane out in English, Malay and the pseudo-locale at 100%, 150% and 200%; validation messages; the guards — the layout test now includes the list (fifty long Malay titles), the editor with every row and both messages, and the history with its question; `reminder_editor.rs` (validation, the draft round trip, weekdays), `reminders_pane.rs` (both guards through `egui_kittest` clicks, loading and empty states, 1000 reminders laying out at most twelve rows), `reminder_book.rs` (save, edit reactivates, delete, the scheduler told), `fields.rs`, and `Store::clear_history`
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (341 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — create, edit, delete (guarded) a reminder; let it fire; check the history row — in both languages, all three themes, the narrow window
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** A long reminder list is tested for per-frame cost, not three rows (ui.md) — 1000 rows lay out at most twelve, and the rows' text is formatted once per list. App, 2026-11-19 from 22:46 local time, debug worker on scratch folders. English Dark: New Reminder showed "Give the reminder a title." and Save disabled; a title and 22:50 saved the row "Custom · next 19/11/2026 at 10:50 pm"; renamed and moved to 22:51 while queued, it fired at 22:51, 4 ms late, and not at 22:50. Malay Light: "Siram pokok bunga" for 22:55 saved and fired; Buka on its toast opened Peringatan with it in the editor, its history "Dipaparkan" and "Dibuka"; Kosongkan Sejarah asked and Kekalkan left both rows; Padam asked, and answered, deleted it, its rows kept unlinked. English System (Windows dark): a weekly reminder with a 15-minute offset on Monday and Thursday, stored as entered, fired at 23:00; its open history updated itself to Shown and Dismissed, and Clear History, answered, emptied it. Malay Dark at the 560 px minimum: labels stacked, nothing clipped. Found on screen and fixed: the text fields ran 8 points past the dropdowns, the "Your Reminders" heading sat above its button's middle line, and an open history did not update after a fire (GOTCHAS). 150% and 200% are held by the layout test, not looked at on screen.

### FEAT-0047 · The shared date formatter, for reminders
- **State:** Completed · **Spec:** docs/10-i18n.md · docs/specs/reminders.md §11 · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** CR-0007
- [x] `ot-i18n` formats every date and time a reminder shows: the next fire, offsets ("1 day before"), recurrence ("every 2 weeks on Monday and Thursday"), the missed list — through Fluent variables, never concatenated — `ot_i18n::format::{before, every, list}` with `$count` as a number (`text_with_count`); `ot_ui::phrases` maps the stored types
- [x] Malay `d/m/yyyy`, 24-hour by default, Malay day and month names; English following the Windows regional setting with the 12- or 24-hour choice the user's — `ot_platform::regional()` reads the short-date order and the clock; Settings ▸ General ▸ Clock (Automatic, 12-Hour, 24-Hour); `TimePrefs::resolve` is the rule
- [x] Test: each phrase in both languages, 12- and 24-hour; a date in each language against a written table — `ot-i18n/tests/phrases.rs` (offsets and repeats with their plurals, lists of one, two and three, dates US- and UK-ordered in English and always d/m/yyyy in Malay, the user's clock over Windows'), `TimePrefs::resolve` against every case, `Clock` round trip, the Windows pattern parsing, the offset note on the toast
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (346 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — a reminder's next fire, its offsets and its recurrence read correctly in Settings and on the toast, in both languages
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, 2026-11-20 from 03:01 local time, debug worker, a reminder for tomorrow every 2 weeks on Saturday and Sunday with a 1-day offset. This machine's Windows is day first and 12-hour. English: the row read "Custom · every 2 weeks on Saturday and Sunday · next 20/11/2026 at 3:03 am", Repeat's summary "Repeats every 2 weeks on Saturday and Sunday."; the offset fired at 03:03, 16 ms late, its toast headed "21/11/2026 at 3:03 am" with "1 day before" in the action row, and the row then moved to the occurrence. Clock → 24-Hour re-said the open history at once ("20/11/2026 at 03:06") and saved `clock = "24"`. Malay: "Tersuai · setiap 2 minggu pada Sabtu dan Ahad · seterusnya 20/11/2026 pada 03:09", "Berulang setiap 2 minggu pada Sabtu dan Ahad.", and a toast headed "21/11/2026 pada 03:09" with "1 hari sebelum". A month-first Windows was not available to look at; the table test holds it. During the English run an Open press on the toast was logged that no command of the check made — most likely a click at the machine; Dismiss, pressed by the script on a second fire, registered as Dismiss. README: the Clock in both, and `settings-general` and `settings-reminders` retaken in both languages. This item carries the exit criterion "the date format is correct in each language".

### FEAT-0048 · Fatigue reminders
- **State:** Completed · **Spec:** docs/specs/reminders.md §3 · **Phase:** 4
- **Branch:** feat/phase-4-scheduler
- **Depends on:** FEAT-0042
- [x] Eye break, posture, hydration and the work-hour limit, each with its default schedule, each switched on by the user — every 20, 30 and 60 minutes and after 8 hours (`ot_store::reminders::FATIGUE`), all off until switched on in Settings ▸ Reminders' Fatigue Reminders; each kind a managed reminder row with the new `every` or `work_hours` trigger, left out of Your Reminders
- [x] The work-hour limit counts elapsed wall time from the day's first fatigue reminder — from the start of the working day, where the first fatigue reminder's interval begins; midnight carries on, an hour or more away (off, asleep, not running) starts a new day; kept in `settings` across a restart (spec §3)
- [x] Test: each kind's default schedule; the work-hour count across midnight and a resume — `fatigue.rs` (each default, strictly-after, never at the start), the core (a limit from 20:00 at 04:00, once, never done; a resume three hours on starting the day again with the limit counted from it and the breaks of the sleep not missed; a half-hour sleep skipping its break and keeping the day; a restart within the hour keeping the day, two hours later not), the store round trip, `set_fatigue` on, change, off, and the section in the layout test
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (354 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — turn on each kind with a short interval and see it fire, in both languages
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, 2026-11-20 from 03:19 local time, debug worker. The UI's shortest work-hour limit is an hour, so posture (2 minutes), drink water (3) and the work-hour limit (4 minutes) were planted in the scratch database; Eye Break was switched on through the section at 1 minute, which created its row. English: the working day began at 03:19:33; eye breaks fired every minute from 03:20:33, posture at 03:21:33 and 03:23:33, the drink at 03:22:33 and the work-hour limit once at 03:23:33, each about 10 ms late, the toasts saying each type's own name and text. Malay: the same eight fires from 03:24, "Rehat Mata", "Postur", "Had Waktu Bekerja", and the section reading "minit sekali" and "jam bekerja". The section shows a planted 4-minute limit as "1 hour of work" — the UI's unit is whole hours. A real midnight and a real sleep were not waited for; the tests drive both. The README screenshot of Settings ▸ Reminders shows the list and the editor, above the new section, and was not retaken.

## v0.3.1 — Done 2026-11-18

Documentation only: the Malay README the rules have always required. Labelled
after v0.3.0, which Phase 3 holds on its own branch.

### FEAT-0037 · README.ms.md, the Malay README
- **State:** Completed · **Spec:** .claude/rules/docs-and-release.md · PROPOSAL.md §11
- **Branch:** docs/readme-ms
- **Source:** found while finishing FEAT-0030: the rules require `README.md` and `README.ms.md`, each linking to the other, and the second had never been written. The owner, 2026-11-18: "Do this task here"
- **Verified:** both files read side by side; every relative link and image resolves; CI on the branch
- [x] `README.ms.md`: the whole of `README.md` in Malaysian Malay (DBP spelling), commands, paths and code untouched, the same sections, tables and code blocks
- [x] Settings, shapes, sections and tray terms are the app's own Malay strings from `locales/ms-MY/omni_toaster.ftl` (Tetapan ▸ Penampilan, Pustaka Gambar, Segi Empat Bucu Bulat, Keluar…); the glass kinds use the names Phase 3 gives them (Tiada, Kabur, Akrilik, Seperti Mika)
- [x] Each README links to the other on its first line under the title
- [x] Test: every relative link and image path in both files exists; both have the same `##` sections and code blocks
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (217 passed) · deny check · --self-test — run locally on the branch, then CI
- [x] App: not applicable — this item ships no user-visible behaviour
- [x] Docs: README · README.ms · CHANGELOG
- **Notes:** From now on every change to `README.md` changes `README.ms.md` in the same commit. Malay text is reviewed by a named native speaker before Phase 9, like the locale files.

## v0.3.0 — Done 2026-11-30

Phase 3, Glass and Animations. Exit criteria (docs/07-roadmap.md): "Each
animation runs at 60 fps on the reference machine and falls back cleanly when
it cannot". The spike (FEAT-0028) set how — ADR-016 — and the owner chose, on
2026-11-17, to keep Phase 2's corners, shadow and opacity as they are and to
make all three glass kinds from the accent policy's Acrylic.

### FEAT-0028 · Spike: transparency, glass and frame rate on the reference machine
- **State:** Completed · **Spec:** docs/08-decisions.md ADR-016 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Verified:** screen captures over a window of red and blue stripes, and frame counts from the log; the spike code was reverted and none of it is committed
- [x] Per-pixel alpha: black with the frame as it is; **see-through with the frame extended into the client area**, at alpha 0 and alpha 128 — ADR-015's "no transparent window on this driver" corrected
- [x] Glass: Windows 11 Mica, Acrylic and Tabbed backdrops draw a flat colour on an inactive window, even one the script tried to activate; the accent policy's plain blur draws black; **the accent policy's Acrylic blurs**, on an inactive window, with or without the corner region
- [x] Windows' shadow (non-client rendering on) makes the Rectangle opaque black in every mode; with the shadow off it takes the glass like the others
- [x] Frame rate: three deferred viewports — only the newest is ever repainted (60 fps), the others stop after two frames, with or without vsync and whoever asks; **three immediate viewports all repaint together, 54–56 fps in a debug build** with every window moved each frame
- [x] ADR-016 recorded; spec §4.2 and §5 rewritten from it; the owner's two decisions recorded there
- [x] Docs: ADR-016 · spec · ledger
- **Notes:** The 60 fps criterion is measured in a release build once the animations exist, not here. Not checked: Windows 10, where the accent policy is the long-used path; there is no Windows 10 machine here.

### FEAT-0029 · Toast windows: painted from the root's frame, with per-pixel alpha
- **State:** Completed · **Spec:** docs/specs/toast.md §5 · ADR-016 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0028
- **Verified:** the gate, and the running app on a scratch data folder (screen captures over a striped window)
- [x] Toasts are immediate viewports painted inside the root's frame (`ot_toast::viewport::show_all`); `paint` is an `FnMut` that borrows rather than a cloned `Send + Sync + 'static` closure. Repainting continuously while something animates is FEAT-0031's, where there is something to animate
- [x] `ot_platform::toast_window` extends each toast's frame into its whole client area (margins −1) and the app clears to alpha 0, so the renderer's alpha reaches the desktop — except a Rectangle with Windows' shadow, which keeps today's path
- [x] Phase 2's look unchanged: the corner region, window-alpha opacity, the Rectangle-only shadow, the preview
- [x] Test: the viewport builder still carries every flag (`the_viewport_carries_every_flag_the_spec_names`, unchanged). The alpha reaching the desktop is DWM's doing and is checked on screen, not in a test: no unit test can see it
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (217) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — three sample toasts (`--test-toast`) over a striped window: corners, opacity at 70% and the Rectangle's shadow look exactly as in v0.10.0; the settings window and its Appearance preview unchanged. Frame counts on this code are FEAT-0031's check; the spike measured the same immediate path
- [x] Docs: spec §5 and the viewport paragraph · CHANGELOG · GOTCHAS (in FEAT-0028's commit). README and CHECKLIST: nothing a user sees changed

### FEAT-0030 · Glass: None, Blur, Acrylic, Mica-like
- **State:** Completed · **Spec:** docs/specs/toast.md §4.2 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0029
- [x] `Glass` in `Style` (`none` by default, kebab-case in `settings.toml`; an unknown value loads as `none` with a warning) and the tint each kind lays over the blur — 45 %, 60 %, 88 %
- [x] `ot_platform` applies the accent policy's Acrylic, loaded by name, with a faint grey tint of its own (a black one draws black); Windows older than 10 1809 or a refusal logs once and the toast is drawn solid
- [x] Glass turns Windows' shadow off, and the Shadow control says why, in both languages
- [x] Settings ▸ Appearance: a Glass dropdown (Title Case, both languages), and the preview's note that it shows the tint and not the blur
- [x] Rectangle only (owner, 2026-11-18): Windows blurs the whole window rectangle past a rounded toast's region, so the Glass control is greyed out for the other shapes with the reason, and they draw solid
- [x] Test: the tint per kind; a gradient tints with its first colour; glass on the Rectangle only; glass turns the shadow off; settings round-trip; an unknown kind loads as None and keeps the rest; text colour under glass follows the first colour
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (224 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — each kind over the striped window and over the desktop, in Dark and Light toast colours; a Rectangle with glass shows no shadow; Malay labels fit
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, checked 2026-11-18 over a window of red and blue stripes (another process): Rectangle Blur, Acrylic and Mica-like each blur, graded, in a dark and a light toast colour; Rounded Rectangle and Pill stay solid with clean corners; the Rectangle with glass has no shadow; at 70 % opacity the blur fades too and the sharp stripes show faintly (spec §4.2); no glass warnings in the log. Over the ordinary desktop (a dark app window): Acrylic shows the blurred window, a light Blur toast keeps dark readable text. Appearance pane in Malay (Dark) and English (Light): the Glass row lines up, the dropdown is greyed with its hint on a rounded rectangle, both hints and the shadow's glass hint wrap inside the pane; the Blur preview's text reads in both themes. **Not checked:** the solid fallback after a refusal, which this Windows never gave; Windows 10; DPI above 100 %. Over OmniToaster's own settings window the blur samples black (GOTCHAS). Docs: spec, ADR-016 amendment, README and README.ms (the latter once FEAT-0037 created it, 2026-11-18), CHANGELOG and GOTCHAS done; the Docs box stayed open until the CHECKLIST moved at the end of the phase. Screenshots retaken and added when the phase closed, 2026-11-19 (`docs/screenshots/README.md`), and the CHECKLIST's Phase 3 rows written. `toast-glass.png` is a Rectangle with Acrylic over stripes.
- **Owner decisions (2026-11-18):** glass for the Rectangle only; Blur at 45 % instead of "almost none".

### FEAT-0031 · The animation model and the toast timeline
- **State:** Completed · **Spec:** docs/specs/toast.md §5 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0029
- [x] `Animation` in `ToastSpec` and `Prefs`: in kind, out kind, duration (150–1000 ms, default 350, clamped in the model), easing (linear, ease-out, spring); defaults appear and ease-out; unknown words load as defaults with a warning; shrink to tray is out only
- [x] `LiveToast` enters, holds and leaves, every method taking the time: the countdown starts when the in-animation ends; dismissal and expiry play the out-animation before the window closes; a queued toast has not entered; a leaving toast frees its place at once
- [x] Toasts below a leaving one move up with the same easing (`Toasts::slots`, `placement::place_at`)
- [x] The easing curves, with an alpha that never overshoots past solid
- [x] Every effect plays as a fade of the window's alpha until FEAT-0032 to FEAT-0034 build it; an opacity-only change sets only the alpha, not the region
- [x] Found on the way and fixed: a toast window flashed at full strength before its fade, because it showed before it was shaped — it now stays hidden until shaped, and enters then
- [x] Found on the way and fixed: three toasts animated at 11–16 fps in a debug build because each window's present waited for vsync in turn; `vsync: false`, paced at 1/60 s while anything moves (ADR-016 amendment)
- [x] Test: every stage boundary of the timeline; the countdown excludes the in-animation and hover; a toast dismissed mid-entry leaves from where it is; a toast waits for its window and starts anyway after a second; the stack slots while one leaves; the easing curves at 0, ½ and 1 and the spring's overshoot; the clamp; settings round-trip
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (234 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — fire a test toast and watch it enter, hold for its whole duration and leave; dismiss one while it enters (done with FEAT-0038's Dismiss, 2026-11-18: dismissed 557 ms and 542 ms into a 1-second entry, each left in the same time, from where it had got to)
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, checked 2026-11-18: three toasts over the stripes, 1000 ms linear, captured from 36 ms to 5.8 s — nothing on screen until each window was shaped, then a fade in over a second, three seconds held, a fade out with the stack collapsing toward the edge, then gone; no flash. Frame counts from the log (`--log-level debug`), three toasts, reference machine: **release** 137–444 fps for every in and out, settings window open or minimised; **debug** 62 fps open, 46–48 minimised. CPU: 6% of one core with three toasts held, 1% with none. **Not checked yet:** dismissing a toast while it enters — nothing in the app can dismiss one until FEAT-0038 builds the Dismiss button (the owner's choice, 2026-11-18); the model's own test covers it. The App box waits for that. Hovering does nothing on screen yet: BUG-0009. No README text change, since the README already lists the animations. Screenshots retaken and added when the phase closed, 2026-11-19 (`docs/screenshots/README.md`), and the CHECKLIST's Phase 3 rows written.

### FEAT-0032 · Slide from right, slide from bottom, drawer, pop out, appear
- **State:** Completed · **Spec:** docs/specs/toast.md §5 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0031
- [x] One pure function decides every frame of every effect (`ot_toast::effects::look`): the window's rect, where the toast sits in it, its content's transform, the part that shows, its alpha; the window's region is cut to the toast as transformed and that part (`toast_window::Outline`)
- [x] Slide from right and from bottom: the window travels in from beyond the work area's edge, clipped to it — never over the taskbar
- [x] Drawer: the toast slides out of the edge it sits against, only the part that is out showing
- [x] Pop out: scales from the centre, from 30%, fading in, with a spring's overshoot inside an 8% transparent margin
- [x] Appear: an alpha ramp; the effects of FEAT-0033 and FEAT-0034 play as it until they are built
- [x] Each one's mirror as its out-animation (progress run backwards)
- [x] A click is brought back through the effect's transform before it meets the buttons
- [x] Found on the way and fixed: egui's layer transforms are one map for the whole context, and every panel shares a layer id, so a toast's transform is cleared as soon as its window is painted (GOTCHAS)
- [x] Test: every effect rests exactly where the toast belongs; at every preset, slides and drawers start hidden, a pop at 30% and the fades at alpha 0; a slide starts beyond the edge and is clipped to the work area at ½; a drawer's shift and visible half for every edge, against a table; a pop's scale at 0 and ½ and every frame of a spring inside the window; only a pop has a margin
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (248 passed) · deny check · --self-test
- [ ] App: `--data-dir ./tmp-data` — each in and out at every corner, at 100% and 150% scaling; frame counts in a release build
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, checked 2026-11-18 at the default Bottom Right with three toasts, 1-second linear runs (spring for one pop run) captured every 100 ms with the taskbar in frame: slide from right enters from beyond the screen's edge; slide from bottom rises from the taskbar's top edge and never draws over it; the drawer opens out of the right-hand edge and closes back into it; pop grows from small and faint at the centre and shrinks back; appear fades. Clicking where Dismiss rests, while a drawer was still opening, dismissed nothing (the pointer mapped to the body); at rest it dismissed. Release build, three toasts at 350 ms: slide 143–312 fps, drawer 174–361, pop 158–285. **Not checked:** the other eight corners and edges on screen (the preset test covers their geometry), and 150% on screen (GOTCHAS: `--ui-scale`). When three toasts slide in from the same edge together they pass over one another; a single toast does not. **2026-11-19, the other eight positions:** each preset run with drawer, three toasts, the toast windows' rectangles read every 40 ms (no screen capture): every one rests inside the work area with the 16-point margin — Top Left 16,16; Top 1740,16; Top Right 3464,16; Left 16,956; Centre 1740,956; Right 3464,956; Bottom Left 16,1896; Bottom 1740,1896; Bottom Right 3464,1896 on a 3840 × 2064 work area — the stack grows away from its edge and glides back into place when the first toast leaves. Which edge a drawer opens from at each preset is the preset test's (`a_drawer_opens_from_the_edge_the_toast_sits_against`); it was seen on screen at Bottom Right only. **The App box stays open for one check this session cannot make: 150% on screen**, which needs Windows' display scaling changed (the owner's). A faint white box at the very start of every fade, visible over a light background, predates these effects: BUG-0010. **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: the animations on screen at real 150% display scaling.

### FEAT-0033 · Dissolve, glow and alpha to solid
- **State:** Completed · **Spec:** docs/specs/toast.md §5 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0031
- [x] Dissolve: a noise mask that eats or grows the toast, generated once per toast size and cached (`effects::noise_for`); the window's region is cut to the cells that show, joined into runs per row and built in one `ExtCreateRegion` call
- [x] Glow: a halo in the accent colour in an 18-point transparent margin, swelling and settling (`render::halo`); the region grows by the halo's reach while there is one
- [x] Alpha to solid: the background, border and accent bar fade in behind text that is already there (`render::frame_with`)
- [x] Each one's mirror as its out-animation
- [x] Windows' shadow waits while a halo or a part-solid background needs the window see-through (`Look::shadow_ok`)
- [x] Test: the noise is made once per grid (the same `Arc`), the cells grow in order, cover the toast at the end and about half at half way, and never overlap; the halo stays inside the window at every frame of a spring, alone and beside a pop, and has settled on arrival; alpha to solid keeps its text and ends at the toast's own opacity; every preset starts each effect hidden or bare
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (251 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — each in and out over the striped window, in Dark and Light toast colours; frame counts in a release build
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, checked 2026-11-18 with three toasts, 1-second linear runs captured every 100 ms: dissolve builds up grain by grain and comes apart in reverse; glow's blue halo shows around each toast over the Light and the Dark settings window and has gone when it arrives; alpha to solid shows crisp text over a part-solid background, the Rectangle included. Release build, three toasts at 350 ms: dissolve 123–299 fps (56.6 at worst before the cells were joined into runs), glow 146–289, alpha to solid 126–552. **2026-11-19, a Light toast colour** (`background` set to near-white in `[toast.style]`), dissolve, glow and alpha to solid captured every ~35 ms over the Light settings window: the text turns dark on the light background, the glow's halo shows in the accent colour and has settled on arrival, dissolve's grains build the light toast, alpha to solid keeps its text crisp while the background comes in; no white box. The light runs were over the Light settings window rather than the stripes. The eight other positions: see FEAT-0032's notes. Screenshots retaken and added when the phase closed, 2026-11-19 (`docs/screenshots/README.md`), and the CHECKLIST's Phase 3 rows written.

### FEAT-0034 · Genie from bottom, and shrink to tray
- **State:** Completed · **Spec:** docs/specs/toast.md §5 · §12 question 2 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0031
- [x] Genie: a warp from the bottom edge in 24 bands, each the toast clipped to its slice and drawn through its own transform on a layer of its own (`effects::genie_bands`, `genie_layer`), in a window that covers its path for the toast's whole life; the region is cut to where the bands land
- [x] Shrink to tray: Genie's out-animation, towards the tray icon (`Tray::icon_rect`, physical pixels, divided by the primary monitor's scale), or the work area's bottom-right corner when Windows will not say
- [x] Answer §12's question 2 from the frame time measured on the reference machine: affordable, no capability check (spec §12)
- [x] Found on the way and fixed: `set_shape` knew a mask by its number of rects, which suits a dissolve but not a Genie — 24 bands in new places every frame — so the window stayed cut to the warp's first frame; it is now known by a hash of its rects
- [x] Test: the bands at t = 0 (all hidden below the work area), ½ (the top band in place, the bottom one narrow) and 1 (no warp, the toast where it belongs); every frame's bands touch with no gap and what shows is inside the window; shrink to tray heads for the icon, or the corner without one, and the window covers that path; at every preset both start hidden; two masks of the same size in different places are told apart
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (254 passed) · deny check · --self-test
- [ ] App: `--data-dir ./tmp-data` — Genie in and out at each corner, with the tray icon visible and hidden in the overflow; frame counts in a release build
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, checked 2026-11-19 with three toasts at Bottom Right, 1-second linear runs captured every 100 ms: Genie pours each toast out of the bottom edge, top first, and sinks it back on the way out; shrink to tray pours them down and right into the corner and they vanish at the taskbar. Release build, three toasts at 350 ms: Genie in 189–277 fps, shrink to tray out 97–316, twice. Once in three shrink-to-tray runs the toasts showed at full strength for a frame before their fade; the next two runs did not, and plain Appear did not — recorded, not reproduced. **Not checked:** whether Windows gave the tray icon's position or the corner was used, and the icon visible versus in the overflow — that is the owner's taskbar setting, not changed here; the other eight positions on screen (placement at every preset: FEAT-0032's notes). **The App box stays open for the owner's check** of shrink to tray with the icon in the tray and in the overflow. Screenshots retaken and added when the phase closed, 2026-11-19 (`docs/screenshots/README.md`), and the CHECKLIST's Phase 3 rows written. `anim-genie.gif` is Genie from bottom, release build. **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: shrink to tray with the tray icon visible and in the overflow.

### FEAT-0035 · Reduced motion and the 30 fps fallback
- **State:** Completed · **Spec:** docs/specs/toast.md §5 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0032, FEAT-0033, FEAT-0034
- [x] Reduced motion follows Windows' "Show animations in Windows" (`SPI_GETCLIENTAREAANIMATION`, `ot_platform::motion`, re-read every five seconds and logged when it changes) and the `reduce_motion` setting (its switch is FEAT-0036's), and turns every animation into a fade (`LiveToast::animation`, `Animation::as_fade`)
- [x] Frame-time budget: an effect whose frames fall below 30 fps — the median of its last six intervals — finishes as a fade, and the next toast starts as one; logged with the toast and the measured frame time
- [x] A way to force both for checking: `--reduce-motion` and `--slow-frames` (every frame counted as 50 ms), debug builds only, passed through a `DevOptions` with the other development switches
- [x] Test: the fallback triggers on a steady series of 50 ms frames and not on one 200 ms frame among 16 ms ones; the next toast starts as a fade and the one after does not; the floor forces it; reduced motion — Windows' or the setting — maps every kind to a fade, and neither leaves the toast's own effect; Windows answers the query
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (259 passed) · deny check · --self-test
- [ ] App: `--data-dir ./tmp-data` — Windows' setting off and on, watching a toast; the fallback forced, watching a toast and reading the log
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, checked 2026-11-19 with slide from right: `--reduce-motion` — the toasts fade in place; `--slow-frames` — they start to slide in, then finish as a fade where they rest, and the log names each with "fell below 30 fps … frame_ms=57". The debug build also triggered the real fallback on its own in one run, at 28.8 fps. **Not checked:** turning Windows' own "Show animations" off and on — that is a system setting this session does not change; `--reduce-motion` stands in for it, and the platform test shows Windows answers the query. The App box stays open for the owner's check of that switch. Screenshots retaken and added when the phase closed, 2026-11-19 (`docs/screenshots/README.md`), and the CHECKLIST's Phase 3 rows written. A debug build under a capture loop fell back on its own again on 2026-11-19 (28.2 fps, logged), which is why the GIFs were recorded from a release build (GOTCHAS, Testing). A full-strength flash on a toast's first visible frame, seen in one of these runs, is BUG-0012. **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: Windows' own "Show animations" switched off and on.

### FEAT-0036 · Settings ▸ Animation
- **State:** Completed · **Spec:** docs/04-ui-design.md · docs/specs/toast.md §5 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0031
- [x] The pane the UI design names (`ot_ui::animation::controls`, `Section::Animation`): Animation In, Animation Out, Duration (a slider, 150–1000 ms in steps of 10), Easing, and Reduce Motion, with a line under it saying whether Windows' own "Show animations" is on, or that every animation fades; Windows' setting re-read every five seconds for the pane as well as for the toasts
- [x] A Play button that fires a test toast with the chosen animation
- [x] Every label a Fluent key in both languages, with a translator comment each — 9 pane keys, 10 effects, 3 easings — laid out for the longest Malay string; the pane saves when the pointer is released, as Appearance does
- [x] Test: the layout test lays the Animation controls out with Appearance's, in English, Malay and the pseudo-locale, at the default and the narrow width, at 100%, 150% and 200% — nothing runs past the pane; settings round-trip with every animation field; every key is in both catalogues
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (259 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — choose each animation and press Play, in both languages and all three themes; the narrow window
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, checked 2026-11-19: the pane in English and Dark, in Malay and Light with Reduce Motion ticked and Jin dari Bawah chosen, and in Malay and Dark at the 560-pixel minimum, where each label stacks above its field and the Windows hint wraps; every row on one middle line; the ▶ glyph seen drawn. Play with Slide from Right fired a test toast that was caught mid-slide. **2026-11-19, Play for every in-animation:** each of the nine chosen and Play pressed, the toast captured 350 ms later and the log's "a test toast was fired" read — slide from right (English, Dark), slide from bottom (Malay, Light), drawer (English, System), pop out (Malay, Dark), appear (English, Light), dissolve (Malay, System) with its grains still showing, glow (English, Dark) with its halo, alpha to solid (Malay, Light), Genie from bottom (English, System); shrink to tray is out only. The pane itself in the System theme follows Windows, which is Dark here; Windows' own theme switch, which System follows, was checked in Phase 1 (CR-0002) and not toggled here. **Not checked:** 150% on screen (FEAT-0032). Screenshots retaken and added when the phase closed, 2026-11-19 (`docs/screenshots/README.md`), and the CHECKLIST's Phase 3 rows written. `settings-animation.png` and `-ms.png`. README and README.ms describe the pane and show it.

### BUG-0009 · Hovering a toast does not pause its countdown
- **State:** Completed · **Spec:** docs/specs/toast.md §6 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0031
- **Source:** found while building FEAT-0031, 2026-11-18. §6 says hovering pauses the countdown; `LiveToast::set_hovered` does, and its test passes, but nothing in the app ever calls it, so on screen a toast under the pointer runs out as if it were not there. The owner chose to fix it in this phase as its own item
- **Verified:** the reproducing test, the gate, and the pointer held over a toast in the running app
- [x] Test first: the pointer over one toast pauses that toast only, and its remaining time runs once the pointer leaves (`the_pointer_over_one_toast_pauses_that_toast_only`; it failed first — `Toasts` had no way to tell a toast by id)
- [x] Each toast's own viewport reports whether the pointer is over it (`hover_pos` in that viewport's input), and the app passes it to `Toasts::set_hovered` every frame
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (235 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — three 3-second toasts, the pointer on the bottom one from about a second into its hold: the other two left on time; the hovered one was still alone on screen at 5.6 s, still there 1.5 s after the pointer moved away, and left 2.3 s after it moved — the two seconds it had left plus the leave (log and captures)
- [x] Docs: spec (§6 already says it; no design change) · CHANGELOG · GOTCHAS

### BUG-0010 · A toast's first frames show a white box over a light background
- **State:** Completed — **closed by the owner, 2026-11-18, as not reproduced**; the boxes below stay open because no fix was made or needed · **Spec:** docs/specs/toast.md §5 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0031
- **Source:** found while checking FEAT-0032, 2026-11-18. Over a window of red and blue stripes, for roughly the first 150 ms of a fade in a debug build, each toast shows as a faint white box with no content before its real frames arrive. Over a dark desktop it cannot be seen
- **What was tried and reverted** (none of it is in the code): starting the fade 150 ms after the window is shown removed the white but showed the toasts at full strength for a frame; keeping the window visible but far off-screen until shaped turned the shadowed Rectangle white for the whole fade. The cause to pin down first is what Windows shows between `ShowWindow` and the window's first present — likely egui not painting a hidden immediate viewport, so the first visible frame has nothing in it
- **Investigated 2026-11-18 — not reproduced.** The white box came only from capture runs whose striped background window was not reliably on top. With the stripes forced topmost (`SetWindowPos(HWND_TOPMOST)`; WinForms' `TopMost` alone left it under Chrome), the brightness of a patch of the bottom toast's plain background was measured in every frame of a 1-second fade, twice each, on the committed build and on a build that shows each window only after a frame has been painted into it (the way eframe shows its own first window, egui PR 3631). Both read the same: the stripes' 139, then only darker, to the toast's 39 — never brighter, so no white box. Over OmniToaster's own window, light and dark, the same. The trial change made no difference, so it was not kept.
- **Seen instead, in both builds:** for 150–200 ms after a toast's window shows, its picture does not change — the patch holds at one early value — and then jumps to where the fade has got to. The window's first frames are slow to reach the screen in a debug build while its timeline runs on, so the start of a fade skips. Not measured in a release build, where `--test-toast` does not exist.
- [ ] Test first, if it can be made one: a frame-by-frame capture over a light window, taken by script, that fails while the white box is there
- [ ] The fix
- [ ] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [ ] App: `--data-dir ./tmp-data` — every effect over a light window and a dark one, captured every 50 ms from the moment the toast appears; and the Rectangle with its shadow
- [ ] Docs: spec · CHANGELOG · GOTCHAS

### BUG-0011 · The first 150–200 ms of a toast's fade do not reach the screen
- **State:** Completed · **Spec:** docs/specs/toast.md §5 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0031
- **Source:** found while investigating BUG-0010, 2026-11-18, filed by the owner's decision the same day. Measured frame by frame over a striped window in a debug build: after a toast's window shows, its picture holds at one early value for 150–200 ms, then jumps to where the fade has got to
- **Verified:** the reproducing capture, before and after, in a release and a debug build; the gate; slides and pops on screen
- [x] Measured in a release build (one toast from Settings ▸ Appearance ▸ Show a Test Toast, over a topmost striped window, a patch's brightness sampled from before the click): the first frame that reached the screen was already a third of the way through a 1-second fade (126 → 98 in one step), and the fade showed for about 680 ms of its 1000 — three runs alike. Not a debug-only effect
- [x] The cause: Windows' own show animation. A frame takes a few milliseconds, so it was not slow painting; Windows plays a transition on a window it has just made visible, and for its length what is on screen is the transition, not the window's frames, while the toast's timeline runs on
- [x] Test first: the release capture above is the reproducing check — it failed as described; a unit test would need a real Win32 window and a compositor, so this one is a script (`docs/GOTCHAS.md`, Testing)
- [x] The fix: `DWMWA_TRANSITIONS_FORCEDISABLED` on every toast window, set with its other compositor settings in `toast_window::set_shape`, while it is still hidden
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (248 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — after the fix, release: the fade starts at the background (129 → 125 → 123 …) and shows for 950 ms of its 1000, three runs alike; debug: a steady decline from the first frame, no hold, twice; slide from right and pop out captured every 100 ms look right, the pop now visibly small and faint at its start
- [x] Docs: spec §5 · CHANGELOG · GOTCHAS

### BUG-0012 · Now and then a toast's first visible frame is at full strength
- **State:** Completed · **Spec:** docs/specs/toast.md §5 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0031
- **Source:** seen twice while checking FEAT-0034 and FEAT-0035, 2026-11-18/19, in debug builds captured every 100 ms: once in three shrink-to-tray runs, and once with `--reduce-motion` (the Pill at full strength at 340 ms, faint at 424, then fading in properly). Not in every run, and not every toast of a run
- **Verified:** the reproducing count before and after, the gate, fades and Dismiss in the running app
- [x] Reproduce it often enough to measure: the flash itself is intermittent, but its cause is not — `set_shape` now checks, on every call, that a toast meant to be see-through still has `WS_EX_LAYERED`, puts it back if not, and logs it. Before the fix that log line came **once per toast, in every run** (3 of 3 toasts, 3 of 3 runs)
- [x] Find where the frame comes from: **winit**. Showing a window (`set_visible(true)`, which egui calls when a viewport's builder turns visible) runs `ShowWindow` and then writes the window's whole extended style from winit's own flags (`SetWindowLongW(GWL_EXSTYLE, …)` in `WindowFlags::apply_diff`), which drops `WS_EX_LAYERED` and so the toast's alpha — and `WS_EX_TOOLWINDOW` too, which is why `make_unobtrusive` has had to run every frame. The toast showed at full strength until the next `set_shape` put the alpha back; whether a screen capture caught that gap was chance
- [x] Test first: the lost-alpha count above is the reproducing check — a unit test would need a real window shown through winit
- [x] The fix: egui never shows a toast window — its builder always says hidden, so winit never rewrites it — and the app shows it itself once it is shaped and at its starting alpha (`toast_window::reveal`: the tool-window style first, then `ShowWindow(SW_SHOWNOACTIVATE)`). The every-call check stays, as a guard
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (259 passed) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — after the fix, three runs: no lost alpha logged, every toast fading in from its first frame, captured every 100 ms; Dismiss on a toast mid-entry and on one holding still works, so a window shown outside egui still takes its clicks
- [x] Docs: spec §5 · CHANGELOG · GOTCHAS

### FEAT-0038 · The action row, with Dismiss working
- **State:** Completed · **Spec:** docs/specs/toast.md §4.3 · §9 · **Phase:** 3
- **Branch:** feat/phase-3-glass-animations
- **Depends on:** FEAT-0031
- **Source:** the owner, 2026-11-18, choosing how a toast is dismissed so the timeline's out-animation can be used and checked: "Build the Dismiss button now". Then, the same day, the row's design: the buttons the actions setting asks for, Snooze and Open greyed until Phase 4; a bottom row that an auto-height toast grows to fit; "Tutup" in Malay
- [x] The spec's action row designed first (§4.3): right-aligned along the bottom, Dismiss always last; 1 → Dismiss, 2 → Snooze · Dismiss, 3 → Open · Snooze · Dismiss; Snooze and Open greyed until Phase 4; an auto-height toast grows by 32 points, a fixed one keeps its height
- [x] The renderer draws the row from the `ToastSpec` alone (`ot_toast::actions`, labels in `Content::action_labels`), so the preview shows it as well — drawn, not pressed
- [x] Dismiss plays the out-animation (`Toasts::dismiss`); hover fills a working button more strongly without moving it; a greyed one takes none
- [x] Labels from `toast-action-*` in both languages, each with a translator comment; the Malay Dismiss is now "Tutup", as `docs/10-i18n.md` and `PROPOSAL.md` say (GOTCHAS, Localization)
- [x] One height for a toast, `Style::toast_height`, used by the window, the stack, the preview and the placement map
- [x] Test: the row fits every shape at the narrowest and default widths in English, Malay and the pseudo-locale, at 100%, 150% and 200%, with Dismiss rightmost; the layout never leaves its row however long the labels; the body gives up exactly the row; only Dismiss works yet. The click itself is checked in the app: it is read from the toast window's own input against the rects the renderer returns
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (241 passed) · deny check · --self-test
- [ ] App: `--data-dir ./tmp-data` — Dismiss on a holding toast and on one still entering (FEAT-0031's open check), in both languages and at 150% scaling
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** App, checked 2026-11-18 with three sample toasts (1 s fade, 8 s hold) and clicks at the computed button positions: in English and in Malay, Dismiss on the bottom toast while it entered (557 ms and 542 ms in) made it leave from there in the same time; the stack closed up; Dismiss on the toast then in the second place, while holding, made that one leave over the full second; Snooze ("Tunda") drawn greyed; hover lit Dismiss without moving it. **Not checked: 150% on screen.** `--ui-scale 1.5` places toasts off the screen (GOTCHAS, Testing), and real 150% means changing Windows' display scaling, which this session does not do; the layout test runs at 150% and 200% instead. The App box stays open for that. README and README.ms describe the row. Screenshots retaken and added when the phase closed, 2026-11-19 (`docs/screenshots/README.md`), and the CHECKLIST's Phase 3 rows written. Every toast screenshot now shows the row. **Closed by the owner, 2026-11-30, with the App box left open.** Not checked: Dismiss on screen at real 150% display scaling.

## v0.2.1 — Done 2026-11-16

A follow-up to Phase 2, which stays closed: the pictures and sounds the owner
supplied for the notification categories. The categories themselves are
created in Phases 4 to 6, which bind these.

### FEAT-0027 · Built-in pictures, and the sounds staged for later
- **State:** Completed · **Spec:** docs/specs/toast.md §8.2 · **Phase:** 2
- **Branch:** feat/builtin-pictures
- **Depends on:** FEAT-0025
- **Source:** the owner, 2026-11-15: "i've put some predefine image and audio to use for the toast category and sound in temp_asset folder. Please use it."
- **Verified:** the gate, and the running app in both languages
- [x] Pictures prepared: the 19 neutral originals (512 × 512 PNG, 7.2 MB) shrunk to 256 × 256 WebP at quality 85 — 326 KB, which is what a toast shows them at and a tenth of the size; the weather icons keep their transparency (a test holds it). `zuhur` renamed `zohor`, the DBP spelling every prayer name here uses; underscores became hyphens
- [x] **The four photos with real brand marks are not in the repository** (the owner's decision, 2026-11-15, after being shown them): `car_insurances` (an insurer), `credit_card` (banks and Visa), `subscription_bill` (a streaming service and others), `games` (a game's interface). They stay in `temp_asset/` for a rights check and drop in later with no code change
- [x] Embedded in the exe as `@builtin/<name>` (`ot_store::builtin`), resolved only against the table, never the disk; a key this build lacks finds nothing
- [x] Both pickers list the user's pictures, then the built-in ones under Prayer Times, Weather and Reminders; Settings ▸ Picture Library lists them read-only. Names and groups are Fluent keys in both languages, prayers carrying both of their names
- [x] A toast's image gets its own 192-pixel texture, because the 64-pixel one shared with the header icon stretched a photo nearly threefold at 250%; the icon stays at 64. Seen: the same picture is visibly sharper at 100%
- [x] Found on the way and fixed: the Picture Library always scrolls now, and egui's floating scrollbar lay over every Remove button; the bar now takes its own room (`scroll.floating = false`)
- [x] Sounds: `alarm`, `azan` and `azan-subuh` committed under `assets/sound/` (the owner's decision), their categories recorded, **not embedded** until the audio engine exists
- [x] **`notification.mp3` committed on the owner's decision, 2026-11-16**, after being told its ID3 tags say it is HTC's *Button* sound from Sense 6 (© HTC, 2014). It is the stand-in default chime; Phase 9's terms check replaces it if it cannot be cleared
- [x] `assets/README.md`: every file, its category, the conversion command, and the provenance with what is not known. **None of the licences is established** (the pictures were made by the owner; the audio's source is unrecorded); Phase 9's terms check has to settle it
- [x] Test: every key is unique, prefixed and findable; what is not a built-in key finds nothing, including `@builtin/../Cargo.toml`; every picture is a WebP, decodes, is at most 256 px, and the total stays under 600 KB; the weather icons keep a transparent corner; every picture is in exactly one group; every label and group key is in both catalogues
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: Image picker open with the groups and thumbnails; Mosque · Subuh (Fajr) chosen, shown in the preview and on a real toast, both with the picture; the Picture Library's built-in section in English, and in Malay at the 560 px minimum width, where the hint wraps; the weather icons on the dark pane. **Not checked:** the toast image at 200% and 250% scaling — the checking script clicks at 100% layout coordinates, so only the texture size is argued, from 180 physical pixels against a 192-pixel texture
- [x] Docs: spec §8.2 · assets/README.md · CHANGELOG · README · GOTCHAS
- **Notes:** The categories the pictures are for do not exist yet, so nothing uses them by default: a prayer toast still shows the app icon until Phase 5 binds `masjid-*`. What the owner can do today is pick one for the test toast, and see how every picture looks. The first of Phases 4 to 6 adds the column that holds a built-in key, because `category.image_id` references `asset(sha256)`.
  **Syuruk, Jumaat, snow and five reminder types have no picture**; `assets/README.md` records which share another and which show the app icon.

## v0.2.0 — Done 2026-11-14

Phase 2, Toast Core. Every item below is `Completed`; how the exit criteria
were met is under Phase 2 in [CHECKLIST.md](CHECKLIST.md). The Phase 2 exit criteria from `docs/07-roadmap.md`:
every shape renders correctly at 100%, 150% and 200% DPI in both languages
with no overflow, and the preview matches the real toast.

Ordered by dependency: FEAT-0017 is the model everything else draws, so it
comes first; FEAT-0018 gives it a window to live in and FEAT-0019 paints it;
FEAT-0020 and FEAT-0021 fill it with content; FEAT-0022 decides where it goes;
FEAT-0023 shows it inside Settings, which is the half of the exit criteria
that cannot be met by the renderer alone; FEAT-0024 is the evidence.

**The rule that governs the whole phase**: the renderer draws a `ToastSpec`
and nothing else. The preview and a real toast therefore cannot diverge, and
anything that renders without going through a `ToastSpec` is a defect, not a
shortcut (`docs/specs/toast.md` §3).

### FEAT-0017 · `ToastSpec`, and its limits enforced in the model
- **State:** Completed · **Spec:** docs/specs/toast.md §3, §4 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Verified:** the gate — 11 tests over the model, including the hand-edited-file case
- [x] `ToastSpec` with its four parts — content, style, animation, behaviour — as `docs/specs/toast.md` §3 names them
- [x] Every limit in §4's table enforced **on construction and on load**, not only in the UI: width 280–600, height 80–300, radius 0–40, opacity 40–100%, border 0–4, duration 3–60 s, persistent capped at 10 minutes, 1–5 visible toasts, 1–3 actions
- [x] A settings file edited by hand to width 20 is clamped, with a logged warning naming the field and both values
- [x] Defaults that match the spec's table, so a spec with nothing set is a usable toast
- [x] Test: every field clamps at both ends; a round trip through TOML keeps what it was given; a hand-edited out-of-range value loads clamped rather than refused
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (131 tests) · deny check · --self-test
- [x] App: not applicable on its own — nothing renders yet. The App box belongs to FEAT-0019
- [x] Docs: spec · CHANGELOG
- **Notes:** Clamping belongs in the model because the model is what the renderer trusts. A UI that clamps and a file that does not is the same defect wearing a hat.
  **A NaN is replaced by the default rather than clamped.** `f32::clamp` panics on a NaN bound and quietly keeps a NaN value, so a NaN width would reach the renderer intact and draw a toast of no size at all. Every non-finite value takes the field's default and says so in the log.
  **The spec's first open question is answered here:** a pill is its own shape, not radius 40 under another name. Its radius is half its height, so it stays a pill as the toast grows; a fixed 40 stops being half the height the moment it does. `a_pill_stays_a_pill_at_any_height_and_a_rectangle_stays_square` is the test, and `docs/specs/toast.md` §12 now records the answer.

### FEAT-0018 · The toast viewport
- **State:** Completed · **Spec:** docs/specs/toast.md §1, §7 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Depends on:** FEAT-0017
- **Verified:** the gate, plus the real window's extended style read back from Win32 while a toast was on screen
- [x] A borderless, transparent, always-on-top viewport that **never steals focus** and appears in neither the taskbar nor Alt+Tab
- [x] Opening and closing one on demand, with more than one alive at once — a deferred viewport per toast, keyed on the toast's own id so it keeps one window rather than getting a new one each frame
- [x] It is not a Windows Action Center notification: the app paints its own
- [x] Test: the viewport builder carries the flags the spec names, so a later edit that drops one fails rather than being noticed by a user. Plus the queue, the hover pause and dismissal, which are the behaviours around it
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (139 tests) · deny check · --self-test
- [x] App: a toast appears over a full-screen window, takes no focus from what is being typed into, and is absent from Alt+Tab. **Two of the three are done:** the window's extended style was read back from Win32 with a toast on screen — `WS_EX_TOPMOST` set, `WS_EX_TOOLWINDOW` set, `WS_EX_APPWINDOW` clear, `WS_EX_NOACTIVATE` set, and the foreground window was not the toast. **Over a full-screen window** needs someone to put one there, so it stays open **The third, done by the owner (2026-11-13):** a toast over a full-screen application, typing into it uninterrupted — passed.
- [x] Docs: spec · CHANGELOG · GOTCHAS
- **Notes:** eframe's second viewport is the obvious route; whether an always-on-top no-focus window is reachable through `ViewportBuilder` alone or needs a Win32 call in `ot-platform` is the thing to establish first, and the answer belongs in the spec.
  **Answered: `ViewportBuilder` gets most of the way and not all of it.** Measured on the built window — borderless, transparent, topmost and unfocused all came out right, but `WS_EX_TOOLWINDOW` was **clear** and `WS_EX_APPWINDOW` was **set**, which is a toast in Alt+Tab and a taskbar button. `with_taskbar(false)` removes the taskbar *button* through the shell's taskbar list; Alt+Tab membership is decided by the extended style, so the style is what has to change. `ot_platform::toast_window::make_unobtrusive` sets it on the real window, found by title within this process. The spec's §1 now says so rather than leaving the next person to find it with Alt+Tab.
  **The title is the app's own name and never changes with the language**, which is what makes that lookup safe: a toast window is found by a string that a language switch cannot move.
  **Hovering pauses the countdown** (§6), which means a paused toast is one whose clock is not running rather than one running slowly — `elapsed()` adds nothing while the pointer is over it.
  **The surplus queues rather than being dropped**, and a queued toast starts its countdown when it *appears*, not when it was pushed. Otherwise a toast that waited behind four others would arrive already expired and flash past unread.

### FEAT-0019 · Shape, radius, colour, opacity, border and shadow
- **State:** Completed · **Spec:** docs/specs/toast.md §4 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Depends on:** FEAT-0018
- **Verified:** the gate, plus every shape photographed at three UI scales in Malay
- [x] Rectangle, rounded rectangle and pill, each drawn from the `ToastSpec` alone
- [x] Corner radius 0–40, solid and gradient backgrounds, opacity 40–100%, border 0–4 px, shadow off / soft / strong
- [x] Nothing hard-codes a colour: the palette comes from the theme and the spec's accent overrides exactly what the template says it does
- [x] Test: `egui_kittest` snapshots per shape, in both languages, with the longest Malay strings — **FEAT-0024's job**, done there as layout tests (the owner's choice over pixel snapshots): every shape's content rect and text at 1×, 1.5× and 2×. which is the item that brings `egui_kittest` in. What this item has instead is the arithmetic: opacity, the content rect per shape, and the shadow settings
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (145 tests) · deny check · --self-test
- [x] App: every shape at 100%, 150% and 200% DPI, in both languages, with no overflow. **Done for Malay, which is the language that decides a layout** — all three shapes at all three scales, nothing overflowing, the longest label fitting, the accent scaling with the rest. English was then seen at 1.5× and 2× too (2026-11-10): all three shapes, nothing clipped, the body wrapping at word boundaries. One gap: the scales come from `--ui-scale`, which scales the window *and* its content exactly as display scaling does but is not literally the Windows setting. Changing that setting is the owner's, and it is what closes this box **Closed by the owner (2026-11-13):** every shape at 100%, 150% and 200% through the real Windows display-scaling setting, both languages, including a change of scaling with a toast on screen — passed. That run is also what found the black corners (BUG-0007).
- [x] Docs: spec · CHANGELOG · GOTCHAS. **README screenshot waits** for FEAT-0020's header and body: a screenshot of a toast showing only its title would be out of date within the phase
- **Notes:** Settles the spec's first open question — whether pill earns its place beside rounded rectangle, or is radius 40 under another name. FEAT-0017 answered it in the model; this item is where it shows: a pill stays a pill at 120 px and at 240 px, which a fixed radius does not.
  **A pill insets its content further than a rectangle**, because its ends are round and text inset by the same padding would have its first glyph clipped by the curve.
  **The accent is a bar down the leading edge** rather than a repaint of the whole toast: it is the one place a category's colour shows without taking the rest of the palette with it.
  **A gradient is a mesh over a rounded fill.** egui has no rounded gradient fill, so the shape is filled with the end colour first and the mesh paints the body inset by the corner radius — anything the mesh does not reach keeps the fill, which is what makes the corners survive.
  **`Color32` stores premultiplied alpha**, so reading a channel back after `from_rgba_unmultiplied` gives the premultiplied value and not the one that went in — 0x3b at 40% reads as 24. The test compares against the colour egui itself would build rather than against the channels; the first version of it failed for this reason and the behaviour was right all along.

### FEAT-0020 · Header, text and the ellipsis rules
- **State:** Completed · **Spec:** docs/specs/toast.md §4 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Depends on:** FEAT-0019
- **Verified:** the gate, plus both languages photographed with a body long enough to wrap
- [x] Header: icon, title, app name, timestamp, each toggleable, the timestamp through `ot_i18n`'s one formatter — **formatted by the caller**, because a spec holds text and never keys, and `ot-i18n` owns the only thing that may turn a time into text. Visible in the captures: English reads `9:37 pm`, Malay `21:37`
- [x] Body text with bold and italic. **As a whole, not per segment:** a markup language inside a notification body is a thing to add when something asks for it
- [x] Boxes size to content in both languages; a long word wraps or truncates with an ellipsis, and **nothing overflows the toast**
- [x] An ellipsis is for user text that can be any length, never for the app's own labels while there is room — the app name and the time are laid out first and get their room; the title takes what is left and is the thing that truncates
- [x] Test: the longest Malay strings in every slot; a single unbroken 200-character word; the pseudo-locale (about 40% longer) catching what Malay does not
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (151 tests) · deny check · --self-test
- [x] App: a long Malay title, a long body and a long app name together, at each DPI. **Both languages are done at 100%** with a body long enough to wrap twice; the three-scale sweep was run for FEAT-0019's frame and is worth repeating once the content is final rather than twice. **English at 1.5× and 2× done** (2026-11-10) with a body long enough to wrap; **A long title, a long app name and a long body together, in both languages at 1×, 1.5× and 2×, done** (2026-11-12): the first debug sample toast now carries all three, and at every scale the title gives way with an ellipsis, the app name and the time stay whole, and the body takes its three lines with nothing overflowing. The scales are `--ui-scale`'s; the real Windows setting is the owner's and is all that keeps this box open **Closed by the owner (2026-11-13):** the long-content sample at 100%, 150% and 200% through the real Windows setting, both languages — passed.
- [x] Docs: spec · CHANGELOG · GOTCHAS
- **Notes:** Malay runs up to 30% wider than English, so the Malay layout is the one that decides the design, not the English one.
  **`break_anywhere` is not the answer to a long word.** It sounds like it — a 200-character word has nowhere to wrap — but it applies to *everything*, so ordinary prose came out broken mid-word: "with your curren / t settings". egui already breaks a word that cannot fit a line of its own, so the flag is off and both cases are covered.
  **The first version of these tests proved nothing.** `FontDefinitions::default()` is empty in this build, because `default_fonts` is off (ADR-014) — so every glyph measured zero wide, nothing ever wrapped, and the assertions passed on text that had not been laid out. The test context now installs the machine's own UI font, and `the_test_context_has_a_font_that_measures_something` is there so the same mistake cannot come back quietly.

### FEAT-0021 · Images on a toast
- **State:** Completed · **Spec:** docs/specs/toast.md §4, docs/06-security-and-privacy.md · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Depends on:** FEAT-0020
- **Verified:** the gate — nine tests over the import path, one per rule it enforces
- [x] The import path in the order security.md fixes it: size limit **before reading**, format by **magic bytes** not extension, canonicalized source and destination, copy in under a content-hashed name, bounded decode at 4096 × 4096
- [x] A thumbnail cached under the data folder and treated as derived data, never as the source of truth. **Ticked too early:** until 2026-11-14 the thumbnail was rebuilt from the picture every time and never written anywhere. Now cached under `cache/thumbs/<hash>-<size>.png`, read back if it decodes, rebuilt if it is missing or corrupt, and removed with its picture — three tests, and the running app left a thumbnail per library picture
- [x] Decoding and resizing happen off the UI thread; the result arrives through a bounded channel drained at frame start. The Windows Open dialog runs on a worker thread too, because `IFileOpenDialog::Show` runs its own modal loop on whatever thread calls it; the import follows on the same thread. Checked: the settings window kept drawing frames while the dialog was open
- [x] An oversize, corrupt or mislabelled file is rejected with a localized message naming the reason — it must not hang or exhaust memory
- [x] Test: a `.png` that is not a PNG is refused; a 6 MB file is refused before it is read; a traversal path cannot land outside `OmniToasterData/assets/`; a decode bomb is bounded
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (174 tests) · deny check · --self-test
- [x] App: import a real image, see it on a toast, and see a rejected one explain itself in both languages. **All three done.** The refusal was seen on 2026-11-10, once FEAT-0025's dialog helper could deliver a file: a text file named `fake.png`, uploaded through the Picture Library, put "fake.png is not a PNG, JPEG or WebP picture, whatever its name says." on the status line in red in English, and its Malay counterpart in Malay. Before that: a picture chosen through the dialog was imported, decoded and drawn — as the header icon and as the body image, separately — on the preview and on a real toast. The refusal message has not been seen on screen: the scripted dialog proved too unreliable to deliver a chosen file, and the rules are proven by test instead (a fake PNG, an oversize file, a decode bomb, a traversal, a RIFF that is not a WebP)
- [x] Docs: spec · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** The first feature in the project that takes a file from outside. Every step above is a requirement from `docs/06-security-and-privacy.md`, not a suggestion, and the decoder choice has to keep the static build and `cargo deny` clean.
  **The decoder is `image` with default features off and only `png`, `jpeg` and `webp` on** (the owner's call, 2026-11-09). Pure Rust, so `+crt-static` and the portable exe are unaffected; MIT/Apache-2.0, so `deny.toml` needed nothing; and the exe carries no decoder for a format the app refuses anyway, which makes the attack surface the three formats we validate rather than the twenty the crate can read. `sha2` comes with it for the content-hashed names the schema already expects.
  **The bomb is refused on its header, not its pixels.** A PNG claiming 50000 × 50000 is a few dozen bytes on disk and 10 GB decoded; `into_dimensions` reads the header alone, so the refusal costs nothing and nothing ever allocates for it. The decode check runs *before* the copy, so a bomb never reaches the data folder at all.
  **"RIFF" alone is not a WebP** — a RIFF wave file starts with the same four bytes, so the payload tag at offset 8 is what settles it. Sniffing the container alone would accept an audio file as a picture.
  **The keys are `error-import-*`, not `import-error-*`.** The project's own key-prefix test refused the first spelling: `import-` is not a documented prefix and an import failure is an error, so it belongs under the prefix that already exists. The test said so before a human had to.

### FEAT-0022 · Placement, DPI, monitors and stacking
- **State:** Completed · **Spec:** docs/specs/toast.md §7 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Depends on:** FEAT-0019
- **Verified:** the gate, plus three live toasts whose window rects were read back from Win32 and matched the arithmetic to the pixel
- [x] A chosen screen, worked out from **that monitor's work area** and never from the primary monitor's rect. **Ticked too early:** the arithmetic took a chosen monitor, but nothing let anyone choose one, so every toast went to the primary monitor. The owner's second-monitor check caught it on 2026-11-13; the box below is the missing half
- [x] **The nine presets** of `docs/specs/toast.md` §7.1 — four corners, four edges and the centre — with Bottom Right the default, a 16 px DPI-scaled margin against an edge, and no margin on an axis the preset centres on
- [x] **A custom point** (§7.2): set by dragging the preview onto a map of the chosen monitor *and* by typing X and Y in percent, the two driving one value. Both checked in the app (2026-11-10): typing 25 and 10 put a real toast's top-left at (480, 98), exactly 25% and 10% of the 1920×984 work area; dragging on the map stored the release point (60.9%, 66.5%) and a real toast's bottom-right landed at (1170, 654), the same point. Two defects found and fixed on the way: the Custom Point row appeared *above* the map mid-drag and pushed the map down under the pointer, and the two fields showed different decimal counts
- [x] A custom point is stored as a **fraction of the work area**, not as pixels, so it means the same place after a resolution change, a taskbar move, or a move to another monitor
- [x] The fraction addresses the toast's **anchor corner** — the corner nearest the point — so a toast placed near an edge grows inward rather than off the screen
- [x] A custom point is clamped so the whole toast stays inside the work area, clamped **at paint time** against the monitor in use rather than once at save time
- [x] **One custom point, not one per monitor** (the owner's call, 2026-11-09): it is a fraction, so it already means the same place on any screen, and moving the toast to another monitor keeps it in the same relative spot there
- [x] Never covers the taskbar; stacks toward the centre of the work area, per §7.3's table
- [x] **Settings ▸ Appearance ▸ Monitor** (2026-11-13): Primary Monitor by default — whichever Windows calls primary at the time — or any attached monitor, listed by number, its own (EDID) name and its size, so two identical monitors can be told apart. A choice is remembered by the monitor's **device path**, which survives a reboot and a re-plug, not by `\\.\DISPLAY2`, which Windows renumbers. A chosen monitor that is not connected stays chosen and is shown as "(Not Connected)" while toasts go to the primary one. The position map draws the chosen monitor. Checked: this machine's one monitor listed as "1: Display 1 (3840 × 2160), Primary" (it reports no name); choosing it saved `\\?\DISPLAY#MS_0001#…`; a saved monitor that is not here showed as "DELL U2720Q (Tidak Disambungkan)" in Malay and a test toast landed at the primary monitor's bottom right. The monitor list is read at most once a second rather than every frame
- [x] When the chosen monitor disappears, toasts move to the primary one and say so in the log — **once**, when it goes and when it comes back, not on every frame
- [x] 1–5 visible with a configurable gap; the surplus queues and appears as earlier ones retire. The model had both but no control set them; Settings ▸ Appearance now has Visible at Once (1–5) and Gap Between Toasts (0–40 px). Checked: at 5 and 16 px, five real toasts stood 136 px apart (120 + 16) and both values reached `settings.toml`; with seven fired, five showed and the log shows a window created for each queued toast at the moment one retired
- [x] Correct from 100% to 250% DPI, including a DPI change mid-session and a monitor unplugged while a toast is visible. **Not checked:** this machine has one monitor at 100% (`\\.\DISPLAY2`, work area 1920×984 at scale 1.0), so a DPI change and an unplug are the owner's to make. The work area is re-read every frame rather than cached, which is what makes an unplug survivable **Since then (owner, 2026-11-13 and 2026-11-14):** a DPI change with a toast on screen passed; a second monitor chosen in Settings, toasts placed on it at several presets, the monitor unplugged with a toast up and the next toast on the primary monitor, and plugged back in — passed. Not reported: the stack of five at 250%. **And the stack of five at 250%, passed (owner, 2026-11-14).**
- [x] Test: the placement arithmetic against a table of work areas, positions and DPI scales, including a monitor whose origin is negative — the second-monitor case that catches a primary-rect assumption
- [x] Test: each of the nine presets lands against the edges it names and is centred on the axes it centres on — `Top` centred horizontally against the top, `Left` centred vertically against the left, `Centre` centred on both
- [x] Test: a custom fraction resolves to the same relative place on a 1920×1080 and a 3840×2160 work area, and a fraction of 1.0 still leaves the whole toast inside it
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: each of the nine presets at 100%, 150% and 200%; a custom point placed by dragging and by typing; a stack of five; **a second monitor and a 250% display are checks this machine cannot make** — it has one monitor at 100%, which is now a recorded fact rather than a guess. What was checked: three live toasts at the default Bottom Right, their window rects read back from Win32 — right edge 1904 (1920 − 16), bottom 968 (984 − 16), stacking upward 128 apart (120 + 8), none over the taskbar. Picking the other presets needs the Appearance pane (FEAT-0023). Since then (2026-11-10): a custom point by dragging and by typing, and a stack of five, both checked. **The other eight presets, done** (2026-11-12): three real toasts at each, window rects read back from Win32 at 1×, 1.5× and 2× (`--ui-scale`) — corners 16 from both edges, edge presets centred on their edge, Centre centred, every stack growing away from the nearest edge 128 apart. That run was on a 3840×2160 display at 100% (work area 3840×2064), which this machine had that day in place of the 1920×984 one; the arithmetic held on both. Still open: the two checks this machine cannot make **The second monitor, done by the owner (2026-11-14):** passed, as above. What remains is the stack of five at 250%. **The stack of five at 250% passed too (owner, 2026-11-14), which closes this box.**
- [x] Docs: spec · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** All monitor and work-area queries are Win32, so they live in `ot-platform` behind a capability-named interface, with the arithmetic in `ot-toast` where it can be tested without a screen.
  **Nine presets — four corners, four edges and the centre — and a custom point are the owner's requirement, asked for on 2026-11-09**, and `docs/specs/toast.md` §7 was rewritten to carry it before any of it was built. The spec previously said only "a chosen screen and corner".
  **The custom point is a fraction, not a pixel pair.** `(1850, 1010)` is wrong the moment the resolution changes, the taskbar moves or the toast appears on another monitor; `(0.96, 0.94)` means the same place on all of them. The fraction addresses the anchor *corner* rather than the toast's top-left, which is what keeps a toast placed near the bottom-right growing up and left instead of off the screen.
  **Two ways in, one value out.** Dragging the preview and typing a percentage set the same fraction, so neither can disagree with the other — the same reason the preview and the real toast share one `ToastSpec`.

### FEAT-0023 · The Settings ▸ Appearance preview
- **State:** Completed · **Spec:** docs/specs/toast.md §3, docs/04-ui-design.md · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Depends on:** FEAT-0019, FEAT-0020
- **Verified:** the gate, plus the preview and a real toast photographed side by side at the same non-default style
- [x] An Appearance pane: shape, radius, width, opacity, border, shadow, background and accent colours, header toggles, and the position picker with its map — each the control `docs/04-ui-design.md` names for its value. **Height** has no control yet: toasts size to their content, and a fixed height is the one style option nobody has asked for
- [x] A live preview drawn by **the same renderer, from the same `ToastSpec`**, so it cannot diverge from the real thing — `Prefs::spec` is the one function both call, and the preview uses `render::frame` and `content::draw` exactly as a toast window does
- [x] A style option the preview cannot show is a design bug, not a preview limitation — there is none: every control on the pane changes the preview
- [x] Test: the pane's strings all resolve in both catalogues; building a spec from the pane and from a template produce the same spec for the same inputs (`the_preview_and_a_real_toast_are_the_same_spec_for_the_same_choices`)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (180 tests) · deny check · --self-test
- [x] App: change a style, look at the preview, fire the real toast, compare them side by side. **Done at width 478 and 77% opacity** — same size, same layout, same text positions, same header, mark and accent bar. The only difference is what shows *through* them at 77%: the window behind the preview and the desktop behind the toast, which is correct for a translucent toast
- [x] Docs: spec · CHANGELOG · CHECKLIST done. README screenshot taken once the image picker was in: `docs/screenshots/settings-appearance.png` and `-ms.png`, on a fresh scratch folder
- **Corrected by the owner, 2026-11-10: icon is icon, image is image, and both belong to the notification.** The first version of this pane had one global "Image" setting drawn in the header's icon slot — wrong twice over. `Content` now carries an **icon** (header, beside the title, the app's own icon when absent), an **image** (inside the content, beside the body, with an optional border), and an **accent** that overrides the default; every notification may carry different ones. Appearance keeps only global style, and a **Test Toast Content** section — in memory, never saved — lets the preview and the test toast show real pictures. Checked on screen: the icon and image in their places on the preview and on a real toast, the image kept wide rather than squashed, the notification's green accent replacing the default blue with nothing written to `settings.toml`.
  **The image border is drawn in the theme's dim-text colour**, not the toast's border colour. The border colour was tried and measured: `#3a3a42` on `#26262c` was findable at 300% zoom and not at 100%, so the switch changed nothing anyone would see. The dim-colour version was not re-photographed, because the scripted dialog could not reliably load a picture a second time.
- **Still to come on this item:** a look at the pane in Malay and at the narrow minimum
- **Notes:** The preview is the reason `ToastSpec` exists. Building one from a reminder plus its template is one function used by both the preview and the scheduler, so there is one path and not two.
  **`Prefs` lives in `ot-toast`, and `settings.toml` carries it as a raw `[toast]` table.** `ot-core` depends on nothing in the workspace, so it cannot name `Style` or `Behaviour`; it holds the table and `ot_toast::Prefs` reads it. A table that does not fit falls back to the defaults with a line in the log, so a hand-edit cannot stop toasts appearing.
  **Saved on release, not on change.** A slider drag changes the prefs every frame; they are written when the pointer comes up, or a sweep across the range would rewrite the file a hundred times.
  **The test-toast bell drew as `?` at first.** Segoe UI has no bell, no clock and no pictographs; the tray shows them only because Windows falls back to Segoe UI Symbol behind the scenes, and egui falls back to nothing it was not given. `ot_platform::ui_font::symbols` loads that same fallback, last in both families, so it only answers for glyphs the UI font lacks.
  **A false alarm worth recording:** a run saved `position = "centre"` that nobody chose. It did not reproduce under a controlled sequence, and a second run showed why — an automation click meant for empty space landed on the Opacity slider because the pane was scrolled. The first was the same thing on the map's centre dot. My clicks, not the app.

### FEAT-0024 · Snapshot and length evidence
- **State:** Completed · **Spec:** docs/specs/toast.md §11 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Depends on:** FEAT-0019, FEAT-0020, FEAT-0023
- **Verified:** the gate; the detection proven able to fail
- [x] `egui_kittest` **layout tests** for every shape, in both languages, with the longest Malay strings: the real UI driven headlessly, asserting that every widget's rect stays inside its toast or its pane, at 100%, 150% and 200%
- [x] A pseudo-locale (about 40% longer than English) built and used to catch layout breakage Malay does not — `ot_i18n::set_pseudo`, run by the Appearance layout test as a third language, and `pseudo()` in the toast's own tests
- [x] The layout tests run in CI and fail on an overflow, so a layout regression is caught by the gate rather than by a user
- **Decided by the owner, 2026-11-10: layout tests, not pixel snapshots.** Pixel snapshots need `egui_kittest`'s `wgpu` feature — a large GPU dependency tree that lengthens every CI build on this machine and may find no adapter under the CI service account in session 0. Layout tests catch the thing the exit criteria are about, overflow, with no GPU at all; colour and paint regressions stay a matter for the running app and its screenshots
- [x] Test: that is what this item is — in `ot-toast`, the content rect of every shape and the width of every line at 1×, 1.5× and 2×; in `crates/ot-ui/tests/layout.rs`, the Appearance controls in English, Malay and the pseudo-locale, at the default and narrow pane widths, at 1×, 1.5× and 2×, plus a test that the detection catches a widget that really overflows
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check (with `egui_kittest` and no `wgpu`) · --self-test
- [x] App: not applicable — this item is the evidence for the others
- [x] Docs: spec · CHANGELOG · GOTCHAS. CHECKLIST moves with the phase, not with this item
- **Notes:** Synthetic clicks never form double-clicks, so any double-click path stays an in-app check. Snapshots are a floor, not a substitute for looking: the phase's exit criteria say *in the running app*.

### FEAT-0025 · The image library
- **State:** Completed · **Spec:** docs/specs/toast.md §8.1 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Scheduled:** in Phase 2, by the owner's decision (2026-11-10). Phase 2 does not close until this is `Completed`
- **Depends on:** FEAT-0021
- **Verified:** the gate (194 tests), and the running app on a scratch data folder in both languages, Dark and Light, at the default and narrow widths
- **Source:** the owner, 2026-11-10 — upload pictures once and use them in notification templates: a meeting picture, a mosque, an alarm, the hourly announcement
- [x] A library of uploaded pictures: upload through FEAT-0021's import path unchanged, list with thumbnails, a label the user gives each one, remove
- [x] The `asset` table records each upload with its label, so the library is a query rather than a folder listing — `docs/05-data-model-and-storage.md` now carries the `label` column, which needs a migration: `002_asset_label.sql`
- [x] One list for both uses: any picture may be an icon in one template and an image in another
- [x] Removing a picture still in use asks first and names the templates that use it; they then fall back to the app icon or no image rather than pointing at a missing file
- [x] The Test Toast Content pickers choose from the library, with "Upload a New Picture" at the end of the list
- [x] Test: two uploads of the same file are one library entry; a label round-trips; removal of a used picture is refused without confirmation; the list survives a restart — plus an unused picture removed without asking, the file going with its row, a removed path that climbs out of the data folder refused, and a version 1 database migrating with its rows kept
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (194 tests) · deny check · --self-test
- [x] App: upload three pictures, label them, use two in the test toast, remove one in use and see the warning — in both languages. Done on a fresh scratch folder: three uploads through the Windows dialog, each with its thumbnail and its file name as its label; one renamed, and an upload of the same file again reported as already there *under the new name*, with still three files in `assets/`; a restart brought the list back, rename included; the icon and image pickers listed the library with thumbnails and Upload a New Picture last; with one as the icon and one as the image, Remove on the icon asked first and said the test toast uses it, in English and in Malay; Keep It kept it, Remove Anyway deleted the row and the file, and the preview fell back to the app icon while the image stayed; the real test toast matched the preview. Light theme and the 560 px minimum width looked at too
- [x] Docs: spec · docs/04 · docs/05 · README with screenshots in both languages · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** The asset store was built content-addressed for exactly this: the same picture uploaded twice is already one file. What this adds is the *list* — names, thumbnails, and knowing what uses what.
  **The template pickers themselves arrive with each template's phase** — reminder types in Phase 4, the Azan per prayer in Phase 5, the hourly announcement in Phase 7. This item builds the library they all choose from, and the Test Toast Content pickers are its first user.
  **Templates are not named yet.** Only the test toast uses a picture in Phase 2, and it is named in the question. A template is a `category` row, which has no name until Phase 4 gives it its keys, so the question says that templates use it without listing them; Phase 4 lists them by name when it has names to list.
  **Only `category.image_id` is checked**, because that is the only picture column the schema has. The template's icon column arrives with Phase 4 and joins `templates_using` then.

### BUG-0005 · Toast text was near-black on the dark toast in the Light theme
- **State:** Completed · **Spec:** docs/specs/toast.md · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Source:** seen in the running app while checking FEAT-0022, 2026-11-10: with the window in Light, the preview's title and body all but vanished
- **Verified:** the gate (195 tests), and the preview and a real toast looked at in Light and Dark
- [x] Cause: the preview and every real toast drew their text in the **window's** palette, while the background is the user's own colour (dark by default) and does not follow the theme. One shared path, so the two agreed — both wrong
- [x] Fix: `Tokens::for_toast` picks the Dark or Light palette's text colours by the toast background's luminance, a gradient judged by both ends; the preview and the real toast both call it
- [x] Test: `a_toasts_text_follows_its_own_background_not_the_window_theme` — dark default fill, white fill, white into black, navy into black. Written first; it did not compile until the function existed
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: Light theme, default background — preview and real toast both show light text on the dark toast; Dark unchanged
- [x] Docs: spec · CHANGELOG · GOTCHAS
- **Notes:** The spec said nothing about text colour, so the rule is new: a toast follows its own background, not the window. A light background chosen by the user now gets dark text rather than white on white.

### BUG-0007 · Rounded and pill toasts had black corners
- **State:** Completed · **Spec:** docs/specs/toast.md §1 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Source:** the owner's DPI check, 2026-11-13: "why the rounded rectangle and pill not transparent on the corner? There is black background on it"
- **Verified:** the gate, and the samples captured on screen with the app's own white settings window behind them: corner pixels (247, 247, 250) where they had been (0, 0, 0)
- [x] Cause found, not guessed: eframe chooses **one** OpenGL pixel format for every window, from the settings window's options; the toast windows ask to be transparent, and eframe logs "Cannot create transparent window: the GL config does not support it" for each one. Asking for transparency on the settings window too was tried: the driver on this machine (Intel Iris Xe) still returned a format without it, and the corners stayed black — so no OpenGL option fixes this here
- [x] Fix: each toast window is cut to its painted shape with a Win32 window region (`ot_platform::toast_window::set_shape`), corner by corner, from the same `render::corner_radii` the painter uses, in that window's own pixels. Windows then leaves the corners out on any driver. The cut is rebuilt only when the window, its size or its radii change
- [x] Each toast window's title carries its id (`OmniToaster 7`), so a toast is cut to its own shape; the Alt+Tab fix matches the `OmniToaster` prefix
- [x] Test: shaping a window that does not exist yet is a quiet no-op (the window opens a frame after it is asked for); the radii themselves are `ot-toast`'s tests under CR-0004
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (203 tests) · deny check · --self-test
- [x] App: the three samples over the app's own white window — the pill's and the rounded rectangle's corners show the window behind; at 3× zoom the edge is stair-stepped but clean, with no dark fringe
- [x] Docs: spec · ADR-015 · CHANGELOG · GOTCHAS
- **Notes:** The cost, said plainly: a region's edge is whole pixels, not smoothed, so a curve is stair-stepped where a transparent window would have anti-aliased it. It reads as a clean edge at 100% and is plain at 3× zoom. A shadow outside the shape cannot show — but none could before either, since the window is the toast's own size.
  **Opacity had the same root**, and was settled by the owner as CR-0005: the whole window fades, from 70%.
  **The Shadow setting has no visible effect on a real toast, and never had.** The window is exactly the toast's size, so a shadow drawn around the toast falls outside it; with the region, nothing outside the shape can show either. Only the Settings preview shows a shadow, which breaks the rule that the preview is the real thing. Settled by the owner as CR-0006.

### CR-0004 · The accent bar sits on the side the toast sits against
- **State:** Completed · **Spec:** docs/specs/toast.md §4.1 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Source:** the owner, 2026-11-13, with two follow-up decisions the same day: at Centre the bars **wrap the corners**; a custom point takes the edge of **the ninth of the screen it falls in**
- **Verified:** the gate, and the three samples looked at in Top, Centre, Left, Bottom and Bottom Right
- [x] Left column (Top Left, Left, Bottom Left): the bar down the left, the left side square, the right side rounded or a pill's half-round end
- [x] Right column (Top Right, Right, Bottom Right): the same, mirrored. Bottom Right is the default, so this is what most toasts now look like
- [x] Top: a bar along the top, the top square, the bottom corners rounded. Bottom: mirrored
- [x] Centre: bars along the top and the bottom, each following the rounded corners round and stopping where the curve ends; every corner keeps its rounding. A pill's corners are its whole ends, so at Centre its two bars meet in a ring
- [x] A custom point: the edge of the preset whose ninth of the work area it falls in; the middle third includes its boundaries
- [x] A pill's text is inset for the curve only on a round side; the square side needs only the padding
- [x] The old behaviour is gone: `the_accent_bar_sits_on_the_side_the_toast_sits_against` asserts Bottom Right's bar is on the right, where every toast used to have it on the left
- [x] Test: the edge for every preset and for custom points in each ninth; each corner's radius per position; a pill against the right edge round on the left only, with its text inset on that side
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (203 tests) · deny check · --self-test
- [x] App: the three samples at Top, Centre, Left, Bottom and Bottom Right, captured; at Centre the rounded rectangle's bars visibly stop where its corners end
- [x] Docs: spec §4.1 and §8 · CHANGELOG
- **Notes:** The window region of BUG-0007 is cut from the same corner radii, so a square side is square on screen too, not only in the painting.

### CR-0005 · Opacity fades the whole toast, from 70% up
- **State:** Completed · **Spec:** docs/specs/toast.md §4 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Source:** the owner, 2026-11-14, choosing between three options after seeing both behaviours captured: "Whole toast fades, 70–100%"
- **Verified:** the gate, and real toasts and the preview captured at 70% over a white window
- [x] Before: the renderer faded each colour and the text by the opacity, and with no transparent pixel format (BUG-0007) the faded pixels had only black behind them — a toast at 50% came out darker, not see-through. Captured: body (16, 33, 55) over white
- [x] Now the renderer paints solid, and opacity is applied to the finished toast: the window's own alpha (`WS_EX_LAYERED`, `SetLayeredWindowAttributes`) for a real toast, alongside its region; the painter's opacity for the preview. Captured at 70% over white: the plain background (103, 103, 107) against a computed (101, 101, 106) — genuinely see-through, corners still cut
- [x] The range is **70–100%**, from 40–100%: the text fades with the background, and below 70% it competes with whatever is behind. A settings file at 40% is clamped to 70% with a logged warning, like every other limit
- [x] Test: `opacity_stops_at_seventy_percent_so_text_stays_readable`; `set_shape` with an opacity on a window that is not there yet is a quiet no-op
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: three real toasts and the Appearance preview at 70%, Light theme, over the app's own white window
- [x] Docs: spec §4 · ADR-015 · CHANGELOG · README
- **Notes:** The preview fades shape by shape (egui has no whole-picture opacity), so where shapes overlap it is not exactly the real toast. The visible case is the shadow: the preview paints one under the toast, and it shows through a faded background, darker than the real toast (81 against 103). The real toast has no visible shadow at all — see the note on the Shadow setting under BUG-0007.

### CR-0006 · Shadow is On or Off, and only a Rectangle shows one
- **State:** Completed · **Spec:** docs/specs/toast.md §4 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Source:** the owner, 2026-11-14, after two native Windows shadows were tried on live toasts and captured: "On/Off, Rectangle only"
- **Verified:** the gate, and real toasts captured over the app's own white window at 100% and 70%
- [x] Before: Off, Soft and Strong, painted by egui around the toast — outside the window, so **no real toast ever showed a shadow**; only the Settings preview did
- [x] Tried: the compositor's own shadow (frame extended by one pixel, non-client rendering on) draws a soft shadow — but only for a window **without a region**, so for the Rectangle alone; Windows also rounded that window's corners unasked. The classic `CS_DROPSHADOW` showed nothing
- [x] Now: a Shadow checkbox. On a Rectangle toast it turns on Windows' own shadow, with the corners kept square (`DWMWCP_DONOTROUND`); for a rounded rectangle or a pill the checkbox is greyed out with the reason under it, in both languages. The preview draws egui's nearest equivalent for a Rectangle only
- [x] A settings file saying `soft` or `strong` still reads, as On
- [x] Test: `a_shadow_shows_only_on_a_rectangle_and_old_settings_still_read`; the Off/Soft/Strong keys and their test went with the picker
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: the three samples — the Rectangle with a soft shadow on its left and bottom and square corners, the other two cut and unshadowed; the shadowed Rectangle at 70% opacity keeps its shadow, fading with it; the greyed checkbox and its hint in English and Malay
- [x] Docs: spec §4 · ADR-015 · CHANGELOG · README · GOTCHAS
- **Notes:** The preview's shadow is egui's and the real one is Windows', so the two are alike rather than identical; Windows' shadow cannot be sized, which is why Soft and Strong could not survive.

### FEAT-0026 · Settings ▸ Appearance ▸ Display Duration
- **State:** Completed · **Spec:** docs/specs/toast.md §6 · **Phase:** 2
- **Branch:** feat/phase-2-toast
- **Source:** the owner, 2026-11-14: "Can the toast be set how many second it will display. restrict to reasonable minimum and maximum duration user can set"
- **Verified:** the gate, and a real toast timed at the minimum
- [x] A slider in whole seconds under the position map, with the spec's limits: **3 to 60 seconds, 8 by default** — long enough to read a two-line body, short of a minute after which a notification is in the way. The model already enforced them on load; nothing set them
- [x] A hint under it: pointing at a toast pauses its countdown until the pointer leaves, which it already did (FEAT-0018)
- [x] Test: the clamping at both ends was already tested in the model; the layout test now lays the row out in English, Malay and the pseudo-locale at three scales
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: dragged to the left end, `duration_secs = 3.0` was saved and a test toast was on screen at 2.5 s and gone by 3.5 s; dragged past the right end, it stopped at `60.0`. The row and its hint looked at in English and Malay
- [x] Docs: spec §6 · CHANGELOG
- **Notes:** The persistent option for urgent types (Alarm, Azan) is per type, so it arrives with the types themselves in Phase 4 and 5; this is the one duration every other toast uses.

## v0.1.0 — Done 2026-11-15

Phase 1, Shell. The Phase 1 exit criteria from `docs/07-roadmap.md`: the tray
works, the theme switches, autostart survives a reboot, and a language switch
updates the tray and the settings window in under one second.

Ordered by dependency: FEAT-0011 to FEAT-0013 are self-contained `ot-platform`
work and come first; FEAT-0014 needs a theme to render; FEAT-0015 needs a
window to open; FEAT-0016 needs both so it has something to re-render.

### FEAT-0011 · Single instance
- **State:** Completed · **Spec:** docs/specs/tray-and-settings.md §5 · **Phase:** 1
- **Branch:** feat/phase-1-shell
- **Verified:** the gate, plus a cross-process test that runs two real executables
- [x] `ot_platform::single_instance` taking a named mutex, with a distinct name per role so the supervisor and its worker cannot collide
- [x] A second launch does not start a second tray icon or a second scheduler; it exits 0 with a localized notice. **Signalling the first instance is deferred to FEAT-0014**, which is where a window exists to focus
- [x] The guard releases on exit, including an abnormal one, so a killed process does not lock the app out
- [x] Test: taking the guard twice in one process fails the second time; the name differs per role; dropping it lets a later take succeed
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: two overlapping processes — the second bows out and the database is left alone
- [x] Docs: spec · CHANGELOG · CHECKLIST
- **Notes:** Windows-only code, so it lives in `ot-platform` behind a capability-named interface with a non-Windows stub (`docs/03-architecture.md`). Focusing the existing window is FEAT-0014's job; this item only has to refuse the second start.
  **A named mutex, not a lock file**, because the kernel releases it when the process ends however it ends — a lock file left by a killed process would lock the app out of its own slot until someone deleted it. The names are `Local\`-scoped so two users logged into the same machine each get their own instance; `Global\` would let one user's copy lock another out.
  The unit tests can only prove the guard within one process, which is not the thing that matters. `a_second_instance_bows_out_instead_of_starting` in `tests/cli.rs` runs two real executables overlapping, asserts the second exits **0** with the notice — not a failure code, since a double-click on a running app is not an error — and asserts it never reached the database. It then starts a third after the first exits, proving the guard is released.
  That test needed a debug-only `--hold-ms`, because until FEAT-0014 there is no window keeping the process alive, so the first copy would exit before a second could start. It is compiled out of release and goes away when the window lands.

### FEAT-0012 · Start with Windows
- **State:** Completed · **Spec:** docs/specs/tray-and-settings.md §7 · **Phase:** 1
- **Branch:** feat/phase-1-shell
- **Verified:** the gate, a real-registry round trip, and the refresh path driven end to end
- [x] `ot_platform::autostart` writing a single HKCU `Run` value, only when the user enables it
- [x] Refreshed on every launch, so a moved or renamed portable folder still starts
- [x] Disabling removes the value; the toggle **reads the registry** rather than trusting `settings.toml`, so a value removed by other means shows as off
- [x] Test: enable writes the value with the current exe path; a moved exe rewrites it; disable removes it; reading an absent value reports off rather than erroring
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: enable it, reboot, confirm the app starts; move the folder, launch, confirm the value updated. **The refresh half is done** — a stale path was seeded under the real value name, the app rewrote it to this folder, and the value was removed afterwards. The **enable and reboot** half needs the settings window's toggle (FEAT-0014) and a reboot, so it stays open **Closed by the owner (2026-11-14):** Start with Windows ticked in Settings, a reboot, the app started; the folder moved, launched once from the new place, re-ticked and rebooted, and it started from there — all OK.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — README waits until the toggle is visible README describes the checkbox under the Settings window (the General pane's language, theme and Start with Windows) and the portable-folder section names the one `Run` value.
- **Notes:** The **one** registry write the app is allowed (ADR-004), so the test must prove nothing else is written. Tests touch the real HKCU hive, so they use a value name scoped to the test run and remove it afterwards — never the production `OmniToaster` value, or running the suite would disable a user's autostart.

### FEAT-0013 · The three themes and system detection
- **State:** Completed · **Spec:** docs/04-ui-design.md · **Phase:** 1
- **Branch:** feat/phase-1-shell
- **Verified:** the gate, a cross-check of the reading against the live registry, and the System path driven through every reading
- [x] `ot_platform::system_theme` reading `AppsUseLightTheme`, rechecked every 5 seconds so a Windows change is followed without a restart
- [x] `ot_ui::theme` with the semantic tokens from `docs/04-ui-design.md` — `surface`, `surface_raised`, `text`, `text_dim`, `accent`, `border`, `danger` — for Dark and Light
- [x] Dark is the default; System follows Windows; nothing hard-codes a colour
- [x] Hover changes fill or border only — never size, position or glyph scale
- [x] Test: each mode resolves to the expected palette; System follows a change in the detected value; every token is defined in both palettes
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: switch all three modes and change the Windows setting with System selected. **The first half is done** — once FEAT-0014 gave it a window, Dark, Light and System were each selected in the running app and each drew correctly, with the stored value matching the choice every time (`dark`, `light`, `system`). The **second half** — changing the Windows setting while System is selected and watching the app follow within five seconds — stays open: it means writing to the user's own `Personalize` key, which is their setting to change, not this session's **Closed by the owner (2026-11-14):** with System selected, switching Windows between light and dark with the window open — the window and its title bar followed within five seconds, all OK.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — README waits until a themed screen exists to describe README's Appearance section describes the three themes, and the Settings screenshots show the themed window.
- **Notes:** The recheck is a poll because Windows offers no cheap notification for this worth a message loop here. 5 seconds is the spec's number.
  **`AppsUseLightTheme`, not `SystemUsesLightTheme`**: the second is the taskbar and Start menu, the two can differ, and following the wrong one would put OmniToaster in light mode while every other app stayed dark. The name reads backwards from how it is spoken about — 1 means light — so the test cross-checks the reading against `reg query` rather than only asserting it does not panic.
  A reading Windows declines (an older build, a profile that never set it) is not an error: it falls back to Dark, the app's default. Guessing light would flash a white window at someone who chose dark everywhere.
  `poll` is split from a pure `resolve(mode, reading)` plus a private `adopt(reading)`, so the test can drive System through Light, Dark and absent without changing the machine's own Windows setting — a test that only read the live value could not prove the app follows a change.
  `widget.expansion = 0.0` on all five widget states: egui grows widgets under the pointer by default, which `.claude/rules/ui.md` forbids outright, and it is the kind of thing only a human notices, so it is asserted.
  Adding `egui` failed `cargo deny` twice over — `epaint_default_fonts` ships the Ubuntu font under licences not on the allow list, and `ab_glyph` reaches the unmaintained `ttf-parser`. ADR-014 turns `default_fonts` off rather than allowing a font licence the app does not need; the advisory is ignored with its reason.

### FEAT-0014 · The settings window
- **State:** Completed · **Spec:** docs/04-ui-design.md · **Phase:** 1
- **Branch:** feat/settings-window
- **Depends on:** FEAT-0013
- **Verified:** the gate, plus the running app driven on a scratch `--data-dir` — both languages, Dark, Light and System, at the default size and at the minimum
- [x] An eframe window: a left rail of sections, a content pane, a status line
- [x] The **General** pane only: language, theme, start with Windows, and the status line. The other panes belong to later phases and must not be stubbed in as empty tabs
- [x] Closing the window does not quit the app — closed by FEAT-0015, which gave it a tray to be reached from. Checked in the running app: the window was closed and the process was still there afterwards, drawing frames
- [x] Every string through Fluent in both catalogues; Title Case for labels, sentence case for hints
- [x] Test: the General pane's strings all resolve; no literal reaches a widget — `the_general_pane_names_only_keys_that_exist_in_both_catalogues` walks every key the window can ask for, in both catalogues
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (110 tests) · deny check · --self-test
- [x] App: `--data-dir ./tmp-data` — the window opens; the language and theme pickers both work and persist; Dark, Light and System were each selected and each drew correctly; the stored language is honoured at the next start; the layout holds at 880×560 and at the 560×400 minimum, in English and in Malay
- [x] App, the part that could not be done from here: the **Start with Windows** checkbox. Clicking it writes the HKCU `Run` value, which this session's permission guard refuses as persistence. The code path is the one FEAT-0012 already proved against the real registry; the click itself needs the owner **Done by the owner (2026-11-14):** the checkbox written, the reboot survived — all OK (see FEAT-0012).
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS · screenshots
- **Notes:** `egui_kittest` covers widget snapshots, but synthetic clicks never form double-clicks, so any double-click path is exercised in the running app. The window is where FEAT-0011's "focus the existing instance" lands — still FEAT-0015's job, since the tray is what raises it.
  **Three pieces had to come with it.** `ot_core::settings` reads and writes `config/settings.toml`, which did not exist yet and is the spec's source of truth for configuration (ADR-007); `ot_platform::ui_font` loads Segoe UI and Consolas out of the Windows font folder, because ADR-014 turned egui's bundled fonts off and without a font nothing renders at all; and `ot_ui::layout` holds the measurements and the one row helper, so the rules in `.claude/rules/ui.md` are implemented once rather than per pane.
  **The language choice is honoured at startup**, which needed the stored value to be read *before* `ot_i18n::init` — the data folder's own failure messages are localized, and the choice lives in that folder. `ot_core::settings::stored_language` reads it without creating or validating anything, and treats every failure as "no choice recorded". Changing the language still needs a restart (the hint says so); the live switch is FEAT-0016.
  **`--worker` now opens a window**, so `worker_is_accepted_but_does_nothing_yet` was renamed and given `--hold-ms 0`. No test may open the window: CI runs as a service in session 0, where no window can open at all. That is also why `--hold-ms` stays.
  **That fix was incomplete, and CI found it.** Run 39 hung on `a_second_instance_bows_out_instead_of_starting` and was cancelled — its *third* instance, the one that proves the guard is released after the first exits, had no flag because it had never needed one. Every `Command::new(exe())` in `tests/cli.rs` now carries `--hold-ms`. The local gate had reported 110 passing beforehand, and it was wrong: a copy of the app was still running, so cargo could not replace `target/debug/OmniToaster.exe` ("Access is denied") and the integration tests ran the previous build. Both are now in `docs/GOTCHAS.md`; the suite is run under a `timeout` so a hang is an exit code rather than a number.
  **Known gap, not fixed here:** in Light mode the window's **title bar stays dark**, because that is Windows chrome and needs `DwmSetWindowAttribute(DWMWA_USE_IMMERSIVE_DARK_MODE)` against the window handle. It is visible in `docs/screenshots/` if you look. Filed as CR-0002 rather than bolted on, since it needs the HWND plumbed out of eframe.

### CR-0002 · The title bar ignores the theme
- **State:** Completed · **Spec:** docs/04-ui-design.md · **Phase:** 1
- **Branch:** feat/phase-1-close
- **Verified:** the gate, and the running window in Light, in Dark, and switched from one to the other while open
- **Source:** seen while checking FEAT-0014 in the running app
- [x] Spec first: `docs/04-ui-design.md` says what the window chrome follows
- [x] `ot_platform` sets `DWMWA_USE_IMMERSIVE_DARK_MODE` on the window, behind a capability-named interface, taking the handle rather than finding it — `ot_platform::title_bar::follow_appearance`, given the `RawWindowHandle` eframe's `Frame` hands over each frame (no plumbing out of `CreationContext` was needed)
- [x] `ot-ui` calls it when the appearance resolves, including when System follows a Windows change while the window is open — every frame it compares the appearance with the one Windows last accepted, so a change from any source is followed on the next frame
- [x] Test: the call is made for each appearance; the non-Windows path is a no-op — `the_title_bar_is_told_each_appearance_once`, and a handle that is not a Win32 window is left alone
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: Light with a light title bar, Dark with a dark one, and System following a change in Windows while the window is open. **Two of three done** (2026-11-14): Light drew a light title bar and Dark a dark one, and switching Light to Dark in the open window turned it dark at once. **Changing the Windows setting is the owner's** — it is a system setting this session may not change **Closed by the owner (2026-11-14):** System following a change in Windows with the window open — all OK.
- [x] Docs: spec · CHANGELOG. The screenshots show the window's own pixels (`PrintWindow`), which include the title bar; the Light ones retaken after the owner's check
- **Notes:** The window is light and its title bar is dark, which is the most visible thing wrong with the first screen the product has. Getting the handle means plumbing `raw-window-handle` out of eframe's `CreationContext`, which is why it is its own item rather than a line in FEAT-0014.

### FEAT-0015 · Tray icon and menu
- **State:** Completed · **Spec:** docs/specs/tray-and-settings.md §3, §4 · **Phase:** 1
- **Branch:** feat/tray-icon
- **Depends on:** FEAT-0014
- **Verified:** the gate, plus the running app — the icon is created, closing the window hides it and the process keeps drawing frames
- [x] `tray-icon` + `muda`, using the icon already embedded in the exe. `muda` arrives **through** `tray-icon` and is used as `tray_icon::menu`, so the two cannot drift apart; adding it separately would have pinned a second version of the same types
- [x] ~~Left-click~~ A double-click opens or focuses the settings window (changed by the owner, BUG-0008). **Shown here with the message Windows posts for one; a real double-click is the owner's** — see the App box **Closed (2026-11-15):** the owner confirmed a double-click on the tray icon opens Settings.
- [x] Right-click menu: Open Settings · Pause All Notifications (30 min · 1 hour · until resumed) · Test Toast · Snooze Last · Quit — each with a glyph, the same glyph for the same verb, chosen in code rather than written into the locale files
- [x] The menu is **rebuilt** on a language change rather than created once — and on a pause starting or lapsing, which changes which items belong in it
- [x] Pause state and its expiry visible in the tooltip and the status line; Quit confirms while a pause is active
- [x] A stale icon left by a killed process is removed on the next start. **Not done and not faked:** `tray-icon` removes the icon when it is dropped, which a killed process never does. Windows clears the ghost when someone next moves the pointer over it, and doing better needs a stable `GUID` identity on the `Shell_NotifyIcon` call, which this crate does not expose. Filed as CR-0003 **Handled by CR-0003**, which records the icon's window and deletes its icons on the next start instead of using a GUID.
- [x] Test: the menu's labels all resolve in both languages — every tray key is in the window's key-coverage test; the pause windows compute the right expiry, including across midnight (`a_pause_started_before_midnight_ends_the_next_day`)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (119 tests) · deny check · --self-test
- [x] App: every menu item, both languages, and the icon at 100% and 200% DPI. **This is the owner's to do.** Windows 11 puts a new tray icon in the hidden-icons overflow, and that flyout cannot be reached from this session — not by clicking (the chevron has no findable position), not through UI Automation (the notification area is a XAML island that exposes nothing), and not by Win+B. What *was* checked here: the icon is created without error in both languages (a failure would show in the status line and it does not), closing the window hides it rather than quitting, and the process keeps drawing while hidden **Done by the owner (2026-11-14), and again on 2026-11-15** once BUG-0008 let the menu act with the window closed: every menu item, both languages, the icon at the scalings tried — all OK.
- [x] Docs: spec · CHANGELOG · CHECKLIST · GOTCHAS. **README screenshot waits** on the menu being photographable, which is the same blocker as the App box
- **Notes:** Test Toast and Snooze Last have nothing to act on until Phases 2 and 4; they are present and disabled rather than hidden, so the menu's shape does not change under the user later. Pause suppresses toasts and announcements but **never Azan** — that is Settings ▸ Prayer's job.
  **The tray shares the window's thread.** It is created inside the eframe app, so winit's message pump delivers its clicks, and the window asks to be repainted every 120 ms because nothing wakes egui when an event lands in the tray's channel. The question that decided the design was whether a *hidden* window still gets updated: it does. Measured with a temporary counter — 18 frames in the 6 seconds after the window was closed, about 3 a second, Windows throttling it from the 8 the interval asks for. That is far inside what a menu click needs, so there is no second thread and no second message loop.
  **Labels cross the crate boundary as strings.** `ot-platform` owns Windows, not language: the caller resolves every Fluent key and hands over a `Labels`, which is also what makes a language change an ordinary rebuild rather than a special case. The same trade appears in `PauseWindow` versus `ot_core::PauseFor` — two enums naming the same three things so that `ot-platform` need not know about clocks. `the_pause_windows_map_across_the_crate_boundary_without_crossing_over` is there because swapping two of them would mute the app for the wrong length of time and nothing else would notice.

### BUG-0008 · With the settings window closed, nothing in the tray menu worked
- **State:** Completed · **Spec:** docs/specs/tray-and-settings.md §3, §6 · **Phase:** 1
- **Branch:** feat/phase-1-close
- **Source:** the owner's tray check, 2026-11-14: "when i click open settings in tray icon, it didn't open the settings. And neither all other action not execute"
- **Verified:** the gate, and the running app with its window closed
- [x] Cause, measured: closing the window hid it, and Windows paints no hidden window, so eframe ran **no frames at all** — 65 in three seconds visible, 0 in five hidden. Tray clicks are drained in a frame, so none was ever acted on; a toast due while the window was closed could not have appeared either. The GOTCHAS entry saying a hidden window is "throttled to about three frames a second" was wrong and is corrected
- [x] Fix: the window is **parked** instead of hidden (`ot_platform::window_park`) — moved off every screen and taken out of the taskbar and Alt+Tab, but still visible to Windows, so the frames keep coming. Opening it puts it back where it was, in front
- [x] **A double-click on the tray icon opens Settings** (the owner, 2026-11-14), replacing the spec's left-click; a single left click does nothing and the menu is the right button's
- [x] Test: a handle that is not a Win32 window is not parked, so the caller falls back to hiding. The behaviour itself needs a real window and is the App box
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: **done here** — with the window closed it sat at (−32000, −32000), out of the taskbar, still visible to Windows; a toast fired just before closing timed out on schedule, which needs frames; and the message Windows posts for a tray double-click brought Settings back to (182, 182), in front. **The owner's:** every menu item acting with the window closed, and a real double-click **Closed by the owner (2026-11-15):** with the window closed, every menu item acts and a double-click on the tray icon opens Settings — "it works".
- [x] Docs: spec · CHANGELOG · GOTCHAS
- **Notes:** This would have broken the product, not only the tray: the app's normal state is no window on screen, and in that state it did nothing at all. It went unseen because every check so far was made with the settings window open.

### CR-0003 · A killed worker leaves a ghost tray icon
- **State:** Completed · **Spec:** docs/specs/tray-and-settings.md §3 · **Phase:** 1
- **Branch:** feat/phase-1-close
- **Source:** FEAT-0015 — the box it could not tick
- [x] Spec first: say what identity the icon takes and what the next start does with a stale one
- [x] ~~Give the icon a stable `GUID`~~ — **changed:** Windows ties a tray GUID to the exe's path, and a portable exe is meant to move, so a GUID icon could fail to register after the folder moved. Instead the icon's window is written to `cache/tray-window` when the icon is made, and the next start asks Windows to delete that window's icons (ids 1–16), only once `IsWindow` says the window is gone
- [x] Test: a record names a window only when it holds one; a record of a live window (the desktop's) or of nothing removes nothing. The two-runs-one-icon half is the App box: an icon count cannot be read from a test
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: kill the process, start it again, confirm one icon. **What could be checked here** (2026-11-14): each run records its window; a delete from another process works — on a live window it removed the icon, id 2; but after a kill Windows reported nothing to delete under the dead window, so either this Windows build already drops a killed process's icon or it refuses the delete. Telling those apart needs eyes on the tray's overflow, which this session cannot open: **the owner's** **Closed by the owner (2026-11-14)** ("all OK"). Which of the two outcomes the owner saw — no ghost after the kill, or a ghost removed on the next start — was not said, and either is fine: the first means this Windows build already clears a killed process's icon and the new code has nothing to do; the second means it works. The code stays: it is cheap and a different Windows build may behave the other way.
- [x] Docs: spec · CHANGELOG · GOTCHAS
- **Notes:** `tray-icon` 0.24 has no way to pass a `GUID` to `Shell_NotifyIcon`, so this is either a patch upstream or the one Win32 call made directly in `ot-platform`. Worth doing before Phase 8, when the supervisor starts restarting workers and every crash would otherwise leave another ghost.

### FEAT-0016 · Live language switch
- **State:** Completed · **Spec:** docs/10-i18n.md · **Phase:** 1
- **Branch:** feat/live-language
- **Depends on:** FEAT-0014, FEAT-0015
- **Verified:** the gate, plus the running app — English to Malay to System, with the switch timing itself
- [x] Changing the language re-renders the settings window and **rebuilds** the tray menu, with no restart. The window's *title* needed its own command: it is set on the viewport rather than drawn, so it kept the old language until it was told
- [x] The whole switch completes in under one second — **measured at 2.4 ms** (English to Malay) and 1.4 ms (Malay to System), catalogues and tray menu included. The switch logs its own duration, so the claim is checkable on a user's machine
- [x] `system` follows the Windows display language; an explicit choice overrides it and persists. Resolved against Windows each time it is chosen rather than once at startup, and stored as the *absence* of a language key, which is what makes "follow Windows" survive a restart
- [x] Test: the active language changes what `text()` returns, including under substitution; the setting round-trips through `settings.toml`; a second `init` is refused rather than becoming a silent way to switch
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (120 tests) · deny check · --self-test
- [x] App: switch English to Malay to System and watch both surfaces change, timed. **The window half is done and photographed** — every label, the hint, the status line and the title bar, in both directions. The **tray menu** half cannot be seen from this session for the same reason as FEAT-0015: Windows 11 hides a new icon in the overflow. The rebuild is called on the measured path and its labels come from the same catalogue the test checks **Closed by the owner (2026-11-14):** the tray menu followed the language within about a second, as the window did — all OK.
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** The global Fluent loader was a `OnceLock` set at startup (FEAT-0004), which a live switch cannot re-set. It is now an `RwLock<Option<Active>>` holding the loader, the language it is serving and the override folder it was built with — so a user who has overridden their Malay text does not lose it by switching away and back.
  **The loader is built before the write lock is taken.** Loading parses both catalogues; doing that under the lock would stall every string lookup in the app for the duration, and a frame that is drawing would block a switch as surely as a switch would block a frame. Readers hold the lock only long enough to clone an `Arc`.
  **A poisoned lock is recovered from, not propagated.** A panic somewhere else in the process is no reason for every label in the app to turn into its key.
  **The switching tests live in their own integration test — their own process.** A unit test that asserts English and a test that switches to Malay cannot share one, and it is the same global-state race that made a release flaky earlier in this project. For the same reason it is *one* test and not several: `cargo test` runs the tests in one file in parallel threads.

---

## v0.0.1 — Done 2026-11-30

Phase 0, Foundation. The Phase 0 exit criteria from `PROPOSAL.md` §13: the app
starts in English and in Malay, writes a log, the locale key parity check
passes, and CI is green. Nothing here is `Completed` until all of that holds.

**All four exit criteria hold as of 2026-11-08, and FEAT-0001 to FEAT-0007 are
`Completed`.** The batch is still `In-Progress` rather than `Done`, because the
batch closes only when *every* item in it is `Completed` and two are not:
FEAT-0009 (the release packaging) is `In-Progress` with the Pester tests and
`THIRD_PARTY_NOTICES.md` outstanding, and BUG-0001 is `Blocked` on the owner.
Neither is an exit criterion, so Phase 1 is not held up by them.

> **Shipped in:** app v0.1.0 and v0.2.0, 2026-11-08 — the batch spans two
> releases, which is exactly what this file's own Format section says a task
> version may do.

The items are ordered by dependency: FEAT-0001 first, then 0002 and 0003 on top
of it, then 0004, 0005 and 0006 in any order.

### FEAT-0001 · Cargo workspace skeleton
- **State:** Completed · **Spec:** docs/03-architecture.md · **Phase:** 0
- **Branch:** feat/phase-0-foundation
- **Verified:** the gate below, run 2026-11-08 on this machine, plus the built exe
- [x] Root `Cargo.toml` with `[workspace]`, `[workspace.package]` (version, edition 2024, licence MIT, repository) and `[workspace.dependencies]` for everything shared
- [x] `crates/omnitoaster` — package `omnitoaster`, `[[bin]] name = "OmniToaster"`, a `main` that prints its version and exits
- [x] The ten library crates, each compiling with a doc comment and nothing else: `ot-core`, `ot-i18n`, `ot-store`, `ot-platform`, `ot-ui`, `ot-toast`, `ot-sched`, `ot-prayer`, `ot-weather`, `ot-media`
- [x] `.cargo/config.toml` with `+crt-static` so the MSVC build stays portable
- [x] `rust-toolchain.toml` pinning the stable channel and the MSVC target
- [x] `deny.toml` so `cargo deny check` has something to read
- [x] `.gitignore` covering `target/`, `tmp-data/` and `OmniToasterData/`
- [x] Test: `cargo metadata` lists all eleven members; a test in `omnitoaster` asserts `env!("CARGO_PKG_VERSION")` is non-empty
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check
- [x] App: `cargo build --release -p omnitoaster` produces `target/release/OmniToaster.exe`, and running it prints the version
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** `ot-platform` is the only crate allowed to contain Windows-only code, so every other crate's clippy must pass on Linux too. No tokio — `PROPOSAL.md` §5 and the architecture spec settle this. Two deliberate deviations from the boxes as written, both recorded in `docs/03-architecture.md`: `[workspace.dependencies]` is present but **empty**, because populating it would have meant inventing twenty version numbers that `--locked` would then enforce — each later item adds its own with `cargo add`, so the versions come from the registry; and `crates/omnitoaster` declares **no** path dependencies yet for the same reason an unused dependency is dead weight, with `cargo build --workspace` still compiling every member so the gate covers them. `.gitignore` landed earlier, in the realignment batch. The release profile sets `panic = "abort"`, which is a design choice the supervisor depends on and is written up in the architecture spec. `+crt-static` was confirmed, not assumed: the built exe imports only `KERNEL32.dll` and `ntdll.dll`, with no `VCRUNTIME`, `msvcp` or `api-ms-win-crt` entries. The gate's `--self-test` step is not in this item's box because the flag arrives with FEAT-0006.

### FEAT-0002 · Portable path resolution and the writability check
- **State:** Completed · **Spec:** docs/05-data-model-and-storage.md · **Phase:** 0
- **Branch:** feat/phase-0-paths
- **Depends on:** FEAT-0001
- **Verified:** the gate below plus both halves of the App box, run 2026-11-08
- [x] `ot-core::paths` resolves the data root: `--data-dir <dir>` when given, otherwise `OmniToasterData/` beside the exe — never `%APPDATA%`, `%TEMP%` or the registry
- [x] Create the subtree on first run: `config/`, `data/`, `locales/`, `assets/{images,audio/azan,audio/chimes,icons}`, `logs/crash/`, `cache/`
- [x] Writability check at startup: write and delete a probe file in the root; on failure return a typed error that the caller can render bilingually, and exit without touching existing data
- [x] Path canonicalization helper that refuses any path resolving outside the data root
- [x] Test: a resolved root under a temp dir gets the whole subtree; a read-only root produces the writability error and creates nothing; `../` and an absolute path outside the root are both refused
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check — 17 tests pass. `--self-test` is **not** in this run because the flag does not exist until FEAT-0006
- [x] App: `--data-dir ./tmp-data` — the folder appears with every subdirectory; point `--data-dir` at a read-only folder and the app reports it and exits instead of panicking
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** The read-only case did **not** need the escape hatch this item anticipated: `icacls /inheritance:d` followed by a `(OI)(CI)(W,AD)` deny produced a genuinely unwritable folder, PowerShell confirmed it refused a write, and the app reported `the data folder … is not writable: Access is denied. (os error 5)`, printed that nothing was changed, exited 1 and — with the ACL restored afterwards to check — had created nothing inside it. The folder and its ACL were cleaned up. `PathError` is a `thiserror` enum with four variants kept separate because their user-facing advice differs; FEAT-0004 turns the binary's plain-English rendering into `error-` Fluent keys. Two things found while building it, both now in `docs/GOTCHAS.md` under "Storage and Migrations": `fs::canonicalize` returns a `\\?\` extended-length path on Windows that leaks into messages and subprocess arguments, so it is stripped unless the path is at or past 260 characters where the prefix is load-bearing; and writability must be proved by writing, since a permission check still says yes on a full disk or a read-only mount. `join()` also re-checks with `canonicalize` where the target exists, so a symlink inside the root that points outside it is refused too. **Scope note:** minimal `--data-dir` parsing landed in `crates/omnitoaster/src/main.rs` here rather than in FEAT-0006, because this item's App box cannot be exercised without it; FEAT-0006 still owns `--self-test`, `--worker` and the bilingual `--help`.

### FEAT-0003 · Logging and the panic hook
- **State:** Completed · **Spec:** docs/03-architecture.md · **Phase:** 0
- **Branch:** feat/phase-0-paths
- **Depends on:** FEAT-0002
- **Verified:** the gate below plus both halves of the App box, run 2026-11-08
- [x] `tracing` + `tracing-appender` writing `logs/app-YYYY-MM-DD.log`, daily rotation, retention configurable with a 14-day default
- [x] A log level from settings, overridable by `--log-level` for a session — the `--log-level` half is done; reading the default from `settings.toml` waits for the settings file itself, which no item has created yet
- [x] `std::panic::set_hook` writing `logs/crash/<timestamp>.txt` with the app version, the OS build, the panic message, the location and the last 200 log lines — and no personal data
- [x] Retention sweep at startup deletes log files past the retention window
- [x] Test: a span and an event reach the log file; the panic hook writes a crash file whose contents contain the panic message and no absolute user path; the sweep deletes an aged file and keeps a fresh one
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check — 27 tests pass. `--self-test` is not in this run because the flag does not exist until FEAT-0006
- [x] App: `--data-dir ./tmp-data` — the log file appears and grows; a deliberate panic behind a debug-only trigger leaves a crash file
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** The supervisor that restarts after a crash is Phase 8; this item only captures the crash. Verified in the app: `app.2026-11-08` appeared with the startup and `startup complete` lines, and `--panic-now` (compiled only under `debug_assertions`) produced `logs/crash/2026-11-08T12-37-36.553.txt` carrying the version, `os: windows x86_64`, the panic message, the source location, and the recent log line with the data folder **redacted to `<data>`** — grepped afterwards for an absolute user path and found none. Three decisions worth knowing. `RecentLines` is a bounded in-memory ring of the last 200 formatted lines, so a crash report has context without re-reading the log while the process is already failing; its mutex recovers from poisoning rather than panicking again inside the logging layer, since a panic is exactly when it is needed. `HostInfo` is passed in rather than discovered, because reading the Windows build number is platform code and `ot-core` depends on nothing — for now it reports `windows x86_64`, and Phase 1 can supply the real build through `ot-platform`. And `LevelFilter` was chosen over `EnvFilter`: per-module levels would be nice but `EnvFilter` pulls regex machinery into a binary that ships as one portable exe, and nothing asks for them. **Found a real bug while doing this** — see the paths note below.

### FEAT-0004 · Fluent setup, both locale files, and locale detection
- **State:** Completed · **Spec:** docs/10-i18n.md · **Phase:** 0
- **Branch:** feat/phase-0-paths
- **Depends on:** FEAT-0001
- **Verified:** the gate below plus the App box in both languages, run 2026-11-08
- [x] `locales/en-US/omni_toaster.ftl` and `locales/ms-MY/omni_toaster.ftl`, embedded with `rust-embed`, holding the Phase 0 keys: the startup and writability errors, the log-path notice, the language names, and `format-` keys
- [x] `ot-i18n` builds the bundles with `i18n-embed`; a missing Malay key falls back to English and logs a warning. **The `fl!()` path is deliberately not used** — see Notes and the ADR-006 amendment
- [x] Locale detection: `GetUserDefaultLocaleName` in `ot-platform`, `ms-*` → `ms-MY`, everything else → `en-US`; an explicit `--lang` overrides it
- [x] User locale overrides loaded from `<data>/locales/` and validated; a broken override is ignored with a logged warning and the embedded text is used
- [x] The single `format_datetime(dt, prefs)` formatter — the only function in the workspace that formats a date, time or number
- [x] Test: key parity — the `en-US` and `ms-MY` key sets are identical, and the test fails naming the keys that are missing from each side; both bundles parse with no syntax errors; a missing Malay key falls back to English; `format_datetime` produces the expected string in both languages for 12-hour and 24-hour
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check — 44 tests pass. `--self-test` is not in this run because the flag does not exist until FEAT-0006. **This box was first ticked on a run that passed by luck:** two tests raced on the global Fluent loader and one unwrapped `init`, so the suite's result depended on thread scheduling. It went green locally, then failed the v0.1.0 release job with `AlreadyInitialised`. Re-ticked after the fix, proven with 20 consecutive parallel runs, a `--test-threads=1` run, and each racing test in isolation
- [x] App: `--data-dir ./tmp-data` in both languages, including the unwritable-folder error path
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** **Edit both `.ftl` files with the Edit tool, never a heredoc** — an unquoted heredoc eats `{ $placeholders }` and backticks and silently drops the message. 16 tests in `ot-i18n` cover parity (naming the missing keys per side), bundle parsing, key casing and prefixes, the OS-locale mapping, override validation, and the Malay-vs-English fallback.
  **Three design changes this forced, each with its document updated in the same commit.** (1) `fl!` and `i18n-embed-fl` are dropped: both derive the catalogue filename from the *crate* name, so they look for `ot-i18n.ftl`, while the locale files are named after the product as the data-model spec requires. `i18n-config` cannot override the domain, so the loader is built with `FluentLanguageLoader::new("omni_toaster", …)` and the compile-time key check is replaced by the parity, prefix and casing tests — ADR-006 carries the amendment and the condition for revisiting it. (2) `format_datetime` lost its `lang` parameter: the words come from the active bundle and `TimePrefs::for_language` carries the only language-dependent choice, so a `lang` argument could only have been ignored. `docs/03` and `docs/10` are corrected. (3) `publish = false` is now inherited by every member, which is true (the deliverable is the exe) and is what lets `cargo deny` accept versionless intra-workspace path dependencies.
  **Two bugs the App check caught that the tests had not**, both now in GOTCHAS: `load_languages` takes the *active* language first and fallbacks after, so "English first for the fallback" made every lookup answer in English while the UI reported Malay — invisible to parity tests and to the language-name key, which reads the same in both files; and Fluent's U+2068/U+2069 isolating marks were reaching users as stray boxes in `Logs are kept in ⁨D:\…⁩.`, now stripped in `text_with`, the one place every substituted string passes through. A regression test covers each.
  `cargo deny` also went red twice: `basic-toml` is flagged **unmaintained** (not vulnerable, no upgrade available) and arrives only inside the `i18n-embed` proc-macro at build time, so it is ignored in `deny.toml` with that reasoning written down.

### FEAT-0005 · SQLite store and migration `001_init.sql`
- **State:** Completed · **Spec:** docs/05-data-model-and-storage.md · **Phase:** 0
- **Branch:** feat/phase-0-store
- **Depends on:** FEAT-0002
- **Verified:** the gate below plus the App box, run 2026-11-08
- [x] `ot-store` opens `data/omnitoaster.db` with `rusqlite`, WAL journal, foreign keys on
- [x] Migration runner tracked with `PRAGMA user_version`, applying numbered files in order inside one transaction each
- [x] `001_init.sql`: `settings`, `location`, `category`, `reminder`, `snooze_log`, `notification_log`, `asset`, `weather_cache`, per `PROPOSAL.md` §9
- [x] Every statement parameterized; no string-built SQL anywhere in the crate
- [x] Test: a fresh database migrates to `user_version = 1` and has every table; running the migration twice is a no-op; an existing database at version 1 is left alone; a settings round trip returns what was written
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check — 52 tests pass. `--self-test` still does not exist; FEAT-0006 owns it
- [x] App: `--data-dir ./tmp-data` — `data/omnitoaster.db` appears on first run, `PRAGMA user_version` reads 1, and a second run does not re-migrate
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** Migrations `002_locale_keys.sql` and `003_jakim.sql` belong to Phases 4 and 5 and are **not** written here — `category` therefore has no key columns and no `authored_lang` yet, which is what `docs/05` assigns to `002`. 8 tests cover the migration, the table set, idempotence, the settings round trip, and three things the schema would otherwise only claim: that foreign keys are actually enforced (SQLite defaults them **off**, which would make every `ON DELETE` clause decorative), that a delete cascades, and that `STRICT` rejects a text value in an INTEGER column. A database at a *higher* `user_version` than the build knows is refused with a message telling the user to update, rather than being written to with an older schema.
  **Decisions.** `rusqlite` uses the `bundled` feature, so SQLite is compiled from source into the exe and a portable folder can never meet a missing or ancient system `sqlite3.dll`; it also makes `STRICT` tables safe to rely on, since the bundled engine is new enough. Verified that this does not break portability: the release exe has **zero** dynamic CRT imports, so the C compilation picked up `+crt-static` correctly, and the binary grew from 970 KB to 2.6 MB — still one file. `Store` has a hand-written `Debug` that prints only the schema version, because the contents are the user's reminders and should not reach a log line or a crash report by accident. Cargo selected `rusqlite` 0.40.2 rather than 0.41.1 because the newer one needs Rust 1.89 and the workspace declares 1.88; worth revisiting only if 0.40 picks up an advisory. **It did, on 2026-11-09** — RUSTSEC-2026-0459 against the SQLite it bundles — and BUG-0004 took the upgrade and the MSRV with it.
  **A false positive worth knowing about:** `scripts/verify-release.ps1` reports "`--version` and `--self-test` OK" for v0.1.0, but `--self-test` does not exist yet, so the flag is ignored and the exit code is 0 for the wrong reason. That check only becomes real with FEAT-0006.

### FEAT-0006 · The `--self-test` and `--data-dir` flags
- **State:** Completed · **Spec:** docs/09-ci-cd-and-releases.md · **Phase:** 0
- **Branch:** feat/phase-0-cli
- **Depends on:** FEAT-0002, FEAT-0003, FEAT-0004, FEAT-0005
- **Verified:** the gate plus the release exe, run 2026-11-08
- [x] CLI parsing in `omnitoaster` for `--data-dir <dir>`, `--self-test`, `--worker` and `--version`, with a bilingual `--help`
- [x] `--self-test` runs the headless checks and prints one flushed line per check with `ok` or `FAILED`: paths resolve and are writable, the log file is written, both locale bundles parse, key parity holds, the database migrates to the expected version, the date formatter returns a value in each language
- [x] Exit code 0 only when every check printed `ok`. **The panic half of this box could not be built as written** — see Notes; the name is printed before the check instead, so an abort still names what died
- [x] `--worker` is accepted and recognised now but does nothing until Phase 8
- [x] Test: `--self-test` against a temp data dir exits 0 and its output contains every check name; the broken-locale case is covered, with a correction — see Notes
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · **--self-test on the release exe** — 61 tests, and the self-test's six checks all `ok`
- [x] App: `--self-test` exits 0 with every line `ok`; `--data-dir ./tmp-data` still starts normally; `--help` reads correctly in both languages
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** **The `--self-test` gate box on FEAT-0001 to FEAT-0005 was left unticked because the flag did not exist. It does now, and it passes on the release exe**, so that caveat on those five items is resolved — their boxes stay as they were ticked, since they record what ran at the time.
  **One box could not be built as written.** "A panic inside a check becomes a `FAILED` line naming it" needs `catch_unwind`, and the release profile sets `panic = "abort"` so the supervisor sees a non-zero exit rather than a half-unwound process — nothing unwinds, so nothing can be caught. Rather than weaken the panic strategy for the benefit of the self-test, the check's **name is printed and flushed before the check runs** and the verdict after it, so an abort leaves the dying check's name as the last line of output. Same diagnostic value, different mechanism; `docs/09-ci-cd-and-releases.md` now specifies the ordering and why, and a test asserts the name precedes the verdict.
  **A correction to this item's own test box.** It asked for "a deliberately broken locale makes it exit non-zero and name the locale check". That contradicts `docs/05-data-model-and-storage.md`, which requires a broken *override* to be ignored with a logged warning so a user cannot break their app by mis-editing one. Both cannot be true. The spec wins: the test now asserts the broken override is survived, the locale check still runs, and nothing crashes or hangs. A broken *embedded* catalogue would fail the check, but it cannot be produced at runtime — it would fail `cargo test` first.
  **Beyond the boxes, one addition worth naming:** an argument starting `--` that is not a known flag is now rejected and named. A silently ignored `--data-dirr` typo would have started the app against the **real** `OmniToasterData/`, which is the kind of thing that eats someone's reminders. A test keeps `--help`'s list and the accepted set from drifting apart.
  `ot-i18n` gained public `message_keys`, `check_key_parity` and `probe_language` so the self-test and the unit test share one parity implementation rather than each parsing the catalogues their own way.

### FEAT-0007 · CI skeleton
- **State:** Completed · **Spec:** docs/09-ci-cd-and-releases.md · **Phase:** 0
- **Branch:** the realignment batch, then `feat/phase-0-cli` for this bookkeeping
- **Depends on:** FEAT-0006
- **Verified:** nine green `ci.yml` runs and two published releases — the run numbers are in Notes
- [x] `.forgejo/workflows/ci.yml` on the owner's machine: fmt, clippy `-D warnings`, `test --workspace --locked -j 4`, locale key parity, `cargo deny check`, release build, then `--version` and `--self-test` on the built exe — every cargo step bounded with `-j 4`
- [x] `.github/workflows/ci.yml` running the same checks on the mirror, guarded with `if: github.server_url == 'https://github.com'`
- [x] `ci.yml` does not run on `main`; documentation-only pushes do not trigger a release
- [x] Test: not applicable — a workflow is verified by a green run, recorded in Notes
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: not applicable — this item ships no user-visible behaviour
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** **This item sat `Pending` while its work was finished and its CHECKLIST row read `Completed`** — the two disagreed for most of Phase 0, which is the exact drift `task-auditor` exists to catch, and it was my oversight rather than anything about the work. The pipeline itself was built in the realignment batch and has been exercised continuously since.
  The evidence this box rests on: `ci.yml` green on runs 3, 4, 9, 10, 11, 13, 15, 17 and 19 across six branches; `release.yml` published v0.1.0 (run 14) and v0.2.0 (run 18), both then verified from a clean download by `scripts/verify-release.ps1`. Docs-only pushes to `main` stayed green and published nothing while no `Cargo.toml` existed (runs 1 and 2), which is the behaviour the third box asks for. Two release runs failed first — run 5 at the version bump with no signing key configured, run 12 at the tests step on a flaky test — and both failed **safely**, before the push and publish steps, leaving no tag and no release.
  The runner **is** this machine, so no local cargo command may run while a job is; that rule held throughout. The asset contract and the updater are Phase 9. **BUG-0001 is open against this pipeline** — the forge intermittently stops creating runs — and it is a fault in the forge rather than in these workflows, which is why it does not block this item.

### FEAT-0010 · The app icon, in every size and embedded in the exe
- **State:** Completed · **Spec:** docs/08-decisions.md (ADR-013) · **Phase:** 0
- **Branch:** feat/app-icon
- **Source:** the owner supplied the artwork and asked for it on the app, the README and the executable
- **Verified:** the generated set, the built exe's resources, and the small sizes looked at rather than assumed
- [x] `assets/icon/omnitoaster-512.png` as the master, committed as supplied
- [x] `scripts/make-icons.ps1` generating 256, 128, 64, 48, 32, 24 and 16 px PNGs and a seven-entry `omnitoaster.ico`, with a `-Check` mode and a refusal to upscale
- [x] `crates/omnitoaster/build.rs` embedding the `.ico` and the VERSIONINFO block, a no-op on non-Windows so Linux clippy still passes
- [x] README shows the icon and explains the master-and-generated arrangement
- [x] ADR-013 records the tool and why the master is raster rather than SVG, which the rule had assumed
- [x] Test: not unit-testable — verified by inspecting the artefacts, recorded in Notes
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [x] App: the exe's icon and metadata read back correctly; the small sizes inspected visually
- [x] Docs: ADR · README · rules · CHANGELOG · CHECKLIST
- **Notes:** The `.ico` holds 16, 24, 32, 48, 64, 128 and 256, the 256 entry PNG-compressed. Windows reads 16 in the tray and title bar, 32 in the taskbar, 48 in Explorer, 256 for Alt-Tab. Confirmed the embedding is verbatim rather than assumed: the 32 px extracted back out of `OmniToaster.exe` is pixel-identical to `omnitoaster-32.png`, and the PNG-compressed 256 entry is present in the binary. Properties ▸ Details now reads ProductName `OmniToaster`, FileDescription "OmniToaster — portable toast notifications", FileVersion `0.3.0`, taken from `CARGO_PKG_VERSION` so it cannot drift from the release.
  **One real quality problem, found by looking instead of assuming.** A plain Lanczos downscale to 16 px turned the artwork into a coloured blob — the card stack and the bell indistinguishable, the rays gone entirely — and 16 px is the tray and title-bar size, the one users see most. An unsharp pass on sizes at or below 32 px recovers the card edges, the bell silhouette and the rays. **16 px is still the weakest size**, because three stacked cards plus a bell and rays is a lot of detail for 256 pixels. The alternative, a cropped bell-only variant at 16 and 24, would change what the icon *is* at those sizes, so it is the owner's call and would need its own ADR.
  The exe grew from 2.68 MB to 2.90 MB, almost all of it the 256 px entry. `build.rs` needs the Windows SDK's `rc.exe`; it panics naming that requirement rather than silently producing a default-looking exe.

### FEAT-0009 · Release packaging, signing keys and release-planner tests
- **State:** Completed · **Spec:** docs/09-ci-cd-and-releases.md · **Phase:** 0
- **Branch:** feat/phase-0-foundation
- **Depends on:** FEAT-0001
- **Verified:** 2026-11-08, a signed local packaging run of 0.1.0, checked independently afterwards. `rsign verify -p keys/minisign.pub -x manifest.json.minisig manifest.json` exits 0 with "Signature and comment signature verified" and the trusted comment `OmniToaster-0.1.0-stable`, so **the committed public key and the owner's private key are a matching pair** and the key is unencrypted — an encrypted one would have hung the 60-second timeout instead. The signing ran through the `$env:OT_MINISIGN_KEY` path from the raw file contents, so the script's two-line normalisation is exercised as the forge will exercise it. All six assets were produced. `manifest.json` reads schema 1, product `OmniToaster`, version `0.1.0`, channel `stable`, tag `v0.1.0`, `min_supported_version` `0.1.0`, `data_schema` 1; both asset entries' recorded size and SHA-256 match the real files; `SHA256SUMS.txt` covers the other five files, every hash agrees, and it correctly omits itself. The zip holds `OmniToaster.exe`, `README.txt`, `LICENSE` and `CHANGELOG-0.1.0.md`. The manifest's asset URLs point at the Forgejo download path, which is right for a Forgejo release — the GitHub pipeline passes `-RepoUrl` explicitly for exactly this reason.
- [x] `scripts/build-and-package.ps1` — builds the release exe, assembles `OmniToaster-<version>-windows-x64.zip` (exe + `README.txt` + `LICENSE` + `THIRD_PARTY_NOTICES.md` + notes), writes `manifest.json`, writes `SHA256SUMS.txt` and `CHANGELOG-<version>.md`, signs the manifest with rsign, and fails if any contract member is missing. Written 2026-11-08; **parsed, never executed** — there is no workspace to build yet
- [x] `keys/README.md` — generation, where the public key is embedded, the `OT_MINISIGN_KEY` forge secret, and rotation. Written 2026-11-08
- [x] `keys/minisign.pub` — the owner generated the keypair 2026-11-08; the public half is committed. Shape verified: two lines, `untrusted comment: minisign public key`, a 56-character `RWQ…` body, and no secret material. The private half sits at `./omnitoaster-minisign.key`, which `.gitignore` covers — `git add` refuses it, confirmed, and `git status --ignored` shows it as `!!`
- [x] `THIRD_PARTY_NOTICES.md` — the packaging script copies it into the zip only `if (Test-Path)`, and it does not exist, so the 0.1.0 zip shipped without it. Harmless today because the workspace has no third-party dependencies; it must exist before the first release that does. Generate it from `cargo about` or `cargo-license` rather than by hand — 2026-11-30: generated by `scripts/make-notices.ps1` (cargo-about 0.9.3, `about.toml`, `about.hbs`): 259 crates under eight licences, each licence's text with the crates it covers; the Windows target only, no build or test dependencies, the workspace's own crates left out; `-Check` regenerates and compares, and a second run is byte-identical. The packaging script now throws without the file instead of skipping it. **Every release up to v0.33.2 shipped its zip without the notices**; the next one carries them. Not covered: the bundled pictures, sounds and JAKIM data (`assets/README.md`, Phase 9's terms check), and CI does not run `-Check`
- [x] `scripts/tests/` — Pester 5 tests for the release planner against throwaway git repositories, covering each Conventional Commit type's bump and a documentation-only push producing no release — `scripts/tests/next-release.Tests.ps1`, 40 tests: the first release, every type's bump (with a scope, with `!`, a `BREAKING CHANGE` footer), the seven no-release types, the largest bump winning, a merge commit, a documentation-only push, plain-verb subjects, the `release:` trailer, the notes' sections, the beta channel and `-Republish`. Mutation-checked on a copy: `fix` made a minor bump and `docs` made releasable fail 11 of them
- [x] Remove the `Test-Path scripts/tests` guard added to `.forgejo/workflows/ci.yml` once the tests exist — removed; the step's own fallback (skip with a warning when Pester 5 cannot be fetched) stays
- [x] Rename the forge secrets: the workflows read `OT_MINISIGN_KEY` and `OT_FORGE_UPLOAD_URL`, and the GitHub mirror `OT_SIGNING_KEY_EXTRA`. **Proven by release run 14**, which signed `manifest.json` on the runner and published v0.1.0; `scripts/verify-release.ps1 -Tag v0.1.0` then verified that signature against the committed public key from a clean download
- [x] Test: `pwsh -c 'Invoke-Pester scripts/tests'` green (2026-11-30: 40 passed, Pester 6.2.0); `scripts/build-and-package.ps1` produces the full asset set and `scripts/verify-release.ps1` accepts a published release. **Two of the three now hold:** packaging produces the full set, and `verify-release.ps1 -Tag v0.1.0` passed against the real published release — downloaded anonymously, signature verified against `keys/minisign.pub`, every size and SHA-256 matched. The box stays unticked **only** because `scripts/tests/` does not exist. The script's "`--self-test` OK" line **was** a false positive from v0.1.0 to v0.2.0 — the flag was unimplemented, so it was ignored and the exe exited 0 for the wrong reason. FEAT-0006 fixed it, and `verify-release.ps1 -Tag v0.3.0` now prints the six check lines inside its own output, so that line means what it says
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-11-30: fmt · clippy · 736 tests, none failed · deny · self-test, with no OmniToaster copy running. A first run had 10 single-instance tests refused by the owner's installed copy, which held the instance lock
- [x] App: not applicable — this item ships no user-visible behaviour — a local packaging dry run (`-Version 0.33.2 -SkipSign`) built the zip with `THIRD_PARTY_NOTICES.md` in it beside the exe, `README.txt`, `LICENSE` and the notes
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — `docs/09` (the pipeline's Pester step, the tests behind the bump table, the notices) · `.claude/rules/build-and-run.md` and `testing.md` · CHANGELOG · GOTCHAS (three entries); README and CHECKLIST: nothing
- **Notes:** Filed 2026-11-08 during the scaffolding realignment, when both `release.yml` files called `scripts/build-and-package.ps1` and referenced `keys/README.md` while neither existed. Both were written the same day and are ticked above; they are **parsed, not executed**, because there is no workspace to build until FEAT-0001. What is still open is `keys/minisign.pub`, the Pester tests, and the forge secret rename. **Now confirmed, and `Blocked` on the owner.** The prediction came true the moment FEAT-0001 merged: release run 5 on `main` failed. Before FEAT-0001 the release job's "Plan the release" step short-circuited on `if (-not (Test-Path Cargo.toml))` and emitted an empty version, so every later step skipped and a docs push to `main` stayed green. A `Cargo.toml` now exists and a `feat:` commit is in history, so the planner computes a minor bump to `0.1.0` and the job proceeds to the signing step, which throws because `OT_MINISIGN_KEY` is unset and `keys/minisign.pub` is absent. The failure was contained: it dies before the push and publish steps, so **no tag was pushed, no release was created, and `main` is untouched** at `71a5ac3` — verified with `git ls-remote --tags` (empty), the releases API (0 releases) and a remote/local `main` comparison. There is no tag yet, so **every further push to `main` will re-attempt `0.1.0` and fail the same way** until two things the owner must do themselves are done: generate the minisign keypair (`rsign generate --unencrypted`, per `keys/README.md`) and commit `keys/minisign.pub`, then set the `OT_MINISIGN_KEY` secret on both forges, along with `OT_FORGE_UPLOAD_URL` and the mirror's `OT_SIGNING_KEY_EXTRA`. **I did not generate the keypair:** a release signing key is the owner's to create and hold, and nothing should ever put its private half where an agent has handled it. `.forgejo/workflows/ci.yml`'s Pester step was unguarded and would have failed the very first branch push; it is guarded now, and this item removes the guard. The asset names are a contract the updater reads — see `docs/specs/updater.md` and ADR-010; renaming one needs a new ADR.

---

## Backlog

### BUG-0029 · The app stops answering once a toast shows or Settings is closed: the tray's Open Settings, Test Toast and Quit do nothing
- **State:** In-Progress · **Spec:** docs/specs/toast.md · docs/specs/tray-and-settings.md · `.claude/rules/threads-and-scheduling.md` (The UI thread never blocks)
- **Branch:** fix/toast-hang-win10 (v0.34.4, the wrong cause), fix/frames-stop-when-parked (the real one)
- **Source:** the owner, 2026-12-16, on a Windows 10 PC running v0.34.3: double-clicking the tray icon or choosing Open Settings did nothing, nor did Test Toast or Quit; it starts after a toast shows. That PC's log has the scheduler firing reminders at 05:02 and 05:12 and no "became a toast" line for either, so the UI thread had stopped; the worker was then ended with exit code 1 and no error logged (what Task Manager's End Task leaves)
- [x] Test first: a hidden top-level window owned by another thread of the process, which does not pump messages, must not stop `toast_window::set_shape` from returning — `a_window_another_thread_owns_and_does_not_pump_cannot_stop_a_toast` (`ot_platform::toast_window`). Seen failing first with the thread check switched off: `set_shape` was still waiting after 3 s; with it, the test passes in 0.01 s. It reproduces on Windows 11, so it does not need the Windows 10 PC
- [x] Fix: the window search in `ot_platform::toast_window` looks only at windows the calling (UI) thread owns, so it never sends `WM_GETTEXT` across threads — `visit` compares the owning thread `GetWindowThreadProcessId` returns with `GetCurrentThreadId` before it reads a title; this also covers the prefix sweep `make_unobtrusive` runs every frame
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-12-16, with the owner's installed copy stopped (it holds the single-instance name, and ten tests failed on `AlreadyRunning` while it ran): fmt and clippy clean, deny ok (after BUG-0030), self-test 6 checks ok. **The workspace tests did not pass clean:** two full runs each gave 753 passed, 1 failed, 6 ignored (`--no-fail-fast`), the failure both times `prayer_pane::tests::the_zone_rows_are_formatted_once_per_query_and_language_not_each_frame`, which then passed in three `-p ot-ui` runs, two filtered workspace runs and two more `-p ot-ui` runs on the workspace build. It reads the process-wide language twice and expects it unchanged, while other tests in the same binary (`reminder_toast.rs`, `announcement.rs`) call `ot_i18n::init` with a language of their own — a race in test code this branch does not touch; whether it also fails on `main` was not run. Ticked on CI: run 203 (`ci.yml`, https://git.zacx.net/owner/omni-toaster/actions/runs/203) passed the whole gate on 2a22362
- [ ] App: `--data-dir ./tmp-data` — fire a toast, then use the tray's Open Settings, Test Toast and Quit; **on the owner's Windows 10 PC**, since this PC is Windows 11 and does not show the hang. *Made here, on Windows 11, 2026-12-16:* a debug `--worker --test-toast` on a scratch folder showed four toasts and stayed responding; read while they were up, the three sample toasts' windows were found and shaped on the UI thread — `WS_EX_TOOLWINDOW` and `WS_EX_NOACTIVATE` set, the rounded and pill toasts carrying a region and the rectangle none — so the narrower search still finds every toast. **Not made:** the tray clicks (not reachable from here, `docs/GOTCHAS.md` → Tray) and anything on Windows 10
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — `docs/specs/toast.md` (how the window is found), CHANGELOG, GOTCHAS (egui and Toast Rendering). No README or CHECKLIST: no feature or phase changes
- [x] **Second round, 2026-12-16 — the owner's dump of a stalled v0.34.4 on Windows 11** ("even running on windows 11 also cannot open setting via system tray"): read without a debugger (thread list, modules, `Memory64ListStream`, stacks against export tables). The UI thread was idle in winit's `MsgWaitForMultipleObjectsEx` with the handle array `[null]` — an infinite wait, no frame scheduled — and blocked on nothing; one `RedrawWindow(RDW_INTERNALPAINT)` sent to the parked Settings window from outside brought it on screen at once, the queued Open Settings handled. So the freeze is eframe losing the frame that asks for the next, not a blocking call, and the v0.34.4 change above did not cure it
- [ ] Reproduce on a scratch copy — **not made:** four debug runs closing Settings while sample toasts animated kept their frames, and an injected tray double-click (message 6002, `WM_LBUTTONDBLCLK`) opened Settings every time. The owner's stall followed sound previews and a toast's Dismiss on the release build; this PC has no sound output. The fix is therefore guarded by its own tests and a forced stall, not by the natural one
- [x] Fix: `ot_ui::frame_watch` — a `frame-watch` thread notes each frame's time and, after a second with none, asks for a repaint through egui and through Windows (`ot_platform::window_park::PaintRequest`, `RedrawWindow` with `RDW_INTERNALPAINT`, the request proven on the owner's copy), logging each stall once
- [x] Test: `frames_that_stop_are_woken`, `frames_that_keep_coming_are_left_alone`, `dropping_the_watch_stops_it` (`ot_ui::frame_watch`). A window cannot be opened in a test, so that the wake restarts eframe is the App box's
- [x] Gate (second round): fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-12-16, the owner's copy stopped: fmt and clippy clean, 757 passed, 0 failed, 6 ignored (`--no-fail-fast`), deny ok, self-test 6 checks ok
- [ ] App (second round): `--data-dir ./tmp-data` on Windows 11, 2026-12-16, debug `--worker --test-toast`: parked with frames running, no watch warning; the injected double-click opened Settings; the UI thread suspended for 2 s from outside → one `the window had stopped running frames; it was asked to paint since_ms=1083`, after which frames ran and the double-click opened Settings again — that shows detection and logging only, since the 120 ms request was still pending. **The dump's state, on purpose** (a throwaway edit: `update()` skips its `TRAY_POLL` request while a marker file exists; reverted): without the watch the parked copy used 0 ms of UI-thread CPU and ignored the injected double-click, Settings left at −32000 — the dump exactly; with the watch, the same double-click with the marker gone opened Settings. **The tray menu held open** (`WM_RBUTTONUP` injected, `#32768` up for 4 s, then `WM_CANCELMODE`): no crash, one expected watch line, the double-click opened Settings, in five runs with the watch; without the watch one run of six ignored a double-click 2 s after the menu closed and four careful runs did not, so the menu is not shown to be the trigger. **Not made:** recovery from the natural stall (not reproduced here) and anything on the Windows 10 PC — both are the owner's, on the release that carries this
- [x] Docs (second round): `docs/specs/tray-and-settings.md` (the watch), `docs/03-architecture.md` (the thread), GOTCHAS (the earlier entry corrected; the lost frame and how the dump was read), CHANGELOG
- **Notes:** The "Cannot create transparent window" lines eframe logs are not this bug: one comes with every toast window, and the window is created anyway (ADR-016). The cause is inferred, not caught in the act: `GetWindowTextW` on a window of this process that another thread owns sends it `WM_GETTEXT` and waits for that thread to take it, and the toast search read the title of every window in the process, hidden ones included, on a new toast's first frames. Which thread on the Windows 10 PC owns such a window has not been seen.

### BUG-0030 · `cargo deny check` fails on three new serde_json advisories and five yanked crates
- **State:** Completed · **Spec:** `.claude/rules/testing.md` (why `cargo deny check` is in the gate)
- **Branch:** fix/toast-hang-win10
- **Source:** found on 2026-12-16 by the gate run for BUG-0029; nothing on the branch caused it — the RustSec database moved
- [x] Patch bumps only: serde_json 1.0.154 → 1.0.157 (RUSTSEC-2026-0649, -0650, -0659), and the yanked pin-project-lite 0.2.17 → 0.2.19, owned_ttf_parser 0.25.1 → 0.25.3, serde / serde_core / serde_derive 1.0.229 → 1.0.230, and ab_glyph 0.2.32 → 0.2.33, because ab_glyph 0.2.32 reads a field owned_ttf_parser 0.25.3 made private and stopped compiling; `THIRD_PARTY_NOTICES.md` regenerated with `scripts/make-notices.ps1` — `cargo deny check`: advisories ok, bans ok, licenses ok, sources ok
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — the same runs as BUG-0029's, on the bumped lock file, with the same one failing test locally; CI run 203 passed the whole gate
- [x] Docs: CHANGELOG, GOTCHAS (the ab_glyph break). No spec, README or CHECKLIST: nothing a user sees changes
- **Notes:** **Not reachable in this code**, checked rather than assumed: nothing in the workspace uses `serde_json::value::RawValue` (RUSTSEC-2026-0649, -0650) or deserializes into a map with a `bool` key (RUSTSEC-2026-0659) — a grep for `RawValue`, `raw_value` and `bool`-keyed maps over `crates/` finds none. The bump is to keep the gate and CI green, not because a vulnerability shipped.

### BUG-0025 · The log grows by about a quarter of a megabyte for every spoken announcement, and an imported sound's full path is written to it
- **State:** Completed · **Spec:** docs/specs/supervisor.md §6 (Logging) · `.claude/rules/security.md` (Logs and crash reports)
- **Branch:** fix/log-and-sound-findings
- **Source:** found on 2026-12-01 while working BUG-0024 (the sound that went silent), in the owner's installed copy's log
- [x] Test first: what the player logs for a `Clip::Speech` is short and holds none of its bytes, and what it logs for a `Clip::File` is not an absolute path — today `tracing::info!(?clip, "playing a clip")` prints the derived `Debug`: every byte of the speech as a number, and the file's whole path — `what_is_logged_of_a_clip_holds_neither_its_bytes_nor_its_folders` (`ot_media::player`): a 100,000-byte speech clip prints as `Speech(100000 bytes)`, an imported clip under `C:\Users\someone\…\assets` as `File(0a1b2c.mp3)`. Run and seen failing first — its failure message was 294 KB of numbers, which is the bug
- [x] Fix in `ot_media::player`: a hand-written `Debug` (or a small display used only for logging) for `Clip` — `Speech(<n> bytes)`, and for `File` the file's name, which is the content hash the asset store gave it — at both `tracing` call sites (`playing a clip`, `a clip could not be played`) — `Clip` no longer derives `Debug`; a hand-written one prints the kind, a speech clip's size and an imported clip's file name. Both log sites use it unchanged, and so does anything else that ever prints a clip
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-12-01, on the batch's final code (all four fixes together): fmt and clippy clean, 753 passed, 0 failed, 6 ignored (`--no-fail-fast`), deny ok, self-test 6 checks ok
- [x] App: `--data-dir ./tmp-data` — let one announcement be spoken (or its voice fallback) and play an imported sound from Settings ▸ Libraries ▸ Audio: each `playing a clip` line in the day's log is under 200 characters and names no drive — **not made.** It needs a clip that plays — the line is written when the output has opened — and this PC had no sound output from the time the fix was built (18:10 to 18:30 on 2026-12-01: `GetDefaultAudioEndpoint` found none). What the line holds is what the test asserts **Made on 2026-12-02, in the owner's installed copy rather than a scratch one** (v0.34.3 from 22:46 on 1 December; its log's sound lines only): nine spoken announcements, each `playing a clip clip=Speech(<59,246 to 67,406> bytes)`; a prayer's imported sound, `clip=File(363556fb…9dce.mp3)` — the asset store's hash name, no folder; and `clip=Chime` seven times. The longest line in that day's log is 230 characters, where the day before had lines of 259,713, and the file is 20 KB against 3.6 MB. The imported sound was played by a prayer firing, not by the Play button in Libraries ▸ Audio; it is the same clip and the same log line
- [x] Docs: spec · README + README.ms · CHANGELOG · CHECKLIST · GOTCHAS — `docs/specs/supervisor.md` §6, GOTCHAS (Audio and Speech), CHANGELOG. No README: nothing a user does changes
- **Notes:** Measured on the owner's copy, sound lines only: the two longest `playing a clip clip=Speech([…])` lines on 30 November were 255,138 and 259,713 characters; the day's log was 3.6 MB, and 5.9 MB the day before, against 5 KB to 40 KB on the days before the 29th. Fourteen days of that is kept, and a crash report copies the last 200 log lines, so one report could carry megabytes of it. The path half is the rule in `docs/specs/supervisor.md` §6: "a file path from a user's import … is logged as a relative path, not an absolute one". Related: BUG-0028, the same rule broken by the supervisor's start line. **Reviewed** (`rust-reviewer`) with the rest of the batch before the commits. A crash report copies the last 200 log lines whole, with no cap on a line's length; that is left, since no line is long any more.

### BUG-0026 · Nothing tells the user that there is no sound output
- **State:** Completed · **Spec:** docs/08-decisions.md ADR-022 ("logged, reported by `has_no_device`, and silent") · docs/specs/announcements.md §5 ("No fallback is silent") · `.claude/rules/ui.md` (States)
- **Branch:** fix/log-and-sound-findings
- **Source:** found on 2026-12-01 while working BUG-0024 (the sound that went silent)
- [x] Spec first, since ADR-022 says "reported" and not where: say in `docs/specs/announcements.md` and `docs/11-prayer-and-azan.md` §9 where the user reads it — proposed: the status line of the pane whose button was pressed (Play Sound in Prayer, Reminders and Libraries; Preview Toast), and the Announcements status in place of "spoken"; nothing for a sound that fires by itself, beyond the log — `docs/specs/announcements.md` §5 and `docs/11-prayer-and-azan.md` §9, and ADR-022's amendment: a sound someone asked for with a button is told in the window's status line; an announcement in its pane's own line; a sound that fires by itself in the log only
- [x] Test first: with a player whose output cannot be opened (the test seam BUG-0024 added), an announcement's status is the no-output sentence, not `announce-status-spoken`; and Play Sound leaves the note in its pane — `a_sound_with_no_output_is_told_where_it_was_asked_for_and_not_before_the_answer` (`ot-ui`, the decision alone: nothing while a clip is starting, the status line for a button's sound, the pane's line for an announcement, nothing for a sound that fired by itself, nothing when it was heard) and, in `ot_media::player`, `a_clip_counts_as_playing_from_the_moment_it_is_asked_for`, which also asserts that each clip that finds no output is counted once. **Not tested:** that each button sets its flag — the window cannot be built in a test; the App box covers two of them
- [x] Fix: `Player::has_no_device()` is read where the user started the sound — it has no caller today — after the audio thread has answered, not in the same frame as `play()`; one Fluent key (sentence case) in both locale files, used by each of those places — `Player::unheard()` counts clips that found no output and `Player::is_starting()` says whether an answer is still due; the window asks both every frame (`note_unheard_sound`) and, once per answer, sets the status line to `error-no-sound-output` if a button asked (Play Sound and Preview Toast in Prayer and Weather, Play in Libraries ▸ Audio) and rewrites the Announcements line if a spoken announcement did. `has_no_device()` is still not read; the count replaces it for this
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-12-01, on the batch's final code (all four fixes together): fmt and clippy clean, 753 passed, 0 failed, 6 ignored (`--no-fail-fast`), deny ok, self-test 6 checks ok
- [x] App: `--data-dir ./tmp-data` at a moment this PC has no sound output (it had none at 16:31 on 2026-12-01, and all three back by 16:45; if none can be had, say so here and leave the box open): Play Sound in Settings ▸ Prayer and a spoken announcement each say there is no output, in English and Malay, Dark and Light; with an output present neither says it — debug build, scratch folder, 2026-12-01 18:14, with no sound output on this PC. **English, Dark:** Play Sound in Settings ▸ Prayer → the status line read "No sound output could be used, so the sound was not played."; Speak Now in Settings ▸ Announcements → the line under it read the same sentence, not "Spoken by Microsoft David". **Bahasa Melayu, Light:** Play Sound → "Tiada output bunyi yang dapat digunakan, jadi bunyi itu tidak dimainkan.", in the danger colour, whole on a 896-pixel window. **Not made: "with an output present neither says it"** — no output came back while this was being checked — nor the Weather pane's and the Libraries' buttons, nor Malay in Dark and English in Light. *2026-12-02, v0.34.3's code, scratch folder, again with no output:* Preview Toast in Settings ▸ Prayer put the same sentence in the status line. An output was waited for twice, twenty minutes in all with the scratch copy up, and none appeared, so "with an output present" is still not made **"With an output present" made on 2026-12-02 at 08:36 and 08:41**, same build: Play Sound in Settings ▸ Prayer, with `playing a clip clip=AzanSubuh` in the log, left the status line at "Ready."; and in Bahasa Melayu, Speak Now with the speech clip played left it at "Sedia." and put no output sentence under the button. **Not made:** Speak Now in Bahasa Melayu with no output (its sentence was seen in Malay under Play Sound, and under Speak Now in English); the Weather pane's and the Libraries' buttons (a fresh scratch folder has no weather sound and no library sound to play); Malay in Dark and English in Light for the no-output sentence
- [x] Docs: spec · README + README.ms · CHANGELOG · CHECKLIST · GOTCHAS — the three spec places above, CHANGELOG (the fix and the new key), CHECKLIST's Audio playback row. No README: it is a sentence the app says when a sound fails, not a feature to describe
- **Notes:** Today the only trace is the log's `no audio output could be opened`, and the Announcements pane says "Spoken with <voice>" whatever happened. Assumed: a status line, not a toast — a toast about a sound that could not be played, on a machine being used for something else, is noise. Depends on nothing; easier after BUG-0027, which touches the same flag's timing. **Reviewed** (`rust-reviewer`) with the rest of the batch before the commits. The first version told the status line of every unheard clip, including a prayer's sound firing at night, against this item's own words; the review caught it, and the flags are what narrowed it. **Known and left:** the chime that stands in for a missing voice does not rewrite the line (it would replace the hint to install a voice); if an announcement and another sound are both waiting for an answer and only the other one fails, the announcement's line is rewritten anyway (one count, not one per clip); and the log still says `the announcement is spoken` before the answer is in, followed by the warning.

### BUG-0027 · An announcement can replace an Azan that started a moment before it
- **State:** Completed · **Spec:** docs/specs/announcements.md §7 ("When Azan and an announcement collide, the announcement is dropped") · **Phase:** 7
- **Branch:** fix/log-and-sound-findings
- **Source:** found on 2026-12-01 while working BUG-0024 (the sound that went silent), by the review of its fix; not reproduced
- [x] Test first: `play(Azan)` and, at once, the question the announcement asks — `is_playing()` — must answer yes. Today it answers no until the audio thread has taken the command off its channel, opened the output and published the flag; `drain_fires` and `drain_announcement_notes` run one after the other in the same frame (`settings_window.rs`), so a prayer and an announcement due together always meet this — `a_clip_counts_as_playing_from_the_moment_it_is_asked_for` (`ot_media::player`): with an output that takes 400 ms to answer, `is_playing()` is true the moment `play()` returns, and false again once the answer is that nothing could be opened. Run and seen failing first
- [x] Fix in `ot_media::Player`, not in the caller: `play()` marks the player busy as it sends the command, and the thread clears it when the clip ends, fails to open, or is stopped — so `is_playing()` is true from the moment something was asked to play — `Shared::asked` counts clips asked for and not yet answered: `play()` adds one as it sends the command, the thread takes one off after it has published `playing` for that clip, and `is_playing()` is `is_starting() || playing` — so there is no moment between the two when neither says so. Nothing in `settings_window.rs` changed for this
- [x] Check the other reader: the `NoVoice` branch plays its chime only when nothing is playing, and has the same gap — the `NoVoice` chime reads the same `is_playing()` and is covered by the same change; there is no third reader
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-12-01, on the batch's final code (all four fixes together): fmt and clippy clean, 753 passed, 0 failed, 6 ignored (`--no-fail-fast`), deny ok, self-test 6 checks ok
- [x] App: `--data-dir ./tmp-data` — a prayer time planted on the minute an announcement is due (a cache row, as for FEAT-0097's check), announcements every minute or hour as the pane allows: the Azan plays to its end, the log says the announcement was dropped because something is playing, and the Announcements status says so. In English and Malay — **not made.** It needs an Azan that is actually playing, and this PC had no sound output from the time the fix was built (18:10 to 18:30 on 2026-12-01); nor on 2026-12-02 from 07:35 to 07:59, when a scratch copy was kept up for it **Made on 2026-12-02 at 08:40 and 08:44**, when the outputs were back: debug build of v0.34.3's code, scratch folder, Kuala Lumpur, a cache row planted with Dhuhr on the minute and a custom announcement time on the same minute. **English:** `playing a clip clip=Azan` at 08:40:00.151, then `an announcement was dropped: something is playing (the Azan wins) text="It is now 08:40."` at .216, and the Announcements pane read "An announcement was dropped: something is playing." **Bahasa Melayu, and the very case:** `a prayer became a toast prayer="dhuhr"` at 08:44:00.0794 and the announcement dropped at .0795 — in the same frame, 43 ms *before* the audio thread's `playing a clip clip=Azan` at .122, so while the Azan had only been asked for; the pane read "Pengumuman digugurkan: ada sesuatu sedang dimainkan." In neither run did anything play over the Azan, and no output error was logged. **Not as written:** the Azan was not left to its end — the copy was stopped about half a minute in, to spare the owner the rest
- [x] Docs: spec · README + README.ms · CHANGELOG · CHECKLIST · GOTCHAS — `docs/specs/announcements.md` §7, GOTCHAS (Audio and Speech), CHANGELOG. No README: the rule was already there
- **Notes:** The same-frame case existed before BUG-0024; that fix made the gap a little longer, because every `Play` now opens an output before the flag is published. Whether it has ever been heard to happen is not known: JAKIM's times rarely fall on the hour, but a reminder's sound and an announcement can. Out of scope: mixing the two, or queueing the announcement — the spec says it is dropped. **Reviewed** (`rust-reviewer`) with the rest of the batch before the commits. Five older player tests waited for `is_playing()` to mean "the output is open"; they now wait for the thread's answer (`started`), which is at least as strict, and one fixed 400 ms sleep became a wait. **Seen in the review and left:** two announcements arriving in one frame — the second is now dropped as "something is playing" where it used to replace the first; the spec says dropped, and the service does not send two together.

### BUG-0028 · A crash report carries the program's full path, which is outside the data folder
- **State:** Completed · **Spec:** docs/specs/supervisor.md §5 (Crash capture) · §6 (Logging) · `.claude/rules/security.md` (Logs and crash reports) · **Phase:** 8
- **Branch:** fix/log-and-sound-findings
- **Source:** seen on 2026-12-01 in a crash report written during BUG-0022's check
- [x] Test first: a crash report built from log lines that include the supervisor's start line holds no absolute path that is not under the data folder — today the line `the supervisor started exe=<drive>:\…\OmniToaster.exe` goes into it whole — `a_crash_report_does_not_name_the_folder_the_program_is_in` (`ot_core::logging`): a report whose log tail holds a start line naming this test's own exe in full does not hold the exe's folder, holds `<app>`, and keeps the file's name. Run and seen failing first
- [x] Fix where it is written, not where it is read: `supervisor.rs` logs the exe's file name (or the path relative to the data folder's parent) instead of `exe.display()`; and decide whether the report's redaction of the data root (`ot_core::logging`) should also cover the folder the exe is in, which is the data folder's parent and is not covered now — both. `supervisor.rs` logs the exe's file name (`exe="OmniToaster.exe"`); and `logging::redact` replaces the folder the program is in with `<app>` after replacing the data root with `<data>` — the data root first, since it is usually inside that folder
- [x] Look for the same thing elsewhere: every `tracing` call in `crates/omnitoaster` and `ot-platform` that formats a path with `display()` — list them in Notes and fix those that leave the data folder — listed in Notes; none of the others names a folder of the user's outside the data folder
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-12-01, on the batch's final code (all four fixes together): fmt and clippy clean, 753 passed, 0 failed, 6 ignored (`--no-fail-fast`), deny ok, self-test 6 checks ok
- [x] App: `--data-dir ./tmp-data --panic-once` through the supervisor — open the report under `logs/crash/` and read every line of it for a drive letter; then the day's log for the same — debug build through the supervisor, scratch folder, 2026-12-01 18:15, `--panic-once`: the worker panicked once and was restarted; both reports (`logs/crash/<time>.txt` from the panic hook and `supervisor-<time>.txt`) were read whole — no line with a drive letter in either; the log tail in them reads `data_dir=<data>` and `the supervisor started exe="OmniToaster.exe"`. In the day's log the start line names the file only; the supervisor's `report=` line still gives the report's own path, which is inside the data folder
- [x] Docs: spec · README + README.ms · CHANGELOG · CHECKLIST · GOTCHAS — `docs/specs/supervisor.md` §5, `docs/06-security-and-privacy.md` (Security review table), GOTCHAS (Tray, Startup and Supervisor), CHANGELOG. No README: nothing a user does changes
- **Notes:** `.claude/rules/security.md`: a crash report holds "no file paths outside the data folder"; `docs/specs/supervisor.md` §5 says the same. The report's last 200 log lines are where it gets in. The path names the folder the owner keeps the app in, which on many machines includes the Windows user name. Assumed: the daily log is in scope too, since the report is built from it. Out of scope: the minidump. **Reviewed** (`rust-reviewer`) with the rest of the batch before the commits. **The other places a path is formatted into the log**, all left as they are: the data folder's own path at start (`ot_core::logging`, `data_dir=`), a locale override's path (`ot-i18n`), a thumbnail's cache path (`ot-store::assets`) — each inside the data folder, so `<data>` in a report; the two system font files (`settings_window.rs`), which are Windows' own; and `ot-update::swap`'s "stuck" messages, which name the program and its `.old` on purpose, to tell the user what to rename — `<app>` in a report. In the daily log itself the paths under the data folder stay absolute; the log lives in that folder. **Not checked:** a copy whose `--data-dir` is somewhere other than beside the exe, in the app (the redaction handles each folder on its own, by reading the code).

### BUG-0024 · Every sound goes silent while a video streams, and sometimes stays silent until a restart
- **State:** Completed · **Spec:** docs/08-decisions.md (ADR-022) · docs/11-prayer-and-azan.md §9 · docs/specs/announcements.md §7
- **Branch:** fix/sound-output-reopens
- **Source:** the owner, 2026-12-01: while watching iQIYI, Netflix and others (some in a browser, some in the services' own apps) the toasts still appear but no sound plays — prayer, reminder, weather, announcement. The output device does not change. Afterwards the sound sometimes comes back by itself and sometimes only after OmniToaster is restarted
- [x] Cause, with evidence: what the player does with its output device, and what the audio library does when Windows takes the stream away — read, not reproduced. `ot_media::player::run` opened `open_default_sink()` on the first clip and kept that one stream for the life of the app; nothing ever reopened it. In `cpal` 0.18.2 (`host/wasapi/stream.rs`) an output whose device is invalidated or removed reports the error once and **ends its thread**; `rodio` 0.23.0's default error callback is `eprintln!` (its `tracing` feature is off), and the windowed exe has no stderr. So after that the player logged "playing a clip" into a stream nothing rendered, and a clip left on it never drained, so `is_playing()` stayed true. The owner's own log (sound lines only) has `no audio output could be opened error=Could not find any output device` five times in two days, each the first clip after a start — the case that heals by itself, since nothing had been opened yet. **And this PC's outputs come and go:** on 2026-12-01 Plug and Play showed three sound outputs present earlier in the afternoon and none at 16:31, when Windows had no default output at all (`GetDefaultAudioEndpoint` → not found; every render endpoint "not present"). Which event the owner's video players cause — the device held exclusively, a format change, or the outputs going away — was not established then. **Established on 2026-12-02, from the owner's answers and the PC's own state:** the videos are watched on *another device*, and for as long as they are, this PC has no sound output at all — its three outputs (Speakers MU900, the USB sound device, the LU28R55 monitor's audio) were present at 07:14, absent from about 07:35 and back by 08:36, the window in which the owner says a video was playing on the other device, with the monitor on throughout. How the outputs are shared between the two is not known here. So the silence *during* a video is not the app's to cure — Windows has nothing to play on — and what was the app's fault is the silence *afterwards*, when the outputs were back and the old player went on using the stream that had died
- [x] Fix: every clip opens the sound output anew, and an output that fails is logged, dropped and no longer counted as playing — `player::run` drops the output before and opens one for each `Play` (`open_default`: the default device, then any other that opens, as `rodio` does, with an error callback that logs through `tracing` and sets that output's own flag). On the flag the thread looks at the clip: moved since the last look → the output plays on (Windows only chose another default device) and the flag is cleared; stood still → the output and the clip are dropped; nothing playing → the idle output is closed. `log_on_drop(false)`, since each output is now dropped on purpose. The public API is unchanged; `Player::start_with` and the `Output`/`Open` types exist so a test can give the thread an output with no device behind it
- [x] Test: a second clip opens a second output; an output that reports a failure stops being busy, and the next clip opens another — `every_clip_opens_the_output_anew`, `an_output_that_fails_is_no_longer_playing_and_the_next_clip_opens_another` (both run and seen failing on the test seam with the old open-once behaviour) and `an_error_from_an_output_that_plays_on_does_not_stop_the_clip`, added after the review. They run the real thread on an output that is a bare mixer, unread (dead) or read by a thread (alive); run three times in a row, green each time. Not reached by any test: `open_default` itself — that both of its branches carry the callback — which needs a device
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-12-01, on the final code: fmt and clippy clean, 749 passed, 0 failed, 6 ignored (`--no-fail-fast`), deny ok, self-test 6 checks ok. An earlier run failed clippy on a test helper's type (`type_complexity`) — the same slip as BUG-0023's, an hour apart
- [ ] App: `--data-dir ./tmp-data` — several sounds in a row each open the output (the log says so) and are heard; then, by the owner, with a video streaming: a sound is heard, or its failure is in the log, and sounds are back without a restart once the video stops — **not made.** Debug build, scratch folder, 2026-12-01 16:31: Play Sound and Stop in Settings ▸ Prayer three times gave three `no audio output could be opened error=Could not find any output device` lines, one per press — each clip did try to open an output — because Windows had no sound output present at that moment. That run was of the first version of the fix (before the review's change). At 16:45 the outputs were back, and the final build did the same three presses with `playing a clip clip=AzanSubuh` and `the clip was stopped` three times each, about two seconds apart, each on an output opened for it, and no error line. **Not checked: that any of it was heard**, an output taken away while the app runs, and a video streaming — the check that matters, which is the owner's, on a build with this fix
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — ADR-022's amendment (`docs/08-decisions.md`), `docs/11-prayer-and-azan.md` §9, `docs/specs/announcements.md` §7, GOTCHAS (Audio and Speech), CHANGELOG (Fixed), the CHECKLIST's Audio playback row. Neither README says how the output is opened, so neither changes
- **Notes:** **Closed by the owner, 2026-12-02, with the App box left open** — the sound was heard after a restart on v0.34.3; the outputs leaving and returning while the copy runs, with a sound heard afterwards and no restart between, was not seen in the app or in a log. What follows is the record up to that close. **State stays In-Progress until the owner has heard it** — which now means one thing: with the installed copy running, the outputs leave and come back, and the next sound is heard (or its `playing a clip` line follows a `no audio output could be opened` line with no restart between them). During the video itself nothing can be heard on this PC; since BUG-0026 a button's sound says so. **The owner, 2026-12-02 about 09:20: "now, its ok."** The installed copy (v0.34.3) had been started at 09:17 and its log has one clip played 81 seconds later, with the outputs present. That is a sound heard after a restart; the cycle this box asks for — the outputs leaving and returning *while the copy runs* — had no chance to happen in those three minutes and is not in any log yet. *2026-12-02, from the installed copy's log, v0.34.3 overnight:* seventeen clips were played between 23:00 and 07:02, each on an output opened for it, with no `no audio output could be opened`, no `the audio output reported an error` and no `stopped working` line. That shows the new path runs for hours without failing; it does not show a video streaming, nor that anything was heard. **Reviewed** (`rust-reviewer`) before the commit; it found one real defect in the first version — every error from the output was treated as its end, but `cpal` reports a change of default device through the same callback, with the same kinds, and plays on, so an Azan would have been cut the moment headphones were connected — fixed by judging on whether the clip moves; it also found the first test's last assertion could not fail (fixed) and a dropped error (now logged). **What this cannot fix:** while no sound output exists, or another program holds the device exclusively, nothing can be played; the log now says so for every clip. **Seen and left:** `Player::has_no_device` has no caller, so the user is never told there is no output (ADR-022 says it is "reported"); `drain_announcement_notes` reads `is_playing()` before the audio thread has published it, a gap that existed and is a little wider now that every `Play` opens an output; and every spoken announcement writes about 255 KB to the log — the whole clip as numbers, from `tracing::info!(?clip, …)` — which made the owner's log 5.9 MB on 29 November. None has an item yet. The Opus advisor was not available in this session.

### BUG-0023 · From 1 December no JAKIM times can be fetched: e-Solat refuses a range that runs into the next year
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §4 · docs/08-decisions.md (ADR-018) · **Phase:** 5
- **Branch:** fix/esolat-year-end
- **Source:** found on 2026-12-01 while retaking the Prayer screenshots on v0.34.0: a fresh scratch copy with Kuala Lumpur set showed "Calculated (fallback, approximate)" and its log said `e-Solat answered HTTP 500`
- [x] Reproduce: the app's own request (`period=duration`, POST, `datestart=<today>&dateend=<last day of next month>`) sent by hand for `WLY01` on 1 December, beside the same request cut at 31 December and one for January alone — 2026-12-01, `User-Agent: OmniToaster/0.34.0`: `2026-12-01`–`2027-01-31` is **HTTP 500**, and so are `2026-12-01`–`2027-01-01` and `2026-12-20`–`2027-01-10`; 1–31 December answers 31 days and 1–5 January 2027 answers 5. In the app (v0.34.0's code, scratch folder, Kuala Lumpur, online): "Calculated (fallback, approximate)" and the log's `the prayer fetch failed zone="WLY01" error=e-Solat answered HTTP 500 failures=1 retry_in_secs=60`
- [x] Cause, with evidence: what e-Solat answers to which range, and why the Phase 5 spike did not see it — it depends on whether JAKIM has published the next year **for that zone**. The same day `SGR01` answered `2026-12-01`–`2027-01-31` with `OK!` and the days to 31 December, and January alone with `NO_RECORD!`; `WLY01`, `JHR01`, `KDH01`, `PNG01`, `SBH07` and `SWK08` all had January 2027, and `WLY01` refused the range. So: next year unpublished, a range across the year's end stops at 31 December; published, it is HTTP 500 with an HTML body. The spike (20 and 26 November) ran while no zone had 2027, saw only the first, and ADR-018 and `fetch::range` were built on it. Four captures kept: `crates/ot-prayer/tests/fixtures/esolat-2026-12-01/`
- [x] Fix: no request crosses a year's end. `fetch::range` stops at 31 December, and in December the service asks for January in a second request, looking again daily while that one has nothing or fails — `ot_prayer::fetch::range` (to 31 December when next month is January) and the new `fetch::next_year` (that January, `None` outside December); `ot_ui::prayer_service::Engine::fetch_now` makes the second request after the first is stored: an answer is stored and the next check is the sooner of the two answers' (weekly when both are whole), `NO_RECORD!` (logged at info) or any failure (logged at warn) makes it a day and counts as no failure, a cancel stops. The chain's own fetch (`chain.rs`) needs only today and is unchanged — its range is now inside the year too
- [x] Test: no day of any December gives a range that leaves its year; a December pass against an e-Solat that refuses a range across the year's end stores this year's days and January's; January not yet published leaves today's times from JAKIM and the next check a day away — `the_range_runs_to_the_end_of_next_month` (every day of December 2026 stops at the 31st and `next_year` is January 2027; none outside December), `in_december_january_is_asked_for_by_itself_and_no_range_crosses_the_years_end` and `a_january_not_yet_published_keeps_todays_jakim_times_and_is_looked_for_daily` (the service's stub fetch now refuses a range across a year's end as e-Solat does, and records what it was asked). All three were run and seen failing before the fix. `the_years_end_reads_in_both_of_its_states` and one more body in `no_record_is_no_data_not_an_error` read the four new captures. **One assertion was replaced, not added:** the old test said `range(2026-12-15)` ends on 31 January 2027 "and e-Solat stops it at 31 December by itself" — the falsified assumption itself
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-12-01, on the final code: fmt and clippy clean, 746 passed, 0 failed, 6 ignored (`--no-fail-fast`), deny ok, self-test 6 checks ok. A first run failed clippy on the stub's type (`type_complexity`); a type alias in the test module settled it
- [x] App: `--data-dir ./tmp-data` — a fresh folder with Kuala Lumpur set, online: Settings ▸ Prayer says "Source: JAKIM e-Solat, fetched …" and the log shows December and January fetched, with no HTTP 500 — debug build, 2026-12-01, English, Dark. **Kuala Lumpur (`WLY01`):** "Source: JAKIM e-Solat, fetched 1/12/2026 at 3:38 pm", Fajr 5:52 am; log `fetched next year's prayer times zone="WLY01" days=31` then `fetched prayer times … days=31 cut_short=false next_in_hours=168`; the cache held 62 days, 1 December to 31 January, and the next check was a week on. **Shah Alam (`SGR01`, January not published):** the same source label; log `next year's prayer times were not had … e-Solat has no times for that zone and range` then `fetched prayer times … next_in_hours=24`; 31 days cached, the next check a day on. No HTTP 500 in either. Seen before the last change, which only lowered that `NO_RECORD!` line from warn to info and reworded it; the gate ran after it
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — `docs/11-prayer-and-azan.md` §1 and §4, ADR-018's amendment (`docs/08-decisions.md`), GOTCHAS (Prayer Times and JAKIM), CHANGELOG (Fixed), the CHECKLIST's JAKIM client row, and the captures' own README. Neither README changes: what they say about prayer times is unchanged
- **Notes:** The spike's own words were the warning: "nothing here promises it will keep this shape". **Reviewed** by the `rust-reviewer` pass before the commit: no defect found; its two suggestions taken (the new captures are read by a test; `NO_RECORD!` for January is logged at info, not warn, since it is expected daily for weeks). Left as they are, knowingly: a failure of January's request waits a day rather than 1, 5 and 15 minutes (this year's days are already in, and the midnight pass on 1 January fetches again because the cache has nothing for that day); a cancel between the two requests stores December without the next check's time, costing one extra request at the next start. The Opus advisor was not available in this session. **Not checked:** the turn of the year itself in the running app; a failure of January's request live; and whether e-Solat does the same at other year ends — it is undocumented. The English Prayer screenshot was retaken with this build's own fetch (`docs/screenshots/README.md`). Until this ships, v0.34.0 and earlier fall back to calculated times in December for every zone that has January, unless December was already cached in November.

### BUG-0022 · A Settings window larger than 16,384 pixels ends the worker — first filed as "another program's resize"
- **State:** Completed · **Spec:** docs/specs/tray-and-settings.md · docs/specs/supervisor.md
- **Branch:** fix/settings-resize-crash
- **Source:** found on 2026-12-01 during FEAT-0097's app check, when a check script resized the debug worker's Settings window
- [x] Reproduce on a scratch `--data-dir`: `SetWindowPos` with a new size, called from a separate process on the window titled "Settings", ends the worker with Application Error 1000, exception `0xc000041d` in `igxelpicd64.dll`. Narrow it down: a release build; a maximize from outside; an asynchronous resize; before any toast has been shown; and through the supervisor (does the worker come back, and is a crash report written) — **not reproduced as filed.** Debug worker, scratch folder, 2026-12-01, no toast shown: a move, an asynchronous resize, a maximize and a restore from outside all left it running; synchronous resizes to 600 × 599, 896 × 940, 1,200 × 800 and 896 × 2,400 (taller than the screen) all took effect and it kept running. Raising the height: 4,000, 8,000, 12,000, 16,000 and 16,384 worked; **16,500 ended it**, and so did a width of 20,000. Through the supervisor: the worker's exit was logged as `-1073740771` (`0xc000041d`), a crash report was written under `logs/crash`, and a new worker with a normal 896 × 599 window was up one second later. A release build was not tried: the limit is the driver's, not the build's
- [x] Cause, with evidence: which call faults, and why a resize from another process differs from one made by dragging the edge — it does not differ. The fault is a window whose client area is larger than 16,384 pixels in a dimension, the largest surface this OpenGL driver has; eframe paints inside the size message (`glow_integration.rs`, `Resized` then `run_ui_and_paint`), and the driver faults on the oversized surface. The three crashes that started this item all asked for such a size by accident: the check script's `-H` parameter and its `$h` loop variable are one variable to PowerShell, so the height sent was a window handle's value. Without a debugger on this machine the faulting call inside the driver is not named
- [x] Fix or guard it in our code — or, if the fault is the driver's or eframe's and out of reach, say so with the evidence and decide whether the supervisor's restart is the answer — the fault is the driver's limit on an oversized surface; the owner decided on 2026-12-01 to add no guard, the supervisor's restart being the answer
- [ ] Test: what can be asserted without a window is; what cannot is a written reproduction in the App box
- [ ] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [ ] App: `--data-dir ./tmp-data` — the same outside resize (narrower, wider, taller than the screen) leaves the app running with the window at its new size and the pane laid out for it; a resize by dragging and a maximize still work; a toast still shows afterwards
- [ ] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** **Closed by the owner, 2026-12-01, with no guard and four boxes left open.** No code was changed, so there is nothing for a test to assert and the gate was not run again on this branch (its code is FEAT-0097's, which passed it). Of the App box, the outside resizes narrower, wider and taller than the screen and the maximize were made and the app kept running at each size; not looked at: the pane's layout at those sizes, a resize by dragging on this branch, and a toast afterwards. Docs: GOTCHAS is corrected; nothing a user sees changed, so there is no changelog line. The two sides of the decision, as they were put: *For closing with no guard (recommended):* nobody can drag a window past the size of the desktop, no ordinary window manager asks for 16,384 pixels, and when it does happen the supervisor has the app back in a second with a report. *For a guard:* a largest size for the Settings window (`ViewportBuilder::with_max_inner_size`) would make Windows refuse the oversized request; it has to be worked out in physical pixels, so it changes with the display scale, and a wall of four or more 4K monitors at 250% could reach the limit by dragging. **What the item first said was wrong:** it recorded three crashes at 896 × 2,400, 896 × 940 and 600 × 599; those were the sizes the script printed, not the ones it sent. Seen in passing and not acted on: the supervisor's crash report carries the log line `the supervisor started exe=<full path>`, a path outside the data folder, where `.claude/rules/security.md` says a report holds none; and one asynchronous request for a 65,535-pixel height left the worker running where the synchronous one ended it, which was not pursued.

### FEAT-0097 · A prayer's toast can have a style of its own
- **State:** Completed · **Spec:** docs/11-prayer-and-azan.md §9 · docs/specs/toast.md §8 · **Phase:** 5
- **Branch:** feat/prayer-style-override
- **Source:** the owner, 2026-12-01, after the checklist's "Per-prayer templates" row was found to say **Not built** with no item behind it
- **Depends on:** FEAT-0059
- [x] Spec first: `docs/11-prayer-and-azan.md` §9 and `docs/specs/toast.md` §8 name the style fields a prayer's template may override — shape, corner radius, width and height, background and its gradient, opacity, border, shadow and glass — and say that a field not overridden follows Settings ▸ Appearance, that the accent stays the template's own field, and that position and monitor stay global (§7); `docs/05-data-model-and-storage.md` says what `category.style_json` holds — done: `docs/11` §9 and `docs/specs/toast.md` §8 name **eight** fields — shape, corner radius, width, opacity, border, glass, shadow and background. Height, the gradient and the border colour are left out because Settings ▸ Appearance has no control for them either, so there would be nothing to draw; the reminder ahead of a prayer wears the prayer's style; `docs/05` says what `style_json` holds
- [x] Store: the prayer template reads and writes `category.style_json` as a partial style holding only the overridden fields, unknown fields refused, and a value that does not parse read as "no override" with a logged warning; no migration, the column is migration 001's — done: `Template::style_json` is read with the template and `Store::set_prayer_style` writes it (its own UPDATE, so the weather template's save, which shares `PrayerTemplateEdit`, cannot touch the column). The store keeps the text; `ot_toast::StyleOverride::from_json` is what refuses an unknown field or anything that is not an object, and `reminder_toast::with_own_style` logs the warning and uses the global style
- [x] `reminder_toast::prayer_spec` lays the template's overrides over the global style before the spec is clamped, so the fire and the editor's Preview Toast cannot disagree — done, in `prayer_spec` and `prayer_before_spec`, through `with_own_style`, which clamps the result
- [x] Settings ▸ Prayer ▸ Prayer Templates: a Style section for the chosen prayer — Use the Global Style (the default) or its own — built from Settings ▸ Appearance's own style controls, reused and not copied; every string a key in both locale files — done as a checkbox, "Use a custom style" (off by default), worded like the accent's beside it; ticked, it shows `appearance::style_rows`, which Appearance's own `style_controls` now calls too, without the accent row. Two new keys in both locale files: `prayer-template-style-use` and `prayer-template-style-hint`
- [x] Test: a partial style round-trips through the store; `prayer_spec` with an override differs from the global style in the overridden fields only and follows a later change to the rest; clearing the override gives the global style back; the layout test covers the Style section with the longest Malay strings; a snapshot of a prayer toast with its own style in both languages — done, 7 new tests: `ot-toast` (the override holds only what differs and follows the rest; editing one field keeps an override that equals the global style today, and a field set back follows again; it is stored as its own fields and an unknown field, an unknown shape, an array and non-JSON are refused), `ot-store` (the style is kept as written beside the text and cleared by none), `ot-ui` `reminder_toast` (the styled toast differs from the plain one in the two overridden fields only, in English and Malay, the fire and the preview are equal, the reminder ahead wears it, a later global change is followed; an out-of-range style is clamped and an unreadable one is the global style) and `prayer_pane` (a saved style opens ticked, an unreadable one unticked). The layout test draws the Style section in both languages at every scale — and failed, as it should, when the hint was made unwrapped. **Not a pixel snapshot:** the project has none; a prayer toast's layout in every shape, width and language is `the_action_row_fits_every_shape_and_width_in_every_language`
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — 2026-12-01, with no copy running: fmt, clippy `-D warnings`, 743 tests passed and none failed (`--no-fail-fast`, 6 ignored network tests), `deny check`, `--self-test` (6 checks) and `make-notices.ps1 -Check`
- [x] App: `--data-dir ./tmp-data` — in Settings ▸ Prayer give Fajr its own shape and background, Save Template and Preview Toast, then fire a planted Fajr: the preview and the real toast are identical, and another prayer's toast keeps the global style; change the global opacity in Appearance and see Fajr follow it while keeping its own shape and background; choose Use the Global Style and see Fajr's toast match the rest; in English and Malay, Dark and Light, and the narrow window — **Made, 2026-12-01,** debug worker on a scratch `--data-dir`, offline, Kuala Lumpur set by hand; the controls pressed through the accessibility tree, the pane scrolled with the wheel, the windows captured with `PrintWindow`. *The editor:* Use a custom style ticked for Fajr showed Shape, Corner Radius, Width, Opacity, Border, Glass, Shadow and Background and no accent row; Pill chosen and the background set to `#104020`; Save Template stored `{"shape":"pill","background":272638207}` and nothing else. *The Preview:* a pill with exactly that green, the default accent, Fajr's text and picture. *Following the rest:* Appearance's opacity set to 80% — Fajr's own Opacity row then read 80%, and the next Preview's window alpha was 204 with the pill and the green kept. *Real fires,* from a planted day: the reminder a minute ahead of Fajr and Fajr itself both came as the green pill at alpha 204; Dhuhr four minutes later came as the global rounded rectangle on the default background. The real Fajr and its Preview differ only in the time and in the zone code on the place line, because the Preview was made on calculated times and the fire on the planted JAKIM day. *Back to global:* after a restart the saved style opened ticked with Pill and `#104020`; unticked and saved, `style_json` was NULL and the Preview was the global toast. *Looked at:* the section in English and Malay, Dark and Light, and in a 592 px window (labels above fields, the buttons on two rows), every label and hint whole. **Not made:** the System theme; a real fire in Malay (the Malay Preview was seen); hearing anything — this machine has no audio output
- [x] Docs: spec · README + README.ms (the feature text, and the Prayer pane's screenshot if the pane changes) · CHANGELOG · CHECKLIST (the "Per-prayer templates" row's **Not built** note) · GOTCHAS — the two specs and `docs/05`; both READMEs' feature text and both user guides; four new screenshots (`settings-prayer-style` and `prayer-toast-style`, each with `-ms`) in both READMEs and `docs/screenshots/README.md`; CHANGELOG; the CHECKLIST row; six GOTCHAS entries. `settings-prayer.png` and its Malay twin were not retaken: 1,620 pixels tall and already behind several earlier items. The reason given at the time, that no window could be made taller than the screen, was wrong (BUG-0022: an outside resize to 896 × 2,400 works), so they can be retaken — and were, on 2026-12-01 after v0.34.0, each the whole pane with the custom-style checkbox in it (`docs/screenshots/README.md`)
- **Notes:** FEAT-0059 built a prayer's title, message, accent and picture and ticked its template box with the style recorded as not built; `docs/specs/toast.md` §8 says the same in its "As built for the prayers" paragraph, which this item replaces. `category.style_json` exists since migration 001 and no code reads it. **Assumed, for the owner to narrow in the spec step:** "style" means the fields of `ot_toast::Style` other than the accent. **Out of scope:** a style override for a weather condition's template and for a reminder type's, which `docs/specs/toast.md` §8 promises in the same sentence and which are equally unbuilt, and `category.animation_json`, which nothing reads either — each wants an item of its own if it is wanted. **Before the owner quit the installed copy, 2026-12-01:** fmt, clippy, `deny check`, `--self-test` and `make-notices.ps1 -Check` pass, and 732 of 742 tests pass; the ten that fail are the single-instance ones (4 in `cli`, 4 in `update_swap`, 2 in `ot-platform`), blocked by the owner's installed copy running from `C:\Apps\omni-toaster`, and the scratch copy would not start beside it either, so nothing has been seen in the app. The advisor was not consulted: this session has no advisor tool. **During the app check** the test copy crashed three times in the Intel OpenGL driver when the check script resized its window. It was reported here as any outside resize; BUG-0022 found it was the script asking for a height of tens of thousands of pixels by mistake, past the driver's largest surface. The real pointer was borrowed for the wheel and for two edge drags, and put back each time. **Review (`rust-reviewer`, 2026-12-01):** one real finding, fixed — the editor rebuilt the whole override as the difference from the global style on any change, so a field that was the prayer's own but equalled the global style that day was dropped when another row was moved; `StyleOverride::edited` now changes only the fields the edit touched, with a test. **Left as they are, each a judgement:** the template's text and its style are two UPDATEs with no transaction (the second cannot fail where the first has just succeeded on the same row); a style this build cannot read is shown as none and so is cleared by the next Save of that prayer, which only a row written by a newer build could be; and the checkbox is sentence case like the accent's beside it, where `ui.md` would have Title Case for both.

### CR-0001 · The product is "OmniToaster", one word, everywhere a user sees it
- **State:** Completed · **Spec:** docs/01-vision-and-scope.md · **Phase:** 0
- **Branch:** cr/product-name-omnitoaster
- **Source:** the owner, on seeing `OmniToaster --version` print `Omni Toaster 0.1.0`
- **Verified:** the gate plus the app, run 2026-11-08
- [x] Spec first: `docs/01-vision-and-scope.md` states the canonical spelling and what keeps the hyphenated repository name
- [x] Both locale catalogues, so the Malay strings do not keep a spelling the English ones dropped
- [x] The version line, the startup and error messages, the crash report header
- [x] The packaged `README.txt`, the release title and `TAGGER_NAME` on both forges
- [x] Test: no message in either `.ftl` contains the two-word spelling, naming the offending lines
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check — 53 tests
- [x] App: `--version` prints `OmniToaster 0.1.0`; both languages and the crash report header checked
- [x] Docs: spec · README · CHANGELOG · CHECKLIST
- **Notes:** 66 occurrences across 32 files, done as a literal replacement with no regex or escapes — the only kind of scripted edit this project trusts (`docs/GOTCHAS.md`). The real defect was that the product had **two** spellings: the exe, the data folder, the package, `docs/CHANGELOG.md` and `docs/CHECKLIST.md` already said `OmniToaster`, while the proposal, the specs and every user-visible string said `Omni Toaster`. Two things were deliberately left alone: `Feasibility Study.txt`, which records the owner's own original words and is a historical input rather than a document we maintain; and the released `0.1.0` section of `docs/CHANGELOG.md`, which belongs to the release workflow and is never hand-edited — it happens to contain no occurrence anyway, since its entries are commit subjects. **v0.1.0 shipped with the old spelling** and cannot be changed retrospectively; v0.2.0 carries the fix.
  **A second mistake, found afterwards and worth more than the first:** this was committed as `style:`, which `scripts/next-release.ps1` lists in `$NoReleaseTypes` — no version bump and **no line in the release notes**. So the rename reached users in v0.2.0 carried by the `feat(store)` commit in the same push, and v0.2.0's notes do not mention it. Released sections are never hand-edited, so that cannot be corrected now. A change to user-visible text is `fix:` or `feat:` however cosmetic the diff looks; `docs/09` and `docs/GOTCHAS.md` now say so. The same review also found `docs/09`'s bump table wrongly listing `refactor:` and `build:` as patch bumps when the script treats both as no-release.

### BUG-0006 · The self-test's log check failed on a busy machine
- **State:** Completed · **Spec:** docs/09-ci-cd-and-releases.md · **Phase:** 0
- **Branch:** bug/self-test-log-flush
- **Source:** `self_test_passes_against_a_scratch_data_dir_and_names_every_check` failed once in a full `cargo test --workspace` run on `feat/phase-2-toast` (2026-11-10) with "no non-empty app log", then passed five times alone
- **Verified:** the reproduction below, before and after, plus the gate
- [x] Cause: the check writes a line, drops the log guard and reads the folder **once**. `tracing-appender`'s `WorkerGuard` waits at most about 1.1 s (100 ms to send the shutdown, 1 s for the worker) and then returns without a word, so when the writer thread is starved the line lands after the folder was read. `--self-test` runs before `main` starts logging, so the check's own `init` is the one that succeeds; there is no second subscriber in play
- [x] Reproduced: `--self-test` run 20 times while 32 busy processes ran at AboveNormal priority — **4 of 20 failed** the log check. At Normal priority, 0 of 20: plain CPU load is not enough, the writer has to be starved. (A first attempt leaked its 32 Normal-priority busy processes, so both AboveNormal runs, before and after the fix, also had those 32 underneath: the same load both times)
- [x] Fix: the check looks for the line until it appears or 10 seconds pass (`wait_for_app_log`). A healthy run finds it on the first look; a line that never arrives still fails
- [x] Test: `a_log_line_that_lands_after_the_guard_lets_go_is_still_found` (written 1.5 s late, still found) and `a_log_that_never_arrives_still_fails_the_check` (an empty log within the bound is a failure). Written first; they did not compile until the helpers existed. Same load after the fix: **0 of 20**
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [ ] App: not applicable — the running app is unchanged; the change is to the CI smoke check
- [x] Docs: CHANGELOG · GOTCHAS · TASKS
- **Notes:** The same one-second limit applies when the real app exits: under that much load its last log lines can be lost. That is `tracing-appender`'s behaviour and is not changed here; a crash report does not depend on it, because it carries the last lines from memory.

### BUG-0004 · The bundled SQLite carried CVE-2026-119375
- **State:** Completed · **Spec:** docs/06-security-and-privacy.md · **Phase:** 1
- **Branch:** feat/live-language
- **Source:** `cargo deny check` went red mid-branch on RUSTSEC-2026-0459, with no change of our own — exactly the case the testing rules describe
- **Verified:** the gate, plus the bundled header now reading `SQLITE_VERSION "3.54.1"`
- [x] Establish whether the code reaches the vulnerable path. **It barely does, and the fix was taken anyway:** SQLite before 3.54.0 can return uninitialized page-cache memory when a database is opened alongside a `-wal` file whose page size differs, and only a process that opens a database a less trusted party could have written is exposed. OmniToaster opens one database, the one it created, in its own portable folder. But saying "unreachable" and shipping a known-vulnerable SQLite is not the same as not shipping one
- [x] `rusqlite` 0.40.2 → 0.41.1 and `libsqlite3-sys` 0.38.2 → 0.39.1, which bundles SQLite 3.54.1. No API change was needed
- [x] MSRV 1.88 → 1.89, which `rusqlite` 0.41 requires. The declared floor follows the versions that carry the security fixes rather than the fixes waiting on the floor
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 (120 tests) · deny check · --self-test
- [ ] App: not applicable — no behaviour changed. The migration path is covered by the existing fresh-and-existing database tests, which pass against the new engine
- [x] Docs: CHANGELOG · TASKS
- **Notes:** The advisory landed while an unrelated feature branch was open, which is exactly why `cargo deny check` is in the local gate: its result does not depend on the branch, so one that was green yesterday goes red today with nothing of its own changed.
  Worth saying plainly rather than implying a shipped vulnerability: **the app has never opened a database it did not create**, so no release was exposed in a way that mattered. The upgrade removes the code from the binary regardless.

### BUG-0003 · A path dependency pinned `0.4.0`, so the first minor release could not resolve
- **State:** Completed · **Spec:** docs/08-decisions.md (ADR-001) · **Phase:** 0
- **Branch:** bug/path-dep-pins-a-version
- **Source:** the v0.5.0 release run went red immediately after Phase 1's merge — `failed to select a version for the requirement ot-platform = "^0.4.0"`, candidate versions found which didn't match: 0.5.0
- **Verified:** the gate, plus a simulated version bump to 0.5.0 that now resolves and builds
- [x] Test first: `crates/omnitoaster/tests/manifests.rs` reads every manifest in the workspace and fails on any dependency line carrying both a `path` and a `version`, naming file and line. It failed on the offending line before the fix
- [x] Fix: `crates/omnitoaster/Cargo.toml` takes `ot-platform` by path alone, like its three siblings
- [x] Proved against a real bump: `[workspace.package] version` set to `0.5.0` in a scratch copy, `cargo build` resolves and compiles, then reverted
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test
- [ ] App: not applicable — a manifest defect with no runtime behaviour. The release run going green is the proof, and it is the step that failed
- [x] Docs: CHANGELOG · GOTCHAS · docs/09-ci-cd-and-releases.md
- **Notes:** The version lives once, in `[workspace.package] version` (ADR-001), and `scripts/update-version.ps1` moves it. The pin kept the literal `0.4.0` while the crate it pointed at moved with the workspace.
  **Why it stayed hidden through four releases:** `version = "0.4.0"` is a caret requirement, so it accepted 0.4.1 and every patch release resolved. The first **minor** bump is what breaks it — and that is the release least likely to be watched for a resolver error, since nothing about the change touches the manifest. v0.5.0 is the release that found it; v0.1.0 to v0.4.1 were all patch or same-minor bumps from a version the pin accepted.
  The failure surfaces inside `scripts/build-and-package.ps1`, which made it look like a packaging fault. It is not: the script reported a `cargo build` exit code 101 faithfully, and PowerShell's error rendering mangled the throwing line into `. XITCODE -ne 0) { … }`, which is cosmetic and not a defect in the script.

### BUG-0002 · The GitHub mirror handoff skips silently, so no release reaches GitHub
- **State:** Completed · **Spec:** docs/09-ci-cd-and-releases.md · **Phase:** 0
- **Source:** the owner asked why GitHub had built no release
- **Verified:** v0.5.0, 2026-11-09 — the first release to mirror itself with nothing driven by hand
- [x] Establish what is actually missing
- [x] Set `OT_GITHUB_MIRROR_URL` and `OT_GITHUB_MIRROR_TOKEN` as repository secrets on the Forgejo instance, and `OT_MINISIGN_KEY` on GitHub so its release job can sign — the owner set all three on 2026-11-08. **Now verified:** v0.5.0's Forgejo run pushed the tag to GitHub and dispatched its release workflow, which signed and published six assets without anything being driven from here. All three secrets are therefore present and sufficient
- [x] Back-fill v0.1.0 to v0.4.0, which GitHub never received. **Done 2026-11-08:** the owner pushed the four tags, which started nothing on their own as predicted, and all four builds were dispatched from here and went green — five releases on GitHub, six assets each. One correction was needed afterwards: back-filling in ascending order left `/releases/latest` answering v0.4.0, a downgrade for a v0.4.1 user, so v0.4.1 was re-marked latest. Previously: needed one command from the owner, then this session can finish it. All four tag commits are already reachable from GitHub's `main`, so only the refs are missing — no objects to transfer. Creating them from here is refused by this session's permission guard, both as a `git push` of the tags and as a `gh api` ref creation, which is the right call for an action that creates public surface. The owner runs:
  ```
  git push https://github.com/mzaki-raup/omni-toaster.git v0.1.0 v0.2.0 v0.3.0 v0.4.0
  ```
  That pushes the annotated tags as they exist on Forgejo, and starts nothing on its own: every tagged commit is a `chore(release): … [skip ci]`, which GitHub honours. Dispatching the builds afterwards is **not** blocked — `gh workflow run release.yml -f tag=<tag>` worked for v0.4.1 — so the builds can be driven from here once the refs exist
- [x] Make the skip **loud**: every exit path in `scripts/push-to-mirror.ps1` now reports through `Write-Outcome`, which emits a `::warning::` annotation and a line into `$GITHUB_STEP_SUMMARY`. The unconfigured case still exits 0 — a fork or a forge without a mirror must be able to release — but it can no longer pass for success. Exercised both paths locally: the annotation prints and the summary line is written
- [x] Decide whether an unconfigured mirror should fail the release outright once the secrets exist. **It should not, and does not need to:** once the secrets exist the script gets past the guard, and a push that is refused already throws. The only case that still exits 0 is genuinely-absent configuration, which is the fork case. A warning covers it
- [x] Test: a release run reports what it did with the mirror either way. Forgejo run 30 carried the reporting change and its mirror step worked end to end — the tag reached GitHub and the release workflow was dispatched. The summary line's *rendering* is unverified, since Forgejo's job logs need a token this session does not have; the step's behaviour is proven by its effects
- [x] Docs: spec · CHANGELOG · GOTCHAS. `docs/CHECKLIST.md` gets nothing: it tracks the roadmap's phases, and a fault in the pipeline is not a phase row — FEAT-0009 already carries the release packaging
- **Closed by v0.5.0** (2026-11-09): the end-to-end proof this item was waiting for. Forgejo published v0.5.0 with six assets, its mirror step pushed the tag and dispatched GitHub's release workflow, that run signed and published six assets of its own, and `/releases/latest` on the mirror answers v0.5.0. Nothing in that chain was dispatched by hand, which is what every earlier release needed.
- **Notes:** Found 2026-11-08. GitHub has **no tags and no releases**, while Forgejo has v0.1.0, v0.2.0 and v0.3.0. `.github/workflows/release.yml` triggers on `push: tags: ['v*']`, so with no tag it has never run — GitHub's 10 Actions runs are all `ci.yml`, all green.
  The tags never arrive because the Forgejo release job's last step runs `scripts/push-to-mirror.ps1`, which opens with: if `OT_GITHUB_MIRROR_URL` or `OT_GITHUB_MIRROR_TOKEN` is unset, print "GitHub mirror not configured … skipping" and **`exit 0`**. The job stays green having mirrored nothing. That silence is the actual defect — the missing secrets are just configuration.
  `main` *is* current on GitHub, which is what makes this easy to miss: `origin` carries GitHub as a second **push url**, so `git push origin main` reaches both. That pushes the refs named on the command line, never tags, so branches mirror as a side effect of ordinary pushes while tags depend entirely on the step that is skipping.
  **I may have caused it.** Earlier the same day I renamed every `HS_*` pipeline variable to `OT_*`, including these two. If they had been configured under the old names, that rename broke the handoff — and because the script exits 0, nothing said so. I cannot read secret names from here to tell whether they were ever set for this repository, so the honest position is that the rename is a candidate cause rather than a proven one.
  **Fixed and proven, 2026-11-08.** After the owner replaced the secret with the actual secret key (timestamp moved 15:21:57Z → 15:28:33Z), a re-dispatch went green on every step, including *Publish the release* and *Verify the published release as a user would*. GitHub now carries **v0.4.1 with all six contract assets**, signed and self-verified. The full chain works: Forgejo publishes, pushes the tag to GitHub, dispatches GitHub's workflow, and GitHub builds, signs and publishes its own copy.
  Three distinct faults sat on top of each other here, which is why it took four attempts: the mirror secrets were absent so the step skipped silently; then the token lacked Contents/Workflows/Actions write so the tag push 403'd; then `OT_MINISIGN_KEY` was set under the wrong name, then set to the public key rather than the secret key. Each one masked the next.

  **Second GitHub attempt: the secret exists now, and is the wrong key.** `gh secret list` confirmed `OT_MINISIGN_KEY` was created at 15:21:57Z, eight minutes *after* the failed run started at 15:13:10Z — so the earlier one-second guard failure was simply the secret not existing yet. The repository also carries `OT_SIGNING_KEY` from 04:06, which is the wrong name and is what the first attempt set.
  Re-dispatching the workflow got much further: **the build succeeded in 1m04s**, which proves `build.rs` and the icon's resource embedding work on a GitHub-hosted runner — a genuine unknown until now, since GitHub had never built any release. It then failed at `rsign sign` with **`failed to fill whole buffer`**, rsign's way of saying the key material is shorter than a secret key. The likeliest cause is that the secret holds the **public** key: both halves are two-line files beginning `untrusted comment:`, so the script's shape check passes and only rsign notices. The discriminator is the second line's length — 56 characters for the public key, roughly 140 to 210 for an unencrypted secret key.
  Whatever is pasted must also be the **same** secret key Forgejo signs with, because `keys/minisign.pub` is committed and `build-and-package.ps1` runs `rsign verify` against it straight after signing.
  **Tooling note that should have come first:** `gh` is installed and authenticated here as `mzaki-raup` with `repo` and `workflow` scopes. That makes secret *names*, job logs and `workflow run` all readable or runnable from this session. Two diagnostic rounds were spent inferring from step timings and asking the owner to read logs before this was checked.

  **The mirror itself is fixed (2026-11-08).** After the owner widened the token, Forgejo release run 30 went green, `v0.4.1` reached GitHub, and the script dispatched GitHub's release workflow — which is the only way it starts, since the tagged commit is `chore(release): … [skip ci]` and GitHub honours that marker. So the 403 was the whole of the mirror problem and all three permissions were needed.
  **GitHub's own release build then failed, which is a separate fault.** Its job steps are public even though its logs are not: fmt, clippy, tests, the `rsign2` install and the release notes all passed, and **"Build, package and sign" failed after 1 second**. That timing is the diagnosis — a cargo build takes minutes and the rsign password timeout is 60 s, so it threw before doing any work. The first statement in that step is `if (-not $env:OT_MINISIGN_KEY) { throw … }`, so **`OT_MINISIGN_KEY` is arriving empty in the GitHub job**. The repository is not a fork and the run was a `workflow_dispatch` on `main`, so neither of the usual reasons secrets go missing applies; the likely causes are that it was set as a *variable* rather than a *secret*, at *environment* scope when the job declares no environment, on the wrong repository, or under a slightly different name. It must also be the **same** key as Forgejo's, because `keys/minisign.pub` is committed and `build-and-package.ps1` runs `rsign verify` against it immediately after signing — a separate GitHub keypair would sign fine and fail verification.

  **Root cause, from run 27's log: a 403 on the tag push.**

```
Pushing v0.4.0 to the GitHub mirror failed; GitHub will not build this release.
remote: Permission to mzaki-raup/omni-toaster.git denied to mzaki-raup.
fatal: unable to access '***/': The requested URL returned error: 403
```

  Two things follow. The mirror step **ran** rather than skipping, so the secrets exist and the silent-skip symptom is gone. And `OT_GITHUB_MIRROR_URL` is **correct** — a 403 means git reached the right repository and authenticated as the right account; a wrong URL returns 404. What is wrong is the token's permissions.
  `scripts/push-to-mirror.ps1` states the requirement in its own header: write access to Contents, to Workflows (a pushed history can touch `.github/workflows/`, and this repository has them) and to Actions (to dispatch the release run). A fine-grained PAT needs this repository listed under Repository access — they grant nothing by default — with Contents, Workflows and Actions all read/write; a classic PAT needs `repo` **and** `workflow`.

  **v0.4.0 was the test, and it is inconclusive — but it moved.** Release run 27 published v0.4.0 to Forgejo with all six assets, and `scripts/verify-release.ps1 -Tag v0.4.0` passes from the desktop: signature, every size and hash, and the exe's six self-test checks. So the release itself is sound. The run still went **red**, GitHub still has no tags, and no Release run appeared in GitHub's Actions.
  Which of the last two steps failed is unknown from here. "Verify the published release" runs **before** "Hand the release to the GitHub mirror", so a verify failure would explain the mirror never running — and GOTCHAS already records that step going red on the runner as LocalSystem in session 0 while the same release verifies fine on the desktop, which is exactly the shape of what happened. The alternative is that the mirror step ran with the new secrets and failed on the push, which would point at the token's scope or the URL rather than at the names. Both fit the evidence equally.
  The forge's job-log endpoints return nothing without a token, so this needs one look at run 27 in the forge UI. That is twice now a diagnosis has stalled on not being able to read a job log; making the mirror step report its outcome into the run summary — already an open box above — would make this self-diagnosing instead.

  Note that GitHub's own release job will also need `OT_MINISIGN_KEY` to sign, and uses `GITHUB_TOKEN` plus the `gh` CLI for the rest.

### BUG-0001 · A branch push intermittently creates no `ci.yml` run
- **State:** Blocked · **Spec:** docs/09-ci-cd-and-releases.md · **Phase:** 0
- **Blocked on:** the owner — this is the forge's Actions dispatch, not anything in this repository
- **Reopened:** 2026-11-08, after a second and third occurrence. The earlier closure called it a one-off transient outage; it is a recurring one, which is a different thing
- [x] Reproduce: a branch push creates no workflow run, while the forge, the runner and the git push itself are all healthy
- [x] Rule out the workflow's `on.push` filter — a later branch push triggered `ci.yml` within seconds with the filter untouched
- [ ] Establish why the forge stops creating runs. First occurrence came with `502 Bad Gateway` in the runner's task fetch; the second and third came with **no error at all** in the runner log, so a 502 is a symptom rather than the cause
- [x] Decide what the project does about it: `workflow_dispatch` is tried as a nudge, and there is now a documented "CI did not run" path in docs/09-ci-cd-and-releases.md — after fifteen minutes and one fresh push, merge on the local gate and let the release run on `main` be the check, with the gap recorded in the ledger
- [ ] Docs: CHANGELOG · CHECKLIST · GOTCHAS
- [x] Reproduce: push a branch and check whether a workflow run is created
- [x] Establish the cause
- [x] Confirm `ci.yml` still does not run on `main`
- [x] Test: not unit-testable — settled by a real branch push
- [x] Docs: CHANGELOG · CHECKLIST · GOTCHAS
- **Notes:** My first diagnosis — the `on.push` filter's `!` negation — was wrong, and no code was changed for it. My second — "a transient outage, closed" — was also wrong, just less so.
  **Occurrence 1, 05:26.** `docs/realign-scaffolding` reached Forgejo at `2a720c0` (`git ls-remote` confirmed it) and 20 minutes of polling showed `total_count` still 1. The runner logged `fetching a task timed out after 5s` and `failed to fetch task: unavailable: 502 Bad Gateway` at 05:40. A later push of `feat/phase-0-foundation` triggered `ci.yml` in seconds with the filter untouched, which is what ruled the filter out.
  **Occurrences 2 and 3, ~13:30 onward.** `feat/phase-0-store` at `c084482` and `cr/product-name-omnitoaster` at `e7ec0f0` both reached the remote and neither produced a run. This time the diagnostic came back completely clean: forge responding on `/api/v1/version` with `9.0.3+gitea-1.22.0`, `gitea-runner` service **Running**, and **no error of any kind** in the runner log — whose last task fetch was 13:12:45, consistent with no task existing to fetch rather than a failure to fetch one. So the 502 in occurrence 1 was a symptom of the same underlying stall, not its cause.
  **Occurrence 4, 2026-11-08 evening.** `cab96a0` on `bug/mirror-skips-silently` reached the remote — `git ls-remote` confirms it — and no run was created; `total_count` stayed at 28. Same clean diagnostic: forge answering on `/api/v1/version`, `gitea-runner` **Running**. This time the runner log does carry a network error, `failed to fetch task … wsarecv: An existing connection was forcibly closed by the remote host`, against `104.21.50.102` — a Cloudflare address, not the origin. So the pattern across four occurrences is a **connection between the runner and the forge being dropped by whatever sits in front of it**, which shows up as a 502, a forcible close, or nothing at all depending on timing. That points at the proxy or tunnel rather than at Forgejo itself, which is worth checking before anything in the forge's own configuration.

  **Occurrence 5, 2026-11-09 ~09:25Z.** `f8878dc` on `feat/tray-icon` reached the remote — `git ls-remote` shows it on `refs/heads/feat/tray-icon` — and no run was created; the task list stayed at run 41 for a quarter of an hour. Forge answering on `/api/v1/version`. **New detail worth having:** the runner log shows it was occupied with a job for a *different* repository at the time (`repository=owner/hyper-stack`, run 555, started 17:18 local), and it carries `UpdateLog error: unavailable: 502 Bad Gateway, retrying until reconnected` followed by a reconnect a couple of seconds later. A busy runner should still leave a run *created and waiting* rather than no row at all, so this does not explain it on its own — but it is the first occurrence where the forge was demonstrably mid-conversation with the runner about something else, and the 502 pattern from occurrences 1 and 4 is there again. Everything still points at the proxy in front of the forge.
  **It also means the runner was in use by another project while this session worked**, which is the situation the rules warn about from the other side: the CI runner is this machine, so a local `cargo` run and someone else's CI job can collide.

  **Occurrence 6, 2026-11-30 ~01:20 local.** `d6fd2cd` on `feat/supervisor`, then `d7f9fd5` after one fresh push, and a `workflow_dispatch` on the branch accepted with a 204: none of the three created a run, and the run list stayed at 149. The runner log showed it mid-job for `owner/hyper-stack` (run 1643) at 01:20, the forge answered, and the branch was on the remote. This is the occurrence the decided path exists for: docs/09-ci-cd-and-releases.md now says to merge on the local gate after fifteen minutes and one fresh push, and to let the release run on `main` be the check. The supervisor release went that way and its release run was green.

  **Occurrence 7, 2026-12-01 17:03 local.** `450a2fc` on `docs/ledger-open-items` reached the remote (`git ls-remote` shows it) and no run was created: the run list stayed at run 187 for fifteen minutes. After the one fresh push the procedure asks for — `1fc7066` at 17:19 — still none ten minutes later; then a `check` run for `1fc7066` was created at 17:33, fourteen minutes after that push and thirty after the first, and passed. `450a2fc` never got a run of its own. So this time the stall cleared by itself inside the half hour, as it has before, and the delay is the forge's, not the runner's queue: nothing else was running. The forge answered on `/api/v1/version` (`9.0.3+gitea-1.22.0`) and the `gitea-runner` service was Running; the runner's log was not read this time. The twelve branch pushes before it, from 30 November 03:32Z to 1 December 08:46Z, had each created a `check` run within seconds, three of them earlier the same day. **The owner had asked that same hour whether this still happens, to close the item if not:** it does, so it stays Blocked. The branch was merged on the owner's say-so ("merge without CI", given before the late run was seen); its last two commits, which only record this occurrence, had no run of their own.

  **Why this matters beyond the annoyance:** the project's mandated flow is branch → push → CI green → merge, and it cannot be followed while runs are not created. Work either waits indefinitely or merges unverified. That decision is the owner's, which is why this is `Blocked` rather than carried further here.
  The diagnostic order itself is worth keeping and is in `docs/GOTCHAS.md`: confirm the commit is on the remote, read the runner log, then check the forge — before touching a workflow that is probably innocent.

### FEAT-0008 · In-app updater
- **State:** Completed · **Spec:** docs/specs/updater.md · **Phase:** 9
- [x] Fetch `manifest.json` over HTTPS on a schedule and on demand from Settings → About — FEAT-0077 (the check) and FEAT-0080: Check Now and an optional once-a-day check, in **Settings ▸ Updates** rather than About
- [x] Verify the detached rsign signature against a public key embedded in the exe **before** reading the manifest's contents as trustworthy — FEAT-0078: `verify::verify_manifest`, the key embedded with `include_str!`; a real release's manifest verified against it
- [x] Compare the manifest version with `CARGO_PKG_VERSION` by semver, not by string — FEAT-0077 and FEAT-0078: semver; a manifest not newer than the running version is refused
- [x] Download the bare `OmniToaster.exe` (not the zip — the zip is the manual path, see `docs/specs/updater.md` §3), check its SHA-256 against the manifest, and stage it beside the running exe as `OmniToaster.exe.new` — FEAT-0078: `Downloader::download` and `stage`; made live against both forges on 2026-11-27
- [x] Replace the running exe on restart, leaving `OmniToasterData/` untouched — FEAT-0079: the update helper (`--apply-update`) with rollback. The owner's installed copy has since updated itself in place many times: its log has `removed the program the last update replaced` thirteen times on 29 and 30 November alone
- [ ] Never update silently: the user is told what version, what size and what changed, and chooses — built except for the size (FEAT-0080): the pane says "Version X is available.", links the release notes, and installs only on **Download and Install**; an automatic check only looks. **The size is not shown**, and `docs/specs/updater.md` ("told what version is being installed, and asked") does not ask for it
- [x] A failed signature or digest is reported and abandoned — never retried against an unsigned asset, never fallen back to an unverified download — FEAT-0078: each has its own sentence in the pane (FEAT-0080), and the signature check and the digest check were each broken on purpose and caught
- [x] Test: a manifest with a bad signature is refused; a good manifest with a mismatched digest is refused; an equal or older version offers no update; a newer one does; the staged-replace path is exercised against a fixture — FEAT-0077 (20 tests), FEAT-0078 (46 in all) and FEAT-0079 (12 unit and 4 with real copies of the exe)
- [x] Gate: fmt · clippy -D warnings · test --workspace --locked -j 4 · deny check · --self-test — ran green under each of FEAT-0077 to FEAT-0081
- [ ] App: `--data-dir ./tmp-data` — install the previous release on a clean machine, let it find the current one, accept, and confirm the new version starts with its data intact; then point it at a tampered manifest and confirm it refuses — **not made as written.** What was: the owner's installed copy finds, downloads, swaps and restarts on each new release with its data intact (its log, above); a tampered manifest is refused in the tests against a local server (FEAT-0078), never through the running app; no clean machine was used
- [x] Docs: spec · README · CHANGELOG · CHECKLIST · GOTCHAS — `docs/specs/updater.md`, ADR-024, `docs/09`, both READMEs with the pane's screenshots, CHANGELOG, and the CHECKLIST's In-app updater row, under those items
- **Notes:** The owner has made this a requirement, not an option: it is a Phase 9 deliverable with its own exit criterion in `PROPOSAL.md` §13, and the asset contract it depends on is in §12. It stays in the Backlog until Phase 9 opens as a task version. **2026-12-01: superseded, and still marked Pending.** The work was split into FEAT-0077 to FEAT-0081 under `v0.7.0` (Done 2026-11-30), which says so in its heading, and the CHECKLIST has had "In-app updater" Completed since; this block was never brought in step. The boxes above are ticked where the superseding items record the check, each with its item. Two stay open: the size the user was to be told, which the later design and the spec dropped, and the App check as it was written here. **Closed by the owner, 2026-12-01, as superseded, with those two boxes left open** — the size is not shown and was not asked for by the spec; the App check was never made as written here, and what was made instead is beside its box.

---

