//! Time announcements: when to speak, what to say, which voice, and when to
//! keep quiet (Phase 7, docs/specs/announcements.md).
//!
//! The schedule is a handful of wall-clock times a day, worked out from the
//! settings in the PC's own zone: hourly, half-hourly, quarter-hourly, the start
//! or the end of the day, or the user's own times. A late announcement is
//! dropped, not queued — an hour announced an hour late is wrong — and quiet
//! hours hold it. A fire is synthesised off the UI thread by
//! ot_platform::speech and handed over as the bytes ot_media plays, so speech
//! and the Azan share one output stream and the Azan always wins.

use jiff::civil::Time;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

use ot_core::settings::{ANNOUNCEMENT_SCHEDULES, AnnouncementSettings, QuietHours};
use ot_platform::speech::Voice;

/// The schedules Settings ▸ Announcements offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    Hourly,
    HalfHourly,
    QuarterHourly,
    StartOfDay,
    EndOfDay,
    Custom,
}

impl Schedule {
    pub fn parse(name: &str) -> Self {
        match name {
            "half-hourly" => Self::HalfHourly,
            "quarter-hourly" => Self::QuarterHourly,
            "start-of-day" => Self::StartOfDay,
            "end-of-day" => Self::EndOfDay,
            "custom" => Self::Custom,
            _ => Self::Hourly,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Hourly => ANNOUNCEMENT_SCHEDULES[0],
            Self::HalfHourly => ANNOUNCEMENT_SCHEDULES[1],
            Self::QuarterHourly => ANNOUNCEMENT_SCHEDULES[2],
            Self::StartOfDay => ANNOUNCEMENT_SCHEDULES[3],
            Self::EndOfDay => ANNOUNCEMENT_SCHEDULES[4],
            Self::Custom => ANNOUNCEMENT_SCHEDULES[5],
        }
    }
}

/// `HH:MM`, the form the settings file keeps its clock times in.
pub fn clock(text: &str) -> Option<Time> {
    let (hour, minute) = text.trim().split_once(':')?;
    let hour = hour.parse::<i8>().ok()?;
    let minute = minute.parse::<i8>().ok()?;
    Time::new(hour, minute, 0, 0).ok()
}

/// The times of day a schedule names, in order, for today or any day.
pub fn times_of_day(schedule: Schedule, settings: &AnnouncementSettings) -> Vec<Time> {
    let at = |hour: i8, minute: i8| Time::new(hour, minute, 0, 0).ok();
    match schedule {
        Schedule::Hourly => (0..24).filter_map(|hour| at(hour, 0)).collect(),
        Schedule::HalfHourly => (0..24)
            .flat_map(|hour| [at(hour, 0), at(hour, 30)])
            .flatten()
            .collect(),
        Schedule::QuarterHourly => (0..24)
            .flat_map(|hour| [at(hour, 0), at(hour, 15), at(hour, 30), at(hour, 45)])
            .flatten()
            .collect(),
        Schedule::StartOfDay => clock(&settings.day_start).into_iter().collect(),
        Schedule::EndOfDay => clock(&settings.day_end).into_iter().collect(),
        Schedule::Custom => {
            let mut times: Vec<Time> = settings
                .custom_times
                .iter()
                .take(24)
                .filter_map(|text| clock(text))
                .collect();
            times.sort_unstable();
            times.dedup();
            times
        }
    }
}

/// When the next announcement is due after `now`, in the PC's own zone.
pub fn next_fire(
    settings: &AnnouncementSettings,
    now: Timestamp,
    tz: &TimeZone,
) -> Option<Timestamp> {
    let local = now.to_zoned_datetime(tz.clone());
    let today = local.date();
    let now_time = local.time();
    let times = times_of_day(Schedule::parse(&settings.schedule), settings);
    for time in &times {
        if *time > now_time
            && let Ok(zoned) = today.to_datetime(*time).to_zoned_datetime(tz.clone())
        {
            return Some(zoned.timestamp());
        }
    }
    let first = times.first()?;
    let tomorrow = today.tomorrow().ok()?;
    tomorrow
        .to_datetime(*first)
        .to_zoned_datetime(tz.clone())
        .ok()
        .map(|zoned| zoned.timestamp())
}

