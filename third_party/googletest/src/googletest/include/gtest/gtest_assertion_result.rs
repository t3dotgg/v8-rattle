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

use rt::{Place as _, Text as _};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, eq_unique_ptr, make_unique, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ostream::ostream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::operator::OpShl;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::swiss_hash_table_helpers::BitMask;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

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
    pub unsafe fn destroy(&self) { self.message.destroy::<(), (), (), ()>(); }

    /// Used in the EXPECT_TRUE/FALSE(bool_expression).
    ///
    /// T must be contextually convertible to bool.
    ///
    /// The second parameter prevents this overload from being considered if
    /// the argument is implicitly convertible to AssertionResult. In that case
    /// we want AssertionResult's copy constructor to be used.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_basic_cross_thread_persistent<T: Copy, U: Copy>(
        success: Ptr<BasicCrossThreadPersistent<T, U>>,
    ) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::new() }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_g_ced<T: Copy, U: Copy>(success: Ptr<BasicMember<GCed, T, U>>) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::new() }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new<T: Copy, U: Copy>(success: Ptr<BasicPersistent<T, U>>) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::new() }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_unique_ptr<T: Copy>(success: unique_ptr<T, default_delete<T>>) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::new() }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_bit_mask<T: Copy, const N: i32, const M: i32>(success: BitMask<T, N, M>) -> Self
    where
        BitMask<T, N, M>: ToBool,
    {
        Self { success: <BitMask<T, N, M> as ToBool>::to_bool(&success), message: unique_ptr::new() }
    }

    /// Similar to the mutable overload, but for cases where mutability is
    /// unnecessary or problematic (e.g., bitfields).
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_2<T: Copy>(success: Ptr<T>) -> Self {
        Self { success: !success.is_null(), message: unique_ptr::new() }
    }

    /// Streams a custom failure message into this object.
    #[inline]
    pub unsafe fn shl<T: Copy>(&self, value: Ptr<T>) -> Ptr<Self>
    where
        Message: ShlI8<T>,
    {
        {
            rt::object!(t = Message::construct());
            self.append_message(<Message as ShlI8<T>>::shl(&t, value));
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy, U: Copy>(&self, value: Ptr<T>) -> Ptr<Self>
    where
        Message: Shl<T, U>,
    {
        {
            rt::object!(t = Message::construct());
            self.append_message(<Message as Shl<T, U>>::shl(&t, *value));
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl_3<T: Copy>(&self, value: Ptr<T>) -> Ptr<Self>
    where
        Ptr<ostream>: OpShl<Ptr<T>>,
    {
        {
            rt::object!(t = Message::construct());
            self.append_message(t.shl_2(value));
        }
        self.p()
    }

    /// Returns true if and only if the assertion succeeded.
    /// NOLINT
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.success }

    /// Returns the text streamed into this AssertionResult. Test assertions
    /// use it when they fail (i.e., the predicate's outcome doesn't match the
    /// assertion's expectation). When nothing has been streamed into the
    /// object, returns an empty string.
    #[inline]
    pub unsafe fn message(&self) -> Ptr<i8> {
        if !eq_unique_ptr(self.message, Ptr::null()) { self.message.c_str() } else { Ptr::new(rt::EMPTY.as_ptr()) }
    }

    /// Deprecated; please use message() instead.
    #[inline]
    pub unsafe fn failure_message(&self) -> Ptr<i8> { self.message() }

    /// Appends the contents of message to message.
    #[inline]
    pub unsafe fn append_message(&self, a_message: Ptr<Message>) {
        if eq_unique_ptr(self.message, Ptr::null()) {
            self.message.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<string, default_delete<string>>>(string::new())).0,
            ));
        }
        rt::temp!(t, string);
        self.message.append_i8(
            ({
                a_message.get_string(t.p());
                t.live()
            })
            .c_str(),
        );
    }
}

#[cfg(feature = "testing")]
impl rt::Destroy for AssertionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertionResult) { AssertionResult::destroy(&*this) }
}

pub trait ToBool: Sized {
    unsafe fn to_bool(&self) -> bool;
}

#[cfg(feature = "testing")]
pub trait ShlI8<T>: Sized {
    unsafe fn shl(&self, val: Ptr<T>) -> Ptr<Message>;
}

#[cfg(feature = "testing")]
pub trait Shl<T, T_2>: Sized {
    unsafe fn shl(&self, val: T) -> Ptr<Message>;
}

#[cfg(feature = "testing")]
rt::forward!(AssertionResult as gtest::Shl<Ptr<i8>>: shl(&self, value: Ptr<Ptr<i8>>) -> Ptr<AssertionResult> = Self::shl_2::<Ptr<i8>, i8>);
#[cfg(feature = "testing")]
rt::forward!(AssertionResult as gtest::Shl<f64>: shl(&self, value: Ptr<f64>) -> Ptr<AssertionResult> = Self::shl_2::<f64, f64>);
#[cfg(feature = "testing")]
rt::forward!(AssertionResult as gtest::Shl<Ptr<i32>>: shl(&self, value: Ptr<Ptr<i32>>) -> Ptr<AssertionResult> = Self::shl_i32);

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
    pub unsafe fn destroy(&self) { self.assertion_result.destroy(); }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool {
        let converted = self.assertion_result.to_bool();
        converted == self.expected_result
    }
}

#[cfg(feature = "testing")]
impl rt::Destroy for AssertionResultExpectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertionResultExpectation) { AssertionResultExpectation::destroy(&*this) }
}
