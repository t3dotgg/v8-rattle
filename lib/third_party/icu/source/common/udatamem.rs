// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
//
//   Copyright (C) 1999-2010, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// From third_party/icu/source/common/udatamem.h

use crate::lib::third_party::icu::source::common::ucmndata::{DataHeader, commonDataFuncs};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UDataMemory {
    pub vFuncs: *const commonDataFuncs,
    pub pHeader: *const DataHeader,
    // UDataMemory object.
    pub toc: *const rt::c_void,
    // the pieces within.
    pub heapAllocated: i8,
    pub mapAddr: *mut rt::c_void,
    // Only non-null if a close operation should unmap
    // the associated data.
    pub map: *mut rt::c_void,
    // Only non-null if a close operation should unmap
    // the associated data, and additional info
    // beyond the mapAddr is needed to do that.
    pub length: i32,
}
