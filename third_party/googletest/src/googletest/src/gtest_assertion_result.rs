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

use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, swap, unique_ptr_string};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::string::basic_string;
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
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).success_ = (*other).success_;
        (*this).message_ = unique_ptr_string::new_165(
            if !op_eq::<basic_string<i8>, __Cr_default_delete_b7b17<basic_string<i8>>>(
                (*other).message_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                let p_1 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(p_1, (*other).message_.op_deref());
                p_1
            } else {
                std::ptr::null_mut::<basic_string<i8>>()
            },
        );
    }

    /// Swap the contents of this AssertionResult with other.
    /// Swaps two AssertionResults.
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        __Cr_swap_T_T_41_4e003::<bool>(&raw mut (*this).success_, &raw mut (*other).success_);
        swap::<basic_string<i8>>(&raw mut (*this).message_, &raw mut (*other).message_);
    }

    /// Returns the assertion's negation. Used with EXPECT/ASSERT_FALSE.
    pub unsafe fn op_lnot(ret: *mut Self, this: *const Self) {
        *ret = Self::new_bool_0(!(*this).success_);
        let _negation = rt::guard(ret);
        if !op_eq::<basic_string<i8>, __Cr_default_delete_b7b17<basic_string<i8>>>(
            (*this).message_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            Self::op_shl_string(ret, (*this).message_.op_deref());
        }
        core::mem::forget(_negation);
    }
}

/// Makes a successful assertion result.
pub unsafe fn AssertionSuccess(ret: *mut AssertionResult) { *ret = AssertionResult::new_bool_0(true); }

/// Makes a failed assertion result.
pub unsafe fn AssertionFailure(ret: *mut AssertionResult) { *ret = AssertionResult::new_bool_0(false); }

/// Makes a failed assertion result with the given failure message.
/// Deprecated; use AssertionFailure() << message.
pub unsafe fn AssertionFailure_Message_ref(ret: *mut AssertionResult, message: *const Message) {
    {
        rt::temp!(t_1, AssertionResult);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(ret, AssertionResult::op_shl_Message(t_1.live(), message));
    }
}
