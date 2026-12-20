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

use crate::lib::regex::{EXTENDED, MATCH_DEFAULT, basic_regex};
use crate::lib::string::basic_string;
use crate::test_::benchmarks::cpp::copies::lib::regex::regex_search;

// clang-format on

/// A wrapper around the POSIX regular expression API that provides automatic
/// cleanup
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regex {
    pub init: bool,
    // Underlying regular expression object
    pub re: basic_regex,
}

impl Regex {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).init = false;
        basic_regex::construct(&raw mut (*this).re);
    }
}

impl rt::Destroy for Regex {
    #[inline(always)]
    unsafe fn destroy(this: *mut Regex) { Regex::destroy(this) }
}

impl Regex {
    /// Compile a regular expression matcher from spec.  Returns true on success.
    ///
    /// On failure (and if error is not nullptr), error is populated with a human
    /// readable error message if an error occurs.
    #[inline]
    pub unsafe fn init(this: *mut Self, spec_: *const basic_string<i8>, error: *mut basic_string<i8>) -> bool {
        {
            rt::temp!(t, basic_regex);
            basic_regex::construct_with_p_string(t.p(), spec_, EXTENDED);
            basic_regex::assign_move(&raw mut (*this).re, t.live());
        }
        (*this).init = true;
        (*this).init
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { basic_regex::destroy(&raw mut (*this).re); }

    /// Returns whether str matches the compiled regular expression.
    #[inline]
    pub unsafe fn match_(this: *mut Self, str_: *const basic_string<i8>) -> bool {
        if !(*this).init {
            return false;
        }
        regex_search(str_, &raw const (*this).re, MATCH_DEFAULT)
    }
}
