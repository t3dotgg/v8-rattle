// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *******************************************************************************
//   Copyright (C) 1997-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *******************************************************************************
//
// File brkiter.h
//
// Modification History:
//
//   Date        Name        Description
//   02/18/97    aliu        Added typedef for TextCount.  Made DONE const.
//   05/07/97    aliu        Fixed DLL declaration.
//   07/09/97    jfitz       Renamed BreakIterator and interface synced with JDK
//   08/11/98    helena      Sync-up JDK1.2.
//   01/13/2000  helena      Added UErrorCode parameter to createXXXInstance methods.
// *******************************************************************************
//
// From third_party/icu/source/common/unicode/brkiter.h

use crate::lib::third_party::icu::source::common::unicode::chariter::CharacterIterator;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utext::UText;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// The BreakIterator class implements methods for finding the location
/// of boundaries in text. BreakIterator is an abstract base class.
/// Instances of BreakIterator maintain a current position and scan over
/// text returning the index of characters where boundaries occur.
/// <p>
/// Line boundary analysis determines where a text string can be broken
/// when line-wrapping. The mechanism correctly handles punctuation and
/// hyphenated words.
/// <p>
/// Sentence boundary analysis allows selection with correct
/// interpretation of periods within numbers and abbreviations, and
/// trailing punctuation marks such as quotation marks and parentheses.
/// <p>
/// Word boundary analysis is used by search and replace functions, as
/// well as within text editing applications that allow the user to
/// select words with a double click. Word selection provides correct
/// interpretation of punctuation marks within and following
/// words. Characters that are not part of a word, such as symbols or
/// punctuation marks, have word-breaks on both sides.
/// <p>
/// Character boundary analysis allows users to interact with
/// characters as they expect to, for example, when moving the cursor
/// through a text string. Character boundary analysis provides correct
/// navigation of through character strings, regardless of how the
/// character is stored.  For example, an accented character might be
/// stored as a base character and a diacritical mark. What users
/// consider to be a character can differ between languages.
/// <p>
/// The text boundary positions are found according to the rules
/// described in Unicode Standard Annex #29, Text Boundaries, and
/// Unicode Standard Annex #14, Line Breaking Properties.  These
/// are available at http://www.unicode.org/reports/tr14/ and
/// http://www.unicode.org/reports/tr29/.
/// <p>
/// In addition to the C++ API defined in this header file, a
/// plain C API with equivalent functionality is defined in the
/// file ubrk.h
/// <p>
/// Code snippets illustrating the use of the Break Iterator APIs
/// are available in the ICU User Guide,
/// https://unicode-org.github.io/icu/userguide/boundaryanalysis/
/// and in the sample program icu/source/samples/break/break.cpp
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakIterator {
    pub base: UObject,
    pub actual_locale: Locale,
    pub valid_locale: Locale,
    pub request_locale: Locale,
}

rt::derives!(BreakIterator, base: UObject);

pub type BreakIteratorEnum = i32;
impl BreakIterator {
    /// DONE is returned by previous() and next() after all valid
    /// boundaries have been returned.
    /// @stable ICU 2.0
    pub const DONE: BreakIteratorEnum = -1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakIteratorVtable {
    pub destroy: unsafe extern "C" fn(*mut BreakIterator),
    pub delete: unsafe extern "C" fn(*mut BreakIterator),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const BreakIterator) -> *mut rt::c_void,
    pub eq: unsafe extern "C" fn(*const BreakIterator, *const BreakIterator) -> bool,
    pub clone: unsafe extern "C" fn(*const BreakIterator) -> *mut BreakIterator,
    pub get_text: unsafe extern "C" fn(*const BreakIterator) -> *mut CharacterIterator,
    pub get_u_text: unsafe extern "C" fn(*const BreakIterator, *mut UText, *mut UErrorCode) -> *mut UText,
    pub set_text: unsafe extern "C" fn(*mut BreakIterator, *const UnicodeString),
    pub set_text_2: unsafe extern "C" fn(*mut BreakIterator, *mut UText, *mut UErrorCode),
    pub adopt_text: unsafe extern "C" fn(*mut BreakIterator, *mut CharacterIterator),
    pub first: unsafe extern "C" fn(*mut BreakIterator) -> i32,
    pub last: unsafe extern "C" fn(*mut BreakIterator) -> i32,
    pub previous: unsafe extern "C" fn(*mut BreakIterator) -> i32,
    pub next: unsafe extern "C" fn(*mut BreakIterator) -> i32,
    pub current: unsafe extern "C" fn(*const BreakIterator) -> i32,
    pub following: unsafe extern "C" fn(*mut BreakIterator, i32) -> i32,
    pub preceding: unsafe extern "C" fn(*mut BreakIterator, i32) -> i32,
    pub is_boundary: unsafe extern "C" fn(*mut BreakIterator, i32) -> i8,
    pub next_2: unsafe extern "C" fn(*mut BreakIterator, i32) -> i32,
    pub get_rule_status: unsafe extern "C" fn(*const BreakIterator) -> i32,
    pub get_rule_status_vec: unsafe extern "C" fn(*mut BreakIterator, *mut i32, i32, *mut UErrorCode) -> i32,
    pub create_buffer_clone:
        unsafe extern "C" fn(*mut BreakIterator, *mut rt::c_void, *mut i32, *mut UErrorCode) -> *mut BreakIterator,
    pub refresh_input_text: unsafe extern "C" fn(*mut BreakIterator, *mut UText, *mut UErrorCode) -> *mut BreakIterator,
}
