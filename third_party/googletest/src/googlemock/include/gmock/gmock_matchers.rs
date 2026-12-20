// Copyright 2007, Google Inc.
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
// From third_party/googletest/src/googlemock/include/gmock/gmock-matchers.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::vector_i8;
use crate::test_::common::copies::lib::__vector::vector::vector_b99f;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatchResultListener;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String_;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::FloatingEqMatcher_f64;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MakePolymorphicMatcher_IsNullMatcher, PolymorphicMatcher_IsNullMatcher,
};

// A match result listener that stores the explanation in a string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringMatchResultListener {
    pub base: MatchResultListener,
    pub ss_: stringstream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringMatchResultListener_vtable {
    pub destroy: unsafe fn(*mut StringMatchResultListener),
    pub delete: unsafe fn(*mut StringMatchResultListener),
}

impl rt::Destroy for StringMatchResultListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringMatchResultListener) { StringMatchResultListener::dtor(this) }
}

pub static StringMatchResultListener_VTABLE: rt::Const<(rt::VTable<StringMatchResultListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringMatchResultListener_vtable {
            destroy: StringMatchResultListener::dtor,
            delete: |p0| unsafe {
                StringMatchResultListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl StringMatchResultListener {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StringMatchResultListener_VTABLE.0.0.slots as *const rt::Table;
        stringstream::dtor(&raw mut (*this).ss_);
        MatchResultListener::dtor(this as *mut MatchResultListener);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).base.vptr = &raw const StringMatchResultListener_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut MatchResultListener) =
            MatchResultListener::new((&raw mut (*this).ss_ as *mut u8).add(16) as *mut ostream);
        (*this).base.vptr = &raw const StringMatchResultListener_VTABLE.0.0.slots as *const rt::Table;
        stringstream::ctor(&raw mut (*this).ss_);
    }

    // Returns the explanation accumulated so far.
    #[inline]
    pub unsafe fn str_(ret: *mut string, this: *const Self) { stringstream::str__const(ret, &raw const (*this).ss_); }
}

// If the explanation is not empty, prints it to the ostream.
#[inline]
pub unsafe fn PrintIfNotEmpty(explanation: *const string, os: *mut ostream) {
    if !string::empty(explanation) && !os.is_null() {
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()), explanation);
    }
}

// The base case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TuplePrefix_0 {
    pub _empty: u8,
}

// Implements _, a matcher that matches any value of any
// type.  This is a polymorphic matcher, so we need a template type
// conversion operator to make it appearing as a Matcher<T> for any
// type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnythingMatcher {
    pub _empty: u8,
}

impl AnythingMatcher {
    #[inline]
    pub unsafe fn DescribeTo(self, os: *mut ostream) { op_shl_char_traits_i8_i8_ptr(os, c"is anything".as_ptr()); }

    #[inline]
    pub unsafe fn DescribeNegationTo(self, os: *mut ostream) {
        // This is mostly for completeness' sake, as it's not very useful
        // to write Not(A<bool>()).  However we cannot completely rule out
        // such a possibility, and it doesn't hurt to be prepared.
        op_shl_char_traits_i8_i8_ptr(os, c"never matches".as_ptr());
    }
}

// Implements the polymorphic IsNull() matcher, which matches any raw or smart
// pointer that is NULL.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNullMatcher {
    pub _empty: u8,
}

impl IsNullMatcher {
    #[inline]
    pub unsafe fn DescribeTo(self, os: *mut ostream) { op_shl_char_traits_i8_i8_ptr(os, c"is NULL".as_ptr()); }

    #[inline]
    pub unsafe fn DescribeNegationTo(self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"isn't NULL".as_ptr());
    }
}

// Polymorphic helper functions for narrow and wide string matchers.
#[inline]
pub unsafe fn CaseInsensitiveCStringEquals(lhs: *const i8, rhs: *const i8) -> bool {
    String_::CaseInsensitiveCStringEquals(lhs, rhs)
}

// Connectivity matrix of (elements X matchers), in element-major order.
// Initially, there are no edges.
// Use NextGraph() to iterate over all possible edge configurations.
// Use Randomize() to generate a random edge configuration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchMatrix {
    pub num_elements_: usize,
    pub num_matchers_: usize,
    // Each element is a char interpreted as bool. They are stored as a
    // flattened array in lhs-major order, use 'SpaceIndex()' to translate
    // a (ilhs, irhs) matrix coordinate into an offset.
    pub matched_: vector_i8,
}

impl rt::Destroy for MatchMatrix {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatchMatrix) { MatchMatrix::dtor(this) }
}

