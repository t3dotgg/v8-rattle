// Copyright (C) 1991-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/sys/stat.h

use crate::imports::{__fxstat, __xstat};
use rt::{Place as _, Ptr, Text as _};

// Inlined versions of the real stat and mknod functions.

#[inline]
pub unsafe fn stat(__path: *const i8, __statbuf: *mut crate::lib::x86_64_linux_gnu::bits::stat::stat) -> i32 {
    let __path = Ptr::new(__path);
    let __statbuf = Ptr::new(__statbuf);
    __xstat(1, __path.raw(), __statbuf.raw())
}

#[inline]
pub unsafe fn fstat(__fd: i32, __statbuf: *mut crate::lib::x86_64_linux_gnu::bits::stat::stat) -> i32 {
    let __statbuf = Ptr::new(__statbuf);
    __fxstat(1, __fd, __statbuf.raw())
}
