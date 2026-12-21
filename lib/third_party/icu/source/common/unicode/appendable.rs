// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//   Copyright (C) 2011-2012, International Business Machines
//   Corporation and others.  All Rights Reserved.
// ******************************************************************************
//   file name:  appendable.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 2010dec07
//   created by: Markus W. Scherer
//
// From third_party/icu/source/common/unicode/appendable.h

use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Base class for objects to which Unicode characters and strings can be appended.
/// Combines elements of Java Appendable and ICU4C ByteSink.
///
/// This class can be used in APIs where it does not matter whether the actual destination is
/// a UnicodeString, a char16_t[] array, a UnicodeSet, or any other object
/// that receives and processes characters and/or strings.
///
/// Implementation classes must implement at least appendCodeUnit(char16_t).
/// The base class provides default implementations for the other methods.
///
/// The methods do not take UErrorCode parameters.
/// If an error occurs (e.g., out-of-memory),
/// in addition to returning false from failing operations,
/// the implementation must prevent unexpected behavior (e.g., crashes)
/// from further calls and should make the error condition available separately
/// (e.g., store a UErrorCode, make/keep a UnicodeString bogus).
/// @stable ICU 4.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Appendable {
    pub base: UObject,
}

rt::derives!(Appendable, base: UObject);
