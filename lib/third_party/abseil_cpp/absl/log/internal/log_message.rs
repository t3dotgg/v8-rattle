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
    CopyToEncodedBuffer_0, CopyToEncodedBuffer_1, ctor_LogMessageData_ref, log_internal_dtor_10c3a,
    log_internal_dtor_bae53, log_internal_dtor_fa215, stream,
};
use crate::lib::__filesystem::path::{op_shl_i8_char_traits_i8, path};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_char_traits_i8_u8, ostream};
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::internal::errno_saver::ErrnoSaver;
use crate::lib::third_party::abseil_cpp::absl::log::internal::nullguard::{
    NullGuard_Anchor, NullGuard_Encoding, NullGuard_InstOp, NullGuard_Op, NullGuard_RegexpOp, NullGuard_const_i8_ptr,
    NullGuard_i32, NullGuard_i8_ptr, NullGuard_isize, NullGuard_path, NullGuard_string_ptr, NullGuard_u16,
    NullGuard_u8, NullGuard_usize,
};
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::opaque::LogMessage_LogMessageData;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_LogMessageData;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::time::time::absl_AbslStringify_StringifySink_StringifySink_ref_Duration_714_ff222;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_i8;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::AbslStringify_StringifySink;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::re2::src::re2::prefilter::Prefilter_Op;
use crate::third_party::re2::src::re2::prog::InstOp;
use crate::third_party::re2::src::re2::re2::{RE2_Anchor, RE2_Options_Encoding};
use crate::third_party::re2::src::re2::regexp::RegexpOp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessage {
    // This should be the first data member so that its initializer captures errno
    // before any other initializers alter it (e.g. with calls to new) and so that
    // no other destructors run afterward an alter it (e.g. with calls to delete).
    pub errno_saver_: ErrnoSaver,
    pub data_: unique_ptr_LogMessageData,
}

impl rt::Destroy for LogMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogMessage) { log_internal_dtor_bae53(this) }
}

impl LogMessage {
    // Don't call this method from outside this library.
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

// This streambuf writes directly into the structured logging buffer so that
// arbitrary types can be encoded as string data (using
// `operator<<(std::ostream &, ...)` without any extra allocation or copying.
// Space is reserved before the data to store the length field, which is
// filled in by `~OstreamView`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessage_OstreamView {
    pub base: streambuf,
    pub data_: *mut LogMessage_LogMessageData,
    pub encoded_remaining_copy_: Span_i8,
    pub message_start_: Span_i8,
    pub string_start_: Span_i8,
}

impl rt::Destroy for LogMessage_OstreamView {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogMessage_OstreamView) { log_internal_dtor_10c3a(this) }
}

// Helper class so that `AbslStringify()` can modify the LogMessage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringifySink {
    pub message_: *mut LogMessage,
}

impl StringifySink {
    #[inline]
    pub unsafe fn new(message: *mut LogMessage) -> Self { Self { message_: message } }

    #[inline]
    pub unsafe fn Append(this: *mut Self, v: string_view) { CopyToEncodedBuffer_1((*this).message_, v); }
}

