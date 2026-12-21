// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
//   Copyright (C) 1998-2014, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *********************************************************************
//
// File ustring.h
//
// Modification History:
//
//   Date        Name        Description
//   12/07/98    bertrand    Creation.
// *****************************************************************************
//
// From third_party/icu/source/common/unicode/ustring.h

use crate::imports::{u_str_to_lower_78, u_str_to_upper_78};
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub unsafe fn u_str_to_upper_78_plain(
    p0: *mut u16,
    p1: i32,
    p2: *const u16,
    p3: i32,
    p4: *const i8,
    p5: *mut UErrorCode,
) -> i32 {
    u_str_to_upper_78(p0, p1, p2, p3, p4, p5)
}

pub unsafe fn u_str_to_lower_78_plain(
    p0: *mut u16,
    p1: i32,
    p2: *const u16,
    p3: i32,
    p4: *const i8,
    p5: *mut UErrorCode,
) -> i32 {
    u_str_to_lower_78(p0, p1, p2, p3, p4, p5)
}
