// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
//
//   Copyright (C) 1999-2011, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// From third_party/icu/source/common/ucmndata.h

use crate::lib::third_party::icu::source::common::udatamem::UDataMemory;
use crate::lib::third_party::icu::source::common::unicode::udata::UDataInfo;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedData {
    pub header_size: u16,
    pub magic1: u8,
    pub magic2: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHeader {
    pub data_header: MappedData,
    pub info: UDataInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonDataFuncs {
    pub lookup:
        Option<unsafe extern "C" fn(*const UDataMemory, *const i8, *mut i32, *mut UErrorCode) -> *const DataHeader>,
    pub num_entries: Option<unsafe extern "C" fn(*const UDataMemory) -> u32>,
}
