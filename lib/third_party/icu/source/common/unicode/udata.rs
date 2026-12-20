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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UDataInfo {
    // * sizeof(UDataInfo)
    // @stable ICU 2.0
    pub size: u16,
    // * unused, set to 0
    // @stable ICU 2.0
    pub reservedWord: u16,
    // platform data properties
    // * 0 for little-endian machine, 1 for big-endian
    // @stable ICU 2.0
    pub isBigEndian: u8,
    // * see U_CHARSET_FAMILY values in utypes.h
    // @stable ICU 2.0
    pub charsetFamily: u8,
    // * sizeof(UChar), one of { 1, 2, 4 }
    // @stable ICU 2.0
    pub sizeofUChar: u8,
    // * unused, set to 0
    // @stable ICU 2.0
    pub reservedByte: u8,
    // * data format identifier
    // @stable ICU 2.0
    pub dataFormat: [u8; 4],
    // * versions: [0] major [1] minor [2] milli [3] micro
    // @stable ICU 2.0
    pub formatVersion: [u8; 4],
    // * versions: [0] major [1] minor [2] milli [3] micro
    // @stable ICU 2.0
    pub dataVersion: [u8; 4],
}

pub type UDataFileAccess = u32;
pub const UDATA_FILES_FIRST: UDataFileAccess = 0;
pub const UDATA_DEFAULT_ACCESS: UDataFileAccess = UDATA_FILES_FIRST;
pub const UDATA_ONLY_PACKAGES: UDataFileAccess = 1;
pub const UDATA_PACKAGES_FIRST: UDataFileAccess = 2;
pub const UDATA_NO_FILES: UDataFileAccess = 3;
pub const UDATA_FILE_ACCESS_COUNT: UDataFileAccess = 4;
