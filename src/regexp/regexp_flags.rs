// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-flags.h

use crate::lib::optional::optional_2;
use crate::src::base::flags::{Flags, bitand_4};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type Flag = i32;
pub mod flag {
    pub const HAS_INDICES: i32 = 1 << 7;
    pub const GLOBAL: i32 = 1 << 0;
    pub const IGNORE_CASE: i32 = 1 << 1;
    pub const LINEAR: i32 = 1 << 6;
    pub const MULTILINE: i32 = 1 << 2;
    pub const DOT_ALL: i32 = 1 << 5;
    pub const UNICODE: i32 = 1 << 4;
    pub const UNICODE_SETS: i32 = 1 << 8;
    pub const STICKY: i32 = 1 << 3;
}

#[inline]
pub unsafe fn is_dot_all(f: Flags<i32, i32, i32>) -> bool { bitand_4(f, flag::DOT_ALL).to_mask_type() != 0 }

#[inline]
pub unsafe fn is_global(f: Flags<i32, i32, i32>) -> bool { bitand_4(f, flag::GLOBAL).to_mask_type() != 0 }

#[inline]
pub unsafe fn is_ignore_case(f: Flags<i32, i32, i32>) -> bool { bitand_4(f, flag::IGNORE_CASE).to_mask_type() != 0 }

#[inline]
pub unsafe fn is_multiline(f: Flags<i32, i32, i32>) -> bool { bitand_4(f, flag::MULTILINE).to_mask_type() != 0 }

#[inline]
pub unsafe fn is_sticky(f: Flags<i32, i32, i32>) -> bool { bitand_4(f, flag::STICKY).to_mask_type() != 0 }

#[inline]
pub unsafe fn is_unicode(f: Flags<i32, i32, i32>) -> bool { bitand_4(f, flag::UNICODE).to_mask_type() != 0 }

#[inline]
pub unsafe fn is_unicode_sets(f: Flags<i32, i32, i32>) -> bool { bitand_4(f, flag::UNICODE_SETS).to_mask_type() != 0 }

#[inline]
pub unsafe fn is_either_unicode(f: Flags<i32, i32, i32>) -> bool { is_unicode(f) || is_unicode_sets(f) }

/// Whether to rewind the index when it initially points into the middle of a
/// surrogate pair.
#[inline]
pub unsafe fn should_optionally_step_back_to_lead_surrogate(f: Flags<i32, i32, i32>) -> bool {
    is_either_unicode(f) && (is_global(f) || is_sticky(f))
}

#[inline]
pub unsafe fn try_flag_from_char(c: i8) -> optional_2<i32> {
    if c as u8 == b'd' {
        optional_2::from_value(flag::HAS_INDICES)
    } else if c as u8 == b'g' {
        optional_2::from_value(flag::GLOBAL)
    } else if c as u8 == b'i' {
        optional_2::from_value(flag::IGNORE_CASE)
    } else if c as u8 == b'l' {
        optional_2::from_value(flag::LINEAR)
    } else if c as u8 == b'm' {
        optional_2::from_value(flag::MULTILINE)
    } else if c as u8 == b's' {
        optional_2::from_value(flag::DOT_ALL)
    } else if c as u8 == b'u' {
        optional_2::from_value(flag::UNICODE)
    } else if c as u8 == b'v' {
        optional_2::from_value(flag::UNICODE_SETS)
    } else if c as u8 == b'y' {
        optional_2::from_value(flag::STICKY)
    } else {
        optional_2::<i32>::new()
    }
}
