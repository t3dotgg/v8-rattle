// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//
//   Copyright (C) 2002-2012, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// ******************************************************************************
//
// From third_party/icu/source/common/unicode/strenum.h

use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use rt::{Place as _, Ptr, Text as _};

/// Base class for 'pure' C++ implementations of uenum api.  Adds a
/// method that returns the next UnicodeString since in C++ this can
/// be a common storage format for strings.
///
/// <p>The model is that the enumeration is over strings maintained by
/// a 'service.'  At any point, the service might change, invalidating
/// the enumerator (though this is expected to be rare).  The iterator
/// returns an error if this has occurred.  Lack of the error is no
/// guarantee that the service didn't change immediately after the
/// call, so the returned string still might not be 'valid' on
/// subsequent use.</p>
///
/// <p>Strings may take the form of const char*, const char16_t*, or const
/// UnicodeString*.  The type you get is determine by the variant of
/// 'next' that you call.  In general the StringEnumeration is
/// optimized for one of these types, but all StringEnumerations can
/// return all types.  Returned strings are each terminated with a NUL.
/// Depending on the service data, they might also include embedded NUL
/// characters, so API is provided to optionally return the true
/// length, counting the embedded NULs but not counting the terminating
/// NUL.</p>
///
/// <p>The pointers returned by next, unext, and snext become invalid
/// upon any subsequent call to the enumeration's destructor, next,
/// unext, snext, or reset.</p>
///
/// ICU 2.8 adds some default implementations and helper functions
/// for subclasses.
///
/// @stable ICU 2.4
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEnumeration {
    pub base: UObject,
    /// UnicodeString field for use with default implementations and subclasses.
    /// @stable ICU 2.8
    pub unistr: UnicodeString,
    /// char * default buffer for use with default implementations and subclasses.
    /// @stable ICU 2.8
    pub chars_buffer: [i8; 32],
    /// char * buffer for use with default implementations and subclasses.
    /// Allocated in constructor and in ensureCharsCapacity().
    /// @stable ICU 2.8
    pub chars: Ptr<i8>,
    /// Capacity of chars, for use with default implementations and subclasses.
    /// @stable ICU 2.8
    pub chars_capacity: i32,
}

rt::derives!(StringEnumeration, base: UObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEnumerationVtable {
    pub destroy: unsafe extern "C" fn(*mut StringEnumeration),
    pub delete: unsafe extern "C" fn(*mut StringEnumeration),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const StringEnumeration) -> *mut rt::c_void,
    pub clone: unsafe extern "C" fn(*const StringEnumeration) -> *mut StringEnumeration,
    pub count: unsafe extern "C" fn(*const StringEnumeration, *mut UErrorCode) -> i32,
    pub next: unsafe extern "C" fn(*mut StringEnumeration, *mut i32, *mut UErrorCode) -> *const i8,
    pub unext: unsafe extern "C" fn(*mut StringEnumeration, *mut i32, *mut UErrorCode) -> *const u16,
    pub snext: unsafe extern "C" fn(*mut StringEnumeration, *mut UErrorCode) -> *const UnicodeString,
    pub reset: unsafe extern "C" fn(*mut StringEnumeration, *mut UErrorCode),
    pub eq: unsafe extern "C" fn(*const StringEnumeration, *const StringEnumeration) -> bool,
    pub ne: unsafe extern "C" fn(*const StringEnumeration, *const StringEnumeration) -> bool,
}
