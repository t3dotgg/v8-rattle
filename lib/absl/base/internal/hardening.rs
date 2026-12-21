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

use crate::lib::absl::base::macros::hardening_abort;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_node;
use rt::{Place as _, Ptr, Text as _};

/// `hardening_assert` performs runtime checks when Abseil Hardening is enabled,
/// even if `NDEBUG` is defined.
///
/// When `NDEBUG` is not defined, `hardening_assert`'s behavior is identical to
/// `ABSL_ASSERT`.
///
/// Prefer a more specific assertion function over this more general one,
/// as assertion functions which perform the comparison themselves
/// can have the cost of the comparison attributed to them.
#[inline]
pub unsafe fn hardening_assert(cond: bool) {
    if !cond {
        hardening_abort();
    }
}

#[inline]
pub unsafe fn hardening_assert_ge<T: Copy>(val1: Ptr<T>, val2: Ptr<T>) {
    if !(val1 >= val2) {
        hardening_abort();
    }
}

#[inline]
pub unsafe fn hardening_assert_lt_payload(val1: Ptr<Payload>, val2: Ptr<Payload>) {
    if !(val1 < val2) {
        hardening_abort();
    }
}

#[inline]
pub unsafe fn hardening_assert_lt_usize(val1: usize, val2: usize) {
    if !(val1 < val2) {
        hardening_abort();
    }
}

#[inline]
pub unsafe fn hardening_assert_le<T: Copy>(val1: Ptr<T>, val2: Ptr<T>) {
    if !(val1 <= val2) {
        hardening_abort();
    }
}

#[inline]
pub unsafe fn hardening_assert_le_usize(val1: usize, val2: usize) {
    if !(val1 <= val2) {
        hardening_abort();
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn hardening_assert_non_null(ptr: Ptr<btree_node>) {
    if ptr.is_null() {
        hardening_abort();
    }
}
