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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/ctype.h

use crate::imports::{__ctype_b_loc, __ctype_tolower_loc, __ctype_toupper_loc};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// These are all the characteristics of characters.
// If there get to be more than 16 distinct characteristics,
// many things must be changed that use `unsigned short int's.
//
// The characteristics are stored always in network byte order (big
// endian).  We define the bit value interpretations here dependent on the
// machine's byte order.

pub type Enum = u32;
pub const I_SUPPER: Enum = 1 << 0 << 8;
pub const I_SLOWER: Enum = 1 << 1 << 8;
pub const I_SALPHA: Enum = 1 << 2 << 8;
pub const I_SDIGIT: Enum = 1 << 3 << 8;
pub const I_SXDIGIT: Enum = 1 << 4 << 8;
pub const I_SSPACE: Enum = 1 << 5 << 8;
pub const I_SPRINT: Enum = 1 << 6 << 8;
pub const I_SGRAPH: Enum = 1 << 7 << 8;
pub const I_SBLANK: Enum = (1 << 8) >> 8;
pub const I_SCNTRL: Enum = (1 << 9) >> 8;
pub const I_SPUNCT: Enum = (1 << 10) >> 8;
pub const I_SALNUM: Enum = (1 << 11) >> 8;

/// The following names are all functions:
/// int isCHARACTERISTIC(int c);
/// which return nonzero iff C has CHARACTERISTIC.
/// For the meaning of the characteristic names, see the `enum' above.
#[inline]
pub unsafe fn isalnum(__c: i32) -> i32 { (*(*__ctype_b_loc()).offset(__c as isize) & I_SALNUM as u16) as i32 }

#[inline]
pub unsafe fn isalpha(__c: i32) -> i32 { (*(*__ctype_b_loc()).offset(__c as isize) & I_SALPHA as u16) as i32 }

#[inline]
pub unsafe fn iscntrl(__c: i32) -> i32 { (*(*__ctype_b_loc()).offset(__c as isize) & I_SCNTRL as u16) as i32 }

#[inline]
pub unsafe fn isdigit(__c: i32) -> i32 { (*(*__ctype_b_loc()).offset(__c as isize) & I_SDIGIT as u16) as i32 }

#[inline]
pub unsafe fn islower(__c: i32) -> i32 { (*(*__ctype_b_loc()).offset(__c as isize) & I_SLOWER as u16) as i32 }

#[inline]
pub unsafe fn isprint(__c: i32) -> i32 { (*(*__ctype_b_loc()).offset(__c as isize) & I_SPRINT as u16) as i32 }

#[inline]
pub unsafe fn isspace(__c: i32) -> i32 { (*(*__ctype_b_loc()).offset(__c as isize) & I_SSPACE as u16) as i32 }

#[inline]
pub unsafe fn isupper(__c: i32) -> i32 { (*(*__ctype_b_loc()).offset(__c as isize) & I_SUPPER as u16) as i32 }

#[inline]
pub unsafe fn isxdigit(__c: i32) -> i32 { (*(*__ctype_b_loc()).offset(__c as isize) & I_SXDIGIT as u16) as i32 }

/// Return the lowercase version of C.
#[inline]
pub unsafe fn tolower(__c: i32) -> i32 {
    if __c >= -128 && __c < 256 { *(*__ctype_tolower_loc()).offset(__c as isize) } else { __c }
}

/// Return the uppercase version of C.
#[inline]
pub unsafe fn toupper(__c: i32) -> i32 {
    if __c >= -128 && __c < 256 { *(*__ctype_toupper_loc()).offset(__c as isize) } else { __c }
}