/// Whether `now` is inside the quiet hours. A range whose end is before its
/// start crosses midnight, as 22:00 to 06:00 does.
pub fn quiet_at(quiet: &QuietHours, now: Timestamp, tz: &TimeZone) -> bool {
    if !quiet.enabled {
        return false;
    }
    let (Some(start), Some(end)) = (clock(&quiet.start), clock(&quiet.end)) else {
        return false;
    };
    let time = now.to_zoned_datetime(tz.clone()).time();
    if start <= end {
        time >= start && time < end
    } else {
        time >= start || time < end
    }
}

/// Which voice is to speak, given the voices Windows has and the active
/// language tag. Every fallback is the caller's to log and show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceChoice {
    /// A voice whose language is the one wanted.
    Matching(Voice),
    /// A voice in the other supported language: the announcement is spoken, in
    /// the wrong language, with a notice.
    Other(Voice),
    /// No voice at all: the chime, with a setup hint.
    None,
}

/// The voices the app supports, as language subtags.
const SUPPORTED: [&str; 2] = ["ms", "en"];

fn language_part(tag: &str) -> &str {
    tag.split(['-', '_']).next().unwrap_or_default()
}

/// Pick a voice for `language` (a BCP-47 tag such as `ms-MY`): the first voice
/// whose tag matches, then a voice in the other supported language, then none.
pub fn choose_voice(voices: &[Voice], language: &str) -> VoiceChoice {
    let wanted = language_part(language);
    if let Some(voice) = voices
        .iter()
        .find(|voice| voice.language.eq_ignore_ascii_case(language))
    {
        return VoiceChoice::Matching(voice.clone());
    }
    if let Some(voice) = voices
        .iter()
        .find(|voice| language_part(&voice.language).eq_ignore_ascii_case(wanted))
    {
        return VoiceChoice::Matching(voice.clone());
    }
    if let Some(voice) = voices.iter().find(|voice| {
        SUPPORTED.iter().any(|part| {
            !part.eq_ignore_ascii_case(wanted)
                && language_part(&voice.language).eq_ignore_ascii_case(part)
        })
    }) {
        return VoiceChoice::Other(voice.clone());
    }
    VoiceChoice::None
}

/// The voice that reads an announcement: the one the user chose in Settings
/// when it is still installed, otherwise the language's own order. The bool is
/// true when the choice was the user's own — a deliberately different language
/// is not the wrong-language fallback, so it is logged as the choice it is.
pub fn resolve_voice(
    settings: &AnnouncementSettings,
    voices: &[Voice],
    language: &str,
) -> (VoiceChoice, bool) {
    if let Some(wanted) = settings.voice.as_deref()
        && let Some(voice) = voices.iter().find(|voice| voice.id == wanted)
    {
        return (VoiceChoice::Matching(voice.clone()), true);
    }
    (choose_voice(voices, language), false)
}

/// Why an announcement was not spoken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dropped {
    /// Quiet hours (§6).
    Quiet,
    /// Something is already playing; the Azan is never interrupted (§7).
    AudioBusy,
}

/// Whether an announcement may be spoken now. This is the whole Azan-priority
/// rule: an announcement is dropped while any clip — the Azan's above all — is
/// playing, and never interrupts or mixes with it.
pub fn may_speak(audio_busy: bool, quiet: bool) -> Result<(), Dropped> {
    if quiet {
        return Err(Dropped::Quiet);
    }
    if audio_busy {
        return Err(Dropped::AudioBusy);
    }
    Ok(())
}

