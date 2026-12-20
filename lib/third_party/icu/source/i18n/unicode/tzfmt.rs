// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 2011-2015, International Business Machines Corporation and
// others. All Rights Reserved.
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/tzfmt.h

use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::format::Format;
use crate::lib::third_party::icu::source::i18n::unicode::tznames::TimeZoneNames;
use crate::opaque::{TZDBTimeZoneNames, TimeZoneGenericNames, UVector};

pub type UTimeZoneFormatGMTOffsetPatternType = u32;
/// *
/// Positive offset with hours and minutes fields
/// @stable ICU 50
pub const UTZFMT_PAT_POSITIVE_HM: UTimeZoneFormatGMTOffsetPatternType = 0;
/// *
/// Positive offset with hours, minutes and seconds fields
/// @stable ICU 50
pub const UTZFMT_PAT_POSITIVE_HMS: UTimeZoneFormatGMTOffsetPatternType = 1;
/// *
/// Negative offset with hours and minutes fields
/// @stable ICU 50
pub const UTZFMT_PAT_NEGATIVE_HM: UTimeZoneFormatGMTOffsetPatternType = 2;
/// *
/// Negative offset with hours, minutes and seconds fields
/// @stable ICU 50
pub const UTZFMT_PAT_NEGATIVE_HMS: UTimeZoneFormatGMTOffsetPatternType = 3;
/// *
/// Positive offset with hours field
/// @stable ICU 51
pub const UTZFMT_PAT_POSITIVE_H: UTimeZoneFormatGMTOffsetPatternType = 4;
/// *
/// Negative offset with hours field
/// @stable ICU 51
pub const UTZFMT_PAT_NEGATIVE_H: UTimeZoneFormatGMTOffsetPatternType = 5;
/// The following cannot be #ifndef U_HIDE_INTERNAL_API, needed for other .h declarations */
/// *
/// Number of UTimeZoneFormatGMTOffsetPatternType types.
/// @internal
pub const UTZFMT_PAT_COUNT: UTimeZoneFormatGMTOffsetPatternType = 6;

/// *
/// <code>TimeZoneFormat</code> supports time zone display name formatting and parsing.
/// An instance of TimeZoneFormat works as a subformatter of {@link SimpleDateFormat},
/// but you can also directly get a new instance of <code>TimeZoneFormat</code> and
/// formatting/parsing time zone display names.
/// <p>
/// ICU implements the time zone display names defined by <a href="http://www.unicode.org/reports/tr35/">UTS#35
/// Unicode Locale Data Markup Language (LDML)</a>. {@link TimeZoneNames} represents the
/// time zone display name data model and this class implements the algorithm for actual
/// formatting and parsing.
///
/// @see SimpleDateFormat
/// @see TimeZoneNames
/// @stable ICU 50
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeZoneFormat {
    pub base: Format,
    /// Locale of this object
    pub fLocale: Locale,
    /// Stores the region (could be implicit default)
    pub fTargetRegion: [i8; 4],
    /// TimeZoneNames object used by this formatter
    pub fTimeZoneNames: *mut TimeZoneNames,
    /// TimeZoneGenericNames object used by this formatter - lazily instantiated
    pub fTimeZoneGenericNames: *mut TimeZoneGenericNames,
    /// Localized GMT format pattern - e.g. "GMT{0}"
    pub fGMTPattern: UnicodeString,
    /// Array of offset patterns used by Localized GMT format - e.g. "+HH:mm"
    pub fGMTOffsetPatterns: [UnicodeString; UTZFMT_PAT_COUNT as usize],
    /// Localized decimal digits used by Localized GMT format
    pub fGMTOffsetDigits: [i32; 10],
    /// Localized GMT zero format - e.g. "GMT"
    pub fGMTZeroFormat: UnicodeString,
    /// Bit flags representing parse options
    pub fDefParseOptionFlags: u32,
    /// Constant parts of GMT format pattern, populated from localized GMT format pattern
    /// Substring before {0}
    pub fGMTPatternPrefix: UnicodeString,
    /// Substring after {0}
    pub fGMTPatternSuffix: UnicodeString,
    /// Compiled offset patterns generated from fGMTOffsetPatterns[]
    pub fGMTOffsetPatternItems: [*mut UVector; UTZFMT_PAT_COUNT as usize],
    pub fAbuttingOffsetHoursAndMinutes: i8,
    /// TZDBTimeZoneNames object used for parsing
    pub fTZDBTimeZoneNames: *mut TZDBTimeZoneNames,
}
