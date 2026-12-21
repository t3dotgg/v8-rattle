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
    construct_with_message_data, copy_to_encoded_buffer_literal, copy_to_encoded_buffer_not_literal, destroy, dispose,
    dispose_2, stream,
};
use crate::lib::absl::base::internal::errno_saver::ErrnoSaver;
use crate::lib::absl::log::internal::nullguard::NullGuard;
use crate::lib::absl::types::span::Span;
use crate::lib::filesystem::{path, print_path};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_str, print_u8};
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::opaque::LogMessageData;
use crate::src::base::logging::Shl;
use crate::third_party::re2::src::re2::prefilter::PrefilterOp;
use crate::third_party::re2::src::re2::prog::InstOp;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessage {
    /// This should be the first data member so that its initializer captures errno
    /// before any other initializers alter it (e.g. with calls to new) and so that
    /// no other destructors run afterward an alter it (e.g. with calls to delete).
    pub errno_saver: ErrnoSaver,
    /// We keep the data in a separate struct so that each instance of `LogMessage`
    /// uses less stack space.
    pub data: unique_ptr<LogMessageData, default_delete<LogMessageData>>,
}

/// This streambuf writes directly into the structured logging buffer so that
/// arbitrary types can be encoded as string data (using
/// `operator<<(std::ostream &, ...)` without any extra allocation or copying.
/// Space is reserved before the data to store the length field, which is
/// filled in by `~OstreamView`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamView {
    pub base: streambuf,
    pub data: Ptr<LogMessageData>,
    pub encoded_remaining_copy: Span<i8>,
    pub message_start: Span<i8>,
    pub string_start: Span<i8>,
}

rt::derives!(OstreamView, base: streambuf);

impl rt::Destroy for OstreamView {
    #[inline(always)]
    unsafe fn destroy(this: *mut OstreamView) { dispose(this) }
}

impl LogMessage {
    /// Don't call this method from outside this library.
    #[inline]
    pub unsafe fn internal_stream(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn shl(&self, v: u8) -> Ptr<Self> { self.shl_value_u8(v.p()) }

    #[inline]
    pub unsafe fn shl_i32(&self, v: i32) -> Ptr<Self> { self.shl_value_4(v.p()) }

    #[inline]
    pub unsafe fn shl_isize(&self, v: isize) -> Ptr<Self> { self.shl_value_4(v.p()) }

    #[inline]
    pub unsafe fn shl_u16(&self, v: u16) -> Ptr<Self> { self.shl_value_4(v.p()) }

    #[inline]
    pub unsafe fn shl_usize(&self, v: usize) -> Ptr<Self> { self.shl_value_4(v.p()) }
}

impl rt::Destroy for LogMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogMessage) { destroy(this) }
}

/// Helper class so that `AbslStringify()` can modify the LogMessage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringifySink {
    pub message: Ptr<LogMessage>,
}

impl StringifySink {
    #[inline]
    pub unsafe fn new(message: Ptr<LogMessage>) -> Self { Self { message } }

    #[inline]
    pub unsafe fn append(&self, v: string_view) {
        copy_to_encoded_buffer_not_literal(self.message.raw(), rt::same_bytes(v));
    }
}

pub trait AbslStringify<T>: Sized {
    unsafe fn absl_stringify(sink: Ptr<StringifySink>, status: T);
}

impl LogMessage {
    // `wchar_t[SIZE]` is handled by `operator<< <const wchar_t*>`.

    /// Types that support `AbslStringify()` are serialized that way.
    /// Types that don't support `AbslStringify()` but do support streaming into a
    /// `std::ostream&` are serialized that way.
    /// Note: the following is declared `ABSL_ATTRIBUTE_NOINLINE`
    #[inline(never)]
    pub unsafe fn shl_value_3<T: Copy>(&self, v: T) -> Ptr<Self>
    where
        Ptr<StringifySink>: AbslStringify<T>,
    {
        let mut sink = StringifySink::new(self.p());
        // Replace with public API.
        <Ptr<StringifySink> as AbslStringify<T>>::absl_stringify(sink.p(), v);
        self.p()
    }

