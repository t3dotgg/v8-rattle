// Copyright 2022 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: log/internal/log_message.h
// -----------------------------------------------------------------------------
//
// This file declares `class absl::log_internal::LogMessage`. This class more or
// less represents a particular log message. LOG/CHECK macros create a temporary
// instance of `LogMessage` and then stream values to it.  At the end of the
// LOG/CHECK statement, the LogMessage is voidified by operator&&, and `Flush()`
// directs the message to the registered log sinks.  Heap-allocation of
// `LogMessage` is unsupported.  Construction outside of a `LOG` macro is
// unsupported.
//
// From third_party/abseil-cpp/absl/log/internal/log_message.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_char_traits_i8_u8, ostream};
use crate::imports::{
    CopyToEncodedBuffer_0, CopyToEncodedBuffer_1, ctor_LogMessageData_ref, log_internal_dtor_10c3a,
    log_internal_dtor_bae53, log_internal_dtor_fa215, stream,
};
use crate::lib::__filesystem::path::{op_shl_i8_char_traits_i8, path};
use crate::lib::__memory::unique_ptr::unique_ptr_LogMessageData;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::internal::errno_saver::ErrnoSaver;
use crate::lib::third_party::abseil_cpp::absl::log::internal::nullguard::{
    NullGuard, NullGuard_const_i8_ptr, NullGuard_i8_ptr,
};
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::opaque::LogMessage_LogMessageData;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::time::time::absl_AbslStringify_StringifySink_StringifySink_ref_Duration_714_ff222;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::AbslStringify_StringifySink;
use crate::third_party::abseil_cpp::absl::status::status::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessage {
    /// This should be the first data member so that its initializer captures errno
    /// before any other initializers alter it (e.g. with calls to new) and so that
    /// no other destructors run afterward an alter it (e.g. with calls to delete).
    pub errno_saver_: ErrnoSaver,
    /// We keep the data in a separate struct so that each instance of `LogMessage`
    /// uses less stack space.
    pub data_: unique_ptr_LogMessageData,
}

impl rt::Destroy for LogMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogMessage) { log_internal_dtor_bae53(this) }
}

impl LogMessage {
    /// Don't call this method from outside this library.
    #[inline]
    pub unsafe fn InternalStream(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn op_shl(this: *mut Self, v: u8) -> *mut Self { Self::op_shl_u8(this, &raw const v) }

    #[inline]
    pub unsafe fn op_shl_i32(this: *mut Self, v: i32) -> *mut Self { Self::op_shl_i32_i32_ref_350(this, &raw const v) }

    #[inline]
    pub unsafe fn op_shl_isize(this: *mut Self, v: isize) -> *mut Self {
        Self::op_shl_isize_isize_ref_350(this, &raw const v)
    }

    #[inline]
    pub unsafe fn op_shl_u16(this: *mut Self, v: u16) -> *mut Self { Self::op_shl_u16_u16_ref_350(this, &raw const v) }

    #[inline]
    pub unsafe fn op_shl_usize(this: *mut Self, v: usize) -> *mut Self {
        Self::op_shl_usize_usize_ref_350(this, &raw const v)
    }
}

/// This streambuf writes directly into the structured logging buffer so that
/// arbitrary types can be encoded as string data (using
/// `operator<<(std::ostream &, ...)` without any extra allocation or copying.
/// Space is reserved before the data to store the length field, which is
/// filled in by `~OstreamView`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessage_OstreamView {
    pub base: streambuf,
    pub data_: *mut LogMessage_LogMessageData,
    pub encoded_remaining_copy_: Span<i8, *mut i8>,
    pub message_start_: Span<i8, *mut i8>,
    pub string_start_: Span<i8, *mut i8>,
}

impl rt::Destroy for LogMessage_OstreamView {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogMessage_OstreamView) { log_internal_dtor_10c3a(this) }
}

/// Helper class so that `AbslStringify()` can modify the LogMessage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringifySink {
    pub message_: *mut LogMessage,
}

impl StringifySink {
    #[inline]
    pub unsafe fn new(message: *mut LogMessage) -> Self { Self { message_: message } }

