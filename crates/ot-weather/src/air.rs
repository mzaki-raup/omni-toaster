//! The air-quality reading that says whether the air is hazy (FEAT-0074,
//! ADR-025, `docs/specs/weather.md` §4 and §5).
//!
//! Open-Meteo's forecast has no haze code: haze is not a sky but particles in
//! it. So it is a seventh class, read from the air-quality service's PM2.5 —
//! micrograms per cubic metre, at or over [`HAZE_PM2_5`] — and a code that is
//! fog still wins, because fog is what a person standing in it sees
//! (`docs/specs/weather.md` §4).
//!
//! The body is read like the forecast's: size-capped, JSON only, a sanity range
//! on the number, and no word from the service ever shown.

use serde_json::Value;

use crate::observation::{MAX_BODY, ParseError};

/// The PM2.5 at which the air counts as hazy, in µg/m³: the WHO's 24-hour
/// interim target 4 and the edge of "unhealthy for sensitive groups" on the US
/// index, which is where haze is first visible in Malaysia (ADR-025).
pub const HAZE_PM2_5: f64 = 35.0;

/// The highest PM2.5 the app believes: smoke from a fire is high, but thousands
/// of µg/m³ is a broken answer, not weather.
const SANE_PM2_5: std::ops::RangeInclusive<f64> = 0.0..=2_000.0;

/// Whether a reading's air is hazy. No reading is no information, not haze.
pub fn is_hazy(pm2_5: Option<f64>) -> bool {
    pm2_5.is_some_and(|pm| pm >= HAZE_PM2_5)
}

/// Read an air-quality response: the current PM2.5, or `None` where the
/// service has no value for this hour.
pub fn parse(body: &[u8]) -> Result<Option<f64>, ParseError> {
    if body.len() > MAX_BODY {
        return Err(ParseError::TooLarge(body.len()));
    }
    let root: Value =
        serde_json::from_slice(body).map_err(|error| ParseError::NotJson(error.to_string()))?;
    if root.get("error").and_then(Value::as_bool) == Some(true) {
        let reason = root
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or("no reason given");
        return Err(ParseError::Rejected(reason.to_owned()));
    }
    let Some(current) = root.get("current") else {
        return Err(ParseError::Shape("there is no current block".to_owned()));
    };
    match current.get("pm2_5") {
        Some(Value::Null) | None => Ok(None),
        Some(value) => {
            let Some(pm) = value.as_f64() else {
                return Err(ParseError::Shape("pm2_5 is not a number".to_owned()));
            };
            if !SANE_PM2_5.contains(&pm) {
                return Err(ParseError::Shape(format!(
                    "pm2_5 is {pm}, which is not air"
                )));
            }
            Ok(Some(pm))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KL: &str =
        include_str!("../tests/fixtures/open-meteo-air-2026-11-29/KL-air-quality.json");
    const KUCHING: &str =
        include_str!("../tests/fixtures/open-meteo-air-2026-11-29/Kuching-air-quality.json");
    const DELHI: &str =
        include_str!("../tests/fixtures/open-meteo-air-2026-11-29/Delhi-air-quality.json");

    #[test]
    fn the_captured_answers_read_their_pm2_5_and_the_fixture_day_is_not_that_day() {
        // Captured live on 2026-11-29 (ADR-025): Kuala Lumpur 22.8 µg/m³ and
        // Kuching 4.2, clear of the threshold; Delhi 72.6, well into it.
        assert_eq!(parse(KL.as_bytes()).expect("KL"), Some(22.8));
        assert_eq!(parse(KUCHING.as_bytes()).expect("Kuching"), Some(4.2));
        assert_eq!(parse(DELHI.as_bytes()).expect("Delhi"), Some(72.6));
        assert!(!is_hazy(parse(KL.as_bytes()).expect("KL")));
        assert!(is_hazy(parse(DELHI.as_bytes()).expect("Delhi")));
    }

    #[test]
    fn the_threshold_is_the_edge_and_no_reading_is_not_haze() {
        // Exactly the threshold is haze — the reading at or over it — and a
        // tenth under is not.
        assert!(is_hazy(Some(HAZE_PM2_5)));
        assert!(is_hazy(Some(HAZE_PM2_5 + 0.1)));
        assert!(!is_hazy(Some(HAZE_PM2_5 - 0.1)));
        assert!(!is_hazy(None), "no reading is no information");
    }

    #[test]
    fn a_broken_answer_is_an_error_not_a_hazy_day() {
        assert!(matches!(parse(b""), Err(ParseError::NotJson(_))));
        assert!(matches!(
            parse(br#"{"error":true,"reason":"bad place"}"#),
            Err(ParseError::Rejected(reason)) if reason == "bad place"
        ));
        assert_eq!(
            parse(br#"{"current":{"time":"2026-11-29T10:00"}}"#).expect("no value"),
            None,
            "an hour the service has no value for is no reading"
        );
        assert!(matches!(
            parse(br#"{"current":{"pm2_5":5000}}"#),
            Err(ParseError::Shape(_))
        ));
        assert!(matches!(
            parse(br#"{"current":{"pm2_5":"very"}}"#),
            Err(ParseError::Shape(_))
        ));
    }
}
