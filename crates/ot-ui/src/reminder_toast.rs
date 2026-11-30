//! What a reminder's toast says: the one function that turns a reminder and
//! its template into toast content (`.claude/rules/ui.md`, "A toast is drawn
//! only from a `ToastSpec`"). The scheduler's fires and, from FEAT-0046, the
//! reminder editor's preview both come through here, and both hand the result
//! to `ot_toast::Prefs::spec`, so the preview and the real toast cannot
//! disagree.
//!
//! The user's own words win and are never translated; the template's custom
//! text comes next; the built-in text of the type, in the active language,
//! comes last (`docs/specs/toast.md` §8, `docs/10-i18n.md`).

use std::path::Path;

use ot_store::reminders::{Reminder, Template};

/// The type a reminder with no template, or a template of no type, counts as.
pub const DEFAULT_TYPE: &str = "reminder-custom";

/// The type that goes to the front of the toast queue
/// (`docs/specs/reminders.md` §8). Azan joins it in Phase 5.
const URGENT_TYPE: &str = "reminder-alarm";

/// The toast's content for a reminder. `timestamp` is already formatted, by
/// the one formatter, as everything in a spec is text.
pub fn content(
    reminder: &Reminder,
    template: Option<&Template>,
    timestamp: Option<String>,
) -> ot_toast::Content {
    let type_key = type_key(template);
    let title = non_empty(Some(reminder.draft.title.as_str()))
        .or_else(|| non_empty(template.and_then(|t| t.custom_title.as_deref())))
        .map_or_else(|| ot_i18n::text(type_key), str::to_owned);
    let body = non_empty(reminder.draft.body.as_deref())
        .or_else(|| non_empty(template.and_then(|t| t.custom_body.as_deref())))
        .map_or_else(|| ot_i18n::text(&format!("{type_key}-body")), str::to_owned);
    // The reminder's own picture, header icon and accent win, then its type's
    // template, then the built-in picture, the app's icon and the global accent
    // (FEAT-0086, FEAT-0091).
    let image = reminder
        .draft
        .image
        .clone()
        .or_else(|| template.and_then(|t| t.image.clone()))
        .or_else(|| default_image(type_key).map(str::to_owned));
    let icon = reminder
        .draft
        .icon
        .clone()
        .or_else(|| template.and_then(|t| t.icon.clone()));
    let accent = reminder
        .draft
        .accent_color
        .as_deref()
        .or_else(|| template.and_then(|t| t.accent_color.as_deref()))
        .and_then(parse_accent);

    ot_toast::Content {
        title,
        body,
        app_name: ot_i18n::text("toast-app-name"),
        icon,
        image,
        accent,
        timestamp,
        action_labels: action_labels(),
        ..ot_toast::Content::default()
    }
}

/// A fire's whole toast: [`content`], the user's style, and Snooze — which
/// works on a reminder's toast, until the fire has been snoozed `limit`
/// times, when the row offers only Dismiss and says why
/// (`docs/specs/reminders.md` §5). `before` is an offset fire's phrase, "1 day
/// before", shown in the action row unless the limit's line takes it. An
/// urgent type's toast is persistent: it
/// stays until acted on, up to the ten-minute cap, rather than for the
/// display duration (`docs/specs/toast.md` §6).
pub fn spec(
    prefs: &ot_toast::Prefs,
    reminder: &Reminder,
    template: Option<&Template>,
    timestamp: Option<String>,
    before: Option<String>,
    snoozes: u32,
    limit: u32,
) -> ot_toast::ToastSpec {
    let mut content = content(reminder, template, timestamp);
    content.snoozable = true;
    let at_limit = snoozes >= limit;
    content.note = if at_limit {
        Some(ot_i18n::text("toast-snooze-limit"))
    } else {
        before
    };
    let mut spec = prefs.spec(content);
    if at_limit {
        spec.behaviour.actions = 1;
    }
    if is_urgent(template) {
        spec.behaviour.persistent = true;
        spec.behaviour.duration_secs = ot_toast::spec::PERSISTENT_CAP_SECS;
    }
    spec
}

/// A prayer's toast: the template's own title and message if it has them,
/// else the prayer's name with both names and "It is time for …"; its own
/// picture and accent, else the built-in masjid picture and the global accent;
/// the place the times are for as the bottom line (FEAT-0083; the day's source label
/// is a fact about the times and stays in Settings ▸ Prayer). Dismiss only, persistent up to the
/// ten-minute cap, drawn from the same `ToastSpec` as every other toast
/// (`docs/11-prayer-and-azan.md` §9). The fire and the editor's preview both
/// come through here, so they cannot disagree. `prayer` is the scheduler's key.
pub fn prayer_spec(
    prefs: &ot_toast::Prefs,
    prayer: &str,
    template: Option<&Template>,
    timestamp: Option<String>,
    place: Option<&str>,
    // How long its toast is to stay before dismissing itself, in seconds; `None` is
    // the persistent toast up to the ten-minute cap (FEAT-0090).
    stay: Option<u32>,
) -> ot_toast::ToastSpec {
    let name = crate::prayer_pane::prayer_name(prayer);
    let title = non_empty(template.and_then(|t| t.custom_title.as_deref()))
        .map_or_else(|| name.clone(), str::to_owned);
    let body = non_empty(template.and_then(|t| t.custom_body.as_deref())).map_or_else(
        || ot_i18n::text_with("prayer-toast-body", &[("prayer", name.clone().into())]),
        str::to_owned,
    );
    let image = template
        .and_then(|t| t.image.clone())
        .or_else(|| default_prayer_image(prayer).map(str::to_owned));
    let content = ot_toast::Content {
        title,
        body,
        app_name: ot_i18n::text("toast-app-name"),
        icon: template.and_then(|t| t.icon.clone()),
        image,
        accent: template
            .and_then(|t| t.accent_color.as_deref())
            .and_then(parse_accent),
        timestamp,
        note: place_note(place),
        action_labels: action_labels(),
        ..ot_toast::Content::default()
    };
    let mut spec = with_own_style(prefs.spec(content), template);
    // Dismiss only: an Azan is not put off.
    spec.behaviour.actions = 1;
    match stay {
        // A chosen duration (FEAT-0090): an ordinary timed toast, clamped by the
        // model, within its own display range. It closes by itself and the sound is
        // not stopped with it, so an Azan plays to its end.
        Some(seconds) => {
            spec.behaviour.persistent = false;
            spec.behaviour.duration_secs = ot_toast::spec::DURATION_SECS.clamp(
                f32::from(u16::try_from(seconds).unwrap_or(u16::MAX)),
                "prayer toast duration",
            );
        }
        // The default: persistent up to the ten-minute cap, as every prayer's toast was.
        None => {
            spec.behaviour.persistent = true;
            spec.behaviour.duration_secs = ot_toast::spec::PERSISTENT_CAP_SECS;
        }
    }
    spec
}

