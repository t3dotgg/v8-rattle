// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-flags.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27};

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
pub unsafe fn IsDotAll(f: Flags<i32, i32>) -> bool { base_op_and_T_T_10d27(f, flag::kDotAll).to_i32() != 0 }

#[inline]
pub unsafe fn IsGlobal(f: Flags<i32, i32>) -> bool { base_op_and_T_T_10d27(f, flag::kGlobal).to_i32() != 0 }

#[inline]
pub unsafe fn IsIgnoreCase(f: Flags<i32, i32>) -> bool { base_op_and_T_T_10d27(f, flag::kIgnoreCase).to_i32() != 0 }

#[inline]
pub unsafe fn IsMultiline(f: Flags<i32, i32>) -> bool { base_op_and_T_T_10d27(f, flag::kMultiline).to_i32() != 0 }

#[inline]
pub unsafe fn IsSticky(f: Flags<i32, i32>) -> bool { base_op_and_T_T_10d27(f, flag::kSticky).to_i32() != 0 }

#[inline]
pub unsafe fn IsUnicode(f: Flags<i32, i32>) -> bool { base_op_and_T_T_10d27(f, flag::kUnicode).to_i32() != 0 }

#[inline]
pub unsafe fn IsUnicodeSets(f: Flags<i32, i32>) -> bool { base_op_and_T_T_10d27(f, flag::kUnicodeSets).to_i32() != 0 }

#[inline]
pub unsafe fn IsEitherUnicode(f: Flags<i32, i32>) -> bool { IsUnicode(f) || IsUnicodeSets(f) }

/// Whether to rewind the index when it initially points into the middle of a
/// surrogate pair.
#[inline]
pub unsafe fn ShouldOptionallyStepBackToLeadSurrogate(f: Flags<i32, i32>) -> bool {
    IsEitherUnicode(f) && (IsGlobal(f) || IsSticky(f))
}

#[inline]
pub unsafe fn TryFlagFromChar(c: i8) -> __Cr_optional_15d95<i32> {
    if c as u8 == b'd' {
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(flag::kHasIndices)
    } else if c as u8 == b'g' {
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(flag::kGlobal)
    } else if c as u8 == b'i' {
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(flag::kIgnoreCase)
    } else if c as u8 == b'l' {
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(flag::kLinear)
    } else if c as u8 == b'm' {
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(flag::kMultiline)
    } else if c as u8 == b's' {
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(flag::kDotAll)
    } else if c as u8 == b'u' {
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(flag::kUnicode)
    } else if c as u8 == b'v' {
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(flag::kUnicodeSets)
    } else if c as u8 == b'y' {
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(flag::kSticky)
    } else {
        __Cr_optional_15d95::<i32>::__Cr_new_fc009()
    }
}
