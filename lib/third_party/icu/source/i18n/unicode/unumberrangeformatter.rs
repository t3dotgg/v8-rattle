// © 2020 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/unumberrangeformatter.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type UNumberRangeCollapse = u32;
/// Use locale data and heuristics to determine how much of the string to collapse. Could end up collapsing none,
/// some, or all repeated pieces in a locale-sensitive way.
///
/// The heuristics used for this option are subject to change over time.
///
/// @stable ICU 63
pub const UNUM_RANGE_COLLAPSE_AUTO: UNumberRangeCollapse = 0;
/// Do not collapse any part of the number. Example: "3.2 thousand kilograms – 5.3 thousand kilograms"
///
/// @stable ICU 63
pub const UNUM_RANGE_COLLAPSE_NONE: UNumberRangeCollapse = 1;
/// Collapse the unit part of the number, but not the notation, if present. Example: "3.2 thousand – 5.3 thousand
/// kilograms"
///
/// @stable ICU 63
pub const UNUM_RANGE_COLLAPSE_UNIT: UNumberRangeCollapse = 2;
/// Collapse any field that is equal across the range sign. May introduce ambiguity on the magnitude of the
/// number. Example: "3.2 – 5.3 thousand kilograms"
///
/// @stable ICU 63
pub const UNUM_RANGE_COLLAPSE_ALL: UNumberRangeCollapse = 3;

pub type UNumberRangeIdentityFallback = u32;
/// Show the number as a single value rather than a range. Example: "$5"
///
/// @stable ICU 63
pub const UNUM_IDENTITY_FALLBACK_SINGLE_VALUE: UNumberRangeIdentityFallback = 0;
/// Show the number using a locale-sensitive approximation pattern. If the numbers were the same before rounding,
/// show the single value. Example: "~$5" or "$5"
///
/// @stable ICU 63
pub const UNUM_IDENTITY_FALLBACK_APPROXIMATELY_OR_SINGLE_VALUE: UNumberRangeIdentityFallback = 1;
/// Show the number using a locale-sensitive approximation pattern. Use the range pattern always, even if the
/// inputs are the same. Example: "~$5"
///
/// @stable ICU 63
pub const UNUM_IDENTITY_FALLBACK_APPROXIMATELY: UNumberRangeIdentityFallback = 2;
/// Show the number as the range of two equal values. Use the range pattern always, even if the inputs are the
/// same. Example (with RangeCollapse.NONE): "$5 – $5"
///
/// @stable ICU 63
pub const UNUM_IDENTITY_FALLBACK_RANGE: UNumberRangeIdentityFallback = 3;
