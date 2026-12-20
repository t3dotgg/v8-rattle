// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-flags.h

use crate::lib::optional::optional;
use crate::src::base::flags::{FlagsPropertyHandlerFlags, bitand_4};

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
pub unsafe fn is_dot_all(f: FlagsPropertyHandlerFlags) -> bool { bitand_4::<Flag, i32>(f, flag::DOT_ALL).to_i32() != 0 }

#[inline]
pub unsafe fn is_global(f: FlagsPropertyHandlerFlags) -> bool { bitand_4::<Flag, i32>(f, flag::GLOBAL).to_i32() != 0 }

#[inline]
pub unsafe fn is_ignore_case(f: FlagsPropertyHandlerFlags) -> bool {
    bitand_4::<Flag, i32>(f, flag::IGNORE_CASE).to_i32() != 0
}

#[inline]
pub unsafe fn is_multiline(f: FlagsPropertyHandlerFlags) -> bool {
    bitand_4::<Flag, i32>(f, flag::MULTILINE).to_i32() != 0
}

#[inline]
pub unsafe fn is_sticky(f: FlagsPropertyHandlerFlags) -> bool { bitand_4::<Flag, i32>(f, flag::STICKY).to_i32() != 0 }

#[inline]
pub unsafe fn is_unicode(f: FlagsPropertyHandlerFlags) -> bool { bitand_4::<Flag, i32>(f, flag::UNICODE).to_i32() != 0 }

#[inline]
pub unsafe fn is_unicode_sets(f: FlagsPropertyHandlerFlags) -> bool {
    bitand_4::<Flag, i32>(f, flag::UNICODE_SETS).to_i32() != 0
}

#[inline]
pub unsafe fn is_either_unicode(f: FlagsPropertyHandlerFlags) -> bool { is_unicode(f) || is_unicode_sets(f) }

/// Whether to rewind the index when it initially points into the middle of a
/// surrogate pair.
#[inline]
pub unsafe fn should_optionally_step_back_to_lead_surrogate(f: FlagsPropertyHandlerFlags) -> bool {
    is_either_unicode(f) && (is_global(f) || is_sticky(f))
}

#[inline]
pub unsafe fn try_flag_from_char(c: i8) -> optional<i32> {
    if c as u8 == b'd' {
        optional::<i32>::from_v(flag::HAS_INDICES)
    } else if c as u8 == b'g' {
        optional::<i32>::from_v(flag::GLOBAL)
    } else if c as u8 == b'i' {
        optional::<i32>::from_v(flag::IGNORE_CASE)
    } else if c as u8 == b'l' {
        optional::<i32>::from_v(flag::LINEAR)
    } else if c as u8 == b'm' {
        optional::<i32>::from_v(flag::MULTILINE)
    } else if c as u8 == b's' {
        optional::<i32>::from_v(flag::DOT_ALL)
    } else if c as u8 == b'u' {
        optional::<i32>::from_v(flag::UNICODE)
    } else if c as u8 == b'v' {
        optional::<i32>::from_v(flag::UNICODE_SETS)
    } else if c as u8 == b'y' {
        optional::<i32>::from_v(flag::STICKY)
    } else {
        optional::<i32>::new_2()
    }
}
