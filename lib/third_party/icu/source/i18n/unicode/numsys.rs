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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberingSystem {
    pub base: UObject,
    pub desc: UnicodeString,
    pub radix: i32,
    pub algorithmic: i8,
    pub name: [i8; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberingSystem_vtable {
    pub destroy: unsafe extern "C" fn(*mut NumberingSystem),
    pub delete: unsafe extern "C" fn(*mut NumberingSystem),
    pub getDynamicClassID: unsafe extern "C" fn(*const NumberingSystem) -> *mut rt::c_void,
    pub getDescription: unsafe extern "C" fn(*mut UnicodeString, *const NumberingSystem),
}
