# Spec — Reminders and scheduling

**Status:** approved · **Last updated:** 2026-11-19 · **Source:** [PROPOSAL.md](../../PROPOSAL.md) §8.9, §8.10
**Owner crates:** `ot-sched`, `ot-store`, `ot-ui` · **Phase:** 4

## 1. Purpose

The scheduler and the reminders it fires. The scheduler is **the single source
of time** for the whole app: prayer times, weather checks and announcements all
become entries in its queue. Nothing else decides when something happens.

## 2. User stories

- As **Mei**, I want a reminder a week before, a day before and on the day, so
  an anniversary never arrives unannounced.
- As **Mei**, I want a missed reminder to be waiting for me when I turn the PC
  back on, not silently gone.
- As **anyone**, I want snooze to mean snooze — and to stop nagging me after a
  sensible number of tries.

## 3. Types

Azan Prayer · Weather change · Event · Task · Anniversary · Fatigue (eye break,
posture, hydration, work-hour limit) · Timer · Alarm · Payment · Appointment ·
Custom.

Each type has its own template in both languages
([specs/toast.md](toast.md) §8). The type key is a stable identifier and never
changes with the UI language
([05-data-model-and-storage.md](../05-data-model-and-storage.md)).

Fatigue covers all four sub-kinds, each with its own default schedule, and the
user chooses which to enable. The work-hour limit counts **elapsed wall time**
from the first fatigue reminder of the day, not measured activity (§14,
question 2).

As built (FEAT-0048):

| Kind | Default | Range |
|---|---|---|
| Eye break | every 20 minutes | 1–240 minutes |
| Posture | every 30 minutes | 1–240 minutes |
| Drink water | every 60 minutes | 1–240 minutes |
| Work-hour limit | once, after 8 hours | 1–16 hours |

All four are off until the user switches them on, in Settings ▸ Reminders'
Fatigue Reminders. **The day** they count from is the working day: it begins
when the PC is first in use — the app starts, or the machine wakes — and the
first break comes one interval in, which is where "the first fatigue
reminder of the day" sits. Midnight does not end a working day; **an hour or
more** with the PC off or asleep, or the app not running, does, and the next
use begins a new one. The day's start is kept in the database (`settings`:
`fatigue.workday_start`, `fatigue.last_alive`), so a restart within the hour
carries on the same day. The work-hour limit fires once a day and is never
`done`. A fatigue fire that came due while the PC was away is skipped, not
listed as missed. Each kind is a reminder row the section manages — trigger
`every` or `work_hours`, no title of its own, so its toast says the type's
name and text — and it is left out of Your Reminders.

## 4. Triggers

- **At the exact time.**
- **Offset before:** 1 week · 2 days · 1 day · 1 hour · 15 minutes · custom
  (minutes, hours, days). A reminder may carry several offsets, each firing
  separately.
- **Recurrence:** once · daily · weekly · monthly · yearly (anniversaries) ·
  custom pattern. **Custom** is an interval over the fixed set — every *N*
  days, weeks, months or years — and weekly may name several weekdays; there is
  no expression language (§14, question 1). A monthly or yearly date the month
  does not have (the 31st, 29 February) falls on the month's last day.

A reminder with offsets fires at each offset **and** at its own time: "a week
before, a day before and on the day" is two offsets. Offsets in minutes and
hours are elapsed time; offsets in days and weeks are calendar days, so "1 day
before 07:00" is 07:00 the day before even when a DST change made that day 23
or 25 hours long. Two fires that land on the same instant — a daily reminder
whose 1-day offset meets the next day's own fire — are one fire, not two toasts
at once. An interval of every 0 never fires.

`trigger_json` and `recurrence_json` hold the detail; `next_fire_at` is the one
denormalized field the scheduler reads.

## 5. Snooze

5 minutes · 15 minutes · 1 hour · 1 day · custom. **Default maximum 10 snoozes
per reminder**, after which the toast offers only Dismiss and says so. Each
snooze is recorded in `snooze_log` with its count.

