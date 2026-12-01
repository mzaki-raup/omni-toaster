//! Layout tests of the real Appearance (FEAT-0024), Animation (FEAT-0036)
//! and Reminders (FEAT-0043) controls.
//!
//! `egui_kittest` drives the same functions the settings window calls, with
//! no window and no GPU, and every widget's rect is checked against the pane
//! it lives in: nothing may run past the right-hand edge, in either language,
//! or in the pseudo-locale, at 100%, 150% or 200%, at the default width or
//! the narrow minimum. That is the overflow half of Phase 2's exit criteria,
//! held by the gate instead of by someone remembering to look.
//!
//! In its own process, and as one test, because it changes the process-wide
//! language — the same reason as `ot-i18n`'s switching test.

use egui_kittest::Harness;
use egui_kittest::kittest::NodeT as _;
use ot_i18n::Language;
use ot_toast::Prefs;

/// The pane's width at the window's default size: 880 less the 180 px rail
/// and the margins either side.
const DEFAULT_PANE: f32 = 668.0;
/// And at the 560 px minimum the window allows.
const NARROW_PANE: f32 = 348.0;

/// The work area the position map draws: a 1080p screen with a taskbar.
fn work_area() -> egui::Rect {
    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920.0, 1032.0))
}

/// Two monitors, one with a long name and one with none, so the picker is
/// laid out with real entries rather than the primary alone.
fn monitors() -> Vec<ot_platform::monitors::Monitor> {
    let monitor = |number: u32, label: &str, primary: bool| ot_platform::monitors::Monitor {
        name: format!(r"\\.\DISPLAY{number}"),
        id: format!("monitor-{number}"),
        label: label.to_owned(),
        number,
        size: [3840, 2160],
        work_area: [0.0, 0.0, 1920.0, 1032.0],
        scale: 2.0,
        primary,
    };
    vec![
        monitor(1, "", true),
        monitor(2, "Samsung Odyssey Neo G9 Ultra-Wide Curved", false),
    ]
}

