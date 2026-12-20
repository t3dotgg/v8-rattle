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
use crate::opaque::{DateTimeMatcher, DistanceInfo, FormatParser, Hashtable, PatternMap};

// *
// This class provides flexible generation of date format patterns, like "yy-MM-dd".
// The user can build up the generator by adding successive patterns. Once that
// is done, a query can be made using a "skeleton", which is a pattern which just
// includes the desired fields and lengths. The generator will return the "best fit"
// pattern corresponding to that skeleton.
// <p>The main method people will use is getBestPattern(String skeleton),
// since normally this class is pre-built with data from a particular locale.
// However, generators can be built directly from other data as well.
// <p><i>Issue: may be useful to also have a function that returns the list of
// fields in a pattern, in order, since we have that internally.
// That would be useful for getting the UI order of field elements.</i>
// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimePatternGenerator {
    pub base: UObject,
    pub pLocale: Locale,
    pub fp: *mut FormatParser,
    pub dtMatcher: *mut DateTimeMatcher,
    pub distanceInfo: *mut DistanceInfo,
    pub patternMap: *mut PatternMap,
    pub appendItemFormats: [UnicodeString; 16],
    pub fieldDisplayNames: [[UnicodeString; 3]; 16],
    pub dateTimeFormat: [UnicodeString; 4],
    pub decimal: UnicodeString,
    pub skipMatcher: *mut DateTimeMatcher,
    pub fAvailableFormatKeyHash: *mut Hashtable,
    pub emptyString: UnicodeString,
    pub fDefaultHourFormatChar: u16,
    pub fAllowedHourFormats: [i32; 7],
    // Internal error code used for recording/reporting errors that occur during methods that do not
    // have a UErrorCode parameter. For example: the Copy Constructor, or the ::clone() method.
    // When this is set to an error the object is in an invalid state.
    pub internalErrorCode: UErrorCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimePatternGenerator_vtable {
    pub destroy: unsafe extern "C" fn(*mut DateTimePatternGenerator),
    pub delete: unsafe extern "C" fn(*mut DateTimePatternGenerator),
    pub getDynamicClassID: unsafe extern "C" fn(*const DateTimePatternGenerator) -> *mut rt::c_void,
}
