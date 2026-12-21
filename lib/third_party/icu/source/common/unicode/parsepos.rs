// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// Copyright (C) 1997-2005, International Business Machines Corporation and others. All Rights Reserved.
// ******************************************************************************
//
// File PARSEPOS.H
//
// Modification History:
//
//   Date        Name        Description
//   07/09/97    helena      Converted from java.
//   07/17/98    stephen     Added errorIndex support.
//   05/11/99    stephen     Cleaned up.
// ******************************************************************************
//
// From third_party/icu/source/common/unicode/parsepos.h

use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// \file
// \brief C++ API: Canonical Iterator
// /
// *
// <code>ParsePosition</code> is a simple class used by <code>Format</code>
// and its subclasses to keep track of the current position during parsing.
// The <code>parseObject</code> method in the various <code>Format</code>
// classes requires a <code>ParsePosition</code> object as an argument.
//
// <p>
// By design, as you parse through a string with different formats,
// you can use the same <code>ParsePosition</code>, since the index parameter
// records the current position.
//
// The ParsePosition class is not suitable for subclassing.
//
// @version     1.3 10/30/97
// @author      Mark Davis, Helena Shih
// @see         java.text.Format

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsePosition {
    pub base: UObject,
    /// Input: the place you start parsing.
    /// <br>Output: position where the parse stopped.
    /// This is designed to be used serially,
    /// with each call setting index up for the next one.
    pub index: i32,
    /// The index at which a parse error occurred.
    pub error_index: i32,
}

rt::derives!(ParsePosition, base: UObject);
