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

use crate::imports::icu_78_dtor_f0315;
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
    pub fEras: *mut UnicodeString,
    pub fErasCount: i32,
    /// *
    /// Era name strings. For example: "Anno Domini" and "Before Christ".
    pub fEraNames: *mut UnicodeString,
    pub fEraNamesCount: i32,
    /// *
    /// Narrow era strings. For example: "A" and "B".
    pub fNarrowEras: *mut UnicodeString,
    pub fNarrowErasCount: i32,
    /// *
    /// Month strings. For example: "January", "February", etc.
    pub fMonths: *mut UnicodeString,
    pub fMonthsCount: i32,
    /// *
    /// Short month strings. For example: "Jan", "Feb", etc.
    pub fShortMonths: *mut UnicodeString,
    pub fShortMonthsCount: i32,
    /// *
    /// Narrow month strings. For example: "J", "F", etc.
    pub fNarrowMonths: *mut UnicodeString,
    pub fNarrowMonthsCount: i32,
    /// *
    /// Standalone Month strings. For example: "January", "February", etc.
    pub fStandaloneMonths: *mut UnicodeString,
    pub fStandaloneMonthsCount: i32,
    /// *
    /// Standalone Short month strings. For example: "Jan", "Feb", etc.
    pub fStandaloneShortMonths: *mut UnicodeString,
    pub fStandaloneShortMonthsCount: i32,
    /// *
    /// Standalone Narrow month strings. For example: "J", "F", etc.
    pub fStandaloneNarrowMonths: *mut UnicodeString,
    pub fStandaloneNarrowMonthsCount: i32,
    /// *
    /// CLDR-style format wide weekday strings. For example: "Sunday", "Monday", etc.
    pub fWeekdays: *mut UnicodeString,
    pub fWeekdaysCount: i32,
    /// *
    /// CLDR-style format abbreviated (not short) weekday strings. For example: "Sun", "Mon", etc.
    pub fShortWeekdays: *mut UnicodeString,
    pub fShortWeekdaysCount: i32,
    /// *
    /// CLDR-style format short weekday strings. For example: "Su", "Mo", etc.
    pub fShorterWeekdays: *mut UnicodeString,
    pub fShorterWeekdaysCount: i32,
    /// *
    /// CLDR-style format narrow weekday strings. For example: "S", "M", etc.
    pub fNarrowWeekdays: *mut UnicodeString,
    pub fNarrowWeekdaysCount: i32,
    /// *
    /// CLDR-style standalone wide weekday strings. For example: "Sunday", "Monday", etc.
    pub fStandaloneWeekdays: *mut UnicodeString,
    pub fStandaloneWeekdaysCount: i32,
    /// *
    /// CLDR-style standalone abbreviated (not short) weekday strings. For example: "Sun", "Mon", etc.
    pub fStandaloneShortWeekdays: *mut UnicodeString,
    pub fStandaloneShortWeekdaysCount: i32,
    /// *
    /// CLDR-style standalone short weekday strings. For example: "Su", "Mo", etc.
    pub fStandaloneShorterWeekdays: *mut UnicodeString,
    pub fStandaloneShorterWeekdaysCount: i32,
    /// *
    /// Standalone Narrow weekday strings. For example: "Sun", "Mon", etc.
    pub fStandaloneNarrowWeekdays: *mut UnicodeString,
    pub fStandaloneNarrowWeekdaysCount: i32,
    /// *
    /// Ampm strings. For example: "AM" and "PM".
    pub fAmPms: *mut UnicodeString,
    pub fAmPmsCount: i32,
    /// *
    /// Wide Ampm strings. For example: "ante meridiem" and "post meridiem".
    /// These strings are uncommon but exist in a handful of locales.
    pub fWideAmPms: *mut UnicodeString,
    pub fWideAmPmsCount: i32,
    /// *
    /// Narrow Ampm strings. For example: "a" and "p".
    pub fNarrowAmPms: *mut UnicodeString,
    pub fNarrowAmPmsCount: i32,
    /// *
    /// Time separator string. For example: ":".
    pub fTimeSeparator: UnicodeString,
    /// *
    /// Quarter strings. For example: "1st quarter", "2nd quarter", etc.
    pub fQuarters: *mut UnicodeString,
    pub fQuartersCount: i32,
    /// *
    /// Short quarters. For example: "Q1", "Q2", etc.
    pub fShortQuarters: *mut UnicodeString,
    pub fShortQuartersCount: i32,
    /// *
    /// Narrow quarters. For example: "1", "2", etc.
    /// (In many, but not all, locales, this is the same as "Q", but there are locales for which this isn't true.)
    pub fNarrowQuarters: *mut UnicodeString,
    pub fNarrowQuartersCount: i32,
    /// *
    /// Standalone quarter strings. For example: "1st quarter", "2nd quarter", etc.
    pub fStandaloneQuarters: *mut UnicodeString,
    pub fStandaloneQuartersCount: i32,
    /// *
    /// Standalone short quarter strings. For example: "Q1", "Q2", etc.
    pub fStandaloneShortQuarters: *mut UnicodeString,
    pub fStandaloneShortQuartersCount: i32,
    /// *
    /// Standalone narrow quarter strings. For example: "1", "2", etc.
    /// (In many, but not all, locales, this is the same as "q", but there are locales for which this isn't true.)
    pub fStandaloneNarrowQuarters: *mut UnicodeString,
    pub fStandaloneNarrowQuartersCount: i32,
    /// *
    /// All leap month patterns, for example "{0}bis".
    pub fLeapMonthPatterns: *mut UnicodeString,
    pub fLeapMonthPatternsCount: i32,
    /// *
    /// Cyclic year names, for example: "jia-zi", "yi-chou", ... "gui-hai";
    /// currently we only have data for format/abbreviated.
    /// For the others, just get from format/abbreviated, ignore set.
    pub fShortYearNames: *mut UnicodeString,
    pub fShortYearNamesCount: i32,
    /// *
    /// Cyclic zodiac names, for example "Rat", "Ox", "Tiger", etc.;
    /// currently we only have data for format/abbreviated.
    /// For the others, just get from format/abbreviated, ignore set.
    pub fShortZodiacNames: *mut UnicodeString,
    pub fShortZodiacNamesCount: i32,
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
    pub fZoneStrings: *mut *mut UnicodeString,
    /// Zone string array created by the locale
    pub fLocaleZoneStrings: *mut *mut UnicodeString,
    pub fZoneStringsRowCount: i32,
    pub fZoneStringsColCount: i32,
    /// Locale used for getting ZoneStringFormat
    pub fZSFLocale: Locale,
    /// *
    /// Localized date-time pattern characters. For example: use 'u' as 'y'.
    pub fLocalPatternChars: UnicodeString,
    /// *
    /// Capitalization transforms. For each usage type, the first array element indicates
    /// whether to titlecase for uiListOrMenu context, the second indicates whether to
    /// titlecase for stand-alone context.
    pub fCapitalization: [[i8; 2]; DateFormatSymbols::kCapContextUsageTypeCount as usize],
    /// *
    /// Abbreviated (== short) day period strings.
    pub fAbbreviatedDayPeriods: *mut UnicodeString,
    pub fAbbreviatedDayPeriodsCount: i32,
    /// *
    /// Wide day period strings.
    pub fWideDayPeriods: *mut UnicodeString,
    pub fWideDayPeriodsCount: i32,
    /// *
    /// Narrow day period strings.
    pub fNarrowDayPeriods: *mut UnicodeString,
    pub fNarrowDayPeriodsCount: i32,
    /// *
    /// Stand-alone abbreviated (== short) day period strings.
    pub fStandaloneAbbreviatedDayPeriods: *mut UnicodeString,
    pub fStandaloneAbbreviatedDayPeriodsCount: i32,
    /// *
    /// Stand-alone wide day period strings.
    pub fStandaloneWideDayPeriods: *mut UnicodeString,
    pub fStandaloneWideDayPeriodsCount: i32,
    /// *
    /// Stand-alone narrow day period strings.
    pub fStandaloneNarrowDayPeriods: *mut UnicodeString,
    pub fStandaloneNarrowDayPeriodsCount: i32,
    /// * valid/actual locale information
    /// these are always ICU locales, so the length should not be a problem
    pub validLocale: Locale,
    pub actualLocale: Locale,
}

