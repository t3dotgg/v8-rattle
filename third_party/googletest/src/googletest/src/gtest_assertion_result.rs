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
// From third_party/googletest/src/googletest/src/gtest-assertion-result.cc

use crate::lib::memory::{UniquePtrStringBasicString, default_delete, eq_unique_ptr, swap};
use crate::lib::string::basic_string;
use crate::lib::utility::swap_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;

impl AssertionResult {
    // The Google C++ Testing and Mocking Framework (Google Test)
    //
    // This file defines the AssertionResult type.

    /// Copy constructor.
    /// Used in EXPECT_TRUE/FALSE(assertion_result).
    /// AssertionResult constructors.
    /// Used in EXPECT_TRUE/FALSE(assertion_result).
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).success = (*other).success;
        (*this).message = UniquePtrStringBasicString::with_p(
            if !eq_unique_ptr::<basic_string<i8>, default_delete<basic_string<i8>>>(
                (*other).message,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                let p = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
                <basic_string<i8>>::construct_copy(p, (*other).message.deref());
                p
            } else {
                std::ptr::null_mut::<basic_string<i8>>()
            },
        );
    }

    /// Swap the contents of this AssertionResult with other.
    /// Swaps two AssertionResults.
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        swap_ref::<bool>(&raw mut (*this).success, &raw mut (*other).success);
        swap::<basic_string<i8>>(&raw mut (*this).message, &raw mut (*other).message);
    }

    /// Returns the assertion's negation. Used with EXPECT/ASSERT_FALSE.
    pub unsafe fn not(ret: *mut Self, this: *const Self) {
        *ret = Self::from_bool(!(*this).success);
        let _negation = rt::guard(ret);
        if !eq_unique_ptr::<basic_string<i8>, default_delete<basic_string<i8>>>(
            (*this).message,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            Self::shl::<basic_string<i8>>(ret, (*this).message.deref());
        }
        core::mem::forget(_negation);
    }
}

/// Makes a successful assertion result.
pub unsafe fn assertion_success(ret: *mut AssertionResult) { *ret = AssertionResult::from_bool(true); }

/// Makes a failed assertion result.
pub unsafe fn assertion_failure(ret: *mut AssertionResult) { *ret = AssertionResult::from_bool(false); }

/// Makes a failed assertion result with the given failure message.
/// Deprecated; use assertion_failure() << message.
pub unsafe fn assertion_failure_with_message(ret: *mut AssertionResult, message: *const Message) {
    {
        rt::temp!(t, AssertionResult);
        assertion_failure(t.p());
        AssertionResult::construct_copy(ret, AssertionResult::shl_2::<Message>(t.live(), message));
    }
}