    #[inline(never)]
    pub unsafe fn shl_value<T: Copy>(&self, v: Ptr<Ptr<i8>>) -> Ptr<Self>
    where
        T: Guard,
    {
        {
            rt::local!(view, OstreamView);
            construct_with_message_data(view.raw(), self.data.deref().raw());
            let _view = rt::guard(view);
            print_str(Ptr::new(stream(view.raw())), <T as Guard>::guard(*v));
        }
        self.p()
    }

    #[inline(never)]
    pub unsafe fn shl_value_4<T: Copy>(&self, v: Ptr<T>) -> Ptr<Self>
    where
        ostream: Shl<T>,
    {
        {
            rt::local!(view, OstreamView);
            construct_with_message_data(view.raw(), self.data.deref().raw());
            let _view = rt::guard(view);
            <ostream as Shl<T>>::shl(&(*stream(view.raw())), *NullGuard::guard(v));
        }
        self.p()
    }

    #[inline(never)]
    pub unsafe fn shl_value_2(&self, v: Ptr<u32>) -> Ptr<Self> {
        {
            rt::local!(view, OstreamView);
            construct_with_message_data(view.raw(), self.data.deref().raw());
            let _view = rt::guard(view);
            (*stream(view.raw())).shl_i32(*NullGuard::guard(v) as i32);
        }
        self.p()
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
    pub unsafe fn shl_i8<const N: usize>(&self, buf: Ptr<[i8; N]>) -> Ptr<Self> {
        copy_to_encoded_buffer_literal(self.p().raw(), rt::same_bytes(string_view::from_value(buf.cast())));
        self.p()
    }

    #[inline(never)]
    pub unsafe fn shl_value_inst_op(&self, v: Ptr<InstOp>) -> Ptr<Self> {
        {
            rt::local!(view, OstreamView);
            construct_with_message_data(view.raw(), self.data.deref().raw());
            let _view = rt::guard(view);
            (*stream(view.raw())).shl_i32(*NullGuard::guard(v) as i32);
        }
        self.p()
    }

    #[inline(never)]
    pub unsafe fn shl_value_prefilter_op(&self, v: Ptr<PrefilterOp>) -> Ptr<Self> {
        {
            rt::local!(view, OstreamView);
            construct_with_message_data(view.raw(), self.data.deref().raw());
            let _view = rt::guard(view);
            (*stream(view.raw())).shl_i32(*NullGuard::guard(v) as i32);
        }
        self.p()
    }

    #[inline(never)]
    pub unsafe fn shl_value_path(&self, v: Ptr<path>) -> Ptr<Self> {
        {
            rt::local!(view, OstreamView);
            construct_with_message_data(view.raw(), self.data.deref().raw());
            let _view = rt::guard(view);
            print_path(Ptr::new(stream(view.raw())), NullGuard::guard(v));
        }
        self.p()
    }

    #[inline(never)]
    pub unsafe fn shl_value_string(&self, v: Ptr<Ptr<string>>) -> Ptr<Self> {
        {
            rt::local!(view, OstreamView);
            construct_with_message_data(view.raw(), self.data.deref().raw());
            let _view = rt::guard(view);
            (*stream(view.raw())).shl_void((*NullGuard::guard(v)).cast());
        }
        self.p()
    }

    #[inline(never)]
    pub unsafe fn shl_value_u8(&self, v: Ptr<u8>) -> Ptr<Self> {
        {
            rt::local!(view, OstreamView);
            construct_with_message_data(view.raw(), self.data.deref().raw());
            let _view = rt::guard(view);
            print_u8(Ptr::new(stream(view.raw())), *NullGuard::guard(v));
        }
        self.p()
    }
}

pub trait Guard: Sized {
    unsafe fn guard(v: Ptr<i8>) -> Ptr<i8>;
}

/// `LogMessageFatal` ensures the process will exit in failure after logging this
/// message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessageFatal {
    pub base: LogMessage,
}

rt::derives!(LogMessageFatal, base: LogMessage);

impl rt::Destroy for LogMessageFatal {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogMessageFatal) { dispose_2(this) }
}
