// Copyright 2019 The Abseil Authors.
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
// Copyright 2019 The Abseil Authors.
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
// File: status.h
// -----------------------------------------------------------------------------
//
// This header file defines the Abseil `status` library, consisting of:
//
//   * An `absl::Status` class for holding error handling information
//   * A set of canonical `absl::StatusCode` error codes, and associated
//     utilities for generating and propagating status codes.
//   * A set of helper functions for creating status codes and checking their
//     values
//
// Within Google, `absl::Status` is the primary mechanism for communicating
// errors in C++, and is used to represent error state in both in-process
// library calls as well as RPC calls. Some of these errors may be recoverable,
// but others may not. Most functions that can produce a recoverable error
// should be designed to return an `absl::Status` (or `absl::StatusOr`).
//
// Example:
//
// absl::Status myFunction(absl::string_view fname, ...) {
//   ...
//   // encounter error
//   if (error condition) {
//     return absl::InvalidArgumentError("bad mode");
//   }
//   // else, return OK
//   return absl::OkStatus();
// }
//
// An `absl::Status` is designed to either return "OK" or one of a number of
// different error codes, corresponding to typical error conditions.
// In almost all cases, when using `absl::Status` you should use the canonical
// error codes (of type `absl::StatusCode`) enumerated in this header file.
// These canonical codes are understood across the codebase and will be
// accepted across all API and RPC boundaries.
//
// From third_party/abseil-cpp/absl/status/status.cc, third_party/abseil-cpp/absl/status/status.h

use crate::imports::{
    StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref, StrCat, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref, StrError,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::unique_ptr::unique_ptr_Payloads;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_Cord;
use crate::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::no_destructor::NoDestructor_string;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_99a9d;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::{MapToLocalCode, StatusRep};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::{
    MakeErrorFromStringView_11, MakeErrorFromStringView_2, MakeErrorFromStringView_3, MakeErrorFromStringView_8,
    MakeErrorFromStringView_9,
};

pub unsafe fn StatusCodeToString(ret: *mut string, code: StatusCode) {
    string::ctor_string_view_0(ret, StatusCodeToStringView(code), rt::zeroed!(allocator_i8));
}

pub unsafe fn StatusCodeToStringView(code: StatusCode) -> string_view {
    match code {
        status_code::kOk => string_view { __data_: c"OK".as_ptr(), __size_: 2 },
        status_code::kCancelled => string_view { __data_: c"CANCELLED".as_ptr(), __size_: 9 },
        status_code::kUnknown => string_view { __data_: c"UNKNOWN".as_ptr(), __size_: 7 },
        status_code::kInvalidArgument => string_view { __data_: c"INVALID_ARGUMENT".as_ptr(), __size_: 16 },
        status_code::kDeadlineExceeded => string_view { __data_: c"DEADLINE_EXCEEDED".as_ptr(), __size_: 17 },
        status_code::kNotFound => string_view { __data_: c"NOT_FOUND".as_ptr(), __size_: 9 },
        status_code::kAlreadyExists => string_view { __data_: c"ALREADY_EXISTS".as_ptr(), __size_: 14 },
        status_code::kPermissionDenied => string_view { __data_: c"PERMISSION_DENIED".as_ptr(), __size_: 17 },
        status_code::kUnauthenticated => string_view { __data_: c"UNAUTHENTICATED".as_ptr(), __size_: 15 },
        status_code::kResourceExhausted => string_view { __data_: c"RESOURCE_EXHAUSTED".as_ptr(), __size_: 18 },
        status_code::kFailedPrecondition => string_view { __data_: c"FAILED_PRECONDITION".as_ptr(), __size_: 19 },
        status_code::kAborted => string_view { __data_: c"ABORTED".as_ptr(), __size_: 7 },
        status_code::kOutOfRange => string_view { __data_: c"OUT_OF_RANGE".as_ptr(), __size_: 12 },
        status_code::kUnimplemented => string_view { __data_: c"UNIMPLEMENTED".as_ptr(), __size_: 13 },
        status_code::kInternal => string_view { __data_: c"INTERNAL".as_ptr(), __size_: 8 },
        status_code::kUnavailable => string_view { __data_: c"UNAVAILABLE".as_ptr(), __size_: 11 },
        status_code::kDataLoss => string_view { __data_: c"DATA_LOSS".as_ptr(), __size_: 9 },
        _ => string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
    }
}

pub unsafe fn op_shl(os: *mut ostream, code: StatusCode) -> *mut ostream {
    rt::temp!(t_1, string);
    StatusCodeToString(t_1.p(), code);
    op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live())
}

