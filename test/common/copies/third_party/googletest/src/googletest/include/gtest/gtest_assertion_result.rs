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

use crate::lib::memory::unique_ptr;
use crate::lib::string::wstring;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use rt::{Place as _, Ptr, Text as _};

impl AssertionResult {
    /// Similar to the mutable overload, but for cases where mutability is
    /// unnecessary or problematic (e.g., bitfields).
    #[inline]
    pub unsafe fn from_bool(success: bool) -> Self { Self { success, message: unique_ptr::new() } }

    /// Streams a custom failure message into this object.
    #[inline]
    pub unsafe fn shl_i32(&self, value: Ptr<Ptr<i32>>) -> Ptr<Self> {
        {
            rt::object!(t = Message::construct());
            self.append_message(t.shl_i32(*value));
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl_wstring(&self, value: Ptr<wstring>) -> Ptr<Self> {
        {
            rt::object!(t = Message::construct());
            self.append_message(t.shl_wstring(value));
        }
        self.p()
    }
}