The toast's Snooze puts the reminder off for the length chosen in Settings ▸
Reminders — 15 minutes by default; a custom length is 1 minute to a week. The
limit (1 to 50) counts **one fire's chain** of snoozes: a snooze of a snooze
counts on, and a recurring reminder's next occurrence starts again at zero, so
a daily reminder is not unsnoozable for ever after its tenth snooze. The
scheduler refuses a snooze at the limit even if one is asked for. A snoozed
reminder's status is `snoozed` until its snooze fires, and the waiting snooze
is the latest `snooze_log` row, so it survives a restart; `next_fire_at` is
the earlier of the snooze and the reminder's own next time.

## 6. Missed reminders

If the PC was off or asleep, missed items are listed at next start with dismiss
and snooze options, rather than firing all at once.

| Catch-up window | For |
|---|---|
| 1 hour | Azan |
| 24 hours | everything else |

Both configurable. Anything older than its window is dropped with a log line,
not shown — a reminder from three weeks ago is noise.

How it works (FEAT-0045):

- A fire is **missed** when it is due more than a minute late — the PC was off
  or asleep, or the clock jumped. Within a minute it is an ordinary toast.
- At start, a reminder whose stored `next_fire_at` has passed is queued at that
  time, not skipped, so the scheduler sees it was missed. The same holds after
  a resume or a clock jump, which rebuild the queue.
- Of a recurring reminder's skipped occurrences, only the **latest** is listed,
  if it is inside the window; the older ones are dropped with one log line
  giving their count and one `missed` row at the newest of them. A one-off
  outside the window is dropped the same way.
- Listed fires are written as `missed` and gathered in **Settings ▸ Reminders,
  Missed Reminders**, each with its title, "Due …" through the one formatter,
  and Snooze (greyed at the snooze limit) and Dismiss, which write `snoozed`
  and `dismissed`. One toast says reminders were missed; its Open lands on the
  list. The list says "No reminders were missed." when it is empty.
- The list lives for the run: a missed reminder left there when the app quits
  has its `missed` row and is not listed again.
- The window for reminders is Catch-Up Window (Hours) in Settings ▸ Reminders,
  1 to 168, `[reminders] missed_window_hours`. **Azan's one-hour window comes
  with Azan in Phase 5**; nothing generates an Azan fire before then.

## 7. Time correctness

This is where this feature earns its keep, and where it is easiest to get
wrong.

- The scheduler stores each reminder's **next absolute fire time** and
  recomputes it after: a DST transition, a system resume, a clock change, a time
  zone change, midnight, and any edit to the reminder.
- It **never relies on a long sleep.** It waits on a bounded timeout and
  re-examines the queue, so a suspended machine cannot carry a stale deadline.
- A recurring reminder's next occurrence is computed in the **local wall clock**,
  not by adding 24 hours — "every day at 07:00" stays 07:00 across a DST
  boundary. A wall-clock time a DST gap skips fires when the gap ends (02:30 on
  a day that jumps from 02:00 to 03:00 fires at 03:00); one a DST fold repeats
  fires once, on its first pass.
- A clock jumped forward, or a resume, fires each reminder it skipped **once**,
  not once per skipped occurrence; listing them instead is §6. A clock set back
  does not fire a one-off reminder again: one that has fired its last is
  marked `done`. A recurring one follows the wall clock and fires when its time
  comes round again.
- JAKIM prayer times are read in `Asia/Kuala_Lumpur` and converted to absolute
  timestamps when the queue is built, regardless of the PC's own zone
  ([11-prayer-and-azan.md](../11-prayer-and-azan.md) §4).
- A reminder fires **within one second** of its target (Phase 4's exit
  criterion).

## 8. Priority

When two things want the screen at once:

```
Azan  >  Alarm  >  everything else  >  time announcement
```

Quiet hours suppress announcements and non-urgent toasts; **Azan always has
priority** and is never suppressed
([specs/announcements.md](announcements.md)).

## 9. Data

`reminder`, `snooze_log`, `notification_log`, `category` — see
[05-data-model-and-storage.md](../05-data-model-and-storage.md). Migration
`003_locale_keys.sql` belongs to this phase — it was planned as `002`, which
Phase 2's `002_asset_label.sql` took. A reminder also carries its own picture,
header icon, accent and sound (`image_id`, `icon_id`, `accent_color`,
`sound_mode` and `sound_id`, migrations 011 and 012, FEAT-0086 and FEAT-0091);
each is NULL for its type's default, and the icon for the app's own after that.

