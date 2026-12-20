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

use crate::imports::{
    construct_with_message_data, copy_to_encoded_buffer_literal, copy_to_encoded_buffer_not_literal, destroy,
    destroy_2, destroy_3, stream,
};
use crate::lib::absl::base::internal::errno_saver::ErrnoSaver;
use crate::lib::absl::log::internal::nullguard::{NullGuard, NullGuardI8, NullGuardStr};
use crate::lib::absl::types::span::Span;
use crate::lib::filesystem::{path, print_path};
use crate::lib::memory::UniquePtrLogMessageData;
use crate::lib::ostream::{Shl, basic_ostream, print_str, print_u8};
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::LogMessageData;
use crate::third_party::abseil_cpp::absl::status::status::AbslStringify;
use crate::third_party::re2::src::re2::prefilter::PrefilterOp;
use crate::third_party::re2::src::re2::prog::InstOp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessage {
    /// This should be the first data member so that its initializer captures errno
    /// before any other initializers alter it (e.g. with calls to new) and so that
    /// no other destructors run afterward an alter it (e.g. with calls to delete).
    pub errno_saver: ErrnoSaver,
    /// We keep the data in a separate struct so that each instance of `LogMessage`
    /// uses less stack space.
    pub data: UniquePtrLogMessageData,
}

/// This streambuf writes directly into the structured logging buffer so that
/// arbitrary types can be encoded as string data (using
/// `operator<<(std::ostream &, ...)` without any extra allocation or copying.
/// Space is reserved before the data to store the length field, which is
/// filled in by `~OstreamView`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamView {
    pub base: basic_streambuf,
    pub data: *mut LogMessageData,
    pub encoded_remaining_copy: Span<i8, *mut i8>,
    pub message_start: Span<i8, *mut i8>,
    pub string_start: Span<i8, *mut i8>,
}

impl rt::Destroy for OstreamView {
    #[inline(always)]
    unsafe fn destroy(this: *mut OstreamView) { destroy_2(this) }
}

impl LogMessage {
    /// Don't call this method from outside this library.
    #[inline]
    pub unsafe fn internal_stream(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn shl(this: *mut Self, v: u8) -> *mut Self { Self::shl_v_u8(this, &raw const v) }

    #[inline]
    pub unsafe fn shl_i32(this: *mut Self, v: i32) -> *mut Self { Self::shl_v_3::<i32>(this, &raw const v) }

    #[inline]
    pub unsafe fn shl_isize(this: *mut Self, v: isize) -> *mut Self { Self::shl_v_3::<isize>(this, &raw const v) }

    #[inline]
    pub unsafe fn shl_u16(this: *mut Self, v: u16) -> *mut Self { Self::shl_v_3::<u16>(this, &raw const v) }

    #[inline]
    pub unsafe fn shl_usize(this: *mut Self, v: usize) -> *mut Self { Self::shl_v_3::<usize>(this, &raw const v) }
}

impl rt::Destroy for LogMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogMessage) { destroy(this) }
}

/// Helper class so that `AbslStringify()` can modify the LogMessage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringifySink {
    pub message: *mut LogMessage,
}

impl StringifySink {
    #[inline]
    pub unsafe fn new(message: *mut LogMessage) -> Self { Self { message } }

    #[inline]
    pub unsafe fn append(this: *mut Self, v: basic_string_view<i8, CharTraitsI8>) {
        copy_to_encoded_buffer_not_literal((*this).message, v);
    }
}

impl LogMessage {
    // `wchar_t[SIZE]` is handled by `operator<< <const wchar_t*>`.

    /// Types that support `AbslStringify()` are serialized that way.
    /// Types that don't support `AbslStringify()` but do support streaming into a
    /// `std::ostream&` are serialized that way.
    /// Note: the following is declared `ABSL_ATTRIBUTE_NOINLINE`
    #[inline(never)]
    pub unsafe fn shl_v_2<T: Copy>(this: *mut Self, v: T) -> *mut Self
    where
        *mut StringifySink: AbslStringify<T>,
    {
        let mut sink = StringifySink::new(this);
        // Replace with public API.
        <*mut StringifySink as AbslStringify<T>>::absl_stringify(&raw mut sink, v);
        this
    }

    #[inline(never)]
    pub unsafe fn shl_v_3<T: Copy>(this: *mut Self, v: *const T) -> *mut Self
    where
        basic_ostream: Shl<T>,
    {
        {
            rt::object!(OstreamView, view = construct_with_message_data((*this).data.deref()));
            <basic_ostream as Shl<T>>::shl(stream(view), *NullGuard::<T>::guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn shl_v(this: *mut Self, v: *const u32) -> *mut Self {
        {
            rt::object!(OstreamView, view = construct_with_message_data((*this).data.deref()));
            basic_ostream::shl_i32(stream(view), *NullGuard::<u32>::guard(v) as i32);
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
    pub unsafe fn shl_i8<const N: usize>(this: *mut Self, buf: *const [i8; N]) -> *mut Self {
        copy_to_encoded_buffer_literal(this, basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8));
        this
    }

    #[inline(never)]
    pub unsafe fn shl_v_i8(this: *mut Self, v: *const *mut i8) -> *mut Self {
        {
            rt::object!(OstreamView, view = construct_with_message_data((*this).data.deref()));
            print_str(stream(view), NullGuardI8::guard(*v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn shl_v_str(this: *mut Self, v: *const *const i8) -> *mut Self {
        {
            rt::object!(OstreamView, view = construct_with_message_data((*this).data.deref()));
            print_str(stream(view), NullGuardStr::guard(*v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn shl_v_inst_op(this: *mut Self, v: *const InstOp) -> *mut Self {
        {
            rt::object!(OstreamView, view = construct_with_message_data((*this).data.deref()));
            basic_ostream::shl_i32(stream(view), *NullGuard::<InstOp>::guard(v) as i32);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn shl_v_prefilter_op(this: *mut Self, v: *const PrefilterOp) -> *mut Self {
        {
            rt::object!(OstreamView, view = construct_with_message_data((*this).data.deref()));
            basic_ostream::shl_i32(stream(view), *NullGuard::<PrefilterOp>::guard(v) as i32);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn shl_v_path(this: *mut Self, v: *const path) -> *mut Self {
        {
            rt::object!(OstreamView, view = construct_with_message_data((*this).data.deref()));
            print_path(stream(view), NullGuard::<path>::guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn shl_v_string(this: *mut Self, v: *const *mut basic_string<i8>) -> *mut Self {
        {
            rt::object!(OstreamView, view = construct_with_message_data((*this).data.deref()));
            basic_ostream::shl_void(stream(view), *NullGuard::<*mut basic_string<i8>>::guard(v) as *const rt::c_void);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn shl_v_u8(this: *mut Self, v: *const u8) -> *mut Self {
        {
            rt::object!(OstreamView, view = construct_with_message_data((*this).data.deref()));
            print_u8(stream(view), *NullGuard::<u8>::guard(v));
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
    unsafe fn destroy(this: *mut LogMessageFatal) { destroy_3(this) }
}
