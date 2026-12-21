// Definitions of macros to access `dev_t' values.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/sys/sysmacros.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[inline]
pub unsafe fn gnu_dev_makedev(__major: u32, __minor: u32) -> usize {
    let mut dev = ((__major & 0x00000fff) as usize) << 8;
    dev |= ((__major & 0xfffff000) as usize) << 32;
    dev |= (__minor & 0x000000ff) as usize;
    dev |= ((__minor & 0xffffff00) as usize) << 12;
    dev
}