`notification_log` records every fire with its action and source, which is what
makes the history pane and the "did it actually fire?" question answerable. It
is pruned at 90 days.

## 10. UI

**Two columns (FEAT-0073).** Settings ▸ Reminders puts the reminders' titles in a
column on the left, each with when it next fires, and the chosen reminder's form
and history on the right; New Reminder and Cancel empty that same form rather than
opening another, so one blank form is always on show. A window too narrow for two
columns (the pane under 640 points) stacks them, the list above the form. The
missed list stays above both, and the fatigue and snooze settings below, full
width.

**Cards (FEAT-0085).** Each reminder is a card: its title in the body face over
the type and next fire in the dim colour, in a raised rounded box that fills the
column. The chosen card is filled with the selection colour, and the pointer over
one turns into a hand and outlines it in the accent. Long titles and lines
truncate rather than wrap, so every card is one fixed height; the list scrolls at
a dozen cards beside the form (five stacked) and lays out only the cards in view,
so a thousand reminders cost what a short list does. A blank form nobody has touched does not scold: its Save is disabled and the
empty-title message waits until there is something to correct.

Settings ▸ Reminders: the list, the editor, categories, lead offsets and snooze
defaults ([04-ui-design.md](../04-ui-design.md)). Deleting a reminder and
clearing history are both guarded. The list has an empty state; the editor
validates and says what is wrong in the user's language.

As built (FEAT-0046), top to bottom: Missed Reminders (§6); Your Reminders,
with New Reminder, a loading and an empty state, and each row's card — its title
and "type · next …" (or "· snoozed until …", "· done"), formatted once when the
list arrives and drawn only while in view (FEAT-0085); the editor — Title, Details, Type (the
twelve), Icon (the Icons then the Images library; FEAT-0091), Picture (the Images
library), Accent, Sound (silence, the short chime or an Audio library clip;
FEAT-0086), Date and Time (the shared date and time
fields), Remind Me Before (any
number of amount and unit rows), Repeat (Never, Days, Weeks, Months, Years)
with Repeat Every and, for Weeks, the weekdays; Save, Cancel and Delete — then
the reminder's History, the last twenty rows, with Clear History; then the
Snooze section (§5) and the catch-up window (§6).

- Validation: an empty title, and a time after which the reminder would never
  fire, each said under its own field; Save is disabled while either stands.
- Delete and Clear History ask first, inline, with Keep It to back out.
  Deleting keeps the reminder's history rows, unlinked, until they age out.
- Saving an edit sets the reminder active again: a finished one-off moved to
  a later time fires, and a waiting snooze is replaced by the edited time.
- A reminder's own picture, header icon, accent and sound are saved with it
  (FEAT-0086, FEAT-0091). Empty is its type's template's, then the built-in
  picture, the app's own icon and the global accent; an empty sound is silence,
  which a reminder always was. Removing a library entry that a reminder uses asks
  first and clears the reference, so the toast falls back rather than naming a
  file that is gone.
- The snooze length is the pane's one setting for every reminder; a
  per-reminder snooze length would need a column and is not built.
- The reminders live on their own thread with their own connection, like the
  image library; after a save or delete it tells the scheduler (`Changed`,
  `Removed`). Open on a reminder's toast selects it here.


## 11. Fluent keys

Prefix `reminder-`: type names, offset labels, recurrence labels, snooze
labels, validation messages, the missed-reminders list, the empty state. Every
date and time in them goes through `ot_i18n::format_datetime`, never a manual
format string.