/// What to speak: the time, and the date when asked for, from the one shared
/// formatter (docs/specs/announcements.md §4).
pub fn spoken_text(settings: &AnnouncementSettings, now: Timestamp, tz: &TimeZone) -> String {
    let local = now.to_zoned_datetime(tz.clone()).datetime();
    let prefs = ot_i18n::format::TimePrefs {
        twelve_hour: !settings.hour24,
        ..ot_i18n::format::TimePrefs::current()
    };
    let time = ot_i18n::format::format_time(&local, prefs);
    if settings.include_date {
        let date = ot_i18n::format::format_date(&local, prefs);
        ot_i18n::text_with(
            "announce-time-with-date",
            &[("time", time.into()), ("date", date.into())],
        )
    } else {
        ot_i18n::text_with("announce-time", &[("time", time.into())])
    }
}

/// What the engine tells the window.
#[derive(Debug, Clone)]
pub enum Note {
    /// Speak this: the bytes to play, the text and the voice that read it. A
    /// wrong-language reading carries the notice to show (spec §5 step 2).
    Speak {
        text: String,
        bytes: Vec<u8>,
        voice: String,
        wrong_language: bool,
    },
    /// No voice for the language: the chime, with the setup hint (spec §5
    /// step 3).
    NoVoice { text: String, hint: bool },
    /// The announcement was not spoken, and why.
    Dropped { reason: &'static str },
}

enum Msg {
    Changed,
    Test,
    Stop,
}

/// The announcement thread: one small engine that sleeps until the next time
/// the schedule names, speaks it, and starts over. An announcement is not a
/// reminder — it has no history, and a late one is dropped rather than caught
/// up — so the engine keeps its own single next time instead of a scheduler row
/// (spec §3, as-built note).
pub struct Service {
    control: std::sync::mpsc::Sender<Msg>,
    notes: std::sync::mpsc::Receiver<Note>,
    cancel: ot_weather::fetch::Cancel,
}

impl Service {
    pub fn start(root: &std::path::Path) -> Self {
        let (control, incoming) = std::sync::mpsc::channel();
        let (notes_out, notes) = std::sync::mpsc::sync_channel(8);
        let cancel = ot_weather::fetch::Cancel::new();
        let for_thread = cancel.clone();
        let path = root.to_path_buf();
        if let Err(error) = std::thread::Builder::new()
            .name("announcement".into())
            .spawn(move || serve(&path, &incoming, &notes_out, &for_thread))
        {
            tracing::error!(%error, "the announcement thread could not be started");
        }
        Self {
            control,
            notes,
            cancel,
        }
    }

    /// The settings changed: work the next time out again.
    pub fn changed(&self) {
        let _ = self.control.send(Msg::Changed);
    }

    /// Speak now, whatever the schedule says (the Test button). Quiet hours do
    /// not hold a test: it is the user pressing the button.
    pub fn test(&self) {
        let _ = self.control.send(Msg::Test);
    }

