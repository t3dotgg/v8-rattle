// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
//
//   Copyright (C) 2002-2012, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// *****************************************************************************
//   file name:  uobject.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 2002jun26
//   created by: Markus W. Scherer
//
// From third_party/icu/source/common/unicode/uobject.h

#[cfg(feature = "v8")]
use crate::imports::u_object_vtable;
use rt::{Place as _, Ptr, Text as _};

/// UMemory is the common ICU base class.
/// All other ICU C++ classes are derived from UMemory (starting with ICU 2.4).
///
/// This is primarily to make it possible and simple to override the
/// C++ memory management by adding new/delete operators to this base class.
///
/// To override ALL ICU memory management, including that from plain C code,
/// replace the allocation functions declared in cmemory.h
///
/// UMemory does not contain any virtual functions.
/// Common "boilerplate" functions are defined in UObject.
///
/// @stable ICU 2.4
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UMemory {
    pub _empty: u8,
}

/// UObject is the common ICU "boilerplate" class.
/// UObject inherits UMemory (starting with ICU 2.4),
/// and all other public ICU C++ classes
/// are derived from UObject (starting with ICU 2.2).
///
/// UObject contains common virtual functions, in particular a virtual destructor.
///
/// The clone() function is not available in UObject because it is not
/// implemented by all ICU classes.
/// Many ICU services provide a clone() function for their class trees,
/// defined on the service's C++ base class
/// (which itself is a subclass of UObject).
///
/// @stable ICU 2.2
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UObject {
    pub vptr: Ptr<rt::Table>,
}

impl UObject {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: u_object_vtable.p().cast::<usize>().add(2).cast() } }
}
