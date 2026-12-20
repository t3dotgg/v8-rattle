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
// From third_party/googletest/src/googletest/include/gtest/gtest-assertion-result.h

use crate::lib::string::{string, wstring};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    make_unique_string_0, op_eq_string_default_delete_string, unique_ptr_string,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::wasm_api::wasm::Name;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionResult {
    // Stores result of the assertion predicate.
    pub success_: bool,
    // Stores the message describing the condition in case the expectation
    // construct is not satisfied with the predicate's outcome.
    // Referenced via a pointer to avoid taking too much stack frame space
    // with test assertions.
    pub message_: unique_ptr_string,
}

impl rt::Destroy for AssertionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertionResult) { AssertionResult::dtor(this) }
}

impl AssertionResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_string::dtor(&raw mut (*this).message_); }

    // Used in the EXPECT_TRUE/FALSE(bool_expression).
    //
    // T must be contextually convertible to bool.
    //
    // The second parameter prevents this overload from being considered if
    // the argument is implicitly convertible to AssertionResult. In that case
    // we want AssertionResult's copy constructor to be used.
    #[inline]
    pub unsafe fn new_Name_ref_0(success: *mut Name) -> Self {
        Self { success_: Name::to_bool(success), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    // Similar to the mutable overload, but for cases where mutability is
    // unnecessary or problematic (e.g., bitfields).
    #[inline]
    pub unsafe fn new_bool_0(success: bool) -> Self {
        Self { success_: success, message_: unique_ptr_string::new_default_delete_string_0() }
    }

    // Returns true if and only if the assertion succeeded.
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).success_ }

    // Returns the text streamed into this AssertionResult. Test assertions
    // use it when they fail (i.e., the predicate's outcome doesn't match the
    // assertion's expectation). When nothing has been streamed into the
    // object, returns an empty string.
    #[inline]
    pub unsafe fn message(this: *const Self) -> *const i8 {
        if !op_eq_string_default_delete_string((*this).message_, std::ptr::null_mut::<rt::c_void>()) {
            string::c_str((*this).message_.op_arrow())
        } else {
            rt::EMPTY.as_ptr()
        }
    }

    // Deprecated; please use message() instead.
    #[inline]
    pub unsafe fn failure_message(this: *const Self) -> *const i8 { Self::message(this) }

    // Streams a custom failure message into this object.
    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_c91ee(
        this: *mut Self,
        value: *const [i8; 100],
    ) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_f0531(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_84865(
        this: *mut Self,
        value: *const [i8; 106],
    ) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_78583(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_1e040(this: *mut Self, value: *const [i8; 11]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_a9bf2(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_4d33f(this: *mut Self, value: *const [i8; 12]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_cf70c(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_f8928(this: *mut Self, value: *const [i8; 13]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_84aa3(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_3d45f(this: *mut Self, value: *const [i8; 14]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_2df3b(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_a1d23(this: *mut Self, value: *const [i8; 15]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_0e737(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_4483d(this: *mut Self, value: *const [i8; 16]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_a49dc(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_28ba0(this: *mut Self, value: *const [i8; 17]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_7b53c(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_88e0c(this: *mut Self, value: *const [i8; 24]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_2a6c2(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_d2212(this: *mut Self, value: *const [i8; 27]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_ac3b6(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_bb788(this: *mut Self, value: *const [i8; 29]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_ecfaa(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_75d3c(this: *mut Self, value: *const [i8; 2]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_e880c(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_5b967(this: *mut Self, value: *const [i8; 3]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_54ed0(this: *mut Self, value: *const [i8; 5]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_9f15e(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_06302(this: *mut Self, value: *const [i8; 6]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_75f1a(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_d9a99(this: *mut Self, value: *const [i8; 7]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_e2c17(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_323c1(this: *mut Self, value: *const [i8; 9]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_5c52a(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_i8_ptr(this: *mut Self, value: *const *const i8) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::op_shl_const_i8(t_1.live(), *value));
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_i32_ptr(this: *mut Self, value: *const *const i32) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i32_ptr_834d4(t_1.live(), *value));
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_f64(this: *mut Self, value: *const f64) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::op_shl_f64(t_1.live(), *value));
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_string(this: *mut Self, value: *const string) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::op_shl_string(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_wstring(this: *mut Self, value: *const wstring) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::op_shl_wstring_ref(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_Message(this: *mut Self, value: *const Message) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::op_shl_Message(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_TestPartResult(this: *mut Self, value: *const TestPartResult) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::op_shl_TestPartResult(t_1.live(), value));
        }
        this
    }

    // Appends the contents of message to message_.
    #[inline]
    pub unsafe fn AppendMessage(this: *mut Self, a_message: *const Message) {
        if op_eq_string_default_delete_string((*this).message_, std::ptr::null_mut::<rt::c_void>()) {
            unique_ptr_string::op_assign(&raw mut (*this).message_, &mut rt::scoped(make_unique_string_0()).0);
        }
        {
            rt::temp!(t_1, string);
            string::append(
                (*this).message_.op_arrow(),
                string::c_str({
                    Message::GetString(t_1.p(), a_message);
                    t_1.live()
                }),
            )
        };
    }
}

// A pair containing the result that an assertion is evaluating, and the
// expected result (true, false).
//
// Contains a conversion operator that indicates whether the two match.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionResultExpectation {
    pub assertion_result: AssertionResult,
    pub expected_result: bool,
}

impl rt::Destroy for AssertionResultExpectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertionResultExpectation) { AssertionResultExpectation::dtor(this) }
}

impl AssertionResultExpectation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AssertionResult::dtor(&raw mut (*this).assertion_result); }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        let converted = AssertionResult::to_bool(&raw const (*this).assertion_result);
        converted == (*this).expected_result
    }
}
