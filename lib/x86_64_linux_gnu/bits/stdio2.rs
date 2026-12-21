// Checking macros for stdio functions.
// Copyright (C) 2004-2020 Free Software Foundation, Inc.
// This file is part of the GNU C Library.
//
// The GNU C Library is free software; you can redistribute it and/or
// modify it under the terms of the GNU Lesser General Public
// License as published by the Free Software Foundation; either
// version 2.1 of the License, or (at your option) any later version.
//
// The GNU C Library is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
// Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with the GNU C Library; if not, see
// <https://www.gnu.org/licenses/>.
//
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/stdio2.h

use crate::builtin::__va_list_tag;
use crate::imports::{__fread_alias, __vsnprintf_chk};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
#[cfg(feature = "v8")]
use crate::imports::__fgets_alias;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn vsnprintf(__s: *mut i8, __n: usize, __fmt: *const i8, __ap: *mut __va_list_tag) -> i32 {
    let __s = Ptr::new(__s);
    let __fmt = Ptr::new(__fmt);
    let __ap = Ptr::new(__ap);
    __vsnprintf_chk(__s.raw(), __n, 0 - 1, usize::MAX, __fmt.raw(), __ap.raw())
}

/// Get a newline-terminated string of finite length from STREAM.
///
/// This function is a possible cancellation point and therefore not
/// marked with __THROW.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fgets(__s: *mut i8, __n: i32, __stream: *mut IOFILE) -> *mut i8 {
    let __s = Ptr::new(__s);
    let __stream = Ptr::new(__stream);
    __fgets_alias(__s.raw(), __n, __stream.raw())
}

/// Read chunks of generic data from STREAM.
///
/// This function is a possible cancellation point and therefore not
/// marked with __THROW.
#[inline(always)]
pub unsafe fn fread(__ptr: *mut rt::c_void, __size: usize, __n: usize, __stream: *mut IOFILE) -> usize {
    let __ptr = Ptr::new(__ptr);
    let __stream = Ptr::new(__stream);
    __fread_alias(__ptr.raw(), __size, __n, __stream.raw())
}
