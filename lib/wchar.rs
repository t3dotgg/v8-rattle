// Copyright (C) 1995-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/wchar.h

use crate::imports::{wcstod, wcstof, wcstol, wcstoll, wcstoul, wcstoull};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn wcstod_plain(p0: *const i32, p1: *mut Ptr<i32>) -> f64 { wcstod(p0, p1) }

pub unsafe fn wcstof_plain(p0: *const i32, p1: *mut Ptr<i32>) -> f32 { wcstof(p0, p1) }

pub unsafe fn wcstold_plain(p0: *const i32, p1: *mut Ptr<i32>) -> rt::f80 {
    rt::gap::<rt::f80>(
        "value at the border to a library: wcstold, build/linux/debian_bullseye_amd64-sysroot/usr/include/wchar.h:384",
    )
}

pub unsafe fn wcstol_plain(p0: *const i32, p1: *mut Ptr<i32>, p2: i32) -> isize { wcstol(p0, p1, p2) }

pub unsafe fn wcstoul_plain(p0: *const i32, p1: *mut Ptr<i32>, p2: i32) -> usize { wcstoul(p0, p1, p2) }

pub unsafe fn wcstoll_plain(p0: *const i32, p1: *mut Ptr<i32>, p2: i32) -> i64 { wcstoll(p0, p1, p2) }

pub unsafe fn wcstoull_plain(p0: *const i32, p1: *mut Ptr<i32>, p2: i32) -> u64 { wcstoull(p0, p1, p2) }

pub unsafe fn swprintf_plain(p0: *mut i32, p1: usize, p2: *const i32, p3: rt::Varargs) -> i32 {
    rt::gap::<i32>(
        "pointer to a variadic function of a library: swprintf, build/linux/debian_bullseye_amd64-sysroot/usr/include/wchar.h:590",
    )
}
