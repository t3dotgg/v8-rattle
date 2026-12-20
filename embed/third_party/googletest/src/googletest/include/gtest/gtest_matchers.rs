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
// From third_party/googletest/src/googletest/include/gtest/gtest-matchers.h
// What libv8.so has in another form than third_party/googletest/src/googletest/include/gtest/gtest_matchers.rs, or alone.

use super::*;

impl<Rhs: Copy> ComparisonBase<Rhs> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream)
    where
        Rhs: PrintTo<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".as_ptr());
        universal_print_2::<_, UniversalPrinter<Rhs>>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream)
    where
        Rhs: PrintTo<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".as_ptr());
        universal_print_2::<_, UniversalPrinter<Rhs>>((*this).rhs, os);
    }
}
