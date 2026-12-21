// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 2010-2014, International Business Machines Corporation and
// others. All Rights Reserved.
// ******************************************************************************
//
//
// File NUMSYS.H
//
// Modification History:*
//   Date        Name        Description
//
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/numsys.h

use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// can't be #ifndef U_HIDE_INTERNAL_API; needed for char[] field size
/// Size of a numbering system name.
/// @internal
pub const INTERNAL_NUM_SYS_NAME_CAPACITY: usize = 8;

// Defines numbering systems. A numbering system describes the scheme by which
// numbers are to be presented to the end user.  In its simplest form, a numbering
// system describes the set of digit characters that are to be used to display
// numbers, such as Western digits, Thai digits, Arabic-Indic digits, etc., in a
// positional numbering system with a specified radix (typically 10).
// More complicated numbering systems are algorithmic in nature, and require use
// of an RBNF formatter ( rule based number formatter ), in order to calculate
// the characters to be displayed for a given number.  Examples of algorithmic
// numbering systems include Roman numerals, Chinese numerals, and Hebrew numerals.
// Formatting rules for many commonly used numbering systems are included in
// the ICU package, based on the numbering system rules defined in CLDR.
// Alternate numbering systems can be specified to a locale by using the
// numbers locale keyword.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberingSystem {
    pub base: UObject,
    pub desc: UnicodeString,
    pub radix: i32,
    pub algorithmic: i8,
    pub name: [i8; INTERNAL_NUM_SYS_NAME_CAPACITY + 1],
}

rt::derives!(NumberingSystem, base: UObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberingSystemVtable {
    pub destroy: unsafe extern "C" fn(*mut NumberingSystem),
    pub delete: unsafe extern "C" fn(*mut NumberingSystem),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const NumberingSystem) -> *mut rt::c_void,
    pub get_description: unsafe extern "C" fn(*mut UnicodeString, *const NumberingSystem),
}
