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
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_node_c0b6;

// `HardeningAssert` performs runtime checks when Abseil Hardening is enabled,
// even if `NDEBUG` is defined.
//
// When `NDEBUG` is not defined, `HardeningAssert`'s behavior is identical to
// `ABSL_ASSERT`.
//
// Prefer a more specific assertion function over this more general one,
// as assertion functions which perform the comparison themselves
// can have the cost of the comparison attributed to them.
#[inline]
pub unsafe fn HardeningAssert(cond: bool) {
    if !cond {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertGE_i32_i32(val1: i32, val2: i32) {
    if val1 < val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertLT_i32_i32(val1: i32, val2: i32) {
    if val1 >= val2 {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertNonNull_8208(ptr: *mut btree_node_c0b6) {
    if ptr.is_null() {
        HardeningAbort();
    }
}

#[inline]
pub unsafe fn HardeningAssertNonNull_6a61(ptr: *const btree_node_c0b6) {
    if ptr.is_null() {
        HardeningAbort();
    }
}
