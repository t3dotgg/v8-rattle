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
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;

/// `HardeningAssert` performs runtime checks when Abseil Hardening is enabled,
/// even if `NDEBUG` is defined.
///
/// When `NDEBUG` is not defined, `HardeningAssert`'s behavior is identical to
/// `ABSL_ASSERT`.
///
/// Prefer a more specific assertion function over this more general one,
/// as assertion functions which perform the comparison themselves
/// can have the cost of the comparison attributed to them.
#[inline]
pub unsafe fn HardeningAssert(cond: bool) {
    if !cond {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertGE<T: Copy>(val1: *const T, val2: *const T) {
    if val1 < val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertLT_3802(val1: *const Payload, val2: *const Payload) {
    if val1 >= val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertLT_usize_usize(val1: usize, val2: usize) {
    if val1 >= val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertLE<T: Copy>(val1: *const T, val2: *const T) {
    if val1 > val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertLE_usize_usize(val1: usize, val2: usize) {
    if val1 > val2 {
        HardeningAbort();
    }
}
