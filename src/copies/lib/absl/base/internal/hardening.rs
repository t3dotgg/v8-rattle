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
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_node;

#[inline]
pub unsafe fn hardening_assert_ge(val1: i32, val2: i32) {
    if !(val1 >= val2) {
        hardening_abort();
    }
}

#[inline]
pub unsafe fn hardening_assert_lt(val1: i32, val2: i32) {
    if !(val1 < val2) {
        hardening_abort();
    }
}

#[inline]
pub unsafe fn hardening_assert_non_null(ptr: *mut btree_node) {
    if ptr.is_null() {
        hardening_abort();
    }
}

#[inline]
pub unsafe fn hardening_assert_non_null_2(ptr: *const btree_node) {
    if ptr.is_null() {
        hardening_abort();
    }
}
