// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
//   Copyright (c) 2002-2005, International Business Machines Corporation
//   and others.  All Rights Reserved.
// *********************************************************************
//   Date        Name        Description
//   01/14/2002  aliu        Creation.
// *********************************************************************
//
// From third_party/icu/source/common/unicode/unifunct.h

use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// <code>UnicodeFunctor</code> is an abstract base class for objects
/// that perform match and/or replace operations on Unicode strings.
/// @author Alan Liu
/// @stable ICU 2.4
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeFunctor {
    pub base: UObject,
}

rt::derives!(UnicodeFunctor, base: UObject);
