// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
// Copyright (c) 2002-2014, International Business Machines
// Corporation and others.  All Rights Reserved.
// *********************************************************************
//
// From third_party/icu/source/common/unicode/usetiter.h

use crate::imports::dispose_13;
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use rt::{Place as _, Ptr, Text as _};

///
/// UnicodeSetIterator iterates over the contents of a UnicodeSet.  It
/// iterates over either code points or code point ranges.  After all
/// code points or ranges have been returned, it returns the
/// multicharacter strings of the UnicodeSet, if any.
///
/// This class is not intended for public subclassing.
///
/// <p>To iterate over code points and strings, use a loop like this:
/// <pre>
/// UnicodeSetIterator it(set);
/// while (it.next()) {
///    processItem(it.getString());
/// }
/// </pre>
/// <p>Each item in the set is accessed as a string.  Set elements
///   consisting of single code points are returned as strings containing
///   just the one code point.
///
/// <p>To iterate over code point ranges, instead of individual code points,
///   use a loop like this:
/// <pre>
/// UnicodeSetIterator it(set);
/// while (it.nextRange()) {
///  if (it.isString()) {
///    processString(it.getString());
///  } else {
///    processCodepointRange(it.getCodepoint(), it.getCodepointEnd());
///  }
/// }
/// </pre>
///
/// To iterate over only the strings, start with <code>skipToStrings()</code>.
///
/// @author M. Davis
/// @stable ICU 2.4
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeSetIterator {
    pub base: UObject,
    /// Current code point, or the special value <tt>IS_STRING</tt>, if
    /// the iterator points to a string.
    pub codepoint: i32,
    /// When iterating over ranges using <tt>nextRange()</tt>,
    /// <tt>codepointEnd</tt> contains the inclusive end of the
    /// iteration range, if <tt>codepoint != IS_STRING</tt>.  If
    /// iterating over code points using <tt>next()</tt>, or if
    /// <tt>codepoint == IS_STRING</tt>, then the value of
    /// <tt>codepointEnd</tt> is undefined.
    pub codepoint_end: i32,
    /// If <tt>codepoint == IS_STRING</tt>, then <tt>string</tt> points
    /// to the current string.  If <tt>codepoint != IS_STRING</tt>, the
    /// value of <tt>string</tt> is undefined.
    pub string: Ptr<UnicodeString>,
    // ======================= PRIVATES ===========================
    /// endElement and nextElements are really UChar32's, but we keep
    /// them as signed int32_t's so we can do comparisons with
    /// endElement set to -1.  Leave them as int32_t's.
    /// The set
    pub set: Ptr<UnicodeSet>,
    /// End range
    pub end_range: i32,
    /// Range
    pub range: i32,
    /// End element
    pub end_element: i32,
    /// Next element
    pub next_element: i32,
    /// Next string
    pub next_string: i32,
    /// String count
    pub string_count: i32,
    /// Points to the string to use when the caller asks for a
    /// string and the current iteration item is a code point, not a string.
    pub cp_string: Ptr<UnicodeString>,
}

rt::derives!(UnicodeSetIterator, base: UObject);

impl UnicodeSetIterator {
    /// Skips over the remaining code points/ranges, if any.
    /// A following call to next() or nextRange() will yield a string, if there is one.
    /// No-op if next() would return false, or if it would yield a string anyway.
    ///
    /// @return *this
    /// @stable ICU 70
    /// @see UnicodeSet#strings()
    #[inline]
    pub unsafe fn skip_to_strings(&self) -> Ptr<Self> {
        // Finish code point/range iteration.
        self.m().range = self.end_range;
        self.m().end_element = -1;
        self.m().next_element = 0;
        self.p()
    }
}

impl rt::Destroy for UnicodeSetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnicodeSetIterator) { dispose_13(this) }
}
