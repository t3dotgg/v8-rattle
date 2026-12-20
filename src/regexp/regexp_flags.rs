// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-flags.h

use crate::src::copies::base::flags::{Flags, op_and};
use crate::src::copies::lib::__optional::optional::optional_Flag;

pub type Flag = i32;
pub mod flag {
    pub const kHasIndices: i32 = 1 << 7;
    pub const kGlobal: i32 = 1 << 0;
    pub const kIgnoreCase: i32 = 1 << 1;
    pub const kLinear: i32 = 1 << 6;
    pub const kMultiline: i32 = 1 << 2;
    pub const kDotAll: i32 = 1 << 5;
    pub const kUnicode: i32 = 1 << 4;
    pub const kUnicodeSets: i32 = 1 << 8;
    pub const kSticky: i32 = 1 << 3;
}

#[inline]
pub unsafe fn IsDotAll(f: Flags) -> bool { op_and(f, flag::kDotAll).to_i32() != 0 }

#[inline]
pub unsafe fn IsGlobal(f: Flags) -> bool { op_and(f, flag::kGlobal).to_i32() != 0 }

#[inline]
pub unsafe fn IsIgnoreCase(f: Flags) -> bool { op_and(f, flag::kIgnoreCase).to_i32() != 0 }

#[inline]
pub unsafe fn IsMultiline(f: Flags) -> bool { op_and(f, flag::kMultiline).to_i32() != 0 }

#[inline]
pub unsafe fn IsSticky(f: Flags) -> bool { op_and(f, flag::kSticky).to_i32() != 0 }

#[inline]
pub unsafe fn IsUnicode(f: Flags) -> bool { op_and(f, flag::kUnicode).to_i32() != 0 }

#[inline]
pub unsafe fn IsUnicodeSets(f: Flags) -> bool { op_and(f, flag::kUnicodeSets).to_i32() != 0 }

#[inline]
pub unsafe fn IsEitherUnicode(f: Flags) -> bool { IsUnicode(f) || IsUnicodeSets(f) }

// Whether to rewind the index when it initially points into the middle of a
// surrogate pair.
#[inline]
pub unsafe fn ShouldOptionallyStepBackToLeadSurrogate(f: Flags) -> bool {
    IsEitherUnicode(f) && (IsGlobal(f) || IsSticky(f))
}

#[inline]
pub unsafe fn TryFlagFromChar(c: i8) -> optional_Flag {
    if c as u8 == b'd' {
        optional_Flag::new_Flag_0(flag::kHasIndices)
    } else if c as u8 == b'g' {
        optional_Flag::new_Flag_0(flag::kGlobal)
    } else if c as u8 == b'i' {
        optional_Flag::new_Flag_0(flag::kIgnoreCase)
    } else if c as u8 == b'l' {
        optional_Flag::new_Flag_0(flag::kLinear)
    } else if c as u8 == b'm' {
        optional_Flag::new_Flag_0(flag::kMultiline)
    } else if c as u8 == b's' {
        optional_Flag::new_Flag_0(flag::kDotAll)
    } else if c as u8 == b'u' {
        optional_Flag::new_Flag_0(flag::kUnicode)
    } else if c as u8 == b'v' {
        optional_Flag::new_Flag_0(flag::kUnicodeSets)
    } else if c as u8 == b'y' {
        optional_Flag::new_Flag_0(flag::kSticky)
    } else {
        optional_Flag::new()
    }
}