    /// What the engine has to say.
    pub fn drain(&self) -> Vec<Note> {
        self.notes.try_iter().collect()
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.cancel.cancel();
        let _ = self.control.send(Msg::Stop);
    }
}

/// The active language as a BCP-47 tag the voices use.
fn active_tag() -> String {
    match ot_i18n::current_language() {
        Some(ot_i18n::Language::Malay) => "ms-MY".to_string(),
        _ => "en-US".to_string(),
    }
}

/// Synthesise the text for the active language and say what happened.
fn speak_now(
    settings: &AnnouncementSettings,
    now: Timestamp,
    tz: &TimeZone,
    notes: &std::sync::mpsc::SyncSender<Note>,
) {
    let text = spoken_text(settings, now, tz);
    let language = active_tag();
    let voices = match ot_platform::speech::voices() {
        Ok(voices) => voices,
        Err(error) => {
            tracing::warn!(%error, "the voices could not be listed");
            Vec::new()
        }
    };
    let (choice, chosen) = resolve_voice(settings, &voices, &language);
    match choice {
        VoiceChoice::Matching(voice) | VoiceChoice::Other(voice) => {
            let wrong_language =
                !chosen && language_part(&voice.language) != language_part(&language);
            match ot_platform::speech::synthesize(&text, Some(&voice.id)) {
                Ok(bytes) => {
                    if wrong_language {
                        tracing::info!(
                            voice = %voice.display_name,
                            language = %voice.language,
                            "no voice for the active language; the announcement is spoken in the other one"
                        );
                    } else {
                        tracing::info!(voice = %voice.display_name, "the time is spoken");
                    }
                    let _ = notes.try_send(Note::Speak {
                        text,
                        bytes,
                        voice: voice.display_name,
                        wrong_language,
                    });
                }
                Err(error) => {
                    tracing::warn!(%error, "the announcement could not be synthesised");
                    let _ = notes.try_send(Note::NoVoice {
                        text,
                        hint: settings.chime_fallback,
                    });
                }
            }
        }
        VoiceChoice::None => {
            if settings.chime_fallback {
                tracing::info!("no voice for the active language; the chime is played instead");
            }
            let _ = notes.try_send(Note::NoVoice {
                text,
                hint: settings.chime_fallback,
            });
        }
    }
}

/// The thread: read the settings, work out the next time, sleep, speak, repeat.
fn serve(
    root: &std::path::Path,
    incoming: &std::sync::mpsc::Receiver<Msg>,
    notes: &std::sync::mpsc::SyncSender<Note>,
    cancel: &ot_weather::fetch::Cancel,
) {
    let mut next: Option<Timestamp> = None;
    let data_root = ot_core::DataRoot::resolve(Some(root)).ok();
    loop {
        let settings = data_root
            .as_ref()
            .and_then(|data_root| ot_core::Settings::load(data_root).ok())
            .unwrap_or_default();
        let tz = TimeZone::system();
        if !settings.announcements.enabled {
            next = None;
        }
        if settings.announcements.enabled && next.is_none() {
            next = next_fire(&settings.announcements, Timestamp::now(), &tz);
        }
        let wait = next
            .map(|at| at.duration_since(Timestamp::now()))
            .map(|left| left.clamp(SignedDuration::from_secs(1), MAX_SLEEP))
            .unwrap_or(MAX_SLEEP);
        let timeout =
            std::time::Duration::try_from(wait).unwrap_or(std::time::Duration::from_secs(30));
        match incoming.recv_timeout(timeout) {
            Ok(Msg::Stop) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
            Ok(Msg::Changed) => next = None,
            Ok(Msg::Test) => {
                if cancel.is_cancelled() {
                    return;
                }
                // Read again: the button may be pressed right after a change,
                // and the settings this loop began with are older (BUG-0020).
                let settings = data_root
                    .as_ref()
                    .and_then(|data_root| ot_core::Settings::load(data_root).ok())
                    .unwrap_or_default();
                speak_now(&settings.announcements, Timestamp::now(), &tz, notes);
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                let now = Timestamp::now();
                let Some(at) = next else {
                    continue;
                };
                if now < at {
                    continue;
                }
                next = None;
                if !settings.announcements.enabled {
                    continue;
                }
                if quiet_at(&settings.quiet, now, &tz) {
                    tracing::info!("an announcement came during quiet hours and was not spoken");
                    let _ = notes.try_send(Note::Dropped {
                        reason: "announce-quiet-hours",
                    });
                    continue;
                }
                if cancel.is_cancelled() {
                    return;
                }
                speak_now(&settings.announcements, now, &tz, notes);
            }
        }
    }
}

/// How long the engine sleeps between looks at the clock, so a laptop that
/// slept wakes to the right time rather than to a stale fire.
pub const MAX_SLEEP: SignedDuration = SignedDuration::from_secs(30);

#[cfg(test)]
mod tests {
    use super::*;

    fn tz() -> TimeZone {
        TimeZone::get("Asia/Kuala_Lumpur").expect("a zone")
    }

    fn at(text: &str) -> Timestamp {
        text.parse().expect("an instant")
    }

    fn settings(schedule: &str) -> AnnouncementSettings {
        AnnouncementSettings {
            schedule: schedule.to_string(),
            ..AnnouncementSettings::default()
        }
    }

