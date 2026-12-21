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

use crate::lib::third_party::icu::source::common::ucmndata::{CommonDataFuncs, DataHeader};
use rt::{Place as _, Ptr, Text as _};

// ----------------------------------------------------------------------------------
//
// UDataMemory     A class-like struct that serves as a handle to a piece of memory
//                 that contains some ICU data (resource, converters, whatever.)
//
//                 When an application opens ICU data (with udata_open, for example,
//                 a UDataMemory * is returned.
//
// ----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UDataMemory {
    /// Function Pointers for accessing TOC
    pub v_funcs: Ptr<CommonDataFuncs>,
    /// Header of the memory being described by this    */
    ///  UDataMemory object.
    pub p_header: Ptr<DataHeader>,
    /// For common memory, table of contents for        */
    ///  the pieces within.
    pub toc: Ptr<rt::c_void>,
    /// True if this UDataMemory Object is on the
    pub heap_allocated: i8,
    // heap and thus needs to be deleted when closed.
    /// For mapped or allocated memory, the start addr. */
    /// Only non-null if a close operation should unmap */
    /// the associated data.
    pub map_addr: Ptr<rt::c_void>,
    /// Handle, or other data, OS dependent.            */
    /// Only non-null if a close operation should unmap */
    /// the associated data, and additional info       */
    ///  beyond the mapAddr is needed to do that.
    pub map: Ptr<rt::c_void>,
    /// Length of the data in bytes; -1 if unknown.
    pub length: i32,
}
