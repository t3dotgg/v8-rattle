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

use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::string::{string, wstring};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;

impl AssertionResult {
    /// Similar to the mutable overload, but for cases where mutability is
    /// unnecessary or problematic (e.g., bitfields).
    #[inline]
    pub unsafe fn from_bool(success: bool) -> Self {
        Self { success, message: unique_ptr::<string, default_delete<string>>::new() }
    }

    /// Streams a custom failure message into this object.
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
    pub unsafe fn shl_wstring(this: *mut Self, value: *const wstring) -> *mut Self {
        {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Self::append_message(this, Message::shl_wstring(t.live(), value));
        }
        this
    }
}
