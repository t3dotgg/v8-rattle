// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *******************************************************************************
//   Copyright (C) 1997-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *******************************************************************************
//
// File DTFMTSYM.H
//
// Modification History:
//
//   Date        Name        Description
//   02/19/97    aliu        Converted from java.
//    07/21/98    stephen        Added getZoneIndex()
//                            Changed to match C++ conventions
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/dtfmtsym.h

use crate::imports::destroy_16;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;

/// *
/// DateFormatSymbols is a public class for encapsulating localizable date-time
/// formatting data -- including timezone data. DateFormatSymbols is used by
/// DateFormat and SimpleDateFormat.
/// <P>
/// Rather than first creating a DateFormatSymbols to get a date-time formatter
/// by using a SimpleDateFormat constructor, clients are encouraged to create a
/// date-time formatter using the getTimeInstance(), getDateInstance(), or
/// getDateTimeInstance() method in DateFormat. Each of these methods can return a
/// date/time formatter initialized with a default format pattern along with the
/// date-time formatting data for a given or default locale. After a formatter is
/// created, clients may modify the format pattern using the setPattern function
/// as so desired. For more information on using these formatter factory
/// functions, see DateFormat.
/// <P>
/// If clients decide to create a date-time formatter with a particular format
/// pattern and locale, they can do so with new SimpleDateFormat(aPattern,
/// new DateFormatSymbols(aLocale)).  This will load the appropriate date-time
/// formatting data from the locale.
/// <P>
/// DateFormatSymbols objects are clonable. When clients obtain a
/// DateFormatSymbols object, they can feel free to modify the date-time
/// formatting data as necessary. For instance, clients can
/// replace the localized date-time format pattern characters with the ones that
/// they feel easy to remember. Or they can change the representative cities
/// originally picked by default to using their favorite ones.
/// <P>
/// DateFormatSymbols are not expected to be subclassed. Data for a calendar is
/// loaded out of resource bundles.  The 'type' parameter indicates the type of
/// calendar, for example, "gregorian" or "japanese".  If the type is not gregorian
/// (or nullptr, or an empty string) then the type is appended to the resource name,
/// for example,  'Eras_japanese' instead of 'Eras'.   If the resource 'Eras_japanese' did
/// not exist (even in root), then this class will fall back to just 'Eras', that is,
/// Gregorian data.  Therefore, the calendar implementor MUST ensure that the root
/// locale at least contains any resources that are to be particularized for the
/// calendar type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateFormatSymbols {
    pub base: UObject,
    /// *
    /// Abbreviated era strings. For example: "AD" and "BC".
    pub f_eras: *mut UnicodeString,
    pub f_eras_count: i32,
    /// *
    /// Era name strings. For example: "Anno Domini" and "Before Christ".
    pub f_era_names: *mut UnicodeString,
    pub f_era_names_count: i32,
    /// *
    /// Narrow era strings. For example: "A" and "B".
    pub f_narrow_eras: *mut UnicodeString,
    pub f_narrow_eras_count: i32,
    /// *
    /// Month strings. For example: "January", "February", etc.
    pub f_months: *mut UnicodeString,
    pub f_months_count: i32,
    /// *
    /// Short month strings. For example: "Jan", "Feb", etc.
    pub f_short_months: *mut UnicodeString,
    pub f_short_months_count: i32,
    /// *
    /// Narrow month strings. For example: "J", "F", etc.
    pub f_narrow_months: *mut UnicodeString,
    pub f_narrow_months_count: i32,
    /// *
    /// Standalone Month strings. For example: "January", "February", etc.
    pub f_standalone_months: *mut UnicodeString,
    pub f_standalone_months_count: i32,
    /// *
    /// Standalone Short month strings. For example: "Jan", "Feb", etc.
    pub f_standalone_short_months: *mut UnicodeString,
    pub f_standalone_short_months_count: i32,
    /// *
    /// Standalone Narrow month strings. For example: "J", "F", etc.
    pub f_standalone_narrow_months: *mut UnicodeString,
    pub f_standalone_narrow_months_count: i32,
    /// *
    /// CLDR-style format wide weekday strings. For example: "Sunday", "Monday", etc.
    pub f_weekdays: *mut UnicodeString,
    pub f_weekdays_count: i32,
    /// *
    /// CLDR-style format abbreviated (not short) weekday strings. For example: "Sun", "Mon", etc.
    pub f_short_weekdays: *mut UnicodeString,
    pub f_short_weekdays_count: i32,
    /// *
    /// CLDR-style format short weekday strings. For example: "Su", "Mo", etc.
    pub f_shorter_weekdays: *mut UnicodeString,
    pub f_shorter_weekdays_count: i32,
    /// *
    /// CLDR-style format narrow weekday strings. For example: "S", "M", etc.
    pub f_narrow_weekdays: *mut UnicodeString,
    pub f_narrow_weekdays_count: i32,
    /// *
    /// CLDR-style standalone wide weekday strings. For example: "Sunday", "Monday", etc.
    pub f_standalone_weekdays: *mut UnicodeString,
    pub f_standalone_weekdays_count: i32,
    /// *
    /// CLDR-style standalone abbreviated (not short) weekday strings. For example: "Sun", "Mon", etc.
    pub f_standalone_short_weekdays: *mut UnicodeString,
    pub f_standalone_short_weekdays_count: i32,
    /// *
    /// CLDR-style standalone short weekday strings. For example: "Su", "Mo", etc.
    pub f_standalone_shorter_weekdays: *mut UnicodeString,
    pub f_standalone_shorter_weekdays_count: i32,
    /// *
    /// Standalone Narrow weekday strings. For example: "Sun", "Mon", etc.
    pub f_standalone_narrow_weekdays: *mut UnicodeString,
    pub f_standalone_narrow_weekdays_count: i32,
    /// *
    /// Ampm strings. For example: "AM" and "PM".
    pub f_am_pms: *mut UnicodeString,
    pub f_am_pms_count: i32,
    /// *
    /// Wide Ampm strings. For example: "ante meridiem" and "post meridiem".
    /// These strings are uncommon but exist in a handful of locales.
    pub f_wide_am_pms: *mut UnicodeString,
    pub f_wide_am_pms_count: i32,
    /// *
    /// Narrow Ampm strings. For example: "a" and "p".
    pub f_narrow_am_pms: *mut UnicodeString,
    pub f_narrow_am_pms_count: i32,
    /// *
    /// Time separator string. For example: ":".
    pub f_time_separator: UnicodeString,
    /// *
    /// Quarter strings. For example: "1st quarter", "2nd quarter", etc.
    pub f_quarters: *mut UnicodeString,
    pub f_quarters_count: i32,
    /// *
    /// Short quarters. For example: "Q1", "Q2", etc.
    pub f_short_quarters: *mut UnicodeString,
    pub f_short_quarters_count: i32,
    /// *
    /// Narrow quarters. For example: "1", "2", etc.
    /// (In many, but not all, locales, this is the same as "Q", but there are locales for which this isn't true.)
    pub f_narrow_quarters: *mut UnicodeString,
    pub f_narrow_quarters_count: i32,
    /// *
    /// Standalone quarter strings. For example: "1st quarter", "2nd quarter", etc.
    pub f_standalone_quarters: *mut UnicodeString,
    pub f_standalone_quarters_count: i32,
    /// *
    /// Standalone short quarter strings. For example: "Q1", "Q2", etc.
    pub f_standalone_short_quarters: *mut UnicodeString,
    pub f_standalone_short_quarters_count: i32,
    /// *
    /// Standalone narrow quarter strings. For example: "1", "2", etc.
    /// (In many, but not all, locales, this is the same as "q", but there are locales for which this isn't true.)
    pub f_standalone_narrow_quarters: *mut UnicodeString,
    pub f_standalone_narrow_quarters_count: i32,
    /// *
    /// All leap month patterns, for example "{0}bis".
    pub f_leap_month_patterns: *mut UnicodeString,
    pub f_leap_month_patterns_count: i32,
    /// *
    /// Cyclic year names, for example: "jia-zi", "yi-chou", ... "gui-hai";
    /// currently we only have data for format/abbreviated.
    /// For the others, just get from format/abbreviated, ignore set.
    pub f_short_year_names: *mut UnicodeString,
    pub f_short_year_names_count: i32,
    /// *
    /// Cyclic zodiac names, for example "Rat", "Ox", "Tiger", etc.;
    /// currently we only have data for format/abbreviated.
    /// For the others, just get from format/abbreviated, ignore set.
    pub f_short_zodiac_names: *mut UnicodeString,
    pub f_short_zodiac_names_count: i32,
    /// *
    /// Localized names of time zones in this locale.  This is a
    /// two-dimensional array of strings of size n by m,
    /// where m is at least 5 and up to 7.  Each of the n rows is an
    /// entry containing the localized names for a single TimeZone.
    ///
    /// Each such row contains (with i ranging from 0..n-1):
    ///
    /// zoneStrings[i][0] - time zone ID
    /// example: America/Los_Angeles
    /// zoneStrings[i][1] - long name of zone in standard time
    /// example: Pacific Standard Time
    /// zoneStrings[i][2] - short name of zone in standard time
    /// example: PST
    /// zoneStrings[i][3] - long name of zone in daylight savings time
    /// example: Pacific Daylight Time
    /// zoneStrings[i][4] - short name of zone in daylight savings time
    /// example: PDT
    /// zoneStrings[i][5] - location name of zone
    /// example: United States (Los Angeles)
    /// zoneStrings[i][6] - long generic name of zone
    /// example: Pacific Time
    /// zoneStrings[i][7] - short generic of zone
    /// example: PT
    ///
    /// The zone ID is not localized; it corresponds to the ID
    /// value associated with a system time zone object.  All other entries
    /// are localized names.  If a zone does not implement daylight savings
    /// time, the daylight savings time names are ignored.
    ///
    /// Note:CLDR 1.5 introduced metazone and its historical mappings.
    /// This simple two-dimensional array is no longer sufficient to represent
    /// localized names and its historic changes.  Since ICU 3.8.1, localized
    /// zone names extracted from ICU locale data is stored in a ZoneStringFormat
    /// instance.  But we still need to support the old way of customizing
    /// localized zone names, so we keep this field for the purpose.
    /// Zone string array set by setZoneStrings
    pub f_zone_strings: *mut *mut UnicodeString,
    /// Zone string array created by the locale
    pub f_locale_zone_strings: *mut *mut UnicodeString,
    pub f_zone_strings_row_count: i32,
    pub f_zone_strings_col_count: i32,
    /// Locale used for getting ZoneStringFormat
    pub f_zsf_locale: Locale,
    /// *
    /// Localized date-time pattern characters. For example: use 'u' as 'y'.
    pub f_local_pattern_chars: UnicodeString,
    /// *
    /// Capitalization transforms. For each usage type, the first array element indicates
    /// whether to titlecase for uiListOrMenu context, the second indicates whether to
    /// titlecase for stand-alone context.
    pub f_capitalization: [[i8; 2]; DateFormatSymbols::CAP_CONTEXT_USAGE_TYPE_COUNT as usize],
    /// *
    /// Abbreviated (== short) day period strings.
    pub f_abbreviated_day_periods: *mut UnicodeString,
    pub f_abbreviated_day_periods_count: i32,
    /// *
    /// Wide day period strings.
    pub f_wide_day_periods: *mut UnicodeString,
    pub f_wide_day_periods_count: i32,
    /// *
    /// Narrow day period strings.
    pub f_narrow_day_periods: *mut UnicodeString,
    pub f_narrow_day_periods_count: i32,
    /// *
    /// Stand-alone abbreviated (== short) day period strings.
    pub f_standalone_abbreviated_day_periods: *mut UnicodeString,
    pub f_standalone_abbreviated_day_periods_count: i32,
    /// *
    /// Stand-alone wide day period strings.
    pub f_standalone_wide_day_periods: *mut UnicodeString,
    pub f_standalone_wide_day_periods_count: i32,
    /// *
    /// Stand-alone narrow day period strings.
    pub f_standalone_narrow_day_periods: *mut UnicodeString,
    pub f_standalone_narrow_day_periods_count: i32,
    /// * valid/actual locale information
    /// these are always ICU locales, so the length should not be a problem
    pub valid_locale: Locale,
    pub actual_locale: Locale,
}

