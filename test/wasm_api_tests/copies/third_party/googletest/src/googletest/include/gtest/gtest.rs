// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest.h

use crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_eq_failure_2;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::assertion_success;
use crate::third_party::wasm_api::wasm::{ExternKind, Mutability, ValKind};

/// The helper function for {ASSERT|EXPECT}_EQ.
pub unsafe fn cmp_helper_eq_extern_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ExternKind,
    rhs: *const ExternKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<ExternKind, ExternKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_mutability(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Mutability,
    rhs: *const Mutability,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<Mutability, Mutability>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_val_kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValKind,
    rhs: *const ValKind,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2::<ValKind, ValKind>(ret, lhs_expression, rhs_expression, lhs, rhs);
}