    #[test]
    fn the_schedules_name_their_times_of_day() {
        let hourly = times_of_day(Schedule::Hourly, &AnnouncementSettings::default());
        assert_eq!(hourly.len(), 24);
        assert_eq!(
            times_of_day(Schedule::HalfHourly, &AnnouncementSettings::default()).len(),
            48
        );
        assert_eq!(
            times_of_day(Schedule::QuarterHourly, &AnnouncementSettings::default()).len(),
            96
        );
        assert_eq!(Schedule::parse("bogus"), Schedule::Hourly);
        assert_eq!(Schedule::EndOfDay.name(), "end-of-day");
        let start = AnnouncementSettings {
            day_start: "08:30".into(),
            ..AnnouncementSettings::default()
        };
        assert_eq!(
            times_of_day(Schedule::StartOfDay, &start),
            [clock("08:30").expect("a valid time")]
        );
        let custom = AnnouncementSettings {
            custom_times: vec!["09:15".into(), "08:00".into(), "08:00".into(), "bad".into()],
            ..AnnouncementSettings::default()
        };
        assert_eq!(
            times_of_day(Schedule::Custom, &custom),
            [
                clock("08:00").expect("a valid time"),
                clock("09:15").expect("a valid time")
            ]
        );
    }

    #[test]
    fn the_next_announcement_is_later_today_or_the_first_tomorrow() {
        let tz = tz();
        // 21:12 in Kuala Lumpur: the next hourly one is 22:00 today.
        let next = next_fire(&settings("hourly"), at("2026-11-29T13:12:00Z"), &tz).expect("a fire");
        assert_eq!(next, at("2026-11-29T14:00:00Z"));
        // 23:30: hourly has none left today, so it is 00:00 tomorrow.
        let next = next_fire(&settings("hourly"), at("2026-11-29T15:30:00Z"), &tz).expect("a fire");
        assert_eq!(next, at("2026-11-29T16:00:00Z"));
        // A custom schedule with no times has nothing to say.
        assert_eq!(
            next_fire(&settings("custom"), at("2026-11-29T13:12:00Z"), &tz),
            None
        );
        // The start of the day is its own time, once a day.
        let day = AnnouncementSettings {
            schedule: "start-of-day".into(),
            day_start: "08:00".into(),
            ..AnnouncementSettings::default()
        };
        assert_eq!(
            next_fire(&day, at("2026-11-29T01:00:00Z"), &tz),
            Some(at("2026-11-30T00:00:00Z")),
            "08:00 has passed today, so tomorrow's"
        );
        let before = AnnouncementSettings {
            schedule: "start-of-day".into(),
            day_start: "08:00".into(),
            ..AnnouncementSettings::default()
        };
        assert_eq!(
            next_fire(&before, at("2026-11-28T20:00:00Z"), &tz),
            Some(at("2026-11-29T00:00:00Z")),
            "05:00 in Kuala Lumpur, so today's 08:00"
        );
    }

    #[test]
    fn quiet_hours_cross_midnight_and_let_the_rest_through() {
        let tz = tz();
        let quiet = QuietHours::default();
        // 22:00 to 06:00, off until switched on.
        assert!(!quiet_at(&quiet, at("2026-11-29T14:30:00Z"), &tz));
        let quiet = QuietHours {
            enabled: true,
            ..QuietHours::default()
        };
        for instant in [
            "2026-11-29T14:30:00Z",
            "2026-11-29T16:00:00Z",
            "2026-11-29T21:59:00Z",
        ] {
            assert!(quiet_at(&quiet, at(instant), &tz), "{instant}");
        }
        for instant in ["2026-11-29T22:00:00Z", "2026-11-29T03:00:00Z"] {
            assert!(!quiet_at(&quiet, at(instant), &tz), "{instant}");
        }
        // A range inside one day is straightforward: 13:00 to 14:00.
        let noon = QuietHours {
            enabled: true,
            start: "13:00".into(),
            end: "14:00".into(),
        };
        assert!(quiet_at(&noon, at("2026-11-29T05:30:00Z"), &tz));
        assert!(!quiet_at(&noon, at("2026-11-29T06:30:00Z"), &tz));
    }

    fn voice(language: &str, name: &str) -> Voice {
        Voice {
            id: name.to_string(),
            display_name: name.to_string(),
            language: language.to_string(),
        }
    }

