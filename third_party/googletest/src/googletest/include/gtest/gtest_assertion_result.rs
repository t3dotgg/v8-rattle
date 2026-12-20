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

use crate::include::cppgc::cross_thread_persistent::ToBool;
use crate::lib::memory::{UniquePtrStringBasicString, default_delete, eq_unique_ptr, make_unique_2, unique_ptr};
use crate::lib::ostream::basic_ostream;
use crate::lib::string::{BasicStringI32, basic_string};
use crate::src::base::address_region::PrintOpcode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionResult {
    /// Stores result of the assertion predicate.
    pub success: bool,
    /// Stores the message describing the condition in case the expectation
    /// construct is not satisfied with the predicate's outcome.
    /// Referenced via a pointer to avoid taking too much stack frame space
    /// with test assertions.
    pub message: UniquePtrStringBasicString,
}

impl AssertionResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrStringBasicString::destroy_2::<()>(&raw mut (*this).message); }

    /// Used in the EXPECT_TRUE/FALSE(bool_expression).
    ///
    /// T must be contextually convertible to bool.
    ///
    /// The second parameter prevents this overload from being considered if
    /// the argument is implicitly convertible to AssertionResult. In that case
    /// we want AssertionResult's copy constructor to be used.
    #[inline]
    pub unsafe fn new<T: Copy>(success: *mut T) -> Self
    where
        T: ToBool,
    {
        Self { success: <T as ToBool>::to_bool(success), message: UniquePtrStringBasicString::new() }
    }

    #[inline]
    pub unsafe fn from_unique_ptr_ref<T: Copy>(success: unique_ptr<T, default_delete<T>>) -> Self {
        Self { success: success.to_bool(), message: UniquePtrStringBasicString::new() }
    }

    /// Similar to the mutable overload, but for cases where mutability is
    /// unnecessary or problematic (e.g., bitfields).
    #[inline]
    pub unsafe fn new_2<T: Copy>(success: *mut T) -> Self {
        Self { success: !success.is_null(), message: UniquePtrStringBasicString::new() }
    }

    #[inline]
    pub unsafe fn from_ptr<T: Copy>(success: *const T) -> Self {
        Self { success: !success.is_null(), message: UniquePtrStringBasicString::new() }
    }

    /// Streams a custom failure message into this object.
    #[inline]
    pub unsafe fn shl<T: Copy>(this: *mut Self, value: *const T) -> *mut Self
    where
        Message: gtest_message::Shl<T>,
    {
        {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Self::append_message(this, <Message as gtest_message::Shl<T>>::shl(t.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy>(this: *mut Self, value: *const T) -> *mut Self
    where
        *mut basic_ostream: PrintOpcode<*const T>,
    {
        {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Self::append_message(this, Message::shl_3::<*const T>(t.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn from_bool(success: bool) -> Self { Self { success, message: UniquePtrStringBasicString::new() } }

    /// Returns true if and only if the assertion succeeded.
    /// NOLINT
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).success }

    /// Returns the text streamed into this AssertionResult. Test assertions
    /// use it when they fail (i.e., the predicate's outcome doesn't match the
    /// assertion's expectation). When nothing has been streamed into the
    /// object, returns an empty string.
    #[inline]
    pub unsafe fn message(this: *const Self) -> *const i8 {
        if !eq_unique_ptr::<basic_string<i8>, default_delete<basic_string<i8>>>(
            (*this).message,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            <basic_string<i8>>::c_str((*this).message.arrow())
        } else {
            rt::EMPTY.as_ptr()
        }
    }

    /// Deprecated; please use message() instead.
    #[inline]
    pub unsafe fn failure_message(this: *const Self) -> *const i8 { Self::message(this) }

    #[inline]
    pub unsafe fn shl_str(this: *mut Self, value: *const *const i8) -> *mut Self {
        {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Self::append_message(this, Message::shl_i8_const(t.live(), *value));
        }
        this
    }

    #[inline]
    pub unsafe fn shl_i32(this: *mut Self, value: *const *const i32) -> *mut Self {
        {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Self::append_message(this, Message::shl_i32(t.live(), *value));
        }
        this
    }

    #[inline]
    pub unsafe fn shl_f64(this: *mut Self, value: *const f64) -> *mut Self {
        {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Self::append_message(this, Message::shl::<f64>(t.live(), *value));
        }
        this
    }

    #[inline]
    pub unsafe fn shl_wstring(this: *mut Self, value: *const BasicStringI32) -> *mut Self {
        {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Self::append_message(this, Message::shl_wstring(t.live(), value));
        }
        this
    }

    /// Appends the contents of message to message.
    #[inline]
    pub unsafe fn append_message(this: *mut Self, a_message: *const Message) {
        if eq_unique_ptr::<basic_string<i8>, default_delete<basic_string<i8>>>(
            (*this).message,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            UniquePtrStringBasicString::assign_move_unique_ptr_move(
                &raw mut (*this).message,
                &mut rt::scoped(make_unique_2::<basic_string<i8>>()).0,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::append_i8(
                (*this).message.arrow(),
                <basic_string<i8>>::c_str({
                    Message::get_string(t.p(), a_message);
                    t.live()
                }),
            );
        }
    }
}

impl rt::Destroy for AssertionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertionResult) { AssertionResult::destroy(this) }
}

pub trait Shl<T>: Sized {
    unsafe fn shl(this: *mut AssertionResult, value: *const T) -> *mut AssertionResult;
}

pub trait Shl_2<T, T_2>: Sized {
    unsafe fn shl(this: *mut AssertionResult, value: *const T_2) -> *mut AssertionResult;
}

impl<const N: usize> Shl<[i8; N]> for AssertionResult {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, value: *const [i8; N]) -> *mut Self { AssertionResult::shl::<[i8; N]>(this, value) }
}

impl Shl<basic_string<i8>> for AssertionResult {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, value: *const basic_string<i8>) -> *mut Self {
        AssertionResult::shl::<basic_string<i8>>(this, value)
    }
}

impl Shl_2<i8, *const i8> for AssertionResult {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, value: *const *const i8) -> *mut Self { AssertionResult::shl_str(this, value) }
}

impl Shl_2<i32, *const i32> for AssertionResult {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, value: *const *const i32) -> *mut Self { AssertionResult::shl_i32(this, value) }
}

impl Shl<BasicStringI32> for AssertionResult {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, value: *const BasicStringI32) -> *mut Self {
        AssertionResult::shl_wstring(this, value)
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

impl AssertionResultExpectation {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AssertionResult::destroy(&raw mut (*this).assertion_result); }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        let converted = AssertionResult::to_bool(&raw const (*this).assertion_result);
        converted == (*this).expected_result
    }
}

impl rt::Destroy for AssertionResultExpectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertionResultExpectation) { AssertionResultExpectation::destroy(this) }
}