/// The reminder ahead of a prayer: the prayer's name and "in 10 minutes", with
/// the prayer's own picture, accent and style. A plain toast — it times out, plays no
/// sound and is held back by a pause, unlike the prayer itself.
pub fn prayer_before_spec(
    prefs: &ot_toast::Prefs,
    prayer: &str,
    minutes: u32,
    template: Option<&Template>,
    timestamp: Option<String>,
    place: Option<&str>,
) -> ot_toast::ToastSpec {
    let name = crate::prayer_pane::prayer_name(prayer);
    let content = ot_toast::Content {
        title: name.clone(),
        body: ot_i18n::text_with_count("prayer-before-body", minutes, &[("prayer", name.into())]),
        app_name: ot_i18n::text("toast-app-name"),
        icon: template.and_then(|t| t.icon.clone()),
        image: template
            .and_then(|t| t.image.clone())
            .or_else(|| default_prayer_image(prayer).map(str::to_owned)),
        accent: template
            .and_then(|t| t.accent_color.as_deref())
            .and_then(parse_accent),
        timestamp,
        note: place_note(place),
        action_labels: action_labels(),
        ..ot_toast::Content::default()
    };
    let mut spec = with_own_style(prefs.spec(content), template);
    spec.behaviour.actions = 1;
    spec
}

/// Which clip a reminder's toast plays: its own choice on top of its type's template,
/// then silence (FEAT-0086). `chime` is the short chime, `file` the user's clip from
/// the data folder, and a mode this build does not know is silence - a reminder that
/// never asked for a sound must not suddenly make one. A `file` whose clip has been
/// removed is silence too, the default a reminder falls back to.
pub fn clip_for(
    reminder: &Reminder,
    template: Option<&Template>,
    root: &Path,
) -> Option<ot_media::Clip> {
    use ot_media::Clip;
    let mode = reminder
        .draft
        .sound_mode
        .as_deref()
        .or_else(|| template.and_then(|t| t.sound_mode.as_deref()));
    let sound = reminder
        .draft
        .sound
        .as_deref()
        .or_else(|| template.and_then(|t| t.sound.as_deref()));
    match mode.unwrap_or("none") {
        "none" => None,
        "chime" => Some(Clip::Chime),
        "file" => sound.map(|path| Clip::File(root.join(path))),
        _ => None,
    }
}

/// The toast for a change of weather (FEAT-0069): the new condition's name and
/// "changed from … to …", or the temperature's move and by how much. Built-in text
/// in the active language and the condition's own picture, unless the condition's
/// template (FEAT-0070) chooses its own words, picture, header icon or accent
/// (FEAT-0089). A plain toast: it times out, and a pause holds it back.
pub fn weather_spec(
    prefs: &ot_toast::Prefs,
    change: &ot_weather::detect::Change,
    template: Option<&Template>,
    timestamp: Option<String>,
    place: Option<&str>,
) -> ot_toast::ToastSpec {
    use ot_weather::detect::{Change, Direction};
    let (title, body, image) = match change {
        Change::Condition { from, to } => (
            ot_i18n::text(to.key()),
            ot_i18n::text_with(
                "weather-toast-condition-body",
                &[
                    ("from", ot_i18n::text(from.key()).into()),
                    ("to", ot_i18n::text(to.key()).into()),
                ],
            ),
            weather_image(*to).map(str::to_owned),
        ),
        Change::Temperature {
            direction,
            delta_c,
            to_c,
            window,
            ..
        } => {
            let (title_key, body_key) = match direction {
                Direction::Fall => ("weather-toast-fall-title", "weather-toast-fall-body"),
                Direction::Rise => ("weather-toast-rise-title", "weather-toast-rise-body"),
            };
            let hours = u32::try_from(window.as_hours().max(1)).unwrap_or(1);
            (
                ot_i18n::text(title_key),
                ot_i18n::text_with_count(
                    body_key,
                    hours,
                    &[
                        ("degrees", format!("{}", delta_c.round() as i64).into()),
                        ("now", format!("{}", to_c.round() as i64).into()),
                    ],
                ),
                None,
            )
        }
    };
    // The user's own words and picture win, a temperature move has no template.
    let own = |text: Option<&str>| non_empty(text).map(str::to_owned);
    let content = ot_toast::Content {
        title: own(template.and_then(|t| t.custom_title.as_deref())).unwrap_or(title),
        body: own(template.and_then(|t| t.custom_body.as_deref())).unwrap_or(body),
        app_name: ot_i18n::text("toast-app-name"),
        icon: template.and_then(|t| t.icon.clone()),
        image: template.and_then(|t| t.image.clone()).or(image),
        accent: template
            .and_then(|t| t.accent_color.as_deref())
            .and_then(parse_accent),
        timestamp,
        note: place_note(place),
        action_labels: action_labels(),
        ..ot_toast::Content::default()
    };
    let mut spec = prefs.spec(content);
    spec.behaviour.actions = 1;
    spec
}

/// The built-in picture a condition shows. Snow has none yet.
pub fn weather_image(condition: ot_weather::condition::Condition) -> Option<&'static str> {
    use ot_weather::condition::Condition;
    Some(match condition {
        Condition::Clear => "@builtin/sunny",
        Condition::Cloudy => "@builtin/cloudy",
        Condition::Windy => "@builtin/windy",
        Condition::Drizzle => "@builtin/drizzle",
        Condition::Rain => "@builtin/downpour",
        Condition::Downpour => "@builtin/downpour",
        Condition::Storm => "@builtin/thunderstorm",
        Condition::Fog => "@builtin/fog",
        Condition::Hazy => "@builtin/hazy",
        Condition::Snow | Condition::Unknown => return None,
    })
}

/// The longest a place's name is drawn on a toast before an ellipsis: the name is the
/// user's, or a city's, and can be any length. Only the name is cut, so the code and the
/// coordinates after it always show.
const NAME_CHARS: usize = 26;