impl MatchMatrix {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i8::dtor(&raw mut (*this).matched_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_elements: usize, num_matchers: usize) {
        (*this).num_elements_ = num_elements;
        (*this).num_matchers_ = num_matchers;
        vector_i8::ctor_i8_ref(
            &raw mut (*this).matched_,
            (*this).num_elements_.wrapping_mul((*this).num_matchers_),
            &0,
        );
    }

    #[inline]
    pub unsafe fn LhsSize(this: *const Self) -> usize { (*this).num_elements_ }

    #[inline]
    pub unsafe fn RhsSize(this: *const Self) -> usize { (*this).num_matchers_ }

    #[inline]
    pub unsafe fn HasEdge(this: *const Self, ilhs: usize, irhs: usize) -> bool {
        *vector_i8::op_index_const(&raw const (*this).matched_, Self::SpaceIndex(this, ilhs, irhs)) == 1
    }

    #[inline]
    pub unsafe fn SetEdge(this: *mut Self, ilhs: usize, irhs: usize, b: bool) {
        *vector_i8::op_index(&raw mut (*this).matched_, Self::SpaceIndex(this, ilhs, irhs)) =
            if b { 1i32 } else { 0i32 } as i8;
    }

    #[inline]
    pub unsafe fn SpaceIndex(this: *const Self, ilhs: usize, irhs: usize) -> usize {
        ilhs.wrapping_mul((*this).num_matchers_).wrapping_add(irhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedMatcherRequire {
    pub _empty: u8,
}

pub type UnorderedMatcherRequire_Flags = u32;
impl UnorderedMatcherRequire {
    pub const Superset: UnorderedMatcherRequire_Flags = 1 << 0;
    pub const Subset: UnorderedMatcherRequire_Flags = 1 << 1;
    pub const ExactMatch: UnorderedMatcherRequire_Flags =
        UnorderedMatcherRequire::Superset | UnorderedMatcherRequire::Subset;
}

// Untyped base class for implementing UnorderedElementsAre.  By
// putting logic that's not specific to the element type here, we
// reduce binary bloat and increase compilation speed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImplBase {
    pub match_flags_: UnorderedMatcherRequire_Flags,
    pub matcher_describers_: vector_b99f,
}

impl UnorderedElementsAreMatcherImplBase {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_b99f::dtor(&raw mut (*this).matcher_describers_); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(matcher_flags: UnorderedMatcherRequire_Flags) -> Self {
        Self { match_flags_: matcher_flags, matcher_describers_: vector_b99f::new() }
    }

    #[inline]
    pub unsafe fn matcher_describers(this: *mut Self) -> *mut vector_b99f { &raw mut (*this).matcher_describers_ }

    #[inline]
    pub unsafe fn Elements(ret: *mut Message, n: usize) {
        *ret = {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Message::new(Message::op_shl_const_i8(
                Message::testing_op_shl_i8_array_i8_array_ref_132_5c52a(
                    Message::op_shl_usize(t_1.live(), n),
                    c" element".as_ptr() as *const [i8; 9],
                ),
                if n == 1 { rt::EMPTY.as_ptr() } else { c"s".as_ptr() },
            ))
        };
    }

    #[inline]
    pub unsafe fn match_flags(this: *const Self) -> UnorderedMatcherRequire_Flags { (*this).match_flags_ }
}

// _ is a matcher that matches anything of any type.
//
// This definition is fine as:
//
//   1. The C++ standard permits using the name _ in a namespace that
//      is not the global namespace or ::std.
//   2. The AnythingMatcher class has no data member or constructor,
//      so it's OK to create global variables of this type.
//   3. c-style has approved of using _ in this case.
pub const unused_: AnythingMatcher = AnythingMatcher { _empty: 0 };

pub static unused__: rt::Const<AnythingMatcher> = rt::Const::new(unused_);

// Creates a polymorphic matcher that matches any NULL pointer.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn IsNull() -> PolymorphicMatcher_IsNullMatcher {
    MakePolymorphicMatcher_IsNullMatcher(rt::zeroed!(IsNullMatcher))
}

// Creates a matcher that matches any double argument approximately
// equal to rhs, where two NANs are considered unequal.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn DoubleEq(rhs: f64) -> FloatingEqMatcher_f64 { FloatingEqMatcher_f64::new(rhs, false) }

// Creates a matcher that matches any double argument approximately
// equal to rhs, including NaN values when rhs is NaN.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn NanSensitiveDoubleEq(rhs: f64) -> FloatingEqMatcher_f64 { FloatingEqMatcher_f64::new(rhs, true) }