impl Status {
    pub unsafe fn EmptyString() -> *const string {
        if Status_EmptyString_kEmpty_guard.begin() {
            NoDestructor_string::ctor_0(Status_EmptyString_kEmpty.start());
            Status_EmptyString_kEmpty_guard.end();
        }
        NoDestructor_string::get(Status_EmptyString_kEmpty.p())
    }
}

pub static Status_EmptyString_kEmpty: rt::Late<NoDestructor_string> = rt::Late::zeroed();

pub static Status_EmptyString_kEmpty_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Status {
    pub unsafe fn MovedFromString() -> *const string {
        if Status_MovedFromString_kMovedFrom_guard.begin() {
            NoDestructor_string::ctor_i8_array_ref_0(
                Status_MovedFromString_kMovedFrom.start(),
                Status_kMovedFromString.p(),
            );
            Status_MovedFromString_kMovedFrom_guard.end();
        }
        NoDestructor_string::get(Status_MovedFromString_kMovedFrom.p())
    }
}

pub static Status_MovedFromString_kMovedFrom: rt::Late<NoDestructor_string> = rt::Late::zeroed();

pub static Status_MovedFromString_kMovedFrom_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Status {
    pub unsafe fn MakeNonOkStatusWithOkCode(ret: *mut Self, message: string_view) {
        let p_1 = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
        StatusRep::ctor(
            p_1,
            status_code::kOk,
            message,
            unique_ptr_Payloads::new_default_delete_Payloads_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        *ret = Self::new_usize(Self::PointerToRep(p_1));
    }
}

pub unsafe fn MakeStatusRepImpl_string_ref(inlined_rep: usize, msg: *mut string, loc: SourceLocation) -> usize {
    let ok: bool = inlined_rep == Status::CodeToInlinedRep(status_code::kOk);
    if ok {
        return inlined_rep;
    }
    if string::empty(msg) {
        return inlined_rep;
    }
    let rep: *mut StatusRep = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
    StatusRep::ctor_string_void(
        rep,
        Status::InlinedRepToCode(inlined_rep),
        msg,
        unique_ptr_Payloads::new_default_delete_Payloads_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
    );
    if *loc.file_name().add(0) != 0 {
        StatusRep::AddSourceLocation(rep, loc);
    }
    Status::PointerToRep(rep)
}

pub unsafe fn MakeStatusRepImpl_string_view(inlined_rep: usize, msg: string_view, loc: SourceLocation) -> usize {
    let ok: bool = inlined_rep == Status::CodeToInlinedRep(status_code::kOk);
    if ok {
        return inlined_rep;
    }
    if msg.__Cr_empty_const_13357() {
        return inlined_rep;
    }
    let rep: *mut StatusRep = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
    StatusRep::ctor(
        rep,
        Status::InlinedRepToCode(inlined_rep),
        msg,
        unique_ptr_Payloads::new_default_delete_Payloads_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
    );
    if *loc.file_name().add(0) != 0 {
        StatusRep::AddSourceLocation(rep, loc);
    }
    Status::PointerToRep(rep)
}

impl Status {
    pub unsafe fn MakeRepFromStringView(inlined_rep: usize, msg: string_view, loc: SourceLocation) -> usize {
        MakeStatusRepImpl_string_view(inlined_rep, msg, loc)
    }

    pub unsafe fn MakeRepFromStringRvalue(inlined_rep: usize, msg: *mut string, loc: SourceLocation) -> usize {
        MakeStatusRepImpl_string_ref(inlined_rep, msg, loc)
    }

    pub unsafe fn AddSourceLocationImpl(rep: usize, loc: SourceLocation) -> usize {
        if Self::IsInlined(rep) {
            return rep;
        }
        if *loc.file_name().add(0) == 0 {
            return rep;
        }
        let rep_ptr = Self::PrepareToModify(rep);
        StatusRep::AddSourceLocation(rep_ptr, loc);
        Self::PointerToRep(rep_ptr)
    }

    pub unsafe fn WithContextImpl(rep: usize, context: string_view) -> usize {
        if context.__Cr_empty_const_13357() {
            return rep;
        }
        let rep_ptr = Self::PrepareToModify(rep);
        if string::empty(&raw const (*rep_ptr).message_) {
            {
                rt::temp!(t_1, string);
                string::ctor_string_view_0(t_1.p(), context, rt::zeroed!(allocator_i8));
                string::__Cr_op_assign_string_ref_7549b(&raw mut (*rep_ptr).message_, t_1.live())
            };
        } else {
            StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref(
                &raw mut (*rep_ptr).message_,
                &AlphaNum::new(c"; ".as_ptr()),
                &AlphaNum::new_string_view(context),
            );
        }
        Self::PointerToRep(rep_ptr)
    }

    pub unsafe fn PrepareToModify(rep: usize) -> *mut StatusRep {
        if Self::IsInlined(rep) {
            let p_1 = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
            StatusRep::ctor(
                p_1,
                Self::InlinedRepToCode(rep),
                string_view::__Cr_new_41bb1(),
                unique_ptr_Payloads::new_default_delete_Payloads_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
            return p_1;
        }
        StatusRep::CloneAndUnref(Self::RepToPointer(rep))
    }

    pub unsafe fn ToStringSlow(ret: *mut string, rep: usize, mode: StatusToStringMode) {
        if Self::IsInlined(rep) {
            {
                rt::temp!(t_1, string);
                StatusCodeToString(t_1.p(), Self::InlinedRepToCode(rep));
                StrCat(ret, &AlphaNum::new_allocator_i8(t_1.live()), &AlphaNum::new(c": ".as_ptr()));
            }
            return;
        }
        StatusRep::ToString(ret, Self::RepToPointer(rep), mode);
    }
}

pub unsafe fn op_shl_Status_ref(os: *mut ostream, x: *const Status) -> *mut ostream {
    {
        rt::temp!(t_1, string);
        Status::ToString(t_1.p(), x, status_to_string_mode::kWithEverything);
        op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live())
    };
    os
}

// We use an int in the template parameter to shorten mangled names.
pub unsafe fn MakeErrorStringViewImpl_10(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(10, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_11(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(11, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_12(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(12, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_13(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(13, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_14(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(14, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_15(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(15, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_16(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(16, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_1(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(1, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_2(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(2, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_3(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(3, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_4(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(4, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_5(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(5, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_6(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(6, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_7(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(7, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_8(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(8, message, loc);
}

pub unsafe fn MakeErrorStringViewImpl_9(ret: *mut Status, message: string_view, loc: SourceLocation) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(9, message, loc);
}

// We use an int in the template parameter to shorten mangled names.
pub unsafe fn MakeErrorStringRvalueImpl_10(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(10, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_11(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(11, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_12(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(12, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_13(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(13, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_14(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(14, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_15(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(15, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_16(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(16, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_1(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(1, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_2(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(2, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_3(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(3, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_4(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(4, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_5(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(5, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_6(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(6, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_7(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(7, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_8(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(8, message, loc);
}

pub unsafe fn MakeErrorStringRvalueImpl_9(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    *ret = Status::new_string_void(9, message, loc);
}

pub unsafe fn IsAborted(status: *const Status) -> bool { Status::code(status) == status_code::kAborted }

pub unsafe fn IsAlreadyExists(status: *const Status) -> bool { Status::code(status) == status_code::kAlreadyExists }

pub unsafe fn IsCancelled(status: *const Status) -> bool { Status::code(status) == status_code::kCancelled }

pub unsafe fn IsDataLoss(status: *const Status) -> bool { Status::code(status) == status_code::kDataLoss }

pub unsafe fn IsDeadlineExceeded(status: *const Status) -> bool {
    Status::code(status) == status_code::kDeadlineExceeded
}

pub unsafe fn IsFailedPrecondition(status: *const Status) -> bool {
    Status::code(status) == status_code::kFailedPrecondition
}

pub unsafe fn IsInternal(status: *const Status) -> bool { Status::code(status) == status_code::kInternal }

pub unsafe fn IsInvalidArgument(status: *const Status) -> bool { Status::code(status) == status_code::kInvalidArgument }

pub unsafe fn IsNotFound(status: *const Status) -> bool { Status::code(status) == status_code::kNotFound }

pub unsafe fn IsOutOfRange(status: *const Status) -> bool { Status::code(status) == status_code::kOutOfRange }

pub unsafe fn IsPermissionDenied(status: *const Status) -> bool {
    Status::code(status) == status_code::kPermissionDenied
}

pub unsafe fn IsResourceExhausted(status: *const Status) -> bool {
    Status::code(status) == status_code::kResourceExhausted
}

pub unsafe fn IsUnauthenticated(status: *const Status) -> bool { Status::code(status) == status_code::kUnauthenticated }

pub unsafe fn IsUnavailable(status: *const Status) -> bool { Status::code(status) == status_code::kUnavailable }

pub unsafe fn IsUnimplemented(status: *const Status) -> bool { Status::code(status) == status_code::kUnimplemented }

pub unsafe fn IsUnknown(status: *const Status) -> bool { Status::code(status) == status_code::kUnknown }

pub unsafe fn ErrnoToStatusCode(error_number: i32) -> StatusCode {
    match error_number {
        0 => status_code::kOk,
        22 | 36 | 7 | 89 | 33 | 14 | 84 | 92 | 88 | 25 | 91 | 29 => status_code::kInvalidArgument,
        110 => status_code::kDeadlineExceeded,
        19 | 2 | 123 | 6 | 3 => status_code::kNotFound,
        17 | 99 | 114 | 76 => status_code::kAlreadyExists,
        1 | 13 | 126 | 30 => status_code::kPermissionDenied,
        39 | 21 | 20 | 98 | 9 | 77 | 16 | 10 | 106 | 120 | 15 | 107 | 32 | 108 | 26 | 49 => {
            status_code::kFailedPrecondition
        }
        28 | 122 | 24 | 31 | 23 | 105 | 12 | 87 => status_code::kResourceExhausted,
        44 | 27 | 75 | 34 => status_code::kOutOfRange,
        65 | 38 | 95 | 97 | 96 | 93 | 94 | 18 => status_code::kUnimplemented,
        11 | 70 | 111 | 103 | 104 | 4 | 112 | 113 | 100 | 102 | 101 | 37 | 67 | 64 => status_code::kUnavailable,
        35 | 116 => status_code::kAborted,
        125 => status_code::kCancelled,
        _ => status_code::kUnknown,
    }
}

pub unsafe fn MessageForErrnoToStatus(ret: *mut string, error_number: i32, message: string_view) {
    {
        rt::temp!(t_1, string);
        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
            ret,
            &AlphaNum::new_string_view(message),
            &AlphaNum::new(c": ".as_ptr()),
            &AlphaNum::new_allocator_i8({
                StrError(t_1.p(), error_number);
                t_1.live()
            }),
        );
    }
}

pub unsafe fn ErrnoToStatus(ret: *mut Status, error_number: i32, message: string_view, loc: SourceLocation) {
    *ret = {
        rt::temp!(t_1, string);
        Status::new_string_void(
            ErrnoToStatusCode(error_number),
            {
                MessageForErrnoToStatus(t_1.p(), error_number, message);
                t_1.live()
            },
            loc,
        )
    };
}

pub unsafe fn StatusMessageAsCStr(status: *const Status) -> *const i8 {
    // As an internal implementation detail, we guarantee that if status.message()
    // is non-empty, then the resulting string_view is null terminated.
    let sv_message = Status::message(status);
    if sv_message.__Cr_empty_const_13357() { rt::EMPTY.as_ptr() } else { sv_message.__Cr_data_const_6cc5d() }
}

// absl::StatusCode
//
// An `absl::StatusCode` is an enumerated type indicating either no error ("OK")
// or an error condition. In most cases, an `absl::Status` indicates a
// recoverable error, and the purpose of signalling an error is to indicate what
// action to take in response to that error. These error codes map to the proto
// RPC error codes indicated in https://cloud.google.com/apis/design/errors.
//
// The errors listed below are the canonical errors associated with
// `absl::Status` and are used throughout the codebase. As a result, these
// error codes are somewhat generic.
//
// In general, try to return the most specific error that applies if more than
// one error may pertain. For example, prefer `kOutOfRange` over
// `kFailedPrecondition` if both codes apply. Similarly prefer `kNotFound` or
// `kAlreadyExists` over `kFailedPrecondition`.
//
// Because these errors may cross RPC boundaries, these codes are tied to the
// `google.rpc.Code` definitions within
// https://github.com/googleapis/googleapis/blob/master/google/rpc/code.proto
// The string value of these RPC codes is denoted within each enum below.
//
// If your error handling code requires more context, you can attach payloads
// to your status. See `absl::Status::SetPayload()` and
// `absl::Status::GetPayload()` below.
pub type StatusCode = i32;
pub mod status_code {
    pub const kOk: i32 = 0;
    pub const kCancelled: i32 = 1;
    pub const kUnknown: i32 = 2;
    pub const kInvalidArgument: i32 = 3;
    pub const kDeadlineExceeded: i32 = 4;
    pub const kNotFound: i32 = 5;
    pub const kAlreadyExists: i32 = 6;
    pub const kPermissionDenied: i32 = 7;
    pub const kResourceExhausted: i32 = 8;
    pub const kFailedPrecondition: i32 = 9;
    pub const kAborted: i32 = 10;
    pub const kOutOfRange: i32 = 11;
    pub const kUnimplemented: i32 = 12;
    pub const kInternal: i32 = 13;
    pub const kUnavailable: i32 = 14;
    pub const kDataLoss: i32 = 15;
    pub const kUnauthenticated: i32 = 16;
    pub const kDoNotUseReservedForFutureExpansionUseDefaultInSwitchInstead_: i32 = 20;
}

// absl::StatusToStringMode
//
// An `absl::StatusToStringMode` is an enumerated type indicating how
// `absl::Status::ToString()` should construct the output string for a non-ok
// status.
pub type StatusToStringMode = i32;
pub mod status_to_string_mode {
    pub const kWithNoExtraData: i32 = 0;
    pub const kWithPayload: i32 = 1 << 0;
    pub const kWithSourceLocation: i32 = 1 << 1;
    pub const kWithEverything: i32 = !kWithNoExtraData;
    pub const kDefault: i32 = kWithPayload;
}

// absl::StatusToStringMode is specified as a bitmask type, which means the
// following operations must be provided:
#[inline]
pub unsafe fn op_and(lhs: StatusToStringMode, rhs: StatusToStringMode) -> StatusToStringMode { lhs & rhs }

// absl::Status
//
// The `absl::Status` class is generally used to gracefully handle errors
// across API boundaries (and in particular across RPC boundaries). Some of
// these errors may be recoverable, but others may not. Most
// functions which can produce a recoverable error should be designed to return
// either an `absl::Status` (or the similar `absl::StatusOr<T>`, which holds
// either an object of type `T` or an error).
//
// API developers should construct their functions to return `absl::OkStatus()`
// upon success, or an `absl::StatusCode` upon another type of error (e.g
// an `absl::StatusCode::kInvalidArgument` error). The API provides convenience
// functions to construct each status code.
//
// Example:
//
// absl::Status myFunction(absl::string_view fname, ...) {
//   ...
//   // encounter error
//   if (error condition) {
//     // Construct an absl::StatusCode::kInvalidArgument error
//     return absl::InvalidArgumentError("bad mode");
//   }
//   // else, return OK
//   return absl::OkStatus();
// }
//
// Users handling status error codes should prefer checking for an OK status
// using the `ok()` member function. Handling multiple error codes may justify
// use of switch statement, but only check for error codes you know how to
// handle; do not try to exhaustively match against all canonical error codes.
// Errors that cannot be handled should be logged and/or propagated for higher
// levels to deal with. If you do use a switch statement, make sure that you
// also provide a `default:` switch case, so that code does not break as other
// canonical codes are added to the API.
//
// Example:
//
//   absl::Status result = DoSomething();
//   if (!result.ok()) {
//     LOG(ERROR) << result;
//   }
//
//   // Provide a default if switching on multiple error codes
//   switch (result.code()) {
//     // The user hasn't authenticated. Ask them to reauth
//     case absl::StatusCode::kUnauthenticated:
//       DoReAuth();
//       break;
//     // The user does not have permission. Log an error.
//     case absl::StatusCode::kPermissionDenied:
//       LOG(ERROR) << result;
//       break;
//     // Propagate the error otherwise.
//     default:
//       return true;
//   }
//
// An `absl::Status` can optionally include a payload with more information
// about the error. Typically, this payload serves one of several purposes:
//
//   * It may provide more fine-grained semantic information about the error to
//     facilitate actionable remedies.
//   * It may provide human-readable contextual information that is more
//     appropriate to display to an end user.
//
// Example:
//
//   absl::Status result = DoSomething();
//   // Inform user to retry after 30 seconds
//   // See more error details in googleapis/google/rpc/error_details.proto
//   if (absl::IsResourceExhausted(result)) {
//     google::rpc::RetryInfo info;
//     info.retry_delay().seconds() = 30;
//     // Payloads require a unique key (a URL to ensure no collisions with
//     // other payloads), and an `absl::Cord` to hold the encoded data.
//     absl::string_view url = "type.googleapis.com/google.rpc.RetryInfo";
//     result.SetPayload(url, info.SerializeAsCord());
//     return result;
//   }
//
// For documentation see https://abseil.io/docs/cpp/guides/status.
//
// Returned Status objects may not be ignored. status_internal.h has a forward
// declaration of the form
// class ABSL_MUST_USE_RESULT Status;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Status {
    // Status supports two different representations.
    //  - When the low bit is set it is an inlined representation.
    //    It uses the canonical error space, no message or payload.
    //    The error code is (rep_ >> 2).
    //    The (rep_ & 2) bit is the "moved from" indicator, used in IsMovedFrom().
    //  - When the low bit is off it is an external representation.
    //    In this case all the data comes from a heap allocated Rep object.
    //    rep_ is a status_internal::StatusRep* pointer to that structure.
    pub rep_: usize,
}

impl rt::Destroy for Status {
    #[inline(always)]
    unsafe fn destroy(this: *mut Status) { Status::dtor(this) }
}

impl Status {
    // Appends the `loc` to the current location chain inside the status, iff the
    // status is non-ok and contains a non-empty message.
    #[inline]
    pub unsafe fn AddSourceLocation(this: *mut Self, loc: SourceLocation) {
        if Self::ok(this) {
            return;
        }
        (*this).rep_ = Self::AddSourceLocationImpl((*this).rep_, loc);
        let okay = Self::ok(this);
    }

    #[inline]
    pub unsafe fn WithSourceLocation(this: *mut Self, loc: SourceLocation) -> *mut Self {
        Self::AddSourceLocation(this, loc);
        this
    }

    // Underlying constructor for status from a rep_.
    #[inline]
    pub unsafe fn new_usize(rep: usize) -> Self { Self { rep_: rep } }
}

// MSVC 14.0 limitation requires the const.
pub static Status_kMovedFromString: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"Status accessed after move."));

impl Status {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_StatusCode(status_code::kOk) }

    #[inline]
    pub unsafe fn new_StatusCode(code: StatusCode) -> Self { Self::new_usize(Self::CodeToInlinedRep(code)) }

    #[inline]
    pub unsafe fn new_StatusCode_string_view_SourceLocation(
        code: StatusCode,
        msg: string_view,
        loc: SourceLocation,
    ) -> Self {
        Self::new_usize(Self::MakeRepFromStringView(Self::CodeToInlinedRep(code), msg, loc))
    }

    #[inline]
    pub unsafe fn new_string_void(code: StatusCode, msg: *mut string, loc: SourceLocation) -> Self {
        Self::new_usize(Self::MakeRepFromStringRvalue(Self::CodeToInlinedRep(code), msg, loc))
    }

    #[inline]
    pub unsafe fn absl_new_Status_ref_6cf16(x: *const Self) -> Self {
        let this = Self::new_usize((*x).rep_);
        Self::Ref(this.rep_);
        this
    }

    #[inline]
    pub unsafe fn absl_op_assign_Status_ref_a826a(this: *mut Self, x: *const Self) -> *mut Self {
        let old_rep = (*this).rep_;
        if (*x).rep_ != old_rep {
            Self::Ref((*x).rep_);
            (*this).rep_ = (*x).rep_;
            Self::Unref(old_rep);
        }
        this
    }

    #[inline]
    pub unsafe fn absl_new_Status_ref_58f20(x: *mut Self) -> Self {
        let this = Self::new_usize((*x).rep_);
        (*x).rep_ = Self::MovedFromRep();
        this
    }

    #[inline]
    pub unsafe fn absl_op_assign_Status_ref_664f4(this: *mut Self, x: *mut Self) -> *mut Self {
        let old_rep = (*this).rep_;
        if (*x).rep_ != old_rep {
            (*this).rep_ = (*x).rep_;
            (*x).rep_ = Self::MovedFromRep();
            Self::Unref(old_rep);
        }
        this
    }

    #[inline]
    pub unsafe fn Update(this: *mut Self, new_status: *mut Self) {
        if Self::ok(this) {
            Self::absl_op_assign_Status_ref_664f4(this, new_status);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Unref((*this).rep_); }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { (*this).rep_ == Self::CodeToInlinedRep(status_code::kOk) }

    #[inline]
    pub unsafe fn code(this: *const Self) -> StatusCode { MapToLocalCode(Self::raw_code(this)) }

    #[inline]
    pub unsafe fn raw_code(this: *const Self) -> i32 {
        if Self::IsInlined((*this).rep_) {
            return Self::InlinedRepToCode((*this).rep_);
        }
        StatusRep::code(Self::RepToPointer((*this).rep_))
    }

    #[inline]
    pub unsafe fn message(this: *const Self) -> string_view {
        if !Self::IsInlined((*this).rep_) {
            string::to_string_view(StatusRep::message(Self::RepToPointer((*this).rep_)))
        } else if Self::IsMovedFrom((*this).rep_) {
            string_view::__Cr_new_i8_ptr_1bb49(Status_kMovedFromString.p() as *const i8)
        } else {
            string_view::__Cr_new_41bb1()
        }
    }

    #[inline]
    pub unsafe fn ToString(ret: *mut string, this: *const Self, mode: StatusToStringMode) {
        if Self::ok(this) {
            string::ctor_0(ret, c"OK".as_ptr(), rt::zeroed!(allocator_i8));
        } else {
            Self::ToStringSlow(ret, (*this).rep_, mode);
        }
    }

    #[inline]
    pub unsafe fn GetPayload(ret: *mut optional_Cord, this: *const Self, type_url: string_view) {
        if Self::IsInlined((*this).rep_) {
            *ret = optional_Cord::new(nullopt);
            return;
        }
        StatusRep::GetPayload(ret, Self::RepToPointer((*this).rep_), type_url);
    }

    #[inline]
    pub unsafe fn SetPayload(this: *mut Self, type_url: string_view, payload: *mut Cord) {
        if Self::ok(this) {
            return;
        }
        let rep = Self::PrepareToModify((*this).rep_);
        StatusRep::SetPayload(rep, type_url, &mut rt::scoped(Cord::new(payload)).0);
        (*this).rep_ = Self::PointerToRep(rep);
    }

    #[inline]
    pub unsafe fn ForEachPayload(this: *const Self, visitor: absl_FunctionRef_fn_99a9d) {
        if Self::IsInlined((*this).rep_) {
            return;
        }
        StatusRep::ForEachPayload(Self::RepToPointer((*this).rep_), visitor);
    }

    #[inline]
    pub unsafe fn IsInlined(rep: usize) -> bool { (rep & 1) != 0 }

    #[inline]
    pub unsafe fn IsMovedFrom(rep: usize) -> bool { (rep & 2) != 0 }

    #[inline]
    pub unsafe fn CodeToInlinedRep(code: StatusCode) -> usize { ((code as usize) << 2).wrapping_add(1) }

    #[inline]
    pub unsafe fn InlinedRepToCode(rep: usize) -> StatusCode { (rep >> 2) as StatusCode }

    #[inline]
    pub unsafe fn MovedFromRep() -> usize { Self::CodeToInlinedRep(status_code::kInternal) | 2 }

    #[inline]
    pub unsafe fn RepToPointer(rep: usize) -> *const StatusRep { rep as *const StatusRep }

    #[inline]
    pub unsafe fn PointerToRep(rep: *mut StatusRep) -> usize { rep as usize }

    #[inline]
    pub unsafe fn Ref(rep: usize) {
        if !Self::IsInlined(rep) {
            StatusRep::Ref(Self::RepToPointer(rep));
        }
    }

    #[inline]
    pub unsafe fn Unref(rep: usize) {
        if !Self::IsInlined(rep) {
            StatusRep::Unref(Self::RepToPointer(rep));
        }
    }
}

#[inline]
pub unsafe fn OkStatus(ret: *mut Status) { *ret = Status::new(); }

pub unsafe fn MakeErrorFromStringView_13(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorStringViewImpl_13(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

// FailedPreconditionError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn FailedPreconditionError(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorFromStringView_9(ret, message, loc);
}

// InternalError
#[inline]
pub unsafe fn InternalError(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorFromStringView_13(ret, message, loc);
}

// InvalidArgumentError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn InvalidArgumentError(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorFromStringView_3(ret, message, loc);
}

// OutOfRangeError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn OutOfRangeError(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorFromStringView_11(ret, message, loc);
}

// ResourceExhaustedError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn ResourceExhaustedError(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorFromStringView_8(ret, message, loc);
}

// UnknownError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn UnknownError(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorFromStringView_2(ret, message, loc);
}
