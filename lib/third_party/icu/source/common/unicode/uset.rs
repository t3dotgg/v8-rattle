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

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Bitmask values to be passed to uset_openPatternOptions() or
/// uset_applyPattern() taking an option parameter.
///
/// Use at most one of USET_CASE_INSENSITIVE, USET_ADD_CASE_MAPPINGS, USET_SIMPLE_CASE_INSENSITIVE.
/// These case options are mutually exclusive.
///
/// Undefined options bits are ignored, and reserved for future use.
///
/// @stable ICU 2.4
pub type Enum = u32;
/// Ignore white space within patterns unless quoted or escaped.
/// @stable ICU 2.4
pub const USET_IGNORE_SPACE: Enum = 1;
/// Enable case insensitive matching.  E.g., "[ab]" with this flag
/// will match 'a', 'A', 'b', and 'B'.  "[^ab]" with this flag will
/// match all except 'a', 'A', 'b', and 'B'. This performs a full
/// closure over case mappings, e.g. 'ſ' (U+017F long s) for 's'.
///
/// The resulting set is a superset of the input for the code points but
/// not for the strings.
/// It performs a case mapping closure of the code points and adds
/// full case folding strings for the code points, and reduces strings of
/// the original set to their full case folding equivalents.
///
/// This is designed for case-insensitive matches, for example
/// in regular expressions. The full code point case closure allows checking of
/// an input character directly against the closure set.
/// Strings are matched by comparing the case-folded form from the closure
/// set with an incremental case folding of the string in question.
///
/// The closure set will also contain single code points if the original
/// set contained case-equivalent strings (like U+00DF for "ss" or "Ss" etc.).
/// This is not necessary (that is, redundant) for the above matching method
/// but results in the same closure sets regardless of whether the original
/// set contained the code point or a string.
///
/// @stable ICU 2.4
pub const USET_CASE_INSENSITIVE: Enum = 2;
/// Adds all case mappings for each element in the set.
/// This adds the full lower-, title-, and uppercase mappings as well as the full case folding
/// of each existing element in the set.
///
/// Unlike the “case insensitive” options, this does not perform a closure.
/// For example, it does not add 'ſ' (U+017F long s) for 's',
/// 'K' (U+212A Kelvin sign) for 'k', or replace set strings by their case-folded versions.
///
/// @stable ICU 3.2
pub const USET_ADD_CASE_MAPPINGS: Enum = 4;
/// Enable case insensitive matching.
/// Same as USET_CASE_INSENSITIVE but using only Simple_Case_Folding (scf) mappings,
/// which map each code point to one code point,
/// not full Case_Folding (cf) mappings, which map some code points to multiple code points.
///
/// This is designed for case-insensitive matches, for example in certain
/// regular expression implementations where only Simple_Case_Folding mappings are used,
/// such as in ECMAScript (JavaScript) regular expressions.
///
/// @stable ICU 73
pub const USET_SIMPLE_CASE_INSENSITIVE: Enum = 6;
