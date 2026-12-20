// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/unumberformatter.h

pub type UNumberRoundingPriority = u32;
pub const UNUM_ROUNDING_PRIORITY_RELAXED: UNumberRoundingPriority = 0;
pub const UNUM_ROUNDING_PRIORITY_STRICT: UNumberRoundingPriority = 1;

pub type UNumberUnitWidth = u32;
pub const UNUM_UNIT_WIDTH_NARROW: UNumberUnitWidth = 0;
pub const UNUM_UNIT_WIDTH_SHORT: UNumberUnitWidth = 1;
pub const UNUM_UNIT_WIDTH_FULL_NAME: UNumberUnitWidth = 2;
pub const UNUM_UNIT_WIDTH_ISO_CODE: UNumberUnitWidth = 3;
pub const UNUM_UNIT_WIDTH_FORMAL: UNumberUnitWidth = 4;
pub const UNUM_UNIT_WIDTH_VARIANT: UNumberUnitWidth = 5;
pub const UNUM_UNIT_WIDTH_HIDDEN: UNumberUnitWidth = 6;
pub const UNUM_UNIT_WIDTH_COUNT: UNumberUnitWidth = 7;

pub type UNumberSignDisplay = u32;
pub const UNUM_SIGN_AUTO: UNumberSignDisplay = 0;
pub const UNUM_SIGN_ALWAYS: UNumberSignDisplay = 1;
pub const UNUM_SIGN_NEVER: UNumberSignDisplay = 2;
pub const UNUM_SIGN_ACCOUNTING: UNumberSignDisplay = 3;
pub const UNUM_SIGN_ACCOUNTING_ALWAYS: UNumberSignDisplay = 4;
pub const UNUM_SIGN_EXCEPT_ZERO: UNumberSignDisplay = 5;
pub const UNUM_SIGN_ACCOUNTING_EXCEPT_ZERO: UNumberSignDisplay = 6;
pub const UNUM_SIGN_NEGATIVE: UNumberSignDisplay = 7;
pub const UNUM_SIGN_ACCOUNTING_NEGATIVE: UNumberSignDisplay = 8;
pub const UNUM_SIGN_COUNT: UNumberSignDisplay = 9;

pub type UNumberDecimalSeparatorDisplay = u32;
pub const UNUM_DECIMAL_SEPARATOR_AUTO: UNumberDecimalSeparatorDisplay = 0;
pub const UNUM_DECIMAL_SEPARATOR_ALWAYS: UNumberDecimalSeparatorDisplay = 1;
pub const UNUM_DECIMAL_SEPARATOR_COUNT: UNumberDecimalSeparatorDisplay = 2;

pub type UNumberTrailingZeroDisplay = u32;
pub const UNUM_TRAILING_ZERO_AUTO: UNumberTrailingZeroDisplay = 0;
pub const UNUM_TRAILING_ZERO_HIDE_IF_WHOLE: UNumberTrailingZeroDisplay = 1;