    #[test]
    fn a_voice_is_chosen_by_language_then_the_other_one_then_none() {
        let voices = [voice("en-US", "Zira"), voice("en-GB", "George")];
        assert_eq!(
            choose_voice(&voices, "en-US"),
            VoiceChoice::Matching(voice("en-US", "Zira"))
        );
        assert_eq!(
            choose_voice(&voices, "en-MY"),
            VoiceChoice::Matching(voice("en-US", "Zira")),
            "the same language is close enough"
        );
        assert_eq!(
            choose_voice(&voices, "ms-MY"),
            VoiceChoice::Other(voice("en-US", "Zira")),
            "no Malay voice: English with a notice"
        );
        assert_eq!(choose_voice(&[], "ms-MY"), VoiceChoice::None);
        let malay = [voice("ms-MY", "Siti")];
        assert_eq!(
            choose_voice(&malay, "ms-MY"),
            VoiceChoice::Matching(voice("ms-MY", "Siti"))
        );
    }

    #[test]
    fn a_chosen_voice_wins_over_the_language_order_and_a_missing_one_falls_back() {
        // BUG-0020: Settings ▸ Announcements lets the user pick a voice, and
        // that choice must be the one that speaks.
        let voices = [voice("en-US", "Zira"), voice("en-GB", "George")];
        let mut settings = AnnouncementSettings {
            voice: Some("George".to_string()),
            ..AnnouncementSettings::default()
        };
        assert_eq!(
            resolve_voice(&settings, &voices, "en-US"),
            (VoiceChoice::Matching(voice("en-GB", "George")), true),
            "the user's choice, even in another language"
        );
        settings.voice = Some("gone".to_string());
        assert_eq!(
            resolve_voice(&settings, &voices, "en-US"),
            (VoiceChoice::Matching(voice("en-US", "Zira")), false),
            "uninstalled: the automatic order takes over"
        );
        settings.voice = None;
        assert_eq!(
            resolve_voice(&settings, &[voice("en-US", "Zira")], "ms-MY"),
            (VoiceChoice::Other(voice("en-US", "Zira")), false),
            "no choice: the fallback is a fallback"
        );
    }

    #[test]
    fn quiet_hours_and_a_playing_clip_stop_an_announcement_and_nothing_else_does() {
        assert_eq!(may_speak(false, false), Ok(()));
        assert_eq!(may_speak(false, true), Err(Dropped::Quiet));
        assert_eq!(may_speak(true, false), Err(Dropped::AudioBusy));
        assert_eq!(
            may_speak(true, true),
            Err(Dropped::Quiet),
            "quiet hours are checked first"
        );
    }

    /// The i18n bundle is global, so the tests that switch it take turns.
    static LANGUAGE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn in_language(language: ot_i18n::Language) {
        let _ = ot_i18n::init(ot_i18n::Language::English);
        ot_i18n::set_language(language).expect("switches");
    }

    #[test]
    fn the_spoken_time_comes_from_the_shared_formatter_in_both_languages() {
        let _guard = LANGUAGE.lock().unwrap_or_else(|p| p.into_inner());
        in_language(ot_i18n::Language::English);
        let tz = tz();
        let now = at("2026-11-29T13:05:00Z"); // 21:05 in Kuala Lumpur
        let mut english = AnnouncementSettings {
            hour24: false,
            ..AnnouncementSettings::default()
        };
        let text = spoken_text(&english, now, &tz);
        assert!(text.contains("9:05"), "{text}");
        assert!(text.contains("It is now"), "{text}");
        english.include_date = true;
        let text = spoken_text(&english, now, &tz);
        assert!(
            text.contains("9:05") && text.contains("29/11/2026"),
            "{text}"
        );
        let malay = AnnouncementSettings {
            hour24: true,
            ..AnnouncementSettings::default()
        };
        in_language(ot_i18n::Language::Malay);
        let text = spoken_text(&malay, now, &tz);
        assert!(text.contains("21:05"), "{text}");
        assert!(text.contains("Sekarang"), "{text}");
        in_language(ot_i18n::Language::English);
    }
}
