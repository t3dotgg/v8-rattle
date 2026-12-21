// Checking macros for unistd functions.
// Copyright (C) 2005-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/unistd.h

use crate::imports::__read_alias;
#[cfg(feature = "redline")]
use crate::imports::__readlink_alias;
use rt::{Place as _, Ptr, Text as _};

/// Read NBYTES into BUF from FD.  Return the
/// number read, -1 for errors or 0 for EOF.
///
/// This function is a cancellation point and therefore not marked with
/// __THROW.
#[inline(always)]
pub unsafe fn read(__fd: i32, __buf: *mut rt::c_void, __nbytes: usize) -> isize {
    let __buf = Ptr::new(__buf);
    __read_alias(__fd, __buf.raw(), __nbytes)
}

/// Read the contents of the symbolic link PATH into no more than
/// LEN bytes of BUF.  The contents are not null-terminated.
/// Returns the number of characters read, or -1 for errors.
#[cfg(feature = "redline")]
#[inline(always)]
pub unsafe fn readlink(__path: *const i8, __buf: *mut i8, __len: usize) -> isize {
    let __path = Ptr::new(__path);
    let __buf = Ptr::new(__buf);
    __readlink_alias(__path.raw(), __buf.raw(), __len)
}
