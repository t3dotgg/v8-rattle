// Copyright 2015 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/src/re.h

use crate::lib::regex::{extended, match_default, regex};
use crate::lib::string::basic_string;
use crate::test_::benchmarks::cpp::copies::lib::regex::regex_search_char_traits_i8_723e;

// clang-format on

/// A wrapper around the POSIX regular expression API that provides automatic
/// cleanup
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regex {
    pub init_: bool,
    // Underlying regular expression object
    pub re_: regex,
}

impl rt::Destroy for Regex {
    #[inline(always)]
    unsafe fn destroy(this: *mut Regex) { Regex::dtor(this) }
}

impl Regex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).init_ = false;
        regex::ctor(&raw mut (*this).re_);
    }

    /// Compile a regular expression matcher from spec.  Returns true on success.
    ///
    /// On failure (and if error is not nullptr), error is populated with a human
    /// readable error message if an error occurs.
    #[inline]
    pub unsafe fn Init(this: *mut Self, spec_: *const basic_string<i8>, error: *mut basic_string<i8>) -> bool {
        {
            rt::temp!(t_1, regex);
            regex::ctor_char_traits_i8_allocator_i8(t_1.p(), spec_, extended);
            regex::op_assign(&raw mut (*this).re_, t_1.live());
        }
        (*this).init_ = true;
        (*this).init_
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { regex::dtor(&raw mut (*this).re_); }

    /// Returns whether str matches the compiled regular expression.
    #[inline]
    pub unsafe fn Match(this: *mut Self, str_: *const basic_string<i8>) -> bool {
        if !(*this).init_ {
            return false;
        }
        regex_search_char_traits_i8_723e(str_, &raw const (*this).re_, match_default)
    }
}
