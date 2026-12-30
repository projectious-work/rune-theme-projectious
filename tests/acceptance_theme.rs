//! Acceptance tests of the crate's public interface against `accessibility-preferences@v1`
//! (PRE-002 to PRE-013, PRE-015, PRE-017 and PRE-018) and `theme-foundation@v9`:
//! TFN-002, TFN-004 to TFN-020, TFN-029, TFN-032 and TFN-033, and the journeys F1 to F3 and F5.

#![expect(
    clippy::expect_used,
    reason = "a test helper that cannot do its work must stop the test"
)]

#[path = "acceptance/spec.rs"]
mod spec;

#[path = "acceptance/kit.rs"]
mod kit;

#[path = "acceptance/appearance.rs"]
mod appearance;

#[path = "acceptance/values.rs"]
mod values;

#[path = "acceptance/contrast.rs"]
mod contrast;

#[path = "acceptance/coverage.rs"]
mod coverage;

#[path = "acceptance/runtime.rs"]
mod runtime;

#[path = "acceptance/preferences.rs"]
mod preferences;

#[path = "acceptance/look.rs"]
mod look;
