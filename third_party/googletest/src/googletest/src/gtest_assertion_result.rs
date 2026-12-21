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

use crate::lib::memory::{default_delete, eq_unique_ptr, swap, unique_ptr};
use crate::lib::string::string;
use crate::lib::utility::swap_mut;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use rt::{Place as _, Ptr, Text as _};

impl AssertionResult {
    // The Google C++ Testing and Mocking Framework (Google Test)
    //
    // This file defines the AssertionResult type.

    /// Copy constructor.
    /// Used in EXPECT_TRUE/FALSE(assertion_result).
    /// AssertionResult constructors.
    /// Used in EXPECT_TRUE/FALSE(assertion_result).
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().success = other.success;
        self.m().message =
            unique_ptr::<string, default_delete<string>>::with_ptr(if !eq_unique_ptr(other.message, Ptr::null()) {
                rt::new_at(
                    rt::operator_new(size_of::<string>()).cast::<string>(),
                    string::new_copy(other.message.deref()),
                )
            } else {
                Ptr::null()
            });
    }

    /// Swap the contents of this AssertionResult with other.
    /// Swaps two AssertionResults.
    pub unsafe fn swap(&self, other: Ptr<Self>) {
        swap_mut(self.success.p(), other.success.p());
        swap(self.message.p(), other.message.p());
    }

    /// Returns the assertion's negation. Used with EXPECT/ASSERT_FALSE.
    pub unsafe fn not(&self, ret: Ptr<Self>) {
        *ret.m() = Self::from_bool(!self.success);
        let _negation = rt::guard(ret);
        if !eq_unique_ptr(self.message, Ptr::null()) {
            ret.shl(self.message.deref());
        }
        core::mem::forget(_negation);
    }
}

/// Makes a successful assertion result.
pub unsafe fn assertion_success(ret: Ptr<AssertionResult>) { *ret.m() = AssertionResult::from_bool(true); }

/// Makes a failed assertion result.
pub unsafe fn assertion_failure(ret: Ptr<AssertionResult>) { *ret.m() = AssertionResult::from_bool(false); }

/// Makes a failed assertion result with the given failure message.
/// Deprecated; use assertion_failure() << message.
pub unsafe fn assertion_failure_with_message(ret: Ptr<AssertionResult>, message: Ptr<Message>) {
    rt::object!(AssertionResult, t = assertion_failure());
    ret.construct_copy(t.shl_3(message));
}
