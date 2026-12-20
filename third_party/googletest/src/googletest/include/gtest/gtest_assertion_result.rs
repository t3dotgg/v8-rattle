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

#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::ShlStr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, eq_unique_ptr, make_unique, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ostream::ostream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::{string, wstring};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::operator::PrintOpcode;

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionResult {
    /// Stores result of the assertion predicate.
    pub success: bool,
    /// Stores the message describing the condition in case the expectation
    /// construct is not satisfied with the predicate's outcome.
    /// Referenced via a pointer to avoid taking too much stack frame space
    /// with test assertions.
    pub message: unique_ptr<string, default_delete<string>>,
}

#[cfg(feature = "testing")]
impl AssertionResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<string, default_delete<string>>::destroy_2::<()>(&raw mut (*this).message);
    }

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
        Self { success: <T as ToBool>::to_bool(success), message: unique_ptr::<string, default_delete<string>>::new() }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_unique_ptr_ref<T: Copy>(success: unique_ptr<T, default_delete<T>>) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::<string, default_delete<string>>::new() }
    }

    /// Similar to the mutable overload, but for cases where mutability is
    /// unnecessary or problematic (e.g., bitfields).
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_2<T: Copy>(success: *mut T) -> Self {
        Self { success: !success.is_null(), message: unique_ptr::<string, default_delete<string>>::new() }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_ptr<T: Copy>(success: *const T) -> Self {
        Self { success: !success.is_null(), message: unique_ptr::<string, default_delete<string>>::new() }
    }

    /// Streams a custom failure message into this object.
    #[inline]
    pub unsafe fn shl<T: Copy>(this: *mut Self, value: *const T) -> *mut Self
    where
        Message: Shl<T>,
    {
        {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Self::append_message(this, <Message as Shl<T>>::shl(t.live(), value));
        }
        this
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy>(this: *mut Self, value: *const T) -> *mut Self
    where
        *mut ostream: PrintOpcode<*const T>,
    {
        {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Self::append_message(this, Message::shl_2::<*const T>(t.live(), value));
        }
        this
    }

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
        if !eq_unique_ptr::<string, default_delete<string>>((*this).message, std::ptr::null_mut::<rt::c_void>()) {
            string::c_str((*this).message.arrow())
        } else {
            rt::EMPTY.as_ptr()
        }
    }

    /// Deprecated; please use message() instead.
    #[inline]
    pub unsafe fn failure_message(this: *const Self) -> *const i8 { Self::message(this) }

    /// Appends the contents of message to message.
    #[inline]
    pub unsafe fn append_message(this: *mut Self, a_message: *const Message) {
        if eq_unique_ptr::<string, default_delete<string>>((*this).message, std::ptr::null_mut::<rt::c_void>()) {
            unique_ptr::<string, default_delete<string>>::assign_move_unique_ptr(
                &raw mut (*this).message,
                &mut rt::scoped(make_unique::<string, unique_ptr<string, default_delete<string>>>(string::new())).0,
            );
        }
        {
            rt::temp!(t, string);
            string::append_i8(
                (*this).message.arrow(),
                string::c_str({
                    Message::get_string(t.p(), a_message);
                    t.live()
                }),
            );
        }
    }
}

#[cfg(feature = "testing")]
impl rt::Destroy for AssertionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertionResult) { AssertionResult::destroy(this) }
}

pub trait ToBool: Sized {
    unsafe fn to_bool(this: *const Self) -> bool;
}

#[cfg(feature = "testing")]
pub trait Shl<T>: Sized {
    unsafe fn shl(this: *mut Message, val: *const T) -> *mut Message;
}

#[cfg(feature = "testing")]
impl<const N: usize> gtest::Shl<[i8; N]> for AssertionResult {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, value: *const [i8; N]) -> *mut Self { AssertionResult::shl::<[i8; N]>(this, value) }
}

#[cfg(feature = "testing")]
rt::forward!(AssertionResult as gtest::Shl<string>: shl(this: *mut Self, value: *const string) -> *mut Self = Self::shl::<string>);
#[cfg(feature = "testing")]
rt::forward!(AssertionResult as ShlStr<i8, *const i8>: shl(this: *mut Self, value: *const *const i8) -> *mut Self = Self::shl_str);
#[cfg(feature = "testing")]
rt::forward!(AssertionResult as ShlStr<i32, *const i32>: shl(this: *mut Self, value: *const *const i32) -> *mut Self = Self::shl_i32);
#[cfg(feature = "testing")]
rt::forward!(AssertionResult as gtest::Shl<wstring>: shl(this: *mut Self, value: *const wstring) -> *mut Self = Self::shl_wstring);

/// A pair containing the result that an assertion is evaluating, and the
/// expected result (true, false).
///
/// Contains a conversion operator that indicates whether the two match.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionResultExpectation {
    pub assertion_result: AssertionResult,
    pub expected_result: bool,
}

#[cfg(feature = "testing")]
impl AssertionResultExpectation {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AssertionResult::destroy(&raw mut (*this).assertion_result); }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        let converted = AssertionResult::to_bool(&raw const (*this).assertion_result);
        converted == (*this).expected_result
    }
}

#[cfg(feature = "testing")]
impl rt::Destroy for AssertionResultExpectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertionResultExpectation) { AssertionResultExpectation::destroy(this) }
}