impl rt::Destroy for DateFormatSymbols {
    #[inline(always)]
    unsafe fn destroy(this: *mut DateFormatSymbols) { icu_78_dtor_f0315(this) }
}

/// The following type and kCapContextUsageTypeCount cannot be #ifndef U_HIDE_INTERNAL_API,
/// they are needed for .h file declarations. */
/// *
/// Constants for capitalization context usage types.
/// @internal
pub type DateFormatSymbols_ECapitalizationContextUsageType = u32;
impl DateFormatSymbols {
    pub const kCapContextUsageOther: DateFormatSymbols_ECapitalizationContextUsageType = 0;
    /// except narrow
    pub const kCapContextUsageMonthFormat: DateFormatSymbols_ECapitalizationContextUsageType = 1;
    /// except narrow
    pub const kCapContextUsageMonthStandalone: DateFormatSymbols_ECapitalizationContextUsageType = 2;
    pub const kCapContextUsageMonthNarrow: DateFormatSymbols_ECapitalizationContextUsageType = 3;
    /// except narrow
    pub const kCapContextUsageDayFormat: DateFormatSymbols_ECapitalizationContextUsageType = 4;
    /// except narrow
    pub const kCapContextUsageDayStandalone: DateFormatSymbols_ECapitalizationContextUsageType = 5;
    pub const kCapContextUsageDayNarrow: DateFormatSymbols_ECapitalizationContextUsageType = 6;
    pub const kCapContextUsageEraWide: DateFormatSymbols_ECapitalizationContextUsageType = 7;
    pub const kCapContextUsageEraAbbrev: DateFormatSymbols_ECapitalizationContextUsageType = 8;
    pub const kCapContextUsageEraNarrow: DateFormatSymbols_ECapitalizationContextUsageType = 9;
    pub const kCapContextUsageZoneLong: DateFormatSymbols_ECapitalizationContextUsageType = 10;
    pub const kCapContextUsageZoneShort: DateFormatSymbols_ECapitalizationContextUsageType = 11;
    pub const kCapContextUsageMetazoneLong: DateFormatSymbols_ECapitalizationContextUsageType = 12;
    pub const kCapContextUsageMetazoneShort: DateFormatSymbols_ECapitalizationContextUsageType = 13;
    pub const kCapContextUsageTypeCount: DateFormatSymbols_ECapitalizationContextUsageType = 14;
}
