//! From a WMO weather code to a condition class and its Fluent key
//! (FEAT-0066, `docs/specs/weather.md` §4 and §5).
//!
//! The service sends only numbers, so every word the user sees is ours and both
//! languages are covered by the `weather-` keys. The classes are the nine a WMO
//! code names — with drizzle and downpour told apart from ordinary rain
//! (FEAT-0092, ADR-026) — plus [`Condition::Windy`], given by the wind reading,
//! plus [`Condition::Hazy`], given by the air-quality reading (FEAT-0074,
//! ADR-025), plus [`Condition::Unknown`] for a code this app has not met: it gets
//! a generic key, and a log line so an added code is found rather than shown as an
//! empty toast.

/// The weather as the app tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    Clear,
    Cloudy,
    /// A clear or cloudy sky with the wind at or over [`WINDY_KMH`] (FEAT-0092).
    Windy,
    /// Light rain: WMO drizzle, freezing drizzle included (FEAT-0092).
    Drizzle,
    Rain,
    /// Heavy rain or a violent shower (FEAT-0092).
    Downpour,
    Storm,
    Snow,
    Fog,
    /// Particles in the air rather than a sky: no WMO code names it, and it is
    /// read from the air-quality service (FEAT-0074).
    Hazy,
    /// A code the app does not know.
    Unknown,
}

impl Condition {
    /// The real classes, in the order the settings list them.
    pub const ALL: [Condition; 10] = [
        Condition::Clear,
        Condition::Cloudy,
        Condition::Windy,
        Condition::Drizzle,
        Condition::Rain,
        Condition::Downpour,
        Condition::Storm,
        Condition::Snow,
        Condition::Fog,
        Condition::Hazy,
    ];

    /// The short name the settings file keeps a class under, `rain` and so on;
    /// `None` for [`Condition::Unknown`], which is never kept or chosen.
    pub fn name(self) -> Option<&'static str> {
        Some(match self {
            Condition::Clear => "clear",
            Condition::Cloudy => "cloudy",
            Condition::Windy => "windy",
            Condition::Drizzle => "drizzle",
            Condition::Rain => "rain",
            Condition::Downpour => "downpour",
            Condition::Storm => "storm",
            Condition::Snow => "snow",
            Condition::Fog => "fog",
            Condition::Hazy => "hazy",
            Condition::Unknown => return None,
        })
    }

    /// The class a [`name`](Self::name) names.
    pub fn from_name(name: &str) -> Option<Condition> {
        Condition::ALL
            .into_iter()
            .find(|condition| condition.name() == Some(name))
    }

    /// The Fluent key of its name, which is also what a template for it is stored
    /// under (never renamed: `.claude/rules/i18n.md`).
    pub fn key(self) -> &'static str {
        match self {
            Condition::Clear => "weather-clear",
            Condition::Cloudy => "weather-cloudy",
            Condition::Windy => "weather-windy",
            Condition::Drizzle => "weather-drizzle",
            Condition::Rain => "weather-rain",
            Condition::Downpour => "weather-downpour",
            Condition::Storm => "weather-storm",
            Condition::Snow => "weather-snow",
            Condition::Fog => "weather-fog",
            Condition::Hazy => "weather-hazy",
            Condition::Unknown => "weather-unknown",
        }
    }
}

/// The class a reading gives: the code's own, unless the air is hazy. Fog wins,
/// because fog is what a person standing in it sees; otherwise a PM2.5 at or
/// over the threshold makes it [`Condition::Hazy`] whatever code came with it
/// (`docs/specs/weather.md` §4).
pub fn with_air(weather: Condition, pm2_5: Option<f64>) -> Condition {
    if weather == Condition::Fog {
        Condition::Fog
    } else if crate::air::is_hazy(pm2_5) {
        Condition::Hazy
    } else {
        weather
    }
}

/// The wind at which a clear or cloudy sky is [`Condition::Windy`], in km/h: 30,
/// just under Beaufort 5 (a fresh breeze), which is when a person first calls the
/// day windy (ADR-026).
pub const WINDY_KMH: f64 = 30.0;

