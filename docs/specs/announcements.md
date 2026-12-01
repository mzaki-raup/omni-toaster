# Spec — Time announcements

**Status:** approved · **Last updated:** 2026-11-08 · **Source:** [PROPOSAL.md](../../PROPOSAL.md) §6.5, §8.11
**Owner crates:** `ot-media`, `ot-platform`, `ot-sched` · **Phase:** 7

## 1. Purpose

Speak the time aloud on a schedule, in the active language. Also the home of
quiet hours, because quiet hours are what keep a spoken feature from becoming
an enemy.

## 2. User stories

- As **Siti**, I want the hour announced in Malay, so I don't have to look at a
  clock.
- As **anyone**, I want nothing spoken between 22:00 and 06:00.
- As **anyone with no Malay voice installed**, I want to be told why the
  announcement came out in English, rather than wondering.

## 3. Schedule

Every hour · every 30 minutes · every 15 minutes · start of day · end of day ·
custom times. Entries go into the scheduler's queue like anything else
([specs/reminders.md](reminders.md)), so they inherit DST and resume handling
for free.

**As built (FEAT-0093), and why it changed.** An announcement is not a
reminder: it has no history, no snooze, and a late one is *dropped* (§6), where
a reminder that came due while the PC was off is listed and caught up. A
scheduler row would bring the missed-reminder machinery with it and an
`announcement` trigger through the store for no benefit. So the schedule is one
small engine of its own (`ot_ui::announcement`): it works the next wall-clock
time out in the PC's zone with `jiff`, sleeps until then, speaks, and starts
over; the next time is recomputed when the settings change, and the thread looks
at the clock at least every 30 seconds, so a laptop that slept wakes to the right
time rather than to a stale fire. The wall-clock arithmetic gives DST safety the
same way the scheduler's does.

## 4. What is spoken

Generated from a Fluent template, never from a formatted string built in code:

```ftl
announce-time = Sekarang pukul { $time }.
announce-time-with-date = Sekarang pukul { $time }, { $date }.
```

12-hour or 24-hour by the user's setting, with an optional date. The values
come from the shared formatter, which is the only place in the app that formats
a time or a date ([10-i18n.md](../10-i18n.md)): `format_time` for `$time` and,
through FEAT-0093, a new `format_date` for `$date`. The spec first wrote
`$hour` and `$minute`; the built-in templates use the formatted time as one
value, so the words match the digits the settings pane shows and one formatter
owns the shape.

## 5. Voice selection

Through the Windows `SpeechSynthesizer`, reached via `ot_platform::speech`.
Voices are discovered from `SpeechSynthesizer.AllVoices` — **never by
hard-coded name**.

In order:

1. A voice whose language tag matches the active language (`ms-MY` or `en-US`).
2. Otherwise, any voice in the other supported language, **with a visible
   notice** that the announcement is in the wrong language.
3. Otherwise, play the chime only and show a setup hint naming the Windows path
   (Settings ▸ Time & Language ▸ Speech).

**No fallback is silent.** Each one is logged and visible in the settings status
line. A Malay voice being absent is common, so step 2 and step 3 are normal
paths, not error paths.

**Nor is a sound nobody heard.** When Windows has no usable sound output the
spoken announcement's line says so (`error-no-sound-output`) in place of
"Spoken by …"; the chime that stands in for a missing voice keeps its own line,
the hint to install one (BUG-0026).

## 6. Quiet hours

A start and an end time — 22:00 to 06:00, say — crossing midnight correctly.
During quiet hours:

| Suppressed | Not suppressed |
|---|---|
| Time announcements | **Azan** |
| Non-urgent toasts | Alarm |

Azan always has priority and is never suppressed
([11-prayer-and-azan.md](../11-prayer-and-azan.md) §9). A suppressed
announcement is dropped, not queued — an hour announced an hour late is wrong.

## 7. Audio

