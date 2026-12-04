//! This crate moved to [`pgchangeling-inflection`](https://crates.io/crates/pgchangeling-inflection).
//!
//! `shapeshift-inflection` 0.1.1 is its last release. It re-exports everything from
//! `pgchangeling-inflection` 0.2, so code that uses it keeps building, but it will get no
//! more releases. Replace it in `Cargo.toml`:
//!
//! ```sh
//! cargo remove shapeshift-inflection
//! cargo add pgchangeling-inflection
//! ```
//!
//! and `use shapeshift_inflection::...` with `use pgchangeling_inflection::...`.
//!
//! ```
//! assert_eq!(shapeshift_inflection::pluralize("octopus"), "octopi");
//! ```

pub use pgchangeling_inflection::*;
