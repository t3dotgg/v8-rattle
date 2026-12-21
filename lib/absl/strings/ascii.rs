//
// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: ascii.h
// -----------------------------------------------------------------------------
//
// This package contains functions operating on characters and strings
// restricted to standard ASCII. These include character classification
// functions analogous to those found in the ANSI C Standard Library <ctype.h>
// header file.
//
// C++ implementations provide <ctype.h> functionality based on their
// C environment locale. In general, reliance on such a locale is not ideal, as
// the locale standard is problematic (and may not return invariant information
// for the same character set, for example). These `ascii_*()` functions are
// hard-wired for standard ASCII, much faster, and guaranteed to behave
// consistently.  They will never be overloaded, nor will their function
// signature change.
//
// `ascii_isalnum()`, `ascii_isalpha()`, `ascii_isascii()`, `ascii_isblank()`,
// `ascii_iscntrl()`, `ascii_isdigit()`, `ascii_isgraph()`, `ascii_islower()`,
// `ascii_isprint()`, `ascii_ispunct()`, `ascii_isspace()`, `ascii_isupper()`,
// `ascii_isxdigit()`
//   Analogous to the <ctype.h> functions with similar names, these
//   functions take an unsigned char and return a bool, based on whether the
//   character matches the condition specified.
//
//   If the input character has a numerical value greater than 127, these
//   functions return `false`.
//
// `ascii_tolower()`, `ascii_toupper()`
//   Analogous to the <ctype.h> functions with similar names, these functions
//   take an unsigned char and return a char.
//
//   If the input character is not an ASCII {lower,upper}-case letter (including
//   numerical values greater than 127) then the functions return the same value
//   as the input character.
//
// From third_party/abseil-cpp/absl/strings/ascii.h

use crate::imports::k_property_bits;
use rt::{Place as _, Ptr, Text as _};

/// ascii_isalnum()
///
/// Determines whether the given character is an alphanumeric character.
#[inline]
pub unsafe fn ascii_isalnum(c: u8) -> bool { (*k_property_bits.p().cast::<u8>().offset(c as isize) & 4) != 0 }

/// ascii_isspace()
///
/// Determines whether the given character is a whitespace character (space,
/// tab, vertical tab, formfeed, linefeed, or carriage return).
#[inline]
pub unsafe fn ascii_isspace(c: u8) -> bool { (*k_property_bits.p().cast::<u8>().offset(c as isize) & 8) != 0 }

/// ascii_isdigit()
///
/// Determines whether the given character can be represented as a decimal
/// digit character (i.e. {0-9}).
#[inline]
pub unsafe fn ascii_isdigit(c: u8) -> bool { c >= b'0' && c <= b'9' }
