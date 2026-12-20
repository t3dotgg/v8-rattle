// © 2017 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/unumberoptions.h

pub type UNumberFormatRoundingMode = u32;
pub const UNUM_ROUND_CEILING: UNumberFormatRoundingMode = 0;
pub const UNUM_ROUND_FLOOR: UNumberFormatRoundingMode = 1;
pub const UNUM_ROUND_DOWN: UNumberFormatRoundingMode = 2;
pub const UNUM_ROUND_UP: UNumberFormatRoundingMode = 3;
pub const UNUM_ROUND_HALFEVEN: UNumberFormatRoundingMode = 4;
pub const UNUM_FOUND_HALFEVEN: UNumberFormatRoundingMode = UNUM_ROUND_HALFEVEN;
pub const UNUM_ROUND_HALFDOWN: UNumberFormatRoundingMode = (UNUM_ROUND_HALFEVEN as i32 + 1) as u32;
pub const UNUM_ROUND_HALFUP: UNumberFormatRoundingMode = 6;
pub const UNUM_ROUND_UNNECESSARY: UNumberFormatRoundingMode = 7;
pub const UNUM_ROUND_HALF_ODD: UNumberFormatRoundingMode = 8;
pub const UNUM_ROUND_HALF_CEILING: UNumberFormatRoundingMode = 9;
pub const UNUM_ROUND_HALF_FLOOR: UNumberFormatRoundingMode = 10;

pub type UNumberGroupingStrategy = u32;
pub const UNUM_GROUPING_OFF: UNumberGroupingStrategy = 0;
pub const UNUM_GROUPING_MIN2: UNumberGroupingStrategy = 1;
pub const UNUM_GROUPING_AUTO: UNumberGroupingStrategy = 2;
pub const UNUM_GROUPING_ON_ALIGNED: UNumberGroupingStrategy = 3;
pub const UNUM_GROUPING_THOUSANDS: UNumberGroupingStrategy = 4;
pub const UNUM_GROUPING_COUNT: UNumberGroupingStrategy = 5;
