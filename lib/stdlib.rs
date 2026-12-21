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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/stdlib.h

use crate::imports::{strtod, strtof, strtol, strtoll, strtoul, strtoull};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(feature = "unittests")]
use crate::imports::abs;
#[cfg(not(feature = "libv8.so"))]
use crate::imports::abort;

pub unsafe fn strtod_plain(p0: *const i8, p1: *mut Ptr<i8>) -> f64 { strtod(p0, p1) }

pub unsafe fn strtof_plain(p0: *const i8, p1: *mut Ptr<i8>) -> f32 { strtof(p0, p1) }

pub unsafe fn strtold_plain(p0: *const i8, p1: *mut Ptr<i8>) -> rt::f80 {
    rt::gap::<rt::f80>(
        "value at the border to a library: strtold, build/linux/debian_bullseye_amd64-sysroot/usr/include/stdlib.h:127",
    )
}

pub unsafe fn strtol_plain(p0: *const i8, p1: *mut Ptr<i8>, p2: i32) -> isize { strtol(p0, p1, p2) }

pub unsafe fn strtoul_plain(p0: *const i8, p1: *mut Ptr<i8>, p2: i32) -> usize { strtoul(p0, p1, p2) }

pub unsafe fn strtoll_plain(p0: *const i8, p1: *mut Ptr<i8>, p2: i32) -> i64 { strtoll(p0, p1, p2) }

pub unsafe fn strtoull_plain(p0: *const i8, p1: *mut Ptr<i8>, p2: i32) -> u64 { strtoull(p0, p1, p2) }

/// Convert a string to an integer.
#[inline]
pub unsafe fn atoi(__nptr: *const i8) -> i32 {
    let __nptr = Ptr::new(__nptr);
    strtol(__nptr.raw(), ptr::null_mut(), 10) as i32
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn abort_plain() { abort() }

#[cfg(feature = "unittests")]
pub unsafe fn abs_plain(p0: i32) -> i32 { abs(p0) }
