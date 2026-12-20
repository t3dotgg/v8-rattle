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

use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::pointer_policies::DisabledCheckingPolicy;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, op_eq, unique_ptr_string};
use crate::lib::string::{string, wstring};
use crate::test_::common::copies::lib::__memory::unique_ptr::make_unique_string_0;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::wasm_api::wasm::vec;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionResult {
    /// Stores result of the assertion predicate.
    pub success_: bool,
    /// Stores the message describing the condition in case the expectation
    /// construct is not satisfied with the predicate's outcome.
    /// Referenced via a pointer to avoid taking too much stack frame space
    /// with test assertions.
    pub message_: unique_ptr_string,
}

impl rt::Destroy for AssertionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertionResult) { AssertionResult::dtor(this) }
}

impl AssertionResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_string::__Cr_dtor_d8c1c(&raw mut (*this).message_); }

    /// Used in the EXPECT_TRUE/FALSE(bool_expression).
    ///
    /// T must be contextually convertible to bool.
    ///
    /// The second parameter prevents this overload from being considered if
    /// the argument is implicitly convertible to AssertionResult. In that case
    /// we want AssertionResult's copy constructor to be used.
    #[inline]
    pub unsafe fn testing_new_T_161_bfa59<T: Copy, U: Copy>(success: *mut BasicCrossThreadPersistent<T, U>) -> Self {
        Self { success_: BasicCrossThreadPersistent::<T, U>::to_bool(success), message_: unique_ptr_string::new_157() }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn testing_new_T_161_c0949<T: Copy, U: Copy>(
        success: *mut BasicMember<GCed, T, U, DisabledCheckingPolicy, CompressedPointer>,
    ) -> Self {
        Self {
            success_: BasicMember::<GCed, T, U, DisabledCheckingPolicy, CompressedPointer>::to_bool(success),
            message_: unique_ptr_string::new_157(),
        }
    }

    #[inline]
    pub unsafe fn testing_new_T_161_f3a39<T: Copy, U: Copy>(success: *mut BasicPersistent<T, U>) -> Self {
        Self {
            success_: BasicPersistent::<T, U>::internal_to_bool_const_1d4f7(success),
            message_: unique_ptr_string::new_157(),
        }
    }

    #[inline]
    pub unsafe fn testing_new_T_161_ac0b3<T: Copy>(
        success: __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_157() }
    }

    /// Similar to the mutable overload, but for cases where mutability is
    /// unnecessary or problematic (e.g., bitfields).
    #[inline]
    pub unsafe fn testing_new_T_168_6fdf1<T: Copy>(success: *mut T) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_157() }
    }

    #[inline]
    pub unsafe fn testing_new_T_168_14993<T: Copy>(success: *const T) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_157() }
    }

    /// Streams a custom failure message into this object.
    #[inline]
    pub unsafe fn op_shl<const N: usize>(this: *mut Self, value: *const [i8; N]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::op_shl_i8_array_ref::<N>(t_1.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn new_Name_ref_0(success: *mut vec<i8>) -> Self {
        Self { success_: vec::<i8>::to_bool(success), message_: unique_ptr_string::new_157() }
    }

    #[inline]
    pub unsafe fn new_bool_0(success: bool) -> Self {
        Self { success_: success, message_: unique_ptr_string::new_157() }
    }

    /// Returns true if and only if the assertion succeeded.
    /// NOLINT
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).success_ }

    /// Returns the text streamed into this AssertionResult. Test assertions
    /// use it when they fail (i.e., the predicate's outcome doesn't match the
    /// assertion's expectation). When nothing has been streamed into the
    /// object, returns an empty string.
    #[inline]
    pub unsafe fn message(this: *const Self) -> *const i8 {
        if !op_eq::<string, __Cr_default_delete_b7b17<string>>((*this).message_, std::ptr::null_mut::<rt::c_void>()) {
            string::__Cr_c_str_const_e0295((*this).message_.op_arrow())
        } else {
            rt::EMPTY.as_ptr()
        }
    }

    /// Deprecated; please use message() instead.
    #[inline]
    pub unsafe fn failure_message(this: *const Self) -> *const i8 { Self::message(this) }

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

    /// Appends the contents of message to message_.
    #[inline]
    pub unsafe fn AppendMessage(this: *mut Self, a_message: *const Message) {
        if op_eq::<string, __Cr_default_delete_b7b17<string>>((*this).message_, std::ptr::null_mut::<rt::c_void>()) {
            unique_ptr_string::op_assign_unique_ptr_string_ref(
                &raw mut (*this).message_,
                &mut rt::scoped(make_unique_string_0()).0,
            );
        }
        {
            rt::temp!(t_1, string);
            string::append(
                (*this).message_.op_arrow(),
                string::__Cr_c_str_const_e0295({
                    Message::GetString(t_1.p(), a_message);
                    t_1.live()
                }),
            );
        }
    }
}

/// A pair containing the result that an assertion is evaluating, and the
/// expected result (true, false).
///
/// Contains a conversion operator that indicates whether the two match.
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