/// What a toast says about the place it is for (FEAT-0083): the name and, for JAKIM's
/// times, the zone code beside it, then the coordinates on a row of their own —
/// "Kuala Lumpur (WLY01)" over "3.15, 101.69". It is data, never translated. A place the
/// user typed as coordinates is *named* by them, so they are not said twice: that one
/// is a single row. `None` when there is no name.
pub fn place_line(name: &str, code: Option<&str>, latitude: f64, longitude: f64) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let coordinates = format!("{latitude:.2}, {longitude:.2}");
    let mut line = crate::prayer_pane::ellipsize(name, NAME_CHARS);
    if let Some(code) = code {
        line.push_str(&format!(" ({code})"));
    }
    if name != coordinates {
        line.push('\n');
        line.push_str(&coordinates);
    }
    Some(line)
}

/// A place line as a toast's note: the bottom of the toast (FEAT-0075, FEAT-0076,
/// FEAT-0083), dim like every note, and nothing at all when there is no place.
fn place_note(place: Option<&str>) -> Option<String> {
    place
        .map(str::trim)
        .filter(|place| !place.is_empty())
        .map(str::to_owned)
}

/// The built-in masjid picture a prayer shows until its template chooses one.
/// Syuruk has none of its own and borrows Dhuha's.
pub fn default_prayer_image(prayer: &str) -> Option<&'static str> {
    Some(match prayer {
        "imsak" => "@builtin/masjid-subuh",
        "fajr" => "@builtin/masjid-subuh",
        "syuruk" | "dhuha" => "@builtin/masjid-dhuha",
        "dhuhr" | "jumuah" => "@builtin/masjid-zohor",
        "asr" => "@builtin/masjid-asar",
        "maghrib" => "@builtin/masjid-maghrib",
        "isha" => "@builtin/masjid-isyak",
        _ => return None,
    })
}

/// Whether a reminder of this template jumps the toast queue.
pub fn is_urgent(template: Option<&Template>) -> bool {
    type_key(template) == URGENT_TYPE
}

/// The action row's labels in the active language, for every toast.
pub fn action_labels() -> ot_toast::ActionLabels {
    ot_toast::ActionLabels {
        open: ot_i18n::text("toast-action-open"),
        snooze: ot_i18n::text("toast-action-snooze"),
        dismiss: ot_i18n::text("toast-action-dismiss"),
    }
}

fn type_key(template: Option<&Template>) -> &str {
    template
        .and_then(|t| t.type_key.as_deref())
        .filter(|key| ot_store::reminders::REMINDER_TYPES.contains(key))
        .unwrap_or(DEFAULT_TYPE)
}

/// The built-in picture a type shows until its template chooses one
/// (`assets/README.md` records which picture is for which type).
fn default_image(type_key: &str) -> Option<&'static str> {
    match type_key {
        "reminder-alarm" | "reminder-timer" => Some("@builtin/alarm-clock"),
        "reminder-appointment" => Some("@builtin/meeting"),
        "reminder-event" => Some("@builtin/training"),
        _ => None,
    }
}

/// The template's own style laid over the global one, and the result clamped
/// (`docs/specs/toast.md` §8, FEAT-0097). A style that cannot be read is no
/// override, said in the log: a damaged row must never stop a prayer's toast.
fn with_own_style(
    mut spec: ot_toast::ToastSpec,
    template: Option<&Template>,
) -> ot_toast::ToastSpec {
    let Some(text) = template.and_then(|t| t.style_json.as_deref()) else {
        return spec;
    };
    match ot_toast::StyleOverride::from_json(text) {
        Ok(own) => {
            spec.style = own.over(spec.style);
            spec.clamped()
        }
        Err(error) => {
            tracing::warn!(%error, "a template's style could not be read; the global style is used");
            spec
        }
    }
}

fn non_empty(text: Option<&str>) -> Option<&str> {
    text.filter(|t| !t.trim().is_empty())
}

