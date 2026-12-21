// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
//
//   Copyright (C) 1999-2014, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// *****************************************************************************
//   file name:  udata.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 1999oct25
//   created by: Markus W. Scherer
//
// From third_party/icu/source/common/unicode/udata.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UDataInfo {
    /// sizeof(UDataInfo)
    /// @stable ICU 2.0
    pub size: u16,
    /// unused, set to 0
    /// @stable ICU 2.0
    pub reserved_word: u16,
    /// platform data properties */
    /// * 0 for little-endian machine, 1 for big-endian
    /// @stable ICU 2.0
    pub is_big_endian: u8,
    /// see U_CHARSET_FAMILY values in utypes.h
    /// @stable ICU 2.0
    pub charset_family: u8,
    /// sizeof(UChar), one of { 1, 2, 4 }
    /// @stable ICU 2.0
    pub sizeof_u_char: u8,
    /// unused, set to 0
    /// @stable ICU 2.0
    pub reserved_byte: u8,
    /// data format identifier
    /// @stable ICU 2.0
    pub data_format: [u8; 4],
    /// versions: [0] major [1] minor [2] milli [3] micro
    /// @stable ICU 2.0
    pub format_version: [u8; 4],
    /// versions: [0] major [1] minor [2] milli [3] micro
    /// @stable ICU 2.0
    pub data_version: [u8; 4],
}

pub type UDataFileAccess = u32;
/// ICU looks for data in single files first, then in packages. (default) @stable ICU 3.4
pub const UDATA_FILES_FIRST: UDataFileAccess = 0;
/// An alias for the default access mode. @stable ICU 3.4
pub const UDATA_DEFAULT_ACCESS: UDataFileAccess = UDATA_FILES_FIRST;
/// ICU only loads data from packages, not from single files. @stable ICU 3.4
pub const UDATA_ONLY_PACKAGES: UDataFileAccess = UDATA_DEFAULT_ACCESS + 1;
/// ICU loads data from packages first, and only from single files
/// if the data cannot be found in a package. @stable ICU 3.4
pub const UDATA_PACKAGES_FIRST: UDataFileAccess = UDATA_ONLY_PACKAGES + 1;
/// ICU does not access the file system for data loading. @stable ICU 3.4
pub const UDATA_NO_FILES: UDataFileAccess = UDATA_PACKAGES_FIRST + 1;
/// Number of real UDataFileAccess values.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UDATA_FILE_ACCESS_COUNT: UDataFileAccess = UDATA_NO_FILES + 1;
