// Prototype declarations for math functions; helper file for <math.h>.
// Copyright (C) 1996-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/mathcalls.h

use crate::imports::{ceil, ceilf, floor, floorf, nearbyint, nearbyintf, sqrt, trunc, truncf};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn sqrt_plain(p0: f64) -> f64 { sqrt(p0) }

pub unsafe fn ceil_plain(p0: f64) -> f64 { ceil(p0) }

pub unsafe fn ceilf_plain(p0: f32) -> f32 { ceilf(p0) }

pub unsafe fn floor_plain(p0: f64) -> f64 { floor(p0) }

pub unsafe fn floorf_plain(p0: f32) -> f32 { floorf(p0) }

pub unsafe fn nearbyint_plain(p0: f64) -> f64 { nearbyint(p0) }

pub unsafe fn nearbyintf_plain(p0: f32) -> f32 { nearbyintf(p0) }

pub unsafe fn trunc_plain(p0: f64) -> f64 { trunc(p0) }

pub unsafe fn truncf_plain(p0: f32) -> f32 { truncf(p0) }