As built (FEAT-0047): the list row says how a reminder repeats ("Custom ·
every 2 weeks on Saturday and Sunday · next …"), the editor says it under
Repeat ("Repeats every 2 weeks on Saturday and Sunday."), and an offset fire's
toast gives the event's own date and time in its header and "1 day before" in
its action row. The phrases are `ot_i18n::format::before`, `every` and `list`;
`ot_ui::phrases` maps the stored offsets and repeats onto them. Every cached
piece of text — the list's rows, the open history, the missed list, the
repeat summary — is said again when the language or the Clock changes.

## 12. Threading

The scheduler runs on its own thread and owns the queue. It sends fire events
to the UI through a bounded channel drained at frame start, and receives edits
back the same way. Nothing blocks the UI thread; nothing calls `block_on`
([ADR-002](../08-decisions.md)).

## 13. Verification

| Check | Asserts |
|---|---|
| Recurrence math | daily, weekly, monthly, yearly across month ends and leap years |
| DST | "every day at 07:00" stays 07:00 across both transitions, in both directions |
| Offsets | several offsets on one reminder each fire once |
| Snooze | the count limit is enforced and recorded |
| Resume | a queue built before a simulated resume is recomputed, not trusted |
| Missed | items inside the window are listed, items outside are dropped and logged |
| Timing | a reminder fires within one second of target |
| Migration | `003` on a fresh and on an existing database |

Then in the running app: create a reminder, let it fire, snooze it, dismiss it,
check the history row.

```bash
cargo run -p omnitoaster -- --data-dir ./tmp-data
```

## 14. Open questions

1. ~~Whether a "custom pattern" recurrence needs a real expression language or
   whether the fixed set plus an interval covers every case the owner wants.~~
   **Answered 2026-11-19, when Phase 4 started on the owner's "just proceed":**
   the fixed set plus an interval and chosen weekdays (§4). Reopened if the
   owner wants more.
2. ~~Whether the work-hour-limit fatigue kind needs to track actual activity, or
   only elapsed wall time since the day's first reminder.~~ **Answered the same
   way:** elapsed wall time (§3). Tracking activity would need input hooks the
   app has no other use for.

## What is implemented (2026-11-19)

Phase 4 is built and merged; its items are CR-0007 and FEAT-0039 to FEAT-0048
in `docs/TASKS.md` under `v0.4.0`, all `Completed`. The list below is the
record as each landed; later items (cards, the two columns, a reminder's own
icon, picture, accent and sound) are noted in the sections they changed.

- **The store (FEAT-0039).** Migration `003_locale_keys.sql` adds the
  `category` key columns (`prayer_key`, `weather_key`, `type_key`, one
  template per key), `authored_lang` on `category` and `reminder` (`en-US` or
  `ms-MY` only), and seeds a template with no custom text for each built-in
  reminder type: `reminder-event`, `-task`, `-anniversary`, `-fatigue-eye`,
  `-fatigue-posture`, `-fatigue-hydration`, `-fatigue-work-hours`, `-timer`,
  `-alarm`, `-payment`, `-appointment`, `-custom`. Azan and weather changes are
  seeded with their own keys by Phases 5 and 6.
- `ot_store::reminders` creates, reads, lists, updates and deletes reminders
  with parameterized statements. `trigger_json` and `recurrence_json` are typed
  (`Trigger`, `Recurrence`) and a field this build does not know is refused; a
  row it cannot read is an error from `reminder()` and is left out of
  `reminders()` with a log line. An edit clears `next_fire_at`, which only the
  scheduler writes (`set_next_fire_at`).
- Snoozes are recorded with their running count; `notification_log` rows are
  written with their action and pruned at 90 days on every start. Instants are
  stored as UTC text (`2026-11-19T00:00:00.000Z`) so they compare as text.

- **Recurrence and offsets (FEAT-0040).** `ot_sched::recurrence::next_fire`
  gives the first fire strictly after an instant, in a given zone: once, every
  *N* days, weeks (on chosen weekdays), months or years, counted from the
  reminder's own date; the 31st and 29 February clamped to the month's end and
  back again; gaps and folds as §7 says; offsets as §4 says. A pure function,
  tested in `America/New_York` for DST, since Malaysia has none.

- **The scheduler thread (FEAT-0041).** `ot_sched::scheduler` runs the thread
  `scheduler`, which owns the store's connection it was given and a queue of
  each active reminder's next fire, written to `next_fire_at`. It waits on its
  command channel for at most 30 seconds and never past local midnight,
  re-reading the wall clock on every wake. `Command::Changed`, `Removed` and
  `Recompute` come in on that channel; the queue is rebuilt from the database
  at midnight, on a clock jump it measures itself (the wall clock against the
  monotonic one, beyond 2 seconds), on a zone that differs from the last wake's,
  and on `ot_platform::system_events`' clock change and resume. Fires go out on
  a channel of 64; a full one holds them and retries every 100 ms. The UI
  drains it at frame start and, until FEAT-0042 makes them toasts, logs each.
  The log line `reminder fired` gives the target and `late_ms`.
- **Types and their toasts (FEAT-0042).** Each fire carries the reminder and
  its template, read at the moment it fires, so the UI never touches the
  database. `ot_ui::reminder_toast::content` is the one function that builds
  a reminder's toast: the user's title and body as typed; failing those, the
  template's custom text; failing that, the type's Fluent name
  (`reminder-<type>`) and text (`reminder-<type>-body`) in the active
  language. A template's picture and accent apply; until a template chooses a
  picture, Alarm and Timer show the built-in alarm clock, Appointment the
  meeting and Event the training picture. An Alarm goes to the front of the
  toast queue — it never pushes a toast already on screen off it. A fire
  during a pause shows nothing and is recorded `missed`; every other fire is
  recorded `shown`, and Dismiss and Open record `dismissed` and `opened`,
  sent to the scheduler's thread, which holds the store. Open brings Settings
  forward; landing on the reminder is FEAT-0046's pane.
- **A reminder's own picture, header icon, accent and sound (FEAT-0086,
  FEAT-0091).** The editor has Icon, Picture, Accent and Sound rows: the icon
  lists the Icons then the Images library (a header takes either) with the app's
  own icon as the empty choice, the picture lists the Images library with the
  type's built-in picture as the empty choice, the accent is a checkbox and a
  colour, and the sound is silence (the default), the short chime or the Audio
  library, with "Upload a New …" last in each. They are stored on `reminder`
  (migrations 011 and 012): `image_id`, `icon_id` and `sound_id` reference
  `asset`, so removing an entry clears it, the Libraries pane's in-use question
  counts a reminder too, and the toast falls back to the type's template and
  then the built-in picture, the app's own icon and the global accent.
  `reminder_toast::content` takes the reminder's own picture, icon and accent
  first; `reminder_toast::clip_for` its own sound first, then its type's
  template's, then silence. The sound stops with the toast, as a prayer's does.
