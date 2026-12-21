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

use crate::lib::regex::{EXTENDED, MATCH_DEFAULT, regex};
use crate::lib::string::string;
use crate::test_::benchmarks::cpp::copies::lib::regex::regex_search;
use rt::{Place as _, Ptr, Text as _};

// clang-format on

/// A wrapper around the POSIX regular expression API that provides automatic
/// cleanup
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regex {
    pub init: bool,
    // Underlying regular expression object
    pub re: regex,
}

impl Regex {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().init = false;
        self.re.construct();
    }
}

impl rt::Destroy for Regex {
    #[inline(always)]
    unsafe fn destroy(this: *mut Regex) { Regex::destroy(&*this) }
}

impl Regex {
    /// Compile a regular expression matcher from spec.  Returns true on success.
    ///
    /// On failure (and if error is not nullptr), error is populated with a human
    /// readable error message if an error occurs.
    #[inline]
    pub unsafe fn init(&self, spec_: Ptr<string>, error: Ptr<string>) -> bool {
        {
            rt::object!(t = regex::construct_with_string(spec_, EXTENDED));
            self.re.assign_move(t);
        }
        self.m().init = true;
        self.init
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.re.destroy(); }

    /// Returns whether str matches the compiled regular expression.
    #[inline]
    pub unsafe fn match_(&self, str_: Ptr<string>) -> bool {
        if !self.init {
            return false;
        }
        regex_search(str_, self.re.p(), MATCH_DEFAULT)
    }
}
