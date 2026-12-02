# Screenshots and GIFs

**Last updated:** 2026-12-02

What goes in this folder, how to capture it, and when it has to be retaken.
The root [README.md](../../README.md) and the bilingual user guide are the only
consumers.

## Status

**Thirty-one captured so far.** **Thirteen were retaken on 2026-12-02**, on v0.34.3's code, so that every Settings screenshot shows the rail as it is: `settings-general`, `settings-appearance`, `settings-animation`, `settings-reminders`, `settings-updates` and `settings-pictures`, each in both languages, and `settings-libraries-audio.png`. All thirteen were from before the rail had Announcements, and the General, Appearance, Animation and Updates ones still had the rail's old label, "Picture Library" ("Pustaka Gambar"). Dark, a debug build on a fresh scratch `--data-dir` with the network taken away, the language set in `settings.toml`, the panes driven through the accessibility tree and captured with `PrintWindow`: 896 × 599, and 896 × 780 for Reminders. The scratch folder was seeded straight into its database, not through the upload dialogs and the editor: two plain coloured pictures ("mosque-sample", "alarm-sample"), two short generated tones ("bell", and one with a long Malay name), and two reminders ("Pay the bills", "See the doctor"), the first open in the form on the right. Updates reads version 0.34.3, before the first check. Nothing is stale now. FEAT-0097 added `settings-prayer-style.png`, `settings-prayer-style-ms.png`, `prayer-toast-style.png` and `prayer-toast-style-ms.png`: Fajr's template in Settings ▸ Prayer with **Use a custom style** on (Pill, background `#104020`, the opacity following Appearance's 80%), and the Preview toast it makes, in both languages, Dark, from a debug build on a scratch `--data-dir`. The pane was driven through its accessibility tree and captured with `PrintWindow` at 896 × 974, scrolled so the template fills it. The toast's place line reads "Kuala Lumpur (WLY01)" from a cache row planted for the check; no prayer time is in either picture. `settings-prayer.png` and `settings-prayer-ms.png` were **retaken on 2026-12-01**, after v0.34.0: the whole pane in one window, Dark, a debug build on a scratch `--data-dir`, Kuala Lumpur set by hand (3.15, 101.69) and zone `WLY01`, the window sized from outside (`SetWindowPos`) to the pane's full height at the default width — 896 × 1,940 in English, 896 × 1,988 in Bahasa Melayu — and captured with `PrintWindow`. They now show the current rail, the Imsak, Dhuha and Jumu'ah switches, Prayer Toast Duration, the Icon row and **Use a custom style**. The English one's times are JAKIM's for `WLY01` on 1 December 2026, fetched live by the app itself — by a build with BUG-0023's fix, because v0.34.0's own request that day, 1 December to 31 January, was answered HTTP 500. A first take an hour earlier, with e-Solat's answer for December written into the cache by hand, was replaced by this one. The Malay one was taken with the network taken away and the cache empty, so it carries the calculated-fallback label, as before. FEAT-0096 added `weather-toast.png` and `weather-toast-ms.png`: a weather-change toast in both languages, from a debug build on a scratch `--data-dir` with `--simulate-weather 51`, the toast window captured at 360 × 152 on a Dark desktop. It shows the Drizzle / Hujan Renyai template and the drizzle picture. FEAT-0094/0095 added `settings-weather.png`, `settings-weather-ms.png`, `settings-announcements.png` and `settings-announcements-ms.png`: FEAT-0094/0095 added `settings-weather.png`, `settings-weather-ms.png`, `settings-announcements.png` and `settings-announcements-ms.png`: Settings ▸ Weather with no place set yet (notifications off, which is honest about the first run), and Settings ▸ Announcements with the voice Windows found and quiet hours below, Dark, 896 × 599, a debug build on a scratch `--data-dir`, English and Bahasa Melayu. They show the current rail. FEAT-0084 renamed the rail's "Picture Library" to "Libraries" ("Pustaka"), retook `settings-pictures.png` and `settings-pictures-ms.png` as Libraries ▸ Images (two sample pictures, debug build, scratch `--data-dir`) and added `settings-libraries-audio.png`. The settings screenshots that item left stale, the rail being in every one of them, were retaken on 2026-12-02 (above). FEAT-0080 added `settings-updates.png` and `settings-updates-ms.png`: Settings ▸ Updates before the first check, Dark, 896 × 600, a debug build on a scratch `--data-dir`. `settings-reminders.png` and `settings-reminders-ms.png` were retaken for FEAT-0073's two columns: 896 × 780, two reminders ("Pay the bills", "See the doctor") and the first open in the form on the right, Dark, a debug build on a scratch `--data-dir`; retaken once more for FEAT-0085's cards and their gap, the same two reminders on the same window, Dark, a debug build on a scratch `--data-dir`; and again for FEAT-0091, whose editor now has an Icon row (App Icon, with no icon library in that scratch folder) above Picture. Phase 5 added `settings-prayer.png` (English, JAKIM times fetched live, a place typed by hand as 3.14, 101.69) and `settings-prayer-ms.png` (Malay, offline with an empty cache, so the calculated fallback), each the whole pane on a 900 × 2200 window, debug build, scratch `--data-dir`, cropped. Neither location is anyone's real one. A toast could not be captured this way (its transparent window is not what `PrintWindow` sees here), so there is no `azan-toast.png` yet. Before that: When Phase 3 closed: `toast-dark.png`, `toast-light.png`, `toast-shapes.png` (retaken, now with the action row) and `toast-glass.png`, real toasts captured from the screen over a plain backdrop window of the capture script's own — dark, light, or red and blue stripes for glass — which covers the screen's corner so no desktop shows, each cropped to its toast's window from a debug build on a scratch `--data-dir`; `anim-slide.gif` and `anim-genie.gif`, one toast fired with Show a Test Toast in a **release** build (a debug build under a capture loop drops below 30 fps and the app rightly finishes the animation as a fade), framed every ~45 ms over the dark backdrop and played back at the captured intervals; and `settings-appearance.png`, `settings-appearance-ms.png` (retaken: the taller preview), `settings-animation.png` and `settings-animation-ms.png` on a fresh scratch folder; `settings-pictures.png` and `settings-pictures-ms.png`, the Picture Library in both languages, taken from a debug build on a scratch `--data-dir` when FEAT-0025 landed, with three plain coloured test pictures; and `settings-general.png` and `settings-general-ms.png`,
the Settings ▸ General pane in both languages, taken from a release build on a
scratch `--data-dir` when FEAT-0014 landed and retaken from a debug build for
FEAT-0047 with the Clock row; and `settings-reminders.png` and
`settings-reminders-ms.png`, Settings ▸ Reminders' Snooze section with a
custom length, Dark, from a debug build on a scratch `--data-dir` when
FEAT-0043 landed, retaken for FEAT-0045, and retaken again for FEAT-0046 with
a weekly reminder (one offset, Monday and Thursday) open in the editor, in
Dark, from a scratch folder a debug build had made through the editor, and
retaken for FEAT-0047, its row now saying how it repeats. Six names in the table below are
still reserved and not captured, though the phases that produce their screens
have all landed: `tray-menu.png`, `azan-toast.png`, `flow-first-run.gif`,
`flow-create-reminder.gif`, `flow-language-switch.gif` and `flow-update.gif`.
The README names two of them — the tray menu and the reminder flow, which it
calls `flow-reminder.gif` — and says plainly that they do not exist yet rather
than linking to nothing.

