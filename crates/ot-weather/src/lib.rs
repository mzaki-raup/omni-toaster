//! The Open-Meteo client and condition-change detection.
//!
//! Weather codes map to Fluent keys, so no API text is ever displayed and
//! both languages are covered by our own strings.
//!
//! See `docs/03-architecture.md` for where this crate sits and which crates it
//! may depend on.

pub mod air;
pub mod condition;
pub mod detect;
pub mod fetch;
pub mod observation;
