//
// Copyright 2026 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: hardening.h
// -----------------------------------------------------------------------------
//
// This header file defines macros and functions for performing Abseil
// hardening checks and aborts.
//
// From third_party/abseil-cpp/absl/base/internal/hardening.h

use crate::lib::third_party::abseil_cpp::absl::base::macros::HardeningAbort;
use crate::src::regexp::regexp_flags::Flag;

#[inline]
pub unsafe fn HardeningAssertGT_usize_usize(val1: usize, val2: usize) {
    if val1 <= val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertGE_const_u8_ptr_const_u8_ptr(val1: *const u8, val2: *const u8) {
    if val1 < val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertGE_usize_usize(val1: usize, val2: usize) {
    if val1 < val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertLE_const_u8_ptr_const_u8_ptr(val1: *const u8, val2: *const u8) {
    if val1 > val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertLE_const_Flag_ptr_const_Flag_ptr(val1: *const Flag, val2: *const Flag) {
    if val1 > val2 {
        HardeningAbort();
    }
}
