// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// Copyright (C) 2001-2005, International Business Machines Corporation and others. All Rights Reserved.
// *********************************************************************
//   Date        Name        Description
//   07/18/01    aliu        Creation.
// *********************************************************************
//
// From third_party/icu/source/common/unicode/unimatch.h

use rt::{Place as _, Ptr, Text as _};

/// <code>UnicodeMatcher</code> defines a protocol for objects that can
/// match a range of characters in a Replaceable string.
/// @stable ICU 2.4
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeMatcher {
    pub vptr: Ptr<rt::Table>,
}
