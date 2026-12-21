// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
// Copyright (C) 1999-2010, International Business Machines Corporation and others.
// All Rights Reserved.
// *********************************************************************
//   Date        Name        Description
//   11/17/99    aliu        Creation.
// *********************************************************************
//
// From third_party/icu/source/common/unicode/unifilt.h

use crate::lib::third_party::icu::source::common::unicode::unifunct::UnicodeFunctor;
use crate::lib::third_party::icu::source::common::unicode::unimatch::UnicodeMatcher;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// U_ETHER is used to represent character values for positions outside
// a range.  For example, transliterator uses this to represent
// characters outside the range contextStart..contextLimit-1.  This
// allows explicit matching by rules and UnicodeSets of text outside a
// defined range.
// @stable ICU 3.0

///
/// <code>UnicodeFilter</code> defines a protocol for selecting a
/// subset of the full range (U+0000 to U+10FFFF) of Unicode characters.
/// Currently, filters are used in conjunction with classes like
/// {@link Transliterator} to only process selected characters through a
/// transformation.
///
/// <p>Note: UnicodeFilter currently stubs out two pure virtual methods
/// of its base class, UnicodeMatcher.  These methods are toPattern()
/// and matchesIndexValue().  This is done so that filter classes that
/// are not actually used as matchers -- specifically, those in the
/// UnicodeFilterLogic component, and those in tests -- can continue to
/// work without defining these methods.  As long as a filter is not
/// used in an RBT during real transliteration, these methods will not
/// be called.  However, this breaks the UnicodeMatcher base class
/// protocol, and it is not a correct solution.
///
/// <p>In the future we may revisit the UnicodeMatcher / UnicodeFilter
/// hierarchy and either redesign it, or simply remove the stubs in
/// UnicodeFilter and force subclasses to implement the full
/// UnicodeMatcher protocol.
///
/// @see UnicodeFilterLogic
/// @stable ICU 2.0
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeFilter {
    pub base_unicode_functor: UnicodeFunctor,
    pub base_unicode_matcher: UnicodeMatcher,
}

rt::derives!(UnicodeFilter, base_unicode_functor: UnicodeFunctor);