- **Snooze (FEAT-0043).** §5 as written: Snooze on a reminder's toast sends
  `Command::Snooze` with the fire's count so far and the current length and
  limit; the scheduler records the snooze, a `snoozed` history row and the
  `snoozed` status, and queues the return beside the reminder's own schedule.
  Settings ▸ Reminders holds Snooze Length (5 Minutes, 15 Minutes, 1 Hour,
  1 Day, Custom with Custom Length in minutes) and Snooze Limit, saved to
  `[reminders]` in `settings.toml`.
- **Persistent alarms (FEAT-0044).** An Alarm's toast stays until acted on,
  up to ten minutes (`docs/specs/toast.md` §6), and closing at that cap
  untouched writes a `missed` history row; every other type keeps the 3–60 s
  display duration. A debug build's `--alarm-cap <seconds>` shortens the cap
  for checking it.
- **Settings ▸ Reminders (FEAT-0046).** §10 as built: `ot_ui::reminder_book`
  (the thread), `ot_ui::reminder_editor` (the editor and its validation),
  `ot_ui::reminders` (the list, the history, the missed list, the Snooze
  section) and `ot_ui::fields` (the shared date and time fields).
- **Fatigue reminders (FEAT-0048).** §3 as built: `ot_sched::fatigue` (the
  schedule from the day's start), the working day in `scheduler::Core`
  (`WORKDAY_GAP`, kept in `settings`), `Trigger::Every` and
  `Trigger::WorkHours` in the store, and the section in `ot_ui::reminders`.
- **Missed reminders (FEAT-0045).** §6 as written, for every type but Azan,
  whose window comes with it in Phase 5. `Fired::missed` marks a fire more
  than a minute late; `Core::set_missed_window` / `Command::SetMissedWindow`
  carry the window from Settings.
