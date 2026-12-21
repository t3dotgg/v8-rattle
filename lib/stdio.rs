// Define ISO C stdio on top of C++ iostreams.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/stdio.h

use crate::imports::fclose;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub unsafe fn fclose_plain(p0: *mut IOFILE) -> i32 { fclose(p0) }

pub unsafe fn printf_plain(p0: *const i8, p1: rt::Varargs) -> i32 { rt::printf(p0, p1) }

pub unsafe fn snprintf_plain(p0: *mut i8, p1: usize, p2: *const i8, p3: rt::Varargs) -> i32 {
    rt::snprintf(p0, p1, p2, p3)
}