    #[inline]
    pub unsafe fn Append(this: *mut Self, v: basic_string_view<i8, char_traits_i8>) {
        CopyToEncodedBuffer_1((*this).message_, v);
    }
}

impl LogMessage {
    // `wchar_t[SIZE]` is handled by `operator<< <const wchar_t*>`.

    /// Types that support `AbslStringify()` are serialized that way.
    /// Types that don't support `AbslStringify()` but do support streaming into a
    /// `std::ostream&` are serialized that way.
    /// Note: the following is declared `ABSL_ATTRIBUTE_NOINLINE`
    #[inline(never)]
    pub unsafe fn op_shl_Duration(this: *mut Self, v: Duration) -> *mut Self {
        let mut sink = StringifySink::new(this);
        // Replace with public API.
        absl_AbslStringify_StringifySink_StringifySink_ref_Duration_714_ff222(&raw mut sink, v);
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_Status(this: *mut Self, v: *const Status) -> *mut Self {
        let mut sink = StringifySink::new(this);
        // Replace with public API.
        AbslStringify_StringifySink(&raw mut sink, v);
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_i8_ptr(this: *mut Self, v: *const *mut i8) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            op_shl_char_traits_i8_i8_ptr(stream(view), NullGuard_i8_ptr::Guard(*v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_const_i8_ptr(this: *mut Self, v: *const *const i8) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            op_shl_char_traits_i8_i8_ptr(stream(view), NullGuard_const_i8_ptr::Guard(*v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_i32_i32_ref_350(this: *mut Self, v: *const i32) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            ostream::op_shl_i32(stream(view), *NullGuard::<i32>::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_isize_isize_ref_350(this: *mut Self, v: *const isize) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            ostream::op_shl_isize(stream(view), *NullGuard::<isize>::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_T(this: *mut Self, v: *const u32) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            ostream::op_shl_i32(stream(view), *NullGuard::<u32>::Guard(v) as i32);
        }
        this
    }

    /// Literal strings.  This allows us to record C string literals as literals in
    /// the logging.proto.Value.
    ///
    /// Allow this overload to be inlined to prevent generating instantiations of
    /// this template for every value of `SIZE` encountered in each source code
    /// file. That significantly increases linker input sizes. Inlining is cheap
    /// because the argument to this overload is almost always a string literal so
    /// the call to `strlen` can be replaced at compile time. The overloads for
    /// `char[]`/`wchar_t[]` below should not be inlined. The compiler typically
    /// does not have the string at compile time and cannot replace the call to
    /// `strlen` so inlining it increases the binary size. See the discussion on
    /// cl/107527369.
    pub unsafe fn op_shl_i8_array_ref<const N: usize>(this: *mut Self, buf: *const [i8; N]) -> *mut Self {
        CopyToEncodedBuffer_0(this, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_path(this: *mut Self, v: *const path) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            op_shl_i8_char_traits_i8(stream(view), NullGuard::<path>::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_string_ptr(this: *mut Self, v: *const *mut basic_string<i8>) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            ostream::op_shl_void_ptr(stream(view), *NullGuard::<*mut basic_string<i8>>::Guard(v) as *const rt::c_void);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_u8(this: *mut Self, v: *const u8) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            op_shl_char_traits_i8_u8(stream(view), *NullGuard::<u8>::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_usize_usize_ref_350(this: *mut Self, v: *const usize) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            ostream::op_shl_usize(stream(view), *NullGuard::<usize>::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_u16_u16_ref_350(this: *mut Self, v: *const u16) -> *mut Self {
        {
            rt::local!(view, LogMessage_OstreamView);
            ctor_LogMessageData_ref(view, (*this).data_.op_deref());
            let _view = rt::guard(view);
            ostream::op_shl_u16(stream(view), *NullGuard::<u16>::Guard(v));
        }
        this
    }
}

/// `LogMessageFatal` ensures the process will exit in failure after logging this
/// message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessageFatal {
    pub base: LogMessage,
}

impl rt::Destroy for LogMessageFatal {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogMessageFatal) { log_internal_dtor_fa215(this) }
}
