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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/string_fortified.h

use crate::imports::{__memcpy_chk, __memset_chk};
use rt::{Place as _, Ptr, Text as _};

/// Copy N bytes of SRC to DEST.
#[inline(always)]
pub unsafe fn memcpy(__dest: *mut rt::c_void, __src: *const rt::c_void, __len: usize) -> *mut rt::c_void {
    let __dest = Ptr::new(__dest);
    let __src = Ptr::new(__src);
    __memcpy_chk(__dest.raw(), __src.raw(), __len, usize::MAX)
}

/// Set N bytes of S to C.
/// The first two tests here help to catch a somewhat common problem
/// where the second and third parameter are transposed.  This is
/// especially problematic if the intended fill value is zero.  In this
/// case no work is done at all.  We detect these problems by referring
/// non-existing functions.
#[inline(always)]
pub unsafe fn memset(__dest: *mut rt::c_void, __ch: i32, __len: usize) -> *mut rt::c_void {
    let __dest = Ptr::new(__dest);
    // GCC-5.0 and newer implements these checks in the compiler, so we don't
    // need them here.

    __memset_chk(__dest.raw(), __ch, __len, usize::MAX)
}
