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

use crate::imports::dispose_30;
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
use rt::{Place as _, Ptr, Text as _};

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
    pub f_data: Ptr<FormattedRelativeDateTimeData>,
    pub f_error_code: UErrorCode,
}

rt::derives!(FormattedRelativeDateTime, base: FormattedValue);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedRelativeDateTimeVtable {
    pub destroy: unsafe extern "C" fn(*mut FormattedRelativeDateTime),
    pub delete: unsafe extern "C" fn(*mut FormattedRelativeDateTime),
    pub to_string: unsafe extern "C" fn(*mut UnicodeString, *const FormattedRelativeDateTime, *mut UErrorCode),
    pub to_temp_string: unsafe extern "C" fn(*mut UnicodeString, *const FormattedRelativeDateTime, *mut UErrorCode),
    pub append_to:
        unsafe extern "C" fn(*const FormattedRelativeDateTime, *mut Appendable, *mut UErrorCode) -> *mut Appendable,
    pub next_position:
        unsafe extern "C" fn(*const FormattedRelativeDateTime, *mut ConstrainedFieldPosition, *mut UErrorCode) -> i8,
}

impl rt::Destroy for FormattedRelativeDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormattedRelativeDateTime) { dispose_30(this) }
}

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
    pub f_cache: Ptr<RelativeDateTimeCacheData>,
    pub f_number_format: Ptr<SharedNumberFormat>,
    pub f_plural_rules: Ptr<SharedPluralRules>,
    pub f_style: UDateRelativeDateTimeFormatterStyle,
    pub f_context: UDisplayContext,
    pub f_opt_break_iterator: Ptr<SharedBreakIterator>,
    pub f_locale: Locale,
}

rt::derives!(RelativeDateTimeFormatter, base: UObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelativeDateTimeFormatterVtable {
    pub destroy: unsafe extern "C" fn(*mut RelativeDateTimeFormatter),
    pub delete: unsafe extern "C" fn(*mut RelativeDateTimeFormatter),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const RelativeDateTimeFormatter) -> *mut rt::c_void,
}
