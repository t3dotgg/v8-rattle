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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsePosition {
    pub base: UObject,
    // *
    // Input: the place you start parsing.
    // <br>Output: position where the parse stopped.
    // This is designed to be used serially,
    // with each call setting index up for the next one.
    pub index: i32,
    // *
    // The index at which a parse error occurred.
    pub errorIndex: i32,
}