/// Lay the Appearance controls out and return every widget that ran past
/// the pane, with its label, so a failure says what overflowed.
fn overflowing(width: f32, scale: f32) -> Vec<String> {
    let mut prefs = Prefs::default();
    let mut reminders = ot_core::Reminders {
        snooze_minutes: 30,
        ..Default::default()
    };
    // The editor with every row it can show: an offset, a weekly repeat with
    // its weekdays, and both validation messages.
    let mut editor = ot_ui::reminder_editor::Editor::new_at(
        "2026-11-19T00:00Z".parse().expect("instant"),
        &jiff::tz::TimeZone::UTC,
    );
    editor.id = Some(1);
    editor.type_key = "reminder-fatigue-work-hours";
    editor.offsets = vec![ot_store::reminders::Offset {
        amount: 15,
        unit: ot_store::reminders::OffsetUnit::Minutes,
    }];
    editor.repeat = Some(ot_store::reminders::RecurrenceUnit::Weeks);
    let problems = [
        (
            ot_ui::reminder_editor::Field::Title,
            "error-reminder-title-empty",
        ),
        (
            ot_ui::reminder_editor::Field::When,
            "error-reminder-time-passed",
        ),
    ];
    // Long titles in both languages: a card's title truncates rather than wrapping,
    // whatever its language (FEAT-0085).
    let long_ms = "Mesyuarat jawatankuasa penganjur majlis sambutan hari keluarga syarikat di dewan serbaguna";
    let long_en = "Chair meeting of the organising committee for the company family day in the multipurpose hall";
    let rows: Vec<ot_ui::reminders::ListRow> = (0..50)
        .map(|id| ot_ui::reminders::ListRow {
            id,
            title: if id % 2 == 0 { long_ms } else { long_en }.to_owned(),
            detail: ot_i18n::text_with(
                "settings-reminder-row-snoozed",
                &[
                    ("type", ot_i18n::text("reminder-fatigue-work-hours").into()),
                    ("time", "Khamis, 19 November 2026, 10:00".into()),
                ],
            ),
        })
        .collect();
    let history_rows = vec![ot_i18n::text_with(
        "settings-reminder-history-row",
        &[
            ("time", "19/11/2026 pada 10:00".into()),
            ("action", ot_i18n::text("settings-history-dismissed").into()),
        ],
    )];
    let mut confirming = true;
    // Fatigue Reminders (FEAT-0048), every kind on.
    let mut fatigue: Vec<ot_ui::reminders::FatigueRow> = ot_store::reminders::FATIGUE
        .iter()
        .map(
            |(type_key, repeats, minutes)| ot_ui::reminders::FatigueRow {
                type_key,
                repeats: *repeats,
                on: true,
                minutes: *minutes,
                unit: None,
            },
        )
        .collect();
    // Settings > Prayer (FEAT-0057), twice: with everything on show — a place
    // abroad, JAKIM chosen with the zone whose areas are the longest text in
    // the table, the entry controls with long results and every error — and as
    // a first run, which is the consent card.
    let longest = ot_prayer::zones::zones()
        .iter()
        .max_by_key(|zone| {
            zone.areas_ms
                .chars()
                .count()
                .max(zone.areas_en.chars().count())
        })
        .expect("the zone table");
    let mut prayer_settings = ot_core::PrayerSettings {
        source: "jakim".to_owned(),
        zone: Some(longest.code.clone()),
        ..Default::default()
    };
    let mut location_settings = ot_core::LocationSettings {
        ip_consent: Some(true),
    };
    let place = ot_store::location::StoredLocation {
        name: "Kota Kinabalu, Sabah, Bahagian Pantai Barat, Malaysia Timur".to_owned(),
        latitude: 51.51,
        longitude: -0.13,
        tz: "Europe/London".to_owned(),
        country_code: Some("GB".to_owned()),
        origin: ot_store::location::Origin::Ip,
        updated_at: "2026-11-26T01:00:00Z".parse().expect("instant"),
    };
    let result = |name: &str| ot_prayer::location::Located {
        name: name.to_owned(),
        latitude: 3.09,
        longitude: 101.53,
        tz: "America/Argentina/ComodRivadavia".to_owned(),
        country_code: None,
    };
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let mut prayer_state = ot_ui::prayer_pane::State::for_layout_test(
        scratch.path(),
        &prayer_settings,
        Some(place),
        vec![
            result("Shah Alam, Selangor"),
            result("Kampung Baru Sungai Buloh Hulu Selangor Dengkil Sepang Selangor Darul Ehsan"),
        ],
    );
    let mut first_run_settings = ot_core::PrayerSettings::default();
    let mut first_run = ot_core::LocationSettings::default();
    let mut first_run_state = ot_ui::prayer_pane::State::for_layout_test(
        scratch.path(),
        &first_run_settings,
        None,
        Vec::new(),
    );
    // Settings > Weather (FEAT-0070): everything on, the longest place and text.
    let mut weather_settings = ot_core::WeatherSettings {
        enabled: true,
        rise_enabled: true,
        ..ot_core::WeatherSettings::default()
    };
    let mut weather_state = ot_ui::weather_pane::State::for_layout_test(
        scratch.path(),
        vec![
            result("Kuching, Sarawak"),
            result("Kampung Baru Sungai Buloh Hulu Selangor Dengkil Sepang Selangor Darul Ehsan"),
        ],
    );
    let pictures = vec![ot_ui::prayer_pane::PictureChoice {
        sha256: "abc".to_owned(),
        relative_path: "assets/long-label.png".to_owned(),
        label: "Gambar masjid besar dengan menara tinggi di tepi tasik pada waktu subuh".to_owned(),
        kind: ot_store::library::Kind::Image,
    }];
    let sounds = vec![ot_ui::prayer_pane::SoundChoice {
        sha256: "def".to_owned(),
        relative_path: "assets/0123456789abcdef0123456789abcdef0123456789abcdef.mp3".to_owned(),
        label: "Bunyi loceng pintu depan rumah yang sangat panjang sekali namanya".to_owned(),
    }];
    let now: jiff::Timestamp = "2026-11-26T04:00:00Z".parse().expect("instant");
    // Settings > Updates (FEAT-0080): the longest states, each in its own pane.
    let offered = ot_update::release::Release {
        version: semver::Version::new(10, 20, 30),
        tag: "v10.20.30".to_owned(),
        page_url: "https://git.zacx.net/owner/omni-toaster/releases/tag/v10.20.30".to_owned(),
        assets: Vec::new(),
    };
    let mut update_settings = ot_core::UpdateSettings::default();
    let mut update_states = [
        ot_ui::update_pane::State::for_layout_test(ot_ui::update_pane::Phase::Available(offered)),
        ot_ui::update_pane::State::for_layout_test(ot_ui::update_pane::Phase::Downloading {
            version: semver::Version::new(10, 20, 30),
            done: 5,
            total: 16,
        }),
        ot_ui::update_pane::State::for_layout_test(ot_ui::update_pane::Phase::Staged(
            semver::Version::new(10, 20, 30),
        )),
        ot_ui::update_pane::State::for_layout_test(ot_ui::update_pane::Phase::Failed(
            ot_ui::update_service::Problem::TooOld(semver::Version::new(10, 20, 30)),
        )),
        ot_ui::update_pane::State::for_layout_test(ot_ui::update_pane::Phase::Failed(
            ot_ui::update_service::Problem::FolderNotWritable,
        )),
        ot_ui::update_pane::State::for_layout_test(ot_ui::update_pane::Phase::Failed(
            ot_ui::update_service::Problem::Network,
        )),
    ];
    let mut harness = Harness::builder()
        .with_size([width, 12000.0])
        .with_pixels_per_point(scale)
        .build_ui(|ui| {
            let columns = ot_ui::layout::columns(ui);
            ot_ui::appearance::style_controls(ui, columns, &mut prefs, ot_ui::Tokens::DARK);
            ot_ui::appearance::position_controls(
                ui,
                columns,
                &mut prefs,
                &monitors(),
                work_area(),
                ot_ui::Tokens::DARK,
            );
            // Settings ▸ Animation (FEAT-0036), with Windows' animations on:
            // that hint is the longest of the three it can show.
            ot_ui::animation::controls(ui, columns, &mut prefs, true, ot_ui::Tokens::DARK);
            // Settings > Reminders (FEAT-0043), with a custom length so the
            // Custom Length row is laid out too.
            ot_ui::reminders::snooze_controls(ui, columns, &mut reminders, ot_ui::Tokens::DARK);
            // The missed list (FEAT-0045), with a title far longer than the
            // pane, which must truncate rather than run past it.
            let _ = ot_ui::reminders::missed_list(
                ui,
                &[ot_ui::reminders::MissedRow {
                    title: "Bayar bil elektrik, air dan cukai pintu sebelum hujung bulan ini supaya tidak dikenakan denda lewat".to_owned(),
                    due: ot_i18n::text_with(
                        "settings-missed-due",
                        &[("time", "Khamis, 19 November 2026, 10:00".into())],
                    ),
                    can_snooze: true,
                }],
                ot_ui::Tokens::DARK,
            );
            // The list, the editor and the history (FEAT-0046), with the
            // Clear History question up, its longest state.
            let _ = ot_ui::reminders::list_and_details(
                ui,
                Some(&rows),
                &mut editor,
                &pictures,
                &sounds,
                &problems,
                &history_rows,
                &mut confirming,
                ot_ui::Tokens::DARK,
            );
            let _ = ot_ui::reminders::fatigue_controls(
                ui,
                columns,
                &mut fatigue,
                ot_ui::Tokens::DARK,
            );
            let _ = ot_ui::prayer_pane::show(
                ui,
                &mut prayer_state,
                &mut prayer_settings,
                &mut location_settings,
                &prefs,
                &pictures,
                &sounds,
                ot_ui::Tokens::DARK,
                now,
            );
            let _ = ot_ui::weather_pane::show(
                ui,
                &mut weather_state,
                &mut weather_settings,
                &pictures,
                &sounds,
                ot_ui::Tokens::DARK,
                now,
            );
            for state in &mut update_states {
                let _ = ot_ui::update_pane::show(
                    ui,
                    state,
                    &mut update_settings,
                    ot_ui::Tokens::DARK,
                    jiff::Timestamp::now(),
                );
            }
            let _ = ot_ui::prayer_pane::show(
                ui,
                &mut first_run_state,
                &mut first_run_settings,
                &mut first_run,
                &prefs,
                &pictures,
                &sounds,
                ot_ui::Tokens::DARK,
                now,
            );
        });
    // The real font set: with `default_fonts` off, the harness's own
    // context would measure every glyph as zero wide and pass anything.
    harness
        .ctx
        .set_fonts(ot_ui::settings_window::font_definitions().expect("the Windows UI font"));
    harness.run();

    let pane = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 12000.0));
    let mut found = Vec::new();
    for node in harness.root().children_recursive() {
        // Not `node.rect()`, which panics on a node with no bounds — a text
        // run or a container can have none. Such a node is not a widget that
        // could overflow, so it is skipped rather than failed.
        let Some(bounds) = node.accesskit_node().bounding_box() else {
            continue;
        };
        // Accesskit reports bounds in physical pixels and the pane is in
        // points, so they are brought to the same unit. The first version of
        // this test compared them as they came and reported 123 overflows at
        // 1.5x and 2x - every one of them the scale factor, none of them real.
        let rect = egui::Rect::from_min_max(
            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
        ) / scale;
        if !rect.is_finite() || rect.width() <= 0.0 {
            continue;
        }
        // Half a point of slack for rounding at fractional scales.
        if rect.right() > pane.right() + 0.5 || rect.left() < pane.left() - 0.5 {
            let label = node.accesskit_node().label().unwrap_or_default();
            found.push(format!("{label:?} at {rect:?}"));
        }
    }
    found
}

