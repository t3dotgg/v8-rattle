// © 2017 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/unumberoptions.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type UNumberFormatRoundingMode = u32;
pub const UNUM_ROUND_CEILING: UNumberFormatRoundingMode = 0;
pub const UNUM_ROUND_FLOOR: UNumberFormatRoundingMode = 1;
pub const UNUM_ROUND_DOWN: UNumberFormatRoundingMode = 2;
pub const UNUM_ROUND_UP: UNumberFormatRoundingMode = 3;
/// Half-even rounding
/// @stable, ICU 3.8
pub const UNUM_ROUND_HALFEVEN: UNumberFormatRoundingMode = 4;
/// Half-even rounding, misspelled name
/// @deprecated, ICU 3.8
pub const UNUM_FOUND_HALFEVEN: UNumberFormatRoundingMode = UNUM_ROUND_HALFEVEN;
pub const UNUM_ROUND_HALFDOWN: UNumberFormatRoundingMode = UNUM_ROUND_HALFEVEN.wrapping_add(1);
pub const UNUM_ROUND_HALFUP: UNumberFormatRoundingMode = UNUM_ROUND_HALFDOWN + 1;
/// ROUND_UNNECESSARY reports an error if formatted result is not exact.
/// @stable ICU 4.8
pub const UNUM_ROUND_UNNECESSARY: UNumberFormatRoundingMode = UNUM_ROUND_HALFUP + 1;
/// Rounds ties toward the odd number.
/// @stable ICU 69
pub const UNUM_ROUND_HALF_ODD: UNumberFormatRoundingMode = UNUM_ROUND_UNNECESSARY + 1;
/// Rounds ties toward +∞.
/// @stable ICU 69
pub const UNUM_ROUND_HALF_CEILING: UNumberFormatRoundingMode = UNUM_ROUND_HALF_ODD + 1;
/// Rounds ties toward -∞.
/// @stable ICU 69
pub const UNUM_ROUND_HALF_FLOOR: UNumberFormatRoundingMode = UNUM_ROUND_HALF_CEILING + 1;

pub type UNumberGroupingStrategy = u32;
/// Do not display grouping separators in any locale.
///
/// @stable ICU 61
pub const UNUM_GROUPING_OFF: UNumberGroupingStrategy = 0;
/// Display grouping using locale defaults, except do not show grouping on values smaller than
/// 10000 (such that there is a <em>minimum of two digits</em> before the first separator).
///
/// <p>
/// Note that locales may restrict grouping separators to be displayed only on 1 million or
/// greater (for example, ee and hu) or disable grouping altogether (for example, bg currency).
///
/// <p>
/// Locale data is used to determine whether to separate larger numbers into groups of 2
/// (customary in South Asia) or groups of 3 (customary in Europe and the Americas).
///
/// @stable ICU 61
pub const UNUM_GROUPING_MIN2: UNumberGroupingStrategy = 1;
/// Display grouping using the default strategy for all locales. This is the default behavior.
///
/// <p>
/// Note that locales may restrict grouping separators to be displayed only on 1 million or
/// greater (for example, ee and hu) or disable grouping altogether (for example, bg currency).
///
/// <p>
/// Locale data is used to determine whether to separate larger numbers into groups of 2
/// (customary in South Asia) or groups of 3 (customary in Europe and the Americas).
///
/// @stable ICU 61
pub const UNUM_GROUPING_AUTO: UNumberGroupingStrategy = 2;
/// Always display the grouping separator on values of at least 1000.
///
/// <p>
/// This option ignores the locale data that restricts or disables grouping, described in MIN2 and
/// AUTO. This option may be useful to normalize the alignment of numbers, such as in a
/// spreadsheet.
///
/// <p>
/// Locale data is used to determine whether to separate larger numbers into groups of 2
/// (customary in South Asia) or groups of 3 (customary in Europe and the Americas).
///
/// @stable ICU 61
pub const UNUM_GROUPING_ON_ALIGNED: UNumberGroupingStrategy = 3;
/// Use the Western defaults: groups of 3 and enabled for all numbers 1000 or greater. Do not use
/// locale data for determining the grouping strategy.
///
/// @stable ICU 61
pub const UNUM_GROUPING_THOUSANDS: UNumberGroupingStrategy = 4;
/// One more than the highest UNumberGroupingStrategy value.
///
/// @internal ICU 62: The numeric value may change over time; see ICU ticket #12420.
pub const UNUM_GROUPING_COUNT: UNumberGroupingStrategy = 5;