They were captured with `PrintWindow` on the app's own window handle rather
than a desktop grab, which is what gives a crop with no desktop behind it, and
quantised with `magick <in> -strip -colors 256 -define png:compression-level=9
<out>` — both under 10 KB.

## What we keep

| File | Shows | First captured in |
|---|---|---|
| `toast-dark.png` | The test toast, rounded rectangle, over a Dark window | Phase 2 (captured; retaken in Phase 3) |
| `toast-light.png` | The same toast over a Light window | Phase 2 (captured; retaken in Phase 3) |
| `toast-glass.png` | A Rectangle toast with Acrylic glass over stripes | Phase 3 (captured) |
| `toast-shapes.png` | Rectangle, rounded and pill side by side | Phase 2 (captured; retaken in Phase 3) |
| `settings-general.png` | Settings ▸ General, English | Phase 1 (retaken 2026-12-02) |
| `settings-general-ms.png` | Settings ▸ General, Bahasa Melayu | Phase 1 (retaken 2026-12-02) |
| `settings-appearance.png` | Settings ▸ Appearance with the live preview | Phase 2 (captured; retaken in Phase 3; retaken 2026-12-02) |
| `settings-appearance-ms.png` | The same, Bahasa Melayu | Phase 2 (captured; retaken in Phase 3; retaken 2026-12-02) |
| `settings-animation.png` | Settings ▸ Animation, English | Phase 3 (captured; retaken 2026-12-02) |
| `settings-animation-ms.png` | The same, Bahasa Melayu | Phase 3 (captured; retaken 2026-12-02) |
| `settings-pictures.png` | Settings ▸ Libraries ▸ Images: two uploaded pictures and the built-in ones, English | Phase 2 (captured; retaken for FEAT-0027 and FEAT-0084; retaken 2026-12-02) |
| `settings-libraries-audio.png` | Settings ▸ Libraries ▸ Audio with two sounds, English | FEAT-0084 (captured; retaken 2026-12-02) |
| `settings-pictures-ms.png` | The same, Bahasa Melayu | Phase 2 (captured; retaken for FEAT-0027 and FEAT-0084; retaken 2026-12-02) |
| `settings-prayer.png` | Settings ▸ Prayer: location, zone, notifications, templates and today's times, English | Phase 5 (captured; retaken after v0.34.0) |
| `settings-prayer-ms.png` | The same, Bahasa Melayu, with the calculated fallback label | Phase 5 (captured; retaken after v0.34.0) |
| `settings-prayer-style.png` | Settings ▸ Prayer ▸ Prayer Templates: Fajr with a custom style (Pill, a green background), English, Dark | FEAT-0097 (captured) |
| `settings-prayer-style-ms.png` | The same, Bahasa Melayu | FEAT-0097 (captured) |
| `settings-weather.png` | Settings ▸ Weather with no place set yet, English, Dark | FEAT-0095 (captured) |
| `settings-weather-ms.png` | The same, Bahasa Melayu | FEAT-0095 (captured) |
| `settings-announcements.png` | Settings ▸ Announcements: voice and quiet hours, English, Dark | FEAT-0095 (captured) |
| `settings-announcements-ms.png` | The same, Bahasa Melayu | FEAT-0095 (captured) |
| `settings-updates.png` | Settings ▸ Updates before the first check, English, Dark | FEAT-0080 (captured; retaken 2026-12-02) |
| `settings-updates-ms.png` | The same, Bahasa Melayu | FEAT-0080 (captured; retaken 2026-12-02) |
| `settings-reminders.png` | Settings ▸ Reminders: the list with a reminder open in the editor, English | Phase 4 (captured; retaken for FEAT-0045 and FEAT-0046; retaken 2026-12-02) |
| `settings-reminders-ms.png` | The same, Bahasa Melayu | Phase 4 (captured for FEAT-0043; retaken 2026-12-02) |
| `tray-menu.png` | The tray menu, both languages | Phase 1 |
| `azan-toast.png` | An Azan toast with the JAKIM source label | Phase 5 |
| `weather-toast.png` | A weather-change toast, English (Drizzle) | FEAT-0096 (captured) |
| `weather-toast-ms.png` | The same, Bahasa Melayu (Hujan Renyai) | FEAT-0096 (captured) |
| `prayer-toast-style.png` | Fajr's Preview toast wearing its own style: a pill on a green background, English | FEAT-0097 (captured) |
| `prayer-toast-style-ms.png` | The same, Bahasa Melayu | FEAT-0097 (captured) |
| `anim-slide.gif` | The slide-in and slide-out animation | Phase 3 (captured) |
| `anim-genie.gif` | The Genie animation | Phase 3 (captured) |
| `flow-first-run.gif` | First run: consent, location, zone confirmation | Phase 5 |
| `flow-create-reminder.gif` | Creating a reminder and watching it fire | Phase 4 |
| `flow-language-switch.gif` | Switching language live, tray and settings | Phase 1 |
| `flow-update.gif` | The in-app updater finding and applying a release | Phase 9 |

