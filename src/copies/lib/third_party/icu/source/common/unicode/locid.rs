// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
//
//   Copyright (C) 1996-2015, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// *****************************************************************************
//
// File locid.h
//
// Created by: Helena Shih
//
// Modification History:
//
//   Date        Name        Description
//   02/11/97    aliu        Changed gLocPath to fgLocPath and added methods to
//                           get and set it.
//   04/02/97    aliu        Made operator!= inline; fixed return value of getName().
//   04/15/97    aliu        Cleanup for AIX/Win32.
//   04/24/97    aliu        Numerous changes per code review.
//   08/18/98    stephen     Added tokenizeString(),changed getDisplayName()
//   09/08/98    stephen     Moved definition of kEmptyString for Mac Port
//   11/09/99    weiv        Added const char * getName() const;
//   04/12/00    srl         removing unicodestring api's and cached hash code
//   08/10/01    grhoten     Change the static Locales to accessor functions
// *****************************************************************************
//
// From third_party/icu/source/common/unicode/locid.h

use crate::imports::{getUnicodeKeywordValue, toLanguageTag};
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::common::unicode::bytestream::StringByteSink_string;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE};

impl Locale {
    /// *
    /// Returns a well-formed language tag for this Locale.
    /// <p>
    /// <b>Note</b>: Any locale fields which do not satisfy the BCP47 syntax
    /// requirement will be silently omitted from the result.
    ///
    /// @param status  error information if creating the language tag failed.
    /// @return        the BCP47 language tag for this Locale.
    /// @stable ICU 63
    #[inline]
    pub unsafe fn toLanguageTag_string(ret: *mut basic_string<i8>, this: *const Self, status: *mut UErrorCode) {
        if U_FAILURE(*status) != 0 {
            <basic_string<i8>>::ctor(ret);
            return;
        }
        <basic_string<i8>>::ctor(ret);
        let _result = rt::guard(ret);
        let mut sink = StringByteSink_string::new(ret);
        let _sink = rt::guard(&raw mut sink);
        toLanguageTag(this, &raw mut sink.base, status);
        core::mem::forget(_result);
    }

    /// *
    /// Gets the Unicode value for a Unicode keyword.
    ///
    /// This uses Unicode key-value pairs, like "co-phonebk".
    ///
    /// ICU4C doesn't do automatic conversion between legacy and Unicode
    /// keywords and values in getters and setters (as opposed to ICU4J).
    ///
    /// @param keywordName  name of the keyword for which we want the value.
    /// @param status       error information if getting the value failed.
    /// @return             the keyword value.
    /// @stable ICU 63
    #[inline]
    pub unsafe fn getUnicodeKeywordValue_string(
        ret: *mut basic_string<i8>,
        this: *const Self,
        keywordName: StringPiece,
        status: *mut UErrorCode,
    ) {
        if U_FAILURE(*status) != 0 {
            <basic_string<i8>>::ctor(ret);
            return;
        }
        <basic_string<i8>>::ctor(ret);
        let _result = rt::guard(ret);
        let mut sink = StringByteSink_string::new(ret);
        let _sink = rt::guard(&raw mut sink);
        getUnicodeKeywordValue(this, keywordName, &raw mut sink.base, status);
        core::mem::forget(_result);
    }
}
