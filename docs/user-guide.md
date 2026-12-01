# OmniToaster — user guide

OmniToaster sits in the notification area (the tray) beside the clock and shows
its own toasts: reminders you set, the Azan and prayer times for your place, a
weather change when you asked to be told, and — if you want it — the time
spoken aloud. Everything it knows stays in one folder beside the program.

This guide walks through the app in the order you will meet it. The Settings
window uses the same words, pane by pane, so the two can be read together.

## 1. Install and run

- OmniToaster is portable: there is no installer. Unzip the download into a
  folder you can write to and run `OmniToaster.exe`.
- The first run creates `OmniToasterData` beside the exe and opens Settings.
  Nothing is written to `%APPDATA%`, and nothing leaves the machine until you
  turn on a feature that needs the network.
- Closing Settings does not quit the app; it keeps running in the tray. Quit is
  in the tray menu.
- To start with Windows, switch on **Start with Windows** in General. It is off
  until you ask for it, and moving the folder is fine — the setting follows it.

## 2. First run

Settings opens on **General**: the language (English or Bahasa Melayu, applied
live), the theme (Dark, Light, or follow Windows), and the clock (Automatic is
24-hour in Malay and follows Windows in English). The title bar, the tray menu
and every pane follow the language you pick.

The tray icon is the app from then on: right-click it for the menu.

## 3. The tray menu

- **Open Settings** — the window.
- **Pause All Notifications** — for 30 minutes, for 1 hour, or until you resume.
  While paused, reminders and the spoken time wait; the Azan and alarms never do.
  The tooltip says when the pause ends.
- **Test Toast** — a sample toast, using the style you chose.
- **Snooze Last** — moves the last reminder on by its snooze length.
- **Quit OmniToaster** — asks first, because nothing is delivered afterwards.

## 4. Reminders

Settings ▸ Reminders lists your reminders as cards, each with its next time,
and the chosen card's form on the right.

- **New Reminder**: a title and a message, then when it should fire — once at a
  time, every day, every week on chosen days, every so many minutes or hours,
  or at a date. A reminder can also be an anniversary or a timer.
- **Its own look and sound**: an icon, a picture, an accent colour and a sound,
  each chosen from Libraries or uploaded on the spot. Left empty, the
  reminder's type supplies them.
- **Alarms** stay on screen until dismissed; other reminders fade after their
  duration. Snooze pushes one on by the length you set in the pane.
- **Missed reminders** (the PC was off or asleep) are listed at the top with
  Snooze and Dismiss instead of arriving as a burst of toasts. Their catch-up
  window is set in the same pane.
- The pane also holds the history of what fired and what you did with it.

## 5. Prayer times and Azan

Settings ▸ Prayer starts with the place, then the source and zone.

- **The place**: type a city or coordinates, or let the app suggest one on
  first run. Prayer times and weather can each have their own place.
- **The source**: inside Malaysia the default is **JAKIM e-Solat**, by zone
  code. Elsewhere, or by choice, the times are calculated; the pane is honest
  about which one you are seeing, and says when a calculated time is only an
  approximation inside Malaysia.
- **Per-prayer notifications**: each prayer can be told about, including Imsak
  and Dhuha. A reminder ahead of each prayer is optional and has its own
  minutes.
- **The Azan**: each prayer has its own template (title, message, accent, icon,
  picture and sound) and plays the Azan. The full Azan and the Subuh Azan are
  built in; a sound from Libraries can replace them. Tick **Use a custom style**
  to give one prayer's toast its own shape, width, opacity, border, glass, shadow
  or background; only what you change is that prayer's own, and the rest keeps
  following Appearance.
- **Today's times** are shown with where they came from, and the fetched copy
  is cached so the app can start offline. A dataset ships inside the app as a
  last resort; the labels say **saved copy**, **offline data** or **calculated**.

## 6. Weather

Settings ▸ Weather is off until you switch on **Notify me when the weather
changes**, and it has its own place (started from the prayer place once, and
no longer following it).

- It asks Open-Meteo, with the place rounded to about a kilometre.
- It checks on the interval you set (about every 15 minutes at the shortest,
  which is as often as the service updates).
- A change is told only when the new condition has been seen twice in a row, so
  a flickering forecast does not produce a stream of toasts. Choose the
  conditions you care about: clear, cloudy, windy, drizzle, rain, downpour,
  storm, snow, fog, hazy.
- A quick fall in temperature can be told about too, with its own degrees and
  hours.