/// The class a reading gives when the code alone cannot: a clear or cloudy sky
/// with the wind at or over [`WINDY_KMH`] is [`Condition::Windy`]; rain, snow,
/// storms and fog keep their class whatever the wind (FEAT-0092).
pub fn with_wind(weather: Condition, wind_kmh: Option<f64>) -> Condition {
    if matches!(weather, Condition::Clear | Condition::Cloudy)
        && wind_kmh.is_some_and(|wind| wind >= WINDY_KMH)
    {
        Condition::Windy
    } else {
        weather
    }
}

/// The class of a WMO weather code: the 29 Open-Meteo documents
/// (ADR-023), grouped by what a person would say. Mainly clear is clear, partly
/// cloudy and overcast are cloudy; WMO drizzle and freezing drizzle are
/// [`Condition::Drizzle`]; the heavy rain codes and the violent shower are
/// [`Condition::Downpour`]; the rest of the rain and showers are [`Condition::Rain`];
/// snow grains are snow, and every thunderstorm, with or without hail, is a storm
/// (ADR-026).
pub fn classify(code: u8) -> Condition {
    match code {
        0 | 1 => Condition::Clear,
        2 | 3 => Condition::Cloudy,
        45 | 48 => Condition::Fog,
        51 | 53 | 55 | 56 | 57 => Condition::Drizzle,
        61 | 63 | 66 | 80 | 81 => Condition::Rain,
        65 | 67 | 82 => Condition::Downpour,
        71 | 73 | 75 | 77 | 85 | 86 => Condition::Snow,
        95 | 96 | 97 | 99 => Condition::Storm,
        other => {
            tracing::warn!(code = other, "an unknown weather code was met");
            Condition::Unknown
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;
    use std::sync::{Arc, Mutex};

    /// Every code Open-Meteo documents (`https://open-meteo.com/en/docs`, read
    /// 2026-11-26), with the class each belongs to.
    const DOCUMENTED: [(u8, Condition); 29] = [
        (0, Condition::Clear),
        (1, Condition::Clear),
        (2, Condition::Cloudy),
        (3, Condition::Cloudy),
        (45, Condition::Fog),
        (48, Condition::Fog),
        (51, Condition::Drizzle),
        (53, Condition::Drizzle),
        (55, Condition::Drizzle),
        (56, Condition::Drizzle),
        (57, Condition::Drizzle),
        (61, Condition::Rain),
        (63, Condition::Rain),
        (65, Condition::Downpour),
        (66, Condition::Rain),
        (67, Condition::Downpour),
        (71, Condition::Snow),
        (73, Condition::Snow),
        (75, Condition::Snow),
        (77, Condition::Snow),
        (80, Condition::Rain),
        (81, Condition::Rain),
        (82, Condition::Downpour),
        (85, Condition::Snow),
        (86, Condition::Snow),
        (95, Condition::Storm),
        (96, Condition::Storm),
        (97, Condition::Storm),
        (99, Condition::Storm),
    ];

    #[test]
    fn every_documented_code_maps_to_its_class_and_none_is_unknown() {
        for (code, expected) in DOCUMENTED {
            assert_eq!(classify(code), expected, "code {code}");
        }
    }

    #[test]
    fn drizzle_downpour_and_wind_are_told_apart_and_wind_only_touches_a_quiet_sky() {
        // FEAT-0092: the rain class is split, and wind lifts a clear or cloudy sky
        // to Windy — never rain, snow, a storm or fog.
        assert_eq!(classify(51), Condition::Drizzle);
        assert_eq!(classify(65), Condition::Downpour);
        assert_eq!(classify(82), Condition::Downpour);
        assert_eq!(classify(61), Condition::Rain);
        assert_eq!(
            with_wind(Condition::Clear, Some(WINDY_KMH)),
            Condition::Windy
        );
        assert_eq!(with_wind(Condition::Cloudy, Some(40.0)), Condition::Windy);
        assert_eq!(
            with_wind(Condition::Clear, Some(WINDY_KMH - 0.1)),
            Condition::Clear
        );
        assert_eq!(with_wind(Condition::Clear, None), Condition::Clear);
        for quiet in [
            Condition::Drizzle,
            Condition::Rain,
            Condition::Downpour,
            Condition::Storm,
            Condition::Snow,
            Condition::Fog,
        ] {
            assert_eq!(
                with_wind(quiet, Some(80.0)),
                quiet,
                "{quiet:?} keeps its class"
            );
        }
    }

    #[test]
    fn a_hazy_reading_is_haze_but_fog_stays_fog() {
        // FEAT-0074: the seventh class comes from the air reading, never from a
        // code; fog wins because a person in fog sees fog.
        let hazy = Some(80.0);
        assert_eq!(with_air(Condition::Clear, hazy), Condition::Hazy);
        assert_eq!(with_air(Condition::Cloudy, hazy), Condition::Hazy);
        assert_eq!(with_air(Condition::Rain, hazy), Condition::Hazy);
        assert_eq!(
            with_air(Condition::Fog, hazy),
            Condition::Fog,
            "fog still wins"
        );
        assert_eq!(with_air(Condition::Clear, Some(34.9)), Condition::Clear);
        assert_eq!(with_air(Condition::Clear, None), Condition::Clear);
        // A code alone never says haze.
        for code in 0..=255u8 {
            if classify(code) != Condition::Unknown {
                assert_ne!(classify(code), Condition::Hazy, "code {code}");
            }
        }
    }

    #[test]
    fn a_class_round_trips_through_its_short_name_and_unknown_has_none() {
        for condition in Condition::ALL {
            let name = condition.name().expect("a name");
            assert_eq!(Condition::from_name(name), Some(condition));
        }
        assert_eq!(Condition::Unknown.name(), None);
        assert_eq!(Condition::from_name("hail"), None);
        assert_eq!(Condition::from_name("unknown"), None);
    }

    #[test]
    fn every_class_has_a_distinct_key_and_the_unknown_one_its_own() {
        let mut keys: Vec<&str> = Condition::ALL.iter().map(|c| c.key()).collect();
        keys.push(Condition::Unknown.key());
        assert!(keys.iter().all(|k| k.starts_with("weather-")));
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), keys.len(), "{keys:?}");
    }

    #[test]
    fn the_keys_exist_in_both_locale_files_with_text_in_both() {
        let en = include_str!("../../../locales/en-US/omni_toaster.ftl");
        let ms = include_str!("../../../locales/ms-MY/omni_toaster.ftl");
        let mut all: Vec<Condition> = Condition::ALL.to_vec();
        all.push(Condition::Unknown);
        for condition in all {
            let key = condition.key();
            for (tag, text) in [("en-US", en), ("ms-MY", ms)] {
                let line = text
                    .lines()
                    .find(|line| line.starts_with(&format!("{key} =")))
                    .unwrap_or_else(|| panic!("{key} is missing from {tag}"));
                let words = line.split_once('=').map_or("", |(_, rest)| rest.trim());
                assert!(!words.is_empty(), "{key} is empty in {tag}");
            }
        }
    }

    #[derive(Clone, Default)]
    struct Captured(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Captured {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().expect("lock").extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Captured {
        type Writer = Captured;
        fn make_writer(&'a self) -> Captured {
            self.clone()
        }
    }

    #[test]
    fn an_unknown_code_is_the_generic_class_and_is_logged() {
        let captured = Captured::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(captured.clone())
            .with_ansi(false)
            .finish();
        let condition = tracing::subscriber::with_default(subscriber, || classify(250));
        assert_eq!(condition, Condition::Unknown);
        let log = String::from_utf8(captured.0.lock().expect("lock").clone()).expect("utf8");
        assert!(
            log.contains("unknown weather code") && log.contains("250"),
            "{log}"
        );
    }

    #[test]
    fn a_known_code_logs_nothing() {
        let captured = Captured::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(captured.clone())
            .with_ansi(false)
            .finish();
        tracing::subscriber::with_default(subscriber, || classify(61));
        assert!(captured.0.lock().expect("lock").is_empty());
    }
}
