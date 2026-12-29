//! Reading text, whatever its language.

use unicode_general_category::{get_general_category, GeneralCategory as Category};
use unicode_normalization::UnicodeNormalization;

/// The lines of a data file, without the blank ones and the `#` comments.
pub fn data_lines(file: &str) -> impl Iterator<Item = &str> {
    file.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'))
}

fn is_control(c: char) -> bool {
    use Category::*;
    matches!(get_general_category(c), Control | Format | Surrogate | PrivateUse | Unassigned)
}

/// One form for full and half width, without control characters.
pub fn one_width(text: &str) -> String {
    text.nfkc().filter(|c| matches!(c, '\n' | '\t') || !is_control(*c)).collect()
}