- **Hazy** comes from Open-Meteo's air-quality reading (PM2.5 at or over
  35 µg/m³, fog still wins). **Windy** is a clear or cloudy sky with the wind at
  or over 30 km/h. Turning the pane off sends nothing.

## 7. Time announcements

Settings ▸ Announcements speaks the time aloud, in the app's language.

- **The schedule**: every hour, every 30 minutes, every 15 minutes, start of
  day, end of day (each with its own time), or up to 24 custom `HH:MM` times.
- **How it is read**: 24-hour or 12-hour, and whether the date is said too.
- **The voice**: Automatic picks the voice Windows has for the app's language;
  a voice can also be chosen by name. If Windows has no voice for the language,
  the app says so in the pane and in the log, reads it in the other supported
  language, or plays the chime when the chime fallback is on; the setup hint
  names the Windows page to add a voice.
- **Speak Now** speaks immediately, whatever the schedule says.
- An announcement is dropped, not delayed, if the time has passed or the Azan
  or any other clip is playing: two sounds never fight over the speakers.

## 8. Quiet hours

Quiet hours live on the Announcements pane. Pick a start and an end; a range
whose end is after its start is inside one day, and one that crosses midnight
(22:00 to 06:00, say) works as written. During quiet hours, the spoken time,
weather changes and ordinary reminders wait; **the Azan and every Alarm are
never held**. A held announcement is dropped, not played late.

## 9. Appearance and Animation

Settings ▸ Appearance chooses the toast's shape, its placement on a monitor,
the accent, and whether an icon or a picture leads. The preview is the real
toast, drawn by the same code. Settings ▸ Animation chooses how a toast comes
in and leaves, how long it holds, and can turn motion down for reduced motion.

## 10. Libraries

Settings ▸ Libraries holds the pictures, icons and sounds uploaded once and
then reused by any notification. Pictures and icons are checked before they are
copied (5 MB, 4096 × 4096, real image data); sounds are checked too (20 MB, ten
minutes). They are stored under content-hashed names, so the same file added
twice is stored once, and the supplied pictures are listed beside yours.

## 11. Updates

Settings ▸ Updates shows the running version and where this copy gets its
updates from — decided by where it was built and downloaded from, shown but not
editable. **Check for Updates** can be switched off, which sends nothing; an
optional once-a-day check never installs by itself.

**Check Now** looks, and a newer version is downloaded, verified against the
signed manifest and checksum, and staged beside the running program. **Restart
to Finish** swaps it in; if the new version does not start, the old one is put
back.

## 12. Your data

Everything is in `OmniToasterData` beside the exe:

- `config/settings.toml` — the settings.
- the database — reminders, templates, history, the caches.
- `assets/` — imported pictures and sounds, stored under hashed names.
- `cache/` — thumbnails and caches.
- `logs/` — the daily log, kept 14 days; and `logs/crash/`, the newest 20 crash
  reports. Both stay on the machine.

**Backup** is copying the folder while the app is closed. Restoring is copying
it back. Moving the folder is fine as long as autostart is pointed at it again
(the app refreshes the path if it is on and the folder has moved).

## 13. Troubleshooting

- **Nothing is arriving**: is a pause on, or quiet hours? The tray tooltip says
  when a pause ends, and quiet hours are on the Announcements pane.
- **No sound**: check the volume and output device; a reminder with no sound of
  its own uses its type's; the chime fallback plays when no speech voice exists.
- **The time is spoken in the wrong language**: Windows has no voice for the
  app's language. Add one in Windows Settings ▸ Time & Language ▸ Speech, or
  pick a voice by name in the Announcements pane.
- **No prayer times**: offline and nothing cached yet still shows the bundled
  or calculated times, labelled as such; check the zone and the place.
- **Weather never changes**: the pane is on, a place is set, notifications are
  on, and the conditions you want are ticked.
- **An update is refused**: the download did not match its signed manifest, or
  it did not start and was rolled back. Try again; the log says which.
- **The app will not start twice**: it is already running; it says so rather
  than opening a second copy.

The log and crash reports (section 12) name what happened; they contain no
reminder titles, no coordinates and no personal paths, so they can be attached
to an issue as they are.

## 14. Uninstalling

Quit from the tray. Delete the folder you unzipped — including
`OmniToasterData` — and turn off **Start with Windows** first if it was on.
There is nothing else to remove.

## 15. Licence and attribution

OmniToaster is MIT licensed. Official prayer times come from **JAKIM e-Solat**
(Jabatan Kemajuan Islam Malaysia); weather and air quality from Open-Meteo, and
the first-run place guess from ipapi.co. The bundled offline prayer dataset
exists so the app still works without a network.
