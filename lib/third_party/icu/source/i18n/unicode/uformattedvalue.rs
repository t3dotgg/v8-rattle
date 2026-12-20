// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/uformattedvalue.h

pub type UFieldCategory = u32;
pub const UFIELD_CATEGORY_UNDEFINED: UFieldCategory = 0;
pub const UFIELD_CATEGORY_DATE: UFieldCategory = 1;
pub const UFIELD_CATEGORY_NUMBER: UFieldCategory = 2;
pub const UFIELD_CATEGORY_LIST: UFieldCategory = 3;
pub const UFIELD_CATEGORY_RELATIVE_DATETIME: UFieldCategory = 4;
pub const UFIELD_CATEGORY_DATE_INTERVAL: UFieldCategory = 5;
pub const UFIELD_CATEGORY_COUNT: UFieldCategory = 6;
pub const UFIELD_CATEGORY_LIST_SPAN: UFieldCategory = (0x1000 + UFIELD_CATEGORY_LIST as i32) as u32;
pub const UFIELD_CATEGORY_DATE_INTERVAL_SPAN: UFieldCategory = (0x1000 + UFIELD_CATEGORY_DATE_INTERVAL as i32) as u32;
pub const UFIELD_CATEGORY_NUMBER_RANGE_SPAN: UFieldCategory = (0x1000 + UFIELD_CATEGORY_NUMBER as i32) as u32;
