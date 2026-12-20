// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ****************************************************************************
// Copyright (C) 2014-2016, International Business Machines Corporation and
// others.
// All Rights Reserved.
// ****************************************************************************
//
// File RELDATEFMT.H
// ****************************************************************************
//
// From third_party/icu/source/i18n/unicode/reldatefmt.h

use crate::imports::icu_78_dtor_f4fdd;
use crate::lib::third_party::icu::source::common::unicode::appendable::Appendable;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::UDisplayContext;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{ConstrainedFieldPosition, FormattedValue};
use crate::lib::third_party::icu::source::i18n::unicode::ureldatefmt::UDateRelativeDateTimeFormatterStyle;
use crate::opaque::{
    FormattedRelativeDateTimeData, RelativeDateTimeCacheData, SharedBreakIterator, SharedNumberFormat,
    SharedPluralRules,
};

/// *
/// An immutable class containing the result of a relative datetime formatting operation.
///
/// Instances of this class are immutable and thread-safe.
///
/// Not intended for public subclassing.
///
/// @stable ICU 64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedRelativeDateTime {
    pub base: FormattedValue,
    pub fData: *mut FormattedRelativeDateTimeData,
    pub fErrorCode: UErrorCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedRelativeDateTime_vtable {
    pub destroy: unsafe extern "C" fn(*mut FormattedRelativeDateTime),
    pub delete: unsafe extern "C" fn(*mut FormattedRelativeDateTime),
    pub toString: unsafe extern "C" fn(*mut UnicodeString, *const FormattedRelativeDateTime, *mut UErrorCode),
    pub toTempString: unsafe extern "C" fn(*mut UnicodeString, *const FormattedRelativeDateTime, *mut UErrorCode),
    pub appendTo:
        unsafe extern "C" fn(*const FormattedRelativeDateTime, *mut Appendable, *mut UErrorCode) -> *mut Appendable,
    pub nextPosition:
        unsafe extern "C" fn(*const FormattedRelativeDateTime, *mut ConstrainedFieldPosition, *mut UErrorCode) -> i8,
}

impl rt::Destroy for FormattedRelativeDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormattedRelativeDateTime) { icu_78_dtor_f4fdd(this) }
}

/// *
/// Formats simple relative dates. There are two types of relative dates that
/// it handles:
/// <ul>
///  <li>relative dates with a quantity e.g "in 5 days"</li>
///  <li>relative dates without a quantity e.g "next Tuesday"</li>
/// </ul>
/// <p>
/// This API is very basic and is intended to be a building block for more
/// fancy APIs. The caller tells it exactly what to display in a locale
/// independent way. While this class automatically provides the correct plural
/// forms, the grammatical form is otherwise as neutral as possible. It is the
/// caller's responsibility to handle cut-off logic such as deciding between
/// displaying "in 7 days" or "in 1 week." This API supports relative dates
/// involving one single unit. This API does not support relative dates
/// involving compound units,
/// e.g "in 5 days and 4 hours" nor does it support parsing.
/// <p>
/// This class is mostly thread safe and immutable with the following caveats:
/// 1. The assignment operator violates Immutability. It must not be used
///   concurrently with other operations.
/// 2. Caller must not hold onto adopted pointers.
/// <p>
/// This class is not intended for public subclassing.
/// <p>
/// Here are some examples of use:
/// <blockquote>
/// <pre>
/// UErrorCode status = U_ZERO_ERROR;
/// UnicodeString appendTo;
/// RelativeDateTimeFormatter fmt(status);
/// // Appends "in 1 day"
/// fmt.format(
///    1, UDAT_DIRECTION_NEXT, UDAT_RELATIVE_DAYS, appendTo, status);
/// // Appends "in 3 days"
/// fmt.format(
///    3, UDAT_DIRECTION_NEXT, UDAT_RELATIVE_DAYS, appendTo, status);
/// // Appends "3.2 years ago"
/// fmt.format(
///    3.2, UDAT_DIRECTION_LAST, UDAT_RELATIVE_YEARS, appendTo, status);
/// // Appends "last Sunday"
/// fmt.format(UDAT_DIRECTION_LAST, UDAT_ABSOLUTE_SUNDAY, appendTo, status);
/// // Appends "this Sunday"
/// fmt.format(UDAT_DIRECTION_THIS, UDAT_ABSOLUTE_SUNDAY, appendTo, status);
/// // Appends "next Sunday"
/// fmt.format(UDAT_DIRECTION_NEXT, UDAT_ABSOLUTE_SUNDAY, appendTo, status);
/// // Appends "Sunday"
/// fmt.format(UDAT_DIRECTION_PLAIN, UDAT_ABSOLUTE_SUNDAY, appendTo, status);
///
/// // Appends "yesterday"
/// fmt.format(UDAT_DIRECTION_LAST, UDAT_ABSOLUTE_DAY, appendTo, status);
/// // Appends "today"
/// fmt.format(UDAT_DIRECTION_THIS, UDAT_ABSOLUTE_DAY, appendTo, status);
/// // Appends "tomorrow"
/// fmt.format(UDAT_DIRECTION_NEXT, UDAT_ABSOLUTE_DAY, appendTo, status);
/// // Appends "now"
/// fmt.format(UDAT_DIRECTION_PLAIN, UDAT_ABSOLUTE_NOW, appendTo, status);
///
/// </pre>
/// </blockquote>
/// <p>
/// The UDateRelativeDateTimeFormatterStyle parameter allows selection of
/// different length styles: LONG ("3 seconds ago"), SHORT ("3 sec. ago"),
/// NARROW ("3s ago"). In the future, we may add more forms, such as
/// relative day periods ("yesterday afternoon"), etc.
///
/// The RelativeDateTimeFormatter class is not intended for public subclassing.
///
/// @stable ICU 53
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelativeDateTimeFormatter {
    pub base: UObject,
    pub fCache: *const RelativeDateTimeCacheData,
    pub fNumberFormat: *const SharedNumberFormat,
    pub fPluralRules: *const SharedPluralRules,
    pub fStyle: UDateRelativeDateTimeFormatterStyle,
    pub fContext: UDisplayContext,
    pub fOptBreakIterator: *const SharedBreakIterator,
    pub fLocale: Locale,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelativeDateTimeFormatter_vtable {
    pub destroy: unsafe extern "C" fn(*mut RelativeDateTimeFormatter),
    pub delete: unsafe extern "C" fn(*mut RelativeDateTimeFormatter),
    pub getDynamicClassID: unsafe extern "C" fn(*const RelativeDateTimeFormatter) -> *mut rt::c_void,
}
