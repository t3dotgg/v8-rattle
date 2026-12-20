// © 2020 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/unumberrangeformatter.h

pub type UNumberRangeCollapse = u32;
pub const UNUM_RANGE_COLLAPSE_AUTO: UNumberRangeCollapse = 0;
pub const UNUM_RANGE_COLLAPSE_NONE: UNumberRangeCollapse = 1;
pub const UNUM_RANGE_COLLAPSE_UNIT: UNumberRangeCollapse = 2;
pub const UNUM_RANGE_COLLAPSE_ALL: UNumberRangeCollapse = 3;

pub type UNumberRangeIdentityFallback = u32;
pub const UNUM_IDENTITY_FALLBACK_SINGLE_VALUE: UNumberRangeIdentityFallback = 0;
pub const UNUM_IDENTITY_FALLBACK_APPROXIMATELY_OR_SINGLE_VALUE: UNumberRangeIdentityFallback = 1;
pub const UNUM_IDENTITY_FALLBACK_APPROXIMATELY: UNumberRangeIdentityFallback = 2;
pub const UNUM_IDENTITY_FALLBACK_RANGE: UNumberRangeIdentityFallback = 3;
