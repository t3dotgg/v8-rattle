// Optimizing macros and inline functions for stdio functions.
// Copyright (C) 1998-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/stdio.h

use crate::builtin::__va_list_tag;
use crate::imports::{stdout, vfprintf};
use rt::{Place as _, Ptr, Text as _};

// For -D_FORTIFY_SOURCE{,=2} bits/stdio2.h will define a different
// inline.

/// Write formatted output to stdout from argument list ARG.
///
/// This function is a possible cancellation point and therefore not
/// marked with __THROW.
#[inline]
pub unsafe fn vprintf(__fmt: *const i8, __arg: *mut __va_list_tag) -> i32 {
    let __fmt = Ptr::new(__fmt);
    let __arg = Ptr::new(__arg);
    vfprintf((*stdout.p()).raw(), __fmt.raw(), __arg.raw())
}