/// The detection itself, on a widget that certainly overflows.
///
/// A layout test that cannot fail proves nothing, and this project has had
/// two that could not — one measuring text with no font installed, one
/// comparing pixels to points. This one must find a 500-point button in a
/// 300-point pane, at every scale, or the test above means nothing either.
#[test]
fn the_detection_catches_a_widget_that_really_overflows() {
    for scale in [1.0_f32, 1.5, 2.0] {
        let mut harness = Harness::builder()
            .with_size([300.0, 200.0])
            .with_pixels_per_point(scale)
            .build_ui(|ui| {
                ui.add_sized([500.0, 30.0], egui::Button::new("too wide"));
            });
        harness
            .ctx
            .set_fonts(ot_ui::settings_window::font_definitions().expect("the Windows UI font"));
        harness.run();

        let caught = harness.root().children_recursive().any(|node| {
            node.accesskit_node()
                .bounding_box()
                .map(|b| (b.x1 as f32) / scale > 300.5)
                .unwrap_or(false)
        });
        assert!(
            caught,
            "a 500-point button in a 300-point pane was not caught at {scale}x"
        );
    }
}

#[test]
fn the_appearance_controls_fit_their_pane_in_both_languages_at_every_scale() {
    ot_i18n::init(Language::English).expect("the first install");

    // The fonts measure something, or every assertion below is vacuous.
    let probe = {
        let ctx = egui::Context::default();
        ctx.set_fonts(ot_ui::settings_window::font_definitions().expect("the Windows UI font"));
        let mut width = 0.0;
        let _ = ctx.run(Default::default(), |ctx| {
            let galley = ctx.fonts_mut(|fonts| {
                fonts.layout_no_wrap(
                    "measure me".to_owned(),
                    egui::FontId::proportional(14.0),
                    egui::Color32::WHITE,
                )
            });
            width = galley.size().x;
        });
        width
    };
    assert!(
        probe > 10.0,
        "the font measured {probe}px, so nothing below would mean anything"
    );

    // English, Malay, then Malay as the pseudo-locale: about 40% longer
    // again, to find breakage Malay does not reach yet (`docs/10-i18n.md`).
    let mut failures = Vec::new();
    for (language, pseudo) in [
        (Language::English, false),
        (Language::Malay, false),
        (Language::Malay, true),
    ] {
        ot_i18n::set_language(language).expect("the switch");
        ot_i18n::set_pseudo(pseudo);
        // The switch reached the strings, or the pseudo pass proves nothing.
        assert_eq!(
            ot_i18n::text("settings-section-appearance").starts_with('['),
            pseudo
        );
        let name = if pseudo {
            "pseudo".to_owned()
        } else {
            format!("{language:?}")
        };
        for width in [DEFAULT_PANE, NARROW_PANE] {
            for scale in [1.0_f32, 1.5, 2.0] {
                for widget in overflowing(width, scale) {
                    failures.push(format!("{name}, {width}px pane, {scale}x: {widget}"));
                }
            }
        }
    }
    ot_i18n::set_pseudo(false);
    assert!(
        failures.is_empty(),
        "{} widgets ran past the pane:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