/// `#rrggbb`, as the template stores an accent. Anything else is no accent,
/// so the global one applies.
fn parse_accent(text: &str) -> Option<ot_toast::Rgba> {
    let hex = text.strip_prefix('#')?;
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
    Some(ot_toast::Rgba::new(
        channel(0)?,
        channel(2)?,
        channel(4)?,
        0xff,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ot_i18n::Language;
    use ot_store::reminders::{ReminderDraft, Status, Trigger};

    /// The process-wide bundle, in `language`: tolerates a sibling test
    /// having initialised it first, and asserts the switch took
    /// (docs/GOTCHAS.md, Testing).
    fn in_language(language: Language) {
        let _ = ot_i18n::init(language);
        ot_i18n::set_language(language).expect("switches");
        assert_eq!(ot_i18n::current_language(), Some(language));
    }

    /// The i18n bundle is global, so the tests that switch it take turns.
    static LANGUAGE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn reminder(title: &str, body: Option<&str>) -> Reminder {
        Reminder {
            id: 7,
            draft: ReminderDraft {
                category_id: Some(9),
                title: title.to_owned(),
                body: body.map(str::to_owned),
                authored_lang: "ms-MY".to_owned(),
                image: None,
                icon: None,
                accent_color: None,
                sound_mode: None,
                sound: None,
                trigger: Trigger::At {
                    at: "2026-11-19T10:00".parse().expect("civil"),
                },
                recurrence: None,
            },
            next_fire_at: None,
            status: Status::Active,
        }
    }

    fn template(type_key: &str) -> Template {
        Template {
            id: 9,
            type_key: Some(type_key.to_owned()),
            ..Template::default()
        }
    }

    #[test]
    fn every_type_has_a_name_and_a_body_in_both_catalogues() {
        for tag in ["en-US", "ms-MY"] {
            let keys = ot_i18n::message_keys(tag).expect("parses");
            for key in ot_store::reminders::REMINDER_TYPES {
                assert!(keys.contains(*key), "{key} missing from {tag}");
                let body = format!("{key}-body");
                assert!(keys.contains(&body), "{body} missing from {tag}");
            }
        }
    }

    #[test]
    fn the_users_title_and_body_are_untouched_in_both_languages() {
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        let typed = reminder("Bayar bil TNB", Some("Sebelum 25hb"));
        for language in [Language::English, Language::Malay] {
            in_language(language);
            let content = content(&typed, Some(&template("reminder-payment")), None);
            assert_eq!(content.title, "Bayar bil TNB");
            assert_eq!(content.body, "Sebelum 25hb");
        }
    }

    #[test]
    fn the_template_then_the_type_fill_what_the_user_left_empty() {
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        in_language(Language::Malay);
        let mut custom = template("reminder-alarm");
        custom.custom_body = Some("Bangun!".to_owned());
        let from_template = content(&reminder("Subuh", None), Some(&custom), None);
        assert_eq!(from_template.body, "Bangun!");

        let built_in = content(
            &reminder(" ", None),
            Some(&template("reminder-alarm")),
            None,
        );
        assert_eq!(built_in.title, "Penggera", "the type's name, in Malay");
        assert_eq!(built_in.body, "Penggera anda sedang berbunyi.");

        in_language(Language::English);
        let no_template = content(&reminder("", None), None, None);
        assert_eq!(no_template.title, "Custom");
        assert_eq!(no_template.body, "This is your reminder.");
    }

    #[test]
    fn pictures_and_accent_come_from_the_template_or_the_type() {
        let alarm = content(
            &reminder("x", None),
            Some(&template("reminder-alarm")),
            None,
        );
        assert_eq!(alarm.image.as_deref(), Some("@builtin/alarm-clock"));

        let mut chosen = template("reminder-alarm");
        chosen.image = Some("assets/ab.png".to_owned());
        chosen.accent_color = Some("#1a2b3c".to_owned());
        let custom = content(&reminder("x", None), Some(&chosen), None);
        assert_eq!(custom.image.as_deref(), Some("assets/ab.png"));
        assert_eq!(
            custom.accent,
            Some(ot_toast::Rgba::new(0x1a, 0x2b, 0x3c, 0xff))
        );

        let task = content(&reminder("x", None), Some(&template("reminder-task")), None);
        assert_eq!(task.image, None);
        assert_eq!(task.accent, None);
        assert_eq!(parse_accent("1a2b3c"), None);
        assert_eq!(parse_accent("#1a2b3"), None);
        assert_eq!(parse_accent("#zz2b3c"), None);
    }

    #[test]
    fn a_reminders_own_picture_icon_accent_and_sound_beat_its_types_and_empty_falls_back() {
        let mut own = reminder("Meeting", None);
        own.draft.image = Some("assets/meeting.png".to_owned());
        own.draft.icon = Some("assets/mark.png".to_owned());
        own.draft.accent_color = Some("#336699".to_owned());
        own.draft.sound_mode = Some("file".to_owned());
        own.draft.sound = Some("assets/bell.wav".to_owned());
        let mut type_template = template("reminder-appointment");
        type_template.image = Some("assets/type.png".to_owned());
        type_template.icon = Some("assets/type-mark.png".to_owned());
        type_template.accent_color = Some("#112233".to_owned());
        let own_content = content(&own, Some(&type_template), None);
        assert_eq!(own_content.image.as_deref(), Some("assets/meeting.png"));
        assert_eq!(
            own_content.icon.as_deref(),
            Some("assets/mark.png"),
            "its own header icon beats the type's"
        );
        assert_eq!(
            own_content.accent,
            Some(ot_toast::Rgba::new(0x33, 0x66, 0x99, 0xff))
        );
        // Empty is the type's picture, icon and accent; empty there is the built-in,
        // the app's own icon and the global accent.
        let plain = reminder("Meeting", None);
        let from_type = content(&plain, Some(&type_template), None);
        assert_eq!(from_type.image.as_deref(), Some("assets/type.png"));
        assert_eq!(
            from_type.icon.as_deref(),
            Some("assets/type-mark.png"),
            "the type's icon"
        );
        assert_eq!(
            from_type.accent,
            Some(ot_toast::Rgba::new(0x11, 0x22, 0x33, 0xff))
        );
        assert_eq!(
            content(&reminder("Meeting", None), None, None).icon,
            None,
            "and with neither, the app's own icon"
        );

        // The sound is its own, else its type's template's, else silence.
        let root = Path::new("D:/data");
        assert_eq!(
            clip_for(&own, Some(&type_template), root),
            Some(ot_media::Clip::File(root.join("assets/bell.wav")))
        );
        assert_eq!(clip_for(&plain, None, root), None, "silence is the default");
        let mut chime = reminder("Meeting", None);
        chime.draft.sound_mode = Some("chime".to_owned());
        assert_eq!(clip_for(&chime, None, root), Some(ot_media::Clip::Chime));
        let mut ringing = template("reminder-alarm");
        ringing.sound_mode = Some("chime".to_owned());
        assert_eq!(
            clip_for(&reminder("Meeting", None), Some(&ringing), root),
            Some(ot_media::Clip::Chime),
            "the type's own choice"
        );
        // A file whose clip has gone is silence, and a mode nobody knows is silence.
        let mut gone = reminder("Meeting", None);
        gone.draft.sound_mode = Some("file".to_owned());
        assert_eq!(clip_for(&gone, None, root), None);
        let mut unknown = reminder("Meeting", None);
        unknown.draft.sound_mode = Some("azan".to_owned());
        assert_eq!(clip_for(&unknown, None, root), None);
    }

    #[test]
    fn only_an_alarm_is_urgent() {
        assert!(is_urgent(Some(&template("reminder-alarm"))));
        assert!(!is_urgent(Some(&template("reminder-timer"))));
        assert!(!is_urgent(None));
    }

    #[test]
    fn at_the_limit_the_toast_offers_only_dismiss_and_says_so() {
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        let mut prefs = ot_toast::Prefs::default();
        prefs.behaviour.actions = 3;
        let typed = reminder("Ubat", None);
        let below = spec(&prefs, &typed, None, None, None, 9, 10);
        assert_eq!(below.actions().len(), 3);
        assert!(below.enabled(ot_toast::Action::Snooze));
        assert_eq!(below.content.note, None);
        let offset = spec(
            &prefs,
            &typed,
            None,
            None,
            Some("1 day before".to_owned()),
            0,
            10,
        );
        assert_eq!(
            offset.content.note.as_deref(),
            Some("1 day before"),
            "an offset fire says how far ahead it is"
        );

        for (language, line) in [
            (Language::English, "No more snoozes for this reminder."),
            (Language::Malay, "Tiada lagi tundaan untuk peringatan ini."),
        ] {
            in_language(language);
            let at = spec(
                &prefs,
                &typed,
                None,
                None,
                Some("1 day before".to_owned()),
                10,
                10,
            );
            assert_eq!(at.actions(), &[ot_toast::Action::Dismiss]);
            assert_eq!(at.content.note.as_deref(), Some(line));
        }
    }

    #[test]
    fn a_prayers_toast_is_persistent_dismiss_only_and_carries_both_names() {
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        for (language, names) in [
            (Language::English, ("Fajr", "Subuh")),
            (Language::Malay, ("Subuh", "Fajr")),
        ] {
            in_language(language);
            let spec = prayer_spec(
                &ot_toast::Prefs::default(),
                "fajr",
                None,
                Some("5:49 am".into()),
                None,
                None,
            );
            assert!(spec.behaviour.persistent, "{language:?}");
            assert_eq!(
                spec.behaviour.duration_secs,
                ot_toast::spec::PERSISTENT_CAP_SECS
            );
            assert_eq!(spec.behaviour.actions, 1, "Dismiss, and nothing to snooze");
            assert!(spec.content.title.contains(names.0) && spec.content.title.contains(names.1));
            assert!(
                spec.content.body.contains(&spec.content.title),
                "the body names the prayer: {}",
                spec.content.body
            );
            assert_eq!(spec.clone().clamped(), spec, "the cap survives clamping");
        }
        // A key nobody knows shows as itself rather than as nothing.
        assert!(!crate::prayer_pane::prayer_name("fajr").is_empty());
        assert_eq!(crate::prayer_pane::prayer_name("bogus"), "bogus");
    }

    fn prayer_template(title: Option<&str>, body: Option<&str>, accent: Option<&str>) -> Template {
        Template {
            id: 21,
            prayer_key: Some("fajr".to_owned()),
            custom_title: title.map(str::to_owned),
            custom_body: body.map(str::to_owned),
            accent_color: accent.map(str::to_owned),
            ..Template::default()
        }
    }

    #[test]
    fn a_prayers_toast_can_be_given_its_own_duration_while_a_reminder_keeps_the_general_one() {
        // FEAT-0090: the prayer toast's own duration, within the model's range.
        let mut prefs = ot_toast::Prefs::default();
        prefs.behaviour.duration_secs = 12.0;
        let persistent = prayer_spec(&prefs, "fajr", None, None, None, None);
        assert!(persistent.behaviour.persistent, "the default is as it was");
        assert_eq!(
            persistent.behaviour.duration_secs,
            ot_toast::spec::PERSISTENT_CAP_SECS
        );
        let timed = prayer_spec(&prefs, "fajr", None, None, None, Some(8));
        assert!(!timed.behaviour.persistent, "it dismisses itself");
        assert_eq!(timed.behaviour.duration_secs, 8.0);
        assert_eq!(timed.behaviour.actions, 1, "Dismiss only, as before");
        assert_eq!(timed.clone().clamped(), timed, "the model agrees");
        assert_eq!(
            prayer_spec(&prefs, "fajr", None, None, None, Some(2))
                .behaviour
                .duration_secs,
            3.0,
            "clamped up to the model's minimum"
        );
        assert_eq!(
            prayer_spec(&prefs, "fajr", None, None, None, Some(500))
                .behaviour
                .duration_secs,
            60.0,
            "and down to its maximum"
        );
        // A reminder's toast is untouched: the general duration still applies.
        let reminder_toast = spec(
            &prefs,
            &reminder("Minum air", None),
            None,
            None,
            None,
            0,
            10,
        );
        assert!(!reminder_toast.behaviour.persistent);
        assert_eq!(reminder_toast.behaviour.duration_secs, 12.0);
    }

    #[test]
    fn a_prayer_templates_own_text_wins_and_empty_fields_fall_back_in_the_active_language() {
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        let prefs = ot_toast::Prefs::default();
        let written = prayer_template(
            Some("Bangun, Subuh dah masuk"),
            Some("Jangan lewat."),
            Some("#3b9eff"),
        );
        for language in [Language::English, Language::Malay] {
            in_language(language);
            let own = prayer_spec(&prefs, "fajr", Some(&written), None, None, None);
            assert_eq!(own.content.title, "Bangun, Subuh dah masuk", "{language:?}");
            assert_eq!(own.content.body, "Jangan lewat.");
            assert!(own.content.accent.is_some(), "the template's accent");

            // Nothing written: the built-in text, in the language in force.
            let blank = prayer_template(None, None, None);
            let built_in = prayer_spec(&prefs, "fajr", Some(&blank), None, None, None);
            let name = crate::prayer_pane::prayer_name("fajr");
            assert_eq!(built_in.content.title, name);
            assert!(built_in.content.body.contains(&name));
            assert!(
                built_in.content.accent.is_none(),
                "the global accent applies"
            );
            // No template at all is the same as an empty one.
            assert_eq!(
                prayer_spec(&prefs, "fajr", None, None, None, None),
                built_in
            );
        }
    }

    #[test]
    fn the_fire_and_the_preview_build_the_same_toast_and_its_bottom_line_is_the_place() {
        let prefs = ot_toast::Prefs::default();
        let template = prayer_template(Some("Subuh"), None, None);
        let fire = prayer_spec(
            &prefs,
            "fajr",
            Some(&template),
            Some("5:49 am".into()),
            Some("Kuala Lumpur (WLY01)"),
            None,
        );
        let preview = prayer_spec(
            &prefs,
            "fajr",
            Some(&template),
            Some("5:49 am".into()),
            Some("Kuala Lumpur (WLY01)"),
            None,
        );
        assert_eq!(fire, preview, "one function, so one toast");
        assert_eq!(
            fire.content.note.as_deref(),
            Some("Kuala Lumpur (WLY01)"),
            "the place is the bottom line; the source label is not on the toast"
        );
        assert!(
            !fire.content.body.contains("Kuala Lumpur"),
            "and it is no longer beneath the text"
        );
    }

    #[test]
    fn a_prayers_library_icon_image_and_sound_reach_the_toast_and_the_preview_agrees() {
        // FEAT-0088: a template names one entry of each library.
        let prefs = ot_toast::Prefs::default();
        let template = Template {
            icon: Some("assets/mark.png".to_owned()),
            image: Some("assets/mosque.png".to_owned()),
            sound_mode: Some("file".to_owned()),
            sound: Some("assets/bell.wav".to_owned()),
            ..prayer_template(None, None, None)
        };
        let fire = prayer_spec(&prefs, "fajr", Some(&template), None, Some("Kuching"), None);
        let preview = prayer_spec(&prefs, "fajr", Some(&template), None, Some("Kuching"), None);
        assert_eq!(fire, preview, "one function, so one toast");
        assert_eq!(fire.content.icon.as_deref(), Some("assets/mark.png"));
        assert_eq!(fire.content.image.as_deref(), Some("assets/mosque.png"));
        // The reminder ahead of the prayer wears the same header icon and picture.
        let before = prayer_before_spec(&prefs, "fajr", 10, Some(&template), None, None);
        assert_eq!(before.content.icon.as_deref(), Some("assets/mark.png"));
        assert_eq!(before.content.image.as_deref(), Some("assets/mosque.png"));
        // And the sound is the library clip, played from inside the data folder.
        let root = std::path::Path::new("D:/data");
        assert_eq!(
            crate::prayer::clip_for(
                "fajr",
                template.sound_mode.as_deref(),
                template.sound.as_deref(),
                root
            ),
            Some(ot_media::Clip::File(root.join("assets/bell.wav")))
        );
        // Without a chosen icon the app's own shows, as before.
        let plain = prayer_spec(&prefs, "fajr", None, None, None, None);
        assert_eq!(plain.content.icon, None);
    }

    #[test]
    fn a_prayers_own_style_lies_over_the_global_one_and_follows_the_rest() {
        // FEAT-0097: the template keeps only what differs from the global style.
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        let own = ot_toast::StyleOverride {
            shape: Some(ot_toast::Shape::Pill),
            background: Some(ot_toast::Rgba::new(0x10, 0x40, 0x20, 0xff)),
            ..ot_toast::StyleOverride::default()
        };
        let styled = Template {
            style_json: own.to_json(),
            ..prayer_template(None, None, None)
        };
        let unstyled = prayer_template(None, None, None);
        for language in [Language::English, Language::Malay] {
            in_language(language);
            let mut prefs = ot_toast::Prefs::default();
            let fire = prayer_spec(&prefs, "fajr", Some(&styled), None, Some("Kuching"), None);
            let preview = prayer_spec(&prefs, "fajr", Some(&styled), None, Some("Kuching"), None);
            assert_eq!(fire, preview, "one function, so one toast: {language:?}");
            let plain = prayer_spec(&prefs, "fajr", Some(&unstyled), None, Some("Kuching"), None);
            assert_eq!(plain.style, prefs.style, "no style of its own: the global");
            // The words, the picture and the behaviour are the same toast's; of
            // the style, exactly the two overridden fields differ.
            assert_eq!(
                ot_toast::ToastSpec {
                    style: plain.style,
                    ..fire.clone()
                },
                plain
            );
            assert_eq!(
                ot_toast::StyleOverride::default().edited(&plain.style, &plain.style, &fire.style),
                own
            );
            // The reminder ahead of the prayer wears the prayer's style.
            let before = prayer_before_spec(&prefs, "fajr", 10, Some(&styled), None, None);
            assert_eq!(before.style, fire.style);

            // The global style changes afterwards: the prayer keeps its own two
            // fields and follows the rest.
            prefs.style.opacity = 80.0;
            prefs.style.width = 420.0;
            prefs.style.shape = ot_toast::Shape::Rectangle;
            let later = prayer_spec(&prefs, "fajr", Some(&styled), None, None, None);
            assert_eq!(later.style.shape, ot_toast::Shape::Pill);
            assert_eq!(later.style.background, fire.style.background);
            assert_eq!(later.style.opacity, 80.0);
            assert_eq!(later.style.width, 420.0);
            assert_eq!(later.clone().clamped(), later, "already within its limits");
        }
    }

    #[test]
    fn a_style_out_of_range_is_clamped_and_one_that_cannot_be_read_is_the_global_style() {
        let prefs = ot_toast::Prefs::default();
        let with = |style: &str| Template {
            style_json: Some(style.to_owned()),
            ..prayer_template(None, None, None)
        };
        let wild = prayer_spec(
            &prefs,
            "fajr",
            Some(&with(r#"{"width":5000.0,"opacity":10.0}"#)),
            None,
            None,
            None,
        );
        assert_eq!(wild.style.width, ot_toast::spec::WIDTH.max);
        assert_eq!(wild.style.opacity, ot_toast::spec::OPACITY.min);
        assert!(wild.behaviour.persistent, "still a prayer's toast");
        assert_eq!(
            wild.behaviour.duration_secs,
            ot_toast::spec::PERSISTENT_CAP_SECS
        );

        let global = prayer_spec(&prefs, "fajr", None, None, None, None);
        for unreadable in ["not json", "[]", r#"{"blur":3}"#, r#"{"shape":"hexagon"}"#] {
            assert_eq!(
                prayer_spec(&prefs, "fajr", Some(&with(unreadable)), None, None, None),
                global,
                "{unreadable} is no override, and the toast still shows"
            );
        }
    }

    #[test]
    fn every_prayer_has_a_built_in_picture_that_exists() {
        for prayer in ot_store::reminders::PRAYERS {
            let key = default_prayer_image(prayer).unwrap_or_else(|| panic!("{prayer}"));
            assert!(
                ot_store::builtin::find(key).is_some(),
                "{key} is not built in"
            );
        }
        assert_eq!(default_prayer_image("bogus"), None);
    }

    #[test]
    fn the_prayer_toast_strings_exist_in_both_catalogues() {
        for tag in ["en-US", "ms-MY"] {
            let keys = ot_i18n::message_keys(tag).expect("parses");
            for key in [
                "prayer-toast-body",
                "prayer-toast-unavailable-title",
                "prayer-toast-unavailable-body",
            ] {
                assert!(keys.contains(key), "{key} missing from {tag}");
            }
        }
    }

    #[test]
    fn a_weather_toast_says_what_changed_in_both_languages_with_the_conditions_picture() {
        use ot_weather::condition::Condition;
        use ot_weather::detect::{Change, Direction};
        let _guard = LANGUAGE.lock().unwrap_or_else(|p| p.into_inner());
        let prefs = ot_toast::Prefs::default();
        let rain = Change::Condition {
            from: Condition::Clear,
            to: Condition::Rain,
        };
        let fall = Change::Temperature {
            direction: Direction::Fall,
            delta_c: 6.4,
            from_c: 31.0,
            to_c: 24.6,
            window: jiff::SignedDuration::from_hours(3),
        };
        let one_hour = Change::Temperature {
            direction: Direction::Fall,
            delta_c: 6.4,
            from_c: 31.0,
            to_c: 24.6,
            window: jiff::SignedDuration::from_hours(1),
        };
        in_language(Language::English);
        let spec = weather_spec(&prefs, &rain, None, None, None);
        assert_eq!(spec.content.title, "Rain");
        assert_eq!(spec.content.body, "The weather changed from Clear to Rain.");
        let picture = spec.content.image.clone().expect("a picture");
        assert!(ot_store::builtin::find(&picture).is_some(), "{picture}");
        assert_eq!(spec.behaviour.actions, 1, "Dismiss only");
        let cold = weather_spec(&prefs, &fall, None, None, None);
        assert_eq!(cold.content.title, "Temperature is falling");
        assert_eq!(
            cold.content.body,
            "It is 6 \u{b0}C colder than 3 hours ago, now 25 \u{b0}C."
        );
        assert_eq!(
            weather_spec(&prefs, &one_hour, None, None, None)
                .content
                .body,
            "It is 6 \u{b0}C colder than an hour ago, now 25 \u{b0}C.",
            "the singular"
        );
        in_language(Language::Malay);
        let spec = weather_spec(&prefs, &rain, None, None, None);
        assert_eq!(spec.content.title, "Hujan");
        assert_eq!(
            spec.content.body,
            "Cuaca berubah daripada Cerah kepada Hujan."
        );
        assert_eq!(
            weather_spec(&prefs, &fall, None, None, None).content.body,
            "Suhu 6 \u{b0}C lebih sejuk berbanding 3 jam lalu, kini 25 \u{b0}C."
        );
        in_language(Language::English);
    }

    #[test]
    fn hazy_air_makes_a_toast_with_its_own_word_and_picture() {
        // FEAT-0074: the seventh condition has its own key in both languages and
        // the hazy picture that already ships.
        use ot_weather::condition::Condition;
        use ot_weather::detect::Change;
        let _guard = LANGUAGE.lock().unwrap_or_else(|p| p.into_inner());
        let prefs = ot_toast::Prefs::default();
        let haze = Change::Condition {
            from: Condition::Clear,
            to: Condition::Hazy,
        };
        in_language(Language::English);
        let spec = weather_spec(&prefs, &haze, None, None, None);
        assert_eq!(spec.content.title, "Hazy");
        assert_eq!(spec.content.body, "The weather changed from Clear to Hazy.");
        assert_eq!(spec.content.image.as_deref(), Some("@builtin/hazy"));
        in_language(Language::Malay);
        let spec = weather_spec(&prefs, &haze, None, None, None);
        assert_eq!(spec.content.title, "Jerebu");
        in_language(Language::English);
    }

    #[test]
    fn drizzle_downpour_and_windy_make_toasts_with_their_own_words_and_pictures() {
        // FEAT-0092: the split rain classes and windy each have a key and a picture.
        use ot_weather::condition::Condition;
        use ot_weather::detect::Change;
        let _guard = LANGUAGE.lock().unwrap_or_else(|p| p.into_inner());
        let prefs = ot_toast::Prefs::default();
        for (class, english, malay, picture) in [
            (
                Condition::Drizzle,
                "Drizzle",
                "Hujan Renyai",
                "@builtin/drizzle",
            ),
            (
                Condition::Downpour,
                "Downpour",
                "Hujan Lebat",
                "@builtin/downpour",
            ),
            (Condition::Windy, "Windy", "Berangin", "@builtin/windy"),
        ] {
            let change = Change::Condition {
                from: Condition::Clear,
                to: class,
            };
            in_language(Language::English);
            let spec = weather_spec(&prefs, &change, None, None, None);
            assert_eq!(spec.content.title, english);
            assert_eq!(spec.content.image.as_deref(), Some(picture));
            in_language(Language::Malay);
            let spec = weather_spec(&prefs, &change, None, None, None);
            assert_eq!(spec.content.title, malay);
        }
        in_language(Language::English);
    }

    #[test]
    fn a_condition_template_overrides_the_text_picture_and_accent_and_empty_falls_back() {
        use ot_weather::condition::Condition;
        use ot_weather::detect::Change;
        let _guard = LANGUAGE.lock().unwrap_or_else(|p| p.into_inner());
        in_language(Language::English);
        let prefs = ot_toast::Prefs::default();
        let storm = Change::Condition {
            from: Condition::Clear,
            to: Condition::Storm,
        };
        let built_in = weather_spec(&prefs, &storm, None, None, None);
        let own = Template {
            weather_key: Some("storm".into()),
            custom_title: Some("Lightning!".into()),
            custom_body: Some("Bring the washing in".into()),
            accent_color: Some("#112233".into()),
            image: Some("assets/mine.png".into()),
            icon: None,
            ..Template::default()
        };
        let spec = weather_spec(&prefs, &storm, Some(&own), None, None);
        assert_eq!(spec.content.title, "Lightning!");
        assert_eq!(spec.content.body, "Bring the washing in");
        assert_eq!(spec.content.image.as_deref(), Some("assets/mine.png"));
        assert_eq!(
            spec.content.accent,
            Some(ot_toast::Rgba::new(0x11, 0x22, 0x33, 0xff))
        );
        // A blank template is the built-in.
        let blank = Template {
            custom_title: Some("  ".into()),
            ..Template::default()
        };
        assert_eq!(
            weather_spec(&prefs, &storm, Some(&blank), None, None),
            built_in
        );
    }

    #[test]
    fn a_conditions_library_icon_and_image_reach_the_toast_and_the_preview_agrees() {
        // FEAT-0089: a template names one entry of the Icons and Images libraries.
        use ot_weather::condition::Condition;
        use ot_weather::detect::{Change, Direction};
        let _guard = LANGUAGE.lock().unwrap_or_else(|p| p.into_inner());
        in_language(Language::English);
        let prefs = ot_toast::Prefs::default();
        let rain = Change::Condition {
            from: Condition::Clear,
            to: Condition::Rain,
        };
        let template = Template {
            weather_key: Some("rain".into()),
            icon: Some("assets/mark.png".into()),
            image: Some("assets/rain.png".into()),
            sound_mode: Some("file".into()),
            sound: Some("assets/thunder.wav".into()),
            ..Template::default()
        };
        let fire = weather_spec(&prefs, &rain, Some(&template), None, Some("Kuching"));
        let preview = weather_spec(&prefs, &rain, Some(&template), None, Some("Kuching"));
        assert_eq!(fire, preview, "one function, so one toast");
        assert_eq!(fire.content.icon.as_deref(), Some("assets/mark.png"));
        assert_eq!(fire.content.image.as_deref(), Some("assets/rain.png"));
        // Without a chosen icon the app's own shows, as before.
        let plain = weather_spec(&prefs, &rain, None, None, None);
        assert_eq!(plain.content.icon, None);
        // A temperature move has no template of its own: the app's header icon.
        let fall = Change::Temperature {
            direction: Direction::Fall,
            delta_c: 6.4,
            from_c: 31.0,
            to_c: 24.6,
            window: jiff::SignedDuration::from_hours(3),
        };
        assert_eq!(
            weather_spec(&prefs, &fall, None, None, None).content.icon,
            None
        );
    }

    #[test]
    fn the_weather_and_prayer_toasts_name_the_place_on_their_bottom_line() {
        use ot_weather::condition::Condition;
        use ot_weather::detect::Change;
        let _guard = LANGUAGE.lock().unwrap_or_else(|p| p.into_inner());
        in_language(Language::English);
        let prefs = ot_toast::Prefs::default();
        let rain = Change::Condition {
            from: Condition::Clear,
            to: Condition::Rain,
        };
        let spec = weather_spec(&prefs, &rain, None, None, Some("Kuala Lumpur"));
        assert_eq!(
            spec.content.body, "The weather changed from Clear to Rain.",
            "nothing is added beneath the text"
        );
        assert_eq!(spec.content.note.as_deref(), Some("Kuala Lumpur"));
        // The prayer, its reminder and the preview all say it, on the same line.
        let prayer = prayer_spec(
            &prefs,
            "dhuhr",
            None,
            None,
            Some("Kuala Lumpur (WLY01)"),
            None,
        );
        assert_eq!(prayer.content.note.as_deref(), Some("Kuala Lumpur (WLY01)"));
        assert!(
            !prayer.content.body.contains("WLY01"),
            "{:?}",
            prayer.content.body
        );
        let before =
            prayer_before_spec(&prefs, "asr", 10, None, None, Some("Kuala Lumpur (WLY01)"));
        assert_eq!(before.content.note.as_deref(), Some("Kuala Lumpur (WLY01)"));
        assert!(
            !before.content.body.contains("WLY01"),
            "{:?}",
            before.content.body
        );
        // A user's own message is left exactly as typed, with nothing appended.
        let own = Template {
            custom_body: Some("Bring the washing in".into()),
            ..Template::default()
        };
        let spec = weather_spec(&prefs, &rain, Some(&own), None, Some("Shah Alam"));
        assert_eq!(spec.content.body, "Bring the washing in");
        assert_eq!(spec.content.note.as_deref(), Some("Shah Alam"));
        // No place, or a blank one, has no bottom line.
        let plain = weather_spec(&prefs, &rain, None, None, None);
        assert_eq!(weather_spec(&prefs, &rain, None, None, Some("  ")), plain);
        assert_eq!(plain.content.note, None);
    }

    #[test]
    fn a_place_is_its_name_and_code_over_its_coordinates() {
        // FEAT-0083: two rows, so neither is cut to make room for the other.
        assert_eq!(
            place_line("Kuala Lumpur", Some("WLY01"), 3.15, 101.69).as_deref(),
            Some("Kuala Lumpur (WLY01)\n3.15, 101.69")
        );
        // Weather has no zone code.
        assert_eq!(
            place_line("Kuching, Sarawak", None, 1.55, 110.35).as_deref(),
            Some("Kuching, Sarawak\n1.55, 110.35")
        );
        // A place typed as coordinates is named by them: one row, not the same numbers twice.
        assert_eq!(
            place_line("3.15, 101.69", Some("WLY01"), 3.15, 101.69).as_deref(),
            Some("3.15, 101.69 (WLY01)")
        );
        // The coordinates are always two decimals, whatever the float holds.
        assert_eq!(
            place_line("Here", None, 3.0, 101.5).as_deref(),
            Some("Here\n3.00, 101.50")
        );
        // No name, no line.
        assert_eq!(place_line("   ", Some("WLY01"), 1.0, 2.0), None);
    }

    #[test]
    fn a_long_name_is_cut_but_its_code_and_coordinates_still_show() {
        let long = "Kampung Baru Sungai Buloh Seksyen Tujuh Belas Daerah Petaling Selangor";
        let line = place_line(long, Some("SGR01"), 3.2, 101.5).expect("a line");
        let (first, second) = line.split_once('\n').expect("two rows");
        assert!(first.contains('…'), "{first:?}");
        assert!(first.ends_with("(SGR01)"), "{first:?}");
        assert_eq!(second, "3.20, 101.50");
        assert!(first.chars().count() <= NAME_CHARS + " (SGR01)".chars().count());
    }

    #[test]
    fn every_condition_has_a_picture_that_exists_except_snow_which_has_none_yet() {
        use ot_weather::condition::Condition;
        for condition in Condition::ALL {
            match weather_image(condition) {
                Some(key) => assert!(ot_store::builtin::find(key).is_some(), "{key}"),
                None => assert_eq!(condition, Condition::Snow),
            }
        }
    }

    #[test]
    fn the_weather_toast_strings_exist_in_both_catalogues() {
        for tag in ["en-US", "ms-MY"] {
            let keys = ot_i18n::message_keys(tag).expect("parses");
            for key in [
                "weather-toast-condition-body",
                "weather-toast-fall-title",
                "weather-toast-fall-body",
                "weather-toast-rise-title",
                "weather-toast-rise-body",
            ] {
                assert!(keys.contains(key), "{key} missing from {tag}");
            }
        }
    }

    #[test]
    fn an_alarm_waits_up_to_the_cap_and_a_task_keeps_the_display_duration() {
        let mut prefs = ot_toast::Prefs::default();
        prefs.behaviour.duration_secs = 12.0;
        let typed = reminder("x", None);

        let alarm = spec(
            &prefs,
            &typed,
            Some(&template("reminder-alarm")),
            None,
            None,
            0,
            10,
        );
        assert!(alarm.behaviour.persistent);
        assert_eq!(
            alarm.behaviour.duration_secs,
            ot_toast::spec::PERSISTENT_CAP_SECS
        );
        assert_eq!(alarm.clone().clamped(), alarm, "the cap survives clamping");

        for key in ["reminder-task", "reminder-timer", "reminder-appointment"] {
            let other = spec(&prefs, &typed, Some(&template(key)), None, None, 0, 10);
            assert!(!other.behaviour.persistent, "{key}");
            assert_eq!(other.behaviour.duration_secs, 12.0, "{key}");
        }
    }

    #[test]
    fn a_preview_and_a_fire_build_the_same_toast() {
        // Both callers go through `content` and `Prefs::spec`; the same
        // inputs must give the same spec, field for field.
        let typed = reminder("Mesyuarat", None);
        let prefs = ot_toast::Prefs::default();
        let tpl = template("reminder-appointment");
        let preview = prefs.spec(content(&typed, Some(&tpl), Some("10:00".to_owned())));
        let fired = prefs.spec(content(&typed, Some(&tpl), Some("10:00".to_owned())));
        assert_eq!(preview, fired);
    }
}
