// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 2007-2016, International Business Machines Corporation and
// others. All Rights Reserved.
// ******************************************************************************
//
// File DTPTNGEN.H
//
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/dtptngen.h

use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::udatpg::{UDATPG_FIELD_COUNT, UDATPG_NARROW};
use crate::opaque::{DateTimeMatcher, DistanceInfo, FormatParser, Hashtable, PatternMap};
use rt::{Place as _, Ptr, Text as _};

/// This class provides flexible generation of date format patterns, like "yy-MM-dd".
/// The user can build up the generator by adding successive patterns. Once that
/// is done, a query can be made using a "skeleton", which is a pattern which just
/// includes the desired fields and lengths. The generator will return the "best fit"
/// pattern corresponding to that skeleton.
/// <p>The main method people will use is getBestPattern(String skeleton),
/// since normally this class is pre-built with data from a particular locale.
/// However, generators can be built directly from other data as well.
/// <p><i>Issue: may be useful to also have a function that returns the list of
/// fields in a pattern, in order, since we have that internally.
/// That would be useful for getting the UI order of field elements.</i>
/// @stable ICU 3.8
/// end class DateTimePatternGenerator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimePatternGenerator {
    pub base: UObject,
    /// pattern locale
    pub p_locale: Locale,
    pub fp: Ptr<FormatParser>,
    pub dt_matcher: Ptr<DateTimeMatcher>,
    pub distance_info: Ptr<DistanceInfo>,
    pub pattern_map: Ptr<PatternMap>,
    pub append_item_formats: [UnicodeString; UDATPG_FIELD_COUNT as usize],
    pub field_display_names:
        [[UnicodeString; DateTimePatternGenerator::UDATPG_WIDTH_COUNT as usize]; UDATPG_FIELD_COUNT as usize],
    pub date_time_format: [UnicodeString; 4],
    pub decimal: UnicodeString,
    pub skip_matcher: Ptr<DateTimeMatcher>,
    pub f_available_format_key_hash: Ptr<Hashtable>,
    pub empty_string: UnicodeString,
    pub f_default_hour_format_char: u16,
    /// Actually an array of AllowedHourFormat enum type, ending with UNKNOWN.
    pub f_allowed_hour_formats: [i32; 7],
    /// Internal error code used for recording/reporting errors that occur during methods that do not
    /// have a UErrorCode parameter. For example: the Copy Constructor, or the ::clone() method.
    /// When this is set to an error the object is in an invalid state.
    pub internal_error_code: UErrorCode,
}

rt::derives!(DateTimePatternGenerator, base: UObject);

impl DateTimePatternGenerator {
    pub const UDATPG_WIDTH_COUNT: i32 = UDATPG_NARROW as i32 + 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimePatternGeneratorVtable {
    pub destroy: unsafe extern "C" fn(*mut DateTimePatternGenerator),
    pub delete: unsafe extern "C" fn(*mut DateTimePatternGenerator),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const DateTimePatternGenerator) -> *mut rt::c_void,
}