/// The following type and CAP_CONTEXT_USAGE_TYPE_COUNT cannot be #ifndef U_HIDE_INTERNAL_API,
/// they are needed for .h file declarations. */
/// *
/// Constants for capitalization context usage types.
/// @internal
pub type ECapitalizationContextUsageType = u32;
impl DateFormatSymbols {
    pub const CAP_CONTEXT_USAGE_OTHER: ECapitalizationContextUsageType = 0;
    /// except narrow
    pub const CAP_CONTEXT_USAGE_MONTH_FORMAT: ECapitalizationContextUsageType = 1;
    /// except narrow
    pub const CAP_CONTEXT_USAGE_MONTH_STANDALONE: ECapitalizationContextUsageType = 2;
    pub const CAP_CONTEXT_USAGE_MONTH_NARROW: ECapitalizationContextUsageType = 3;
    /// except narrow
    pub const CAP_CONTEXT_USAGE_DAY_FORMAT: ECapitalizationContextUsageType = 4;
    /// except narrow
    pub const CAP_CONTEXT_USAGE_DAY_STANDALONE: ECapitalizationContextUsageType = 5;
    pub const CAP_CONTEXT_USAGE_DAY_NARROW: ECapitalizationContextUsageType = 6;
    pub const CAP_CONTEXT_USAGE_ERA_WIDE: ECapitalizationContextUsageType = 7;
    pub const CAP_CONTEXT_USAGE_ERA_ABBREV: ECapitalizationContextUsageType = 8;
    pub const CAP_CONTEXT_USAGE_ERA_NARROW: ECapitalizationContextUsageType = 9;
    pub const CAP_CONTEXT_USAGE_ZONE_LONG: ECapitalizationContextUsageType = 10;
    pub const CAP_CONTEXT_USAGE_ZONE_SHORT: ECapitalizationContextUsageType = 11;
    pub const CAP_CONTEXT_USAGE_METAZONE_LONG: ECapitalizationContextUsageType = 12;
    pub const CAP_CONTEXT_USAGE_METAZONE_SHORT: ECapitalizationContextUsageType = 13;
    pub const CAP_CONTEXT_USAGE_TYPE_COUNT: ECapitalizationContextUsageType = 14;
}

impl rt::Destroy for DateFormatSymbols {
    #[inline(always)]
    unsafe fn destroy(this: *mut DateFormatSymbols) { destroy_16(this) }
}
