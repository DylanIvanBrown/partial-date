//! # partial-date
//!
//! Deterministic partial date extraction from natural language text.
//!
//! Unlike full-date parsers, this library handles *partial* dates — inputs where only some
//! of day, month, or year are present. Missing components can be left as [`models::Extracted::NotFound`]
//! or filled with a caller-supplied default via [`models::Extracted::Defaulted`].
//!
//! ## Quick start
//!
//! Pass `None` to use the default configuration. A missing year is not guessed:
//!
//! ```rust
//! use partial_date::extract::extract;
//! use partial_date::models::{Extracted, Input};
//!
//! let date = extract(Input {
//!     utterance: "12 June".to_string(),
//!     config: None,
//! });
//!
//! assert_eq!(date.day.value, Extracted::Found(12));
//! assert_eq!(date.month.number, Extracted::Found(6));
//! assert_eq!(date.year.value, Extracted::NotFound);
//! ```
//!
//! ## Supply a fallback
//!
//! Start with [`Config::default()`](models::Config), then override just the
//! year. [`Extracted::Defaulted`](models::Extracted::Defaulted) keeps a
//! fallback distinguishable from a year found in the text.
//!
//! ```rust
//! use partial_date::extract::extract;
//! use partial_date::models::{Config, Extracted, Input, YearConfig};
//!
//! let config = Config::default().with_year(YearConfig::default().with_default(2025));
//! let date = extract(Input {
//!     utterance: "12 June".to_string(),
//!     config: Some(config),
//! });
//!
//! assert_eq!(date.year.value, Extracted::Defaulted(2025));
//! ```

pub mod extract;
pub mod levenshtein;
pub mod models;
pub mod word_numbers;

// Internal modules
mod interpreter;
mod tokeniser;
mod validator;
