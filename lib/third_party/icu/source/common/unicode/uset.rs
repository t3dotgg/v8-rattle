// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//
//   Copyright (C) 2002-2014, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// ******************************************************************************
//   file name:  uset.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 2002mar07
//   created by: Markus W. Scherer
//
//   C version of UnicodeSet.
//
// From third_party/icu/source/common/unicode/uset.h

// *
// Bitmask values to be passed to uset_openPatternOptions() or
// uset_applyPattern() taking an option parameter.
//
// Use at most one of USET_CASE_INSENSITIVE, USET_ADD_CASE_MAPPINGS, USET_SIMPLE_CASE_INSENSITIVE.
// These case options are mutually exclusive.
//
// Undefined options bits are ignored, and reserved for future use.
//
// @stable ICU 2.4
pub type Enum = u32;
pub const USET_IGNORE_SPACE: Enum = 1;
pub const USET_CASE_INSENSITIVE: Enum = 2;
pub const USET_ADD_CASE_MAPPINGS: Enum = 4;
pub const USET_SIMPLE_CASE_INSENSITIVE: Enum = 6;