Each screen that exists in both languages gets both, named `-ms` for the Malay
one. A screen whose Malay layout is identical in every respect may share one
image, and the table says so when that is the case.

## How to capture

1. Run the app against a **scratch** data folder, never the real one:

```bash
cargo run -p omnitoaster -- --data-dir ./tmp-data
```

2. Seed it with the same demo content every time, so successive captures are
   comparable: one event reminder, one anniversary, one timer, Kuala Lumpur as
   the location, zone `WLY01`, Dark theme, default toast style.
3. Capture at **100% DPI** at the window's default size, unless the image is
   specifically about DPI or a narrow window — the README should not show a
   layout nobody will see.
4. Crop to the window, with no desktop background and no other application
   visible. A toast capture keeps a little surrounding desktop so its
   transparency and shadow read correctly.
5. Quantise PNGs before committing. These go in the repository and are served
   from the README, so a 4 MB screenshot is a defect.
6. GIFs: record the flow, then build the GIF with ImageMagick. Keep them under
   a few seconds and under about 2 MB; a GIF is there to show a motion, not to
   replace the text.

## When they have to be retaken

A batch that changes **what a screen looks like** retakes that screen's
screenshot, and where a flow changed, its GIF, **before the batch merges**. A
new feature with a visible screen gets a screenshot in the README, and the
README's feature text describes it too — not only the CHANGELOG
([.claude/rules/docs-and-release.md](../../.claude/rules/docs-and-release.md)).

This is checked by `spec-guard` as part of the paperwork, so a UI change with a
stale screenshot is a review finding, not an oversight.

## Attribution

Any screenshot showing prayer times carries the "Source: JAKIM e-Solat" label
as the app shows it, in the language of that capture
([11-prayer-and-azan.md](../11-prayer-and-azan.md) §1). A screenshot must never
be cropped to hide it.

## What does not go here

User-supplied media, test fixtures, the app icon (`assets/icon/`), and anything
containing a real person's data. The demo content above is the only content
that should ever appear in a committed capture.