`rodio` for playback. One output stream at a time, owned by `ot-media` and
opened anew for each clip (ADR-022's amendment, BUG-0024), so an announcement
and an Azan clip cannot fight over the device. Speech and audio both run off
the UI thread.

When Azan and an announcement collide, the announcement is dropped and logged;
Azan is never interrupted or mixed. "Collide" includes the same moment: a sound
counts as playing from the instant it is asked for, before its output has
opened, so an announcement asked for in the same frame is dropped too
(BUG-0027).

## 8. Settings

Settings ▸ Announcements: the schedule, the 12/24-hour choice, whether to
include the date, the voice (with the detected voices listed and the fallback
state shown), a **Test** button that speaks immediately, and the chime fallback
choice. Settings ▸ Notifications holds the quiet-hours range, since it governs
toasts too. **As built:** there is no separate Notifications pane yet, so the
quiet-hours block sits on the Announcements pane under the voice it governs, set
apart by a rule, and its hint says it holds weather changes and ordinary
reminders as well as the voice.

## 9. Fluent keys

Prefix `announce-`: the spoken templates, the schedule labels, the voice-state
messages (matched · wrong-language notice · no voice), the setup hint, the test
button. Quiet-hours labels live under `settings-`.

## 10. Verification

| Check | Asserts |
|---|---|
| Voice selection order | matching tag → other language with notice → no voice → chime; driven by a fake voice list, not by the installed set |
| Templates | both languages render with correct hour and minute, 12- and 24-hour |
| Quiet hours | a range crossing midnight suppresses an announcement inside it and not outside it |
| Azan priority | an announcement colliding with Azan is dropped and logged |
| Schedule | every-15, every-30, hourly and custom entries land in the queue at the right times |

Then in the running app, which is the only place this can really be judged:
announcements in Malay **and** in English, with a Malay voice installed and
with none, and quiet hours observed (Phase 7's exit criteria).

```bash
cargo run -p omnitoaster -- --data-dir ./tmp-data
```

## 11. Open questions

1. Whether "end of day" should speak a summary (what fired, what is tomorrow)
   or only the time. **Answered (FEAT-0093):** only the time, as this spec says;
   a summary is a later idea if the owner asks.
2. Whether the wrong-language notice belongs in a toast or only in the settings
   status line — a toast per hour would be worse than the problem. **Answered
   (FEAT-0093):** the status line and the log only; no toast.

## What is implemented (2026-11-08)

Nothing. Phase 7 has not started; this file is the requirement.

**As built (FEAT-0093, 2026-11-29).** The whole phase:

- **Speech** (`ot_platform::speech`, WinRT `SpeechSynthesizer`, ADR-027).
  `voices()` lists what Windows has from `AllVoices` (id, display name, language
tag); `synthesize(text, voice)` asks the engine for its stream and reads the
  bytes of the WAV it produces, so the clip goes through `ot_media`'s one audio
  output as `Clip::Speech` and speech and the Azan cannot fight over the device.
  A build that is not on Windows answers `NotWindows`; nothing panics.
- **Voice selection** (`ot_ui::announcement::choose_voice`): the voice whose tag
  matches the active language, then a voice in the other supported language
  with a visible notice, then none. Driven by the list Windows gives, never a
  hard-coded name; a wrong-language reading is logged and shown in the pane's
  status line (§5 step 2), and no voice plays the chime with the setup hint
  (§5 step 3) when the chime fallback is on.
- **The schedule** (§3): the engine, as built there. Hourly, half-hourly,
  quarter-hourly, start and end of day with their own times, or up to 24 custom
  `HH:MM` times; `next_fire` is tested across a day boundary.
- **The words** (§4): `announce-time` and `announce-time-with-date` in both
  languages, from the shared formatter, with the 12/24-hour choice and the date
  as optional.
- **Quiet hours** (§6): a start and an end on the Announcements pane — there is
  no separate Settings ▸ Notifications pane yet, so the range lives beside the
  voice it governs, and the hint says it holds toasts too. A range crossing
  midnight is tested; an announcement inside it is dropped, not queued, and
  weather changes and non-urgent reminders are held the same way. Azan and every
  Alarm are never suppressed.
- **Azan priority** (§7): an announcement is dropped while any clip is playing —
  the Azan above all — never interrupted or mixed. `may_speak` is the whole rule
  and is tested.
- **The voice the user picks is the voice that speaks** (BUG-0020):
  `resolve_voice` returns the stored voice when it is still installed, even when
  its language differs from the app's — a deliberate choice, not the fallback —
  and only then the language's automatic order; a chosen voice Windows no longer
  has falls back with a notice in the pane. The engine is told only after the
  settings file is written, and Speak Now re-reads the settings first.
- **The pane** (§8): the switch, the schedule, the custom times, the 12/24-hour
  choice, the date choice, the voice list with its state, the chime fallback and
  Speak Now (the Test button), which speaks at once whatever the schedule says;
  quiet hours sit below it, set apart by a rule.
