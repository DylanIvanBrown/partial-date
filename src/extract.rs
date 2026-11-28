//! Public extraction API.

use crate::interpreter::{self, RawMonth};
use crate::models::{Day, Extracted, Input, Month, MonthConfig, MonthName, PartialDate, Year};
use crate::tokeniser;
use crate::validator;

/// Extract a partial date from the given input.
///
/// Returns a [`PartialDate`] where each component is either
/// [`Extracted::Found`], [`Extracted::Defaulted`], or [`Extracted::NotFound`]
/// depending on what could be determined from the utterance and config.
pub fn extract(input: Input) -> PartialDate {
    let config = input.config.unwrap_or_default();
    let tokens = tokeniser::tokenise(&input.utterance, &config);
    let (day_raw, month_raw, year_raw) = interpreter::interpret_tokens(&tokens, &config);

    let day_val = validator::validate_day(day_raw, &config.day);
    let month_val = validator::validate_month(month_raw, &config.month);
    let year_val = validator::validate_year(year_raw, &config.year);

    PartialDate {
        day: Day {
            value: validator::apply_default(day_val, config.day.default),
        },
        month: resolve_month(month_val, &config.month),
        year: Year {
            value: validator::apply_default(year_val, config.year.default),
        },
    }
}

/// Public re-export of the tokenise function.
pub use crate::tokeniser::tokenise;

/// Resolve the month component from its validated raw form and config.
///
/// The name mirrors the number: a month read from the utterance yields
/// [`Extracted::Found`], and a defaulted month yields [`Extracted::Defaulted`]
/// provided the configured default is a Gregorian month (1–12). A default
/// outside that range has no name to report, so the name is
/// [`Extracted::NotFound`] while the number is still `Defaulted`.
fn resolve_month(raw_month: RawMonth, config: &MonthConfig) -> Month {
    let number = validator::apply_default(raw_month.map(|(number, _)| number), config.default);

    let name = match (raw_month.and_then(|(_, name)| name), &number) {
        (Some(name), _) => Extracted::Found(name),
        (None, Extracted::Defaulted(value)) => match MonthName::try_from(*value) {
            Ok(name) => Extracted::Defaulted(name),
            Err(_) => Extracted::NotFound,
        },
        (None, Extracted::Found(_)) | (None, Extracted::NotFound) => Extracted::NotFound,
    };

    Month { number, name }
}
