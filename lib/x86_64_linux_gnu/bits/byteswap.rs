// Macros and inline functions to swap the order of bytes in integer values.
// Copyright (C) 1997-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/byteswap.h

use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __bswap_16(__bsx: u16) -> u16 { ((__bsx as i32 >> 8) as u16 & 0xff) | ((__bsx & 0xff) << 8) }

#[inline]
pub unsafe fn __bswap_32(__bsx: u32) -> u32 {
    ((__bsx & 0xff000000) >> 24)
        | ((__bsx & 0x00ff0000) >> 8)
        | ((__bsx & 0x0000ff00) << 8)
        | ((__bsx & 0x000000ff) << 24)
}