impl LogMessage {
    // Note: the following is declared `ABSL_ATTRIBUTE_NOINLINE`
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
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            op_shl_char_traits_i8_i8_ptr(stream(&raw mut view), NullGuard_i8_ptr::Guard(*v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_const_i8_ptr(this: *mut Self, v: *const *const i8) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            op_shl_char_traits_i8_i8_ptr(stream(&raw mut view), NullGuard_const_i8_ptr::Guard(*v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_i32_i32_ref_350(this: *mut Self, v: *const i32) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_i32(stream(&raw mut view), *NullGuard_i32::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_isize_isize_ref_350(this: *mut Self, v: *const isize) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_isize(stream(&raw mut view), *NullGuard_isize::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_InstOp(this: *mut Self, v: *const InstOp) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_i32(stream(&raw mut view), *NullGuard_InstOp::Guard(v) as i32);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_Op(this: *mut Self, v: *const Prefilter_Op) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_i32(stream(&raw mut view), *NullGuard_Op::Guard(v) as i32);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_Anchor(this: *mut Self, v: *const RE2_Anchor) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_i32(stream(&raw mut view), *NullGuard_Anchor::Guard(v) as i32);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_Encoding(this: *mut Self, v: *const RE2_Options_Encoding) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_i32(stream(&raw mut view), *NullGuard_Encoding::Guard(v) as i32);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_RegexpOp(this: *mut Self, v: *const RegexpOp) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_i32(stream(&raw mut view), *NullGuard_RegexpOp::Guard(v) as i32);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_path(this: *mut Self, v: *const path) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            op_shl_i8_char_traits_i8(stream(&raw mut view), NullGuard_path::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_string_ptr(this: *mut Self, v: *const *mut string) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_void_ptr(stream(&raw mut view), *NullGuard_string_ptr::Guard(v) as *const rt::c_void);
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_u8(this: *mut Self, v: *const u8) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            op_shl_char_traits_i8_u8(stream(&raw mut view), *NullGuard_u8::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_usize_usize_ref_350(this: *mut Self, v: *const usize) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_usize(stream(&raw mut view), *NullGuard_usize::Guard(v));
        }
        this
    }

    #[inline(never)]
    pub unsafe fn op_shl_u16_u16_ref_350(this: *mut Self, v: *const u16) -> *mut Self {
        {
            let mut view = rt::room!(LogMessage_OstreamView);
            ctor_LogMessageData_ref(&raw mut view, (*this).data_.op_deref_LogMessageData_ptr_0());
            let _view = rt::guard(&raw mut view);
            ostream::op_shl_u16(stream(&raw mut view), *NullGuard_u16::Guard(v));
        }
        this
    }

    pub unsafe fn op_shl_10(this: *mut Self, buf: *const [i8; 10]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_11(this: *mut Self, buf: *const [i8; 11]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_12(this: *mut Self, buf: *const [i8; 12]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_13(this: *mut Self, buf: *const [i8; 13]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_14(this: *mut Self, buf: *const [i8; 14]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_15(this: *mut Self, buf: *const [i8; 15]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_16(this: *mut Self, buf: *const [i8; 16]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_17(this: *mut Self, buf: *const [i8; 17]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_18(this: *mut Self, buf: *const [i8; 18]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_19(this: *mut Self, buf: *const [i8; 19]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_20(this: *mut Self, buf: *const [i8; 20]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_21(this: *mut Self, buf: *const [i8; 21]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_22(this: *mut Self, buf: *const [i8; 22]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_23(this: *mut Self, buf: *const [i8; 23]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_24(this: *mut Self, buf: *const [i8; 24]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_25(this: *mut Self, buf: *const [i8; 25]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_26(this: *mut Self, buf: *const [i8; 26]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_27(this: *mut Self, buf: *const [i8; 27]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_28(this: *mut Self, buf: *const [i8; 28]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_29(this: *mut Self, buf: *const [i8; 29]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_2(this: *mut Self, buf: *const [i8; 2]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_30(this: *mut Self, buf: *const [i8; 30]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_312(this: *mut Self, buf: *const [i8; 312]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_31(this: *mut Self, buf: *const [i8; 31]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_32(this: *mut Self, buf: *const [i8; 32]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_33(this: *mut Self, buf: *const [i8; 33]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_34(this: *mut Self, buf: *const [i8; 34]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_35(this: *mut Self, buf: *const [i8; 35]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_36(this: *mut Self, buf: *const [i8; 36]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_37(this: *mut Self, buf: *const [i8; 37]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_38(this: *mut Self, buf: *const [i8; 38]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_39(this: *mut Self, buf: *const [i8; 39]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_3(this: *mut Self, buf: *const [i8; 3]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_40(this: *mut Self, buf: *const [i8; 40]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_41(this: *mut Self, buf: *const [i8; 41]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_42(this: *mut Self, buf: *const [i8; 42]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_43(this: *mut Self, buf: *const [i8; 43]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_45(this: *mut Self, buf: *const [i8; 45]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_46(this: *mut Self, buf: *const [i8; 46]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_47(this: *mut Self, buf: *const [i8; 47]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_48(this: *mut Self, buf: *const [i8; 48]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_49(this: *mut Self, buf: *const [i8; 49]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_4(this: *mut Self, buf: *const [i8; 4]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_50(this: *mut Self, buf: *const [i8; 50]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_51(this: *mut Self, buf: *const [i8; 51]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_52(this: *mut Self, buf: *const [i8; 52]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_55(this: *mut Self, buf: *const [i8; 55]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_57(this: *mut Self, buf: *const [i8; 57]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_59(this: *mut Self, buf: *const [i8; 59]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_5(this: *mut Self, buf: *const [i8; 5]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_60(this: *mut Self, buf: *const [i8; 60]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_61(this: *mut Self, buf: *const [i8; 61]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_62(this: *mut Self, buf: *const [i8; 62]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_63(this: *mut Self, buf: *const [i8; 63]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_65(this: *mut Self, buf: *const [i8; 65]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_66(this: *mut Self, buf: *const [i8; 66]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_68(this: *mut Self, buf: *const [i8; 68]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_6(this: *mut Self, buf: *const [i8; 6]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_71(this: *mut Self, buf: *const [i8; 71]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_74(this: *mut Self, buf: *const [i8; 74]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_78(this: *mut Self, buf: *const [i8; 78]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_7(this: *mut Self, buf: *const [i8; 7]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_82(this: *mut Self, buf: *const [i8; 82]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_8(this: *mut Self, buf: *const [i8; 8]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }

    pub unsafe fn op_shl_9(this: *mut Self, buf: *const [i8; 9]) -> *mut Self {
        CopyToEncodedBuffer_0(this, string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8));
        this
    }
}

// `LogMessageFatal` ensures the process will exit in failure after logging this
// message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessageFatal {
    pub base: LogMessage,
}

impl rt::Destroy for LogMessageFatal {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogMessageFatal) { log_internal_dtor_fa215(this) }
}
