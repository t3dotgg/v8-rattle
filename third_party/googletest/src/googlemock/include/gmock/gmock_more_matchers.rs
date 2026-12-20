// Copyright 2013, Google Inc.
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
// From third_party/googletest/src/googlemock/include/gmock/gmock-more-matchers.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::unordered_set::unordered_set_string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MakePolymorphicMatcher_IsEmptyMatcher, PolymorphicMatcher_IsEmptyMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatchResultListener;

// Implements the polymorphic IsEmpty matcher, which
// can be used as a Matcher<T> as long as T is either a container that defines
// empty() and size() (e.g. std::vector or std::string), or a C-style string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsEmptyMatcher {
    pub _empty: u8,
}

impl IsEmptyMatcher {
    // Matches anything that defines empty() and size().
    #[inline]
    pub unsafe fn MatchAndExplain_unordered_set_string(
        self,
        c: *const unordered_set_string,
        listener: *mut MatchResultListener,
    ) -> bool {
        if unordered_set_string::empty(c) {
            return true;
        }
        MatchResultListener::op_shl_usize(
            MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_47c9e(
                listener,
                c"whose size is ".as_ptr() as *const [i8; 15],
            ),
            &unordered_set_string::size(c),
        );
        false
    }

    // Describes what this matcher matches.
    #[inline]
    pub unsafe fn DescribeTo(self, os: *mut ostream) { op_shl_char_traits_i8_i8_ptr(os, c"is empty".as_ptr()); }

    #[inline]
    pub unsafe fn DescribeNegationTo(self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"isn't empty".as_ptr());
    }
}

// Creates a polymorphic matcher that matches an empty container or C-style
// string. The container must support both size() and empty(), which all
// STL-like containers provide.
#[inline]
pub unsafe fn IsEmpty() -> PolymorphicMatcher_IsEmptyMatcher {
    MakePolymorphicMatcher_IsEmptyMatcher(rt::zeroed!(IsEmptyMatcher))
}
