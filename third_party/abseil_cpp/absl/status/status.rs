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

use crate::copies::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::imports::{
    StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref, StrCat, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref, StrError,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_Payloads;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_Cord_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::no_destructor::NoDestructor;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_99a9d;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::{MapToLocalCode, StatusRep};

const _: () =
    assert!(align_of::<StatusRep>() >= 4, "absl::Status assumes it can use the bottom 2 bits of a StatusRep*.");

/// StatusCodeToString()
///
/// Returns the name for the status code, or "" if it is an unknown value.
pub unsafe fn StatusCodeToString(ret: *mut basic_string<i8>, code: StatusCode) {
    <basic_string<i8>>::ctor_string_view_0(ret, StatusCodeToStringView(code), rt::zeroed!(allocator<i8>));
}

/// StatusCodeToStringView()
///
/// Same as StatusCodeToString(), but returns a string_view.
pub unsafe fn StatusCodeToStringView(code: StatusCode) -> basic_string_view<i8, char_traits_i8> {
    match code {
        status_code::kOk => basic_string_view::<i8, char_traits_i8> {
            __data_: c"OK".as_ptr(),
            __size_: 2,
            _of: std::marker::PhantomData,
        },
        status_code::kCancelled => basic_string_view::<i8, char_traits_i8> {
            __data_: c"CANCELLED".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        status_code::kUnknown => basic_string_view::<i8, char_traits_i8> {
            __data_: c"UNKNOWN".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        status_code::kInvalidArgument => basic_string_view::<i8, char_traits_i8> {
            __data_: c"INVALID_ARGUMENT".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        status_code::kDeadlineExceeded => basic_string_view::<i8, char_traits_i8> {
            __data_: c"DEADLINE_EXCEEDED".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        status_code::kNotFound => basic_string_view::<i8, char_traits_i8> {
            __data_: c"NOT_FOUND".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        status_code::kAlreadyExists => basic_string_view::<i8, char_traits_i8> {
            __data_: c"ALREADY_EXISTS".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        status_code::kPermissionDenied => basic_string_view::<i8, char_traits_i8> {
            __data_: c"PERMISSION_DENIED".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
        status_code::kUnauthenticated => basic_string_view::<i8, char_traits_i8> {
            __data_: c"UNAUTHENTICATED".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
        status_code::kResourceExhausted => basic_string_view::<i8, char_traits_i8> {
            __data_: c"RESOURCE_EXHAUSTED".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        status_code::kFailedPrecondition => basic_string_view::<i8, char_traits_i8> {
            __data_: c"FAILED_PRECONDITION".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
        status_code::kAborted => basic_string_view::<i8, char_traits_i8> {
            __data_: c"ABORTED".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        status_code::kOutOfRange => basic_string_view::<i8, char_traits_i8> {
            __data_: c"OUT_OF_RANGE".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        status_code::kUnimplemented => basic_string_view::<i8, char_traits_i8> {
            __data_: c"UNIMPLEMENTED".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        status_code::kInternal => basic_string_view::<i8, char_traits_i8> {
            __data_: c"INTERNAL".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        status_code::kUnavailable => basic_string_view::<i8, char_traits_i8> {
            __data_: c"UNAVAILABLE".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        status_code::kDataLoss => basic_string_view::<i8, char_traits_i8> {
            __data_: c"DATA_LOSS".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        _ => basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    }
}

/// operator<<
///
/// Streams StatusCodeToString(code) to `os`.
pub unsafe fn op_shl(os: *mut ostream, code: StatusCode) -> *mut ostream {
    rt::temp!(t_1, basic_string<i8>);
    StatusCodeToString(t_1.p(), code);
    op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live())
}

impl Status {
    pub unsafe fn EmptyString() -> *const basic_string<i8> {
        if Status_EmptyString_kEmpty_guard.begin() {
            NoDestructor::<basic_string<i8>>::absl_ctor_0_121_eb742(Status_EmptyString_kEmpty.start());
            Status_EmptyString_kEmpty_guard.end();
        }
        NoDestructor::<basic_string<i8>>::get_const(Status_EmptyString_kEmpty.p())
    }
}

pub static Status_EmptyString_kEmpty: rt::Late<NoDestructor<basic_string<i8>>> = rt::Late::zeroed();

pub static Status_EmptyString_kEmpty_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Status {
    pub unsafe fn MovedFromString() -> *const basic_string<i8> {
        if Status_MovedFromString_kMovedFrom_guard.begin() {
            NoDestructor::<basic_string<i8>>::ctor_i8_array_ref_0(
                Status_MovedFromString_kMovedFrom.start(),
                Status_kMovedFromString.p(),
            );
            Status_MovedFromString_kMovedFrom_guard.end();
        }
        NoDestructor::<basic_string<i8>>::get_const(Status_MovedFromString_kMovedFrom.p())
    }
}

pub static Status_MovedFromString_kMovedFrom: rt::Late<NoDestructor<basic_string<i8>>> = rt::Late::zeroed();

pub static Status_MovedFromString_kMovedFrom_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Status {
    /// Returns a `Status` object which is not `ok()` but
    /// `code() == absl::StatusCode::kOk`. This is necessary to be compatible with
    /// `Status` objects created with an error code in a custom `ErrorSpace` that
    /// is mapped to the canonical code `absl::StatusCode::kOk`.
    pub unsafe fn MakeNonOkStatusWithOkCode(ret: *mut Self, message: basic_string_view<i8, char_traits_i8>) {
        let p_1 = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
        StatusRep::ctor(
            p_1,
            status_code::kOk,
            message,
            unique_ptr_Payloads::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        *ret = Self::new_usize(Self::PointerToRep(p_1));
    }
}

pub unsafe fn MakeStatusRepImpl_string_ref(
    inlined_rep: usize,
    msg: *mut basic_string<i8>,
    loc: SourceLocation,
) -> usize {
    let ok = inlined_rep == Status::CodeToInlinedRep(status_code::kOk);
    if ok {
        return inlined_rep;
    }
    if <basic_string<i8>>::__Cr_empty_const_672c8(msg) {
        return inlined_rep;
    }
    let rep = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
    StatusRep::ctor_string_void(
        rep,
        Status::InlinedRepToCode(inlined_rep),
        msg,
        unique_ptr_Payloads::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
    );
    if *loc.file_name().add(0) != 0 {
        StatusRep::AddSourceLocation(rep, loc);
    }
    Status::PointerToRep(rep)
}

pub unsafe fn MakeStatusRepImpl_string_view(
    inlined_rep: usize,
    msg: basic_string_view<i8, char_traits_i8>,
    loc: SourceLocation,
) -> usize {
    let ok = inlined_rep == Status::CodeToInlinedRep(status_code::kOk);
    if ok {
        return inlined_rep;
    }
    if msg.empty() {
        return inlined_rep;
    }
    let rep = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
    StatusRep::ctor(
        rep,
        Status::InlinedRepToCode(inlined_rep),
        msg,
        unique_ptr_Payloads::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
    );
    if *loc.file_name().add(0) != 0 {
        StatusRep::AddSourceLocation(rep, loc);
    }
    Status::PointerToRep(rep)
}

impl Status {
    /// Delegate factory in header that ensures CodeToInlinedRep is inlined
    /// where possible.
    pub unsafe fn MakeRepFromStringView(
        inlined_rep: usize,
        msg: basic_string_view<i8, char_traits_i8>,
        loc: SourceLocation,
    ) -> usize {
        MakeStatusRepImpl_string_view(inlined_rep, msg, loc)
    }

    /// Same as above but for rvalue string.
    pub unsafe fn MakeRepFromStringRvalue(
        inlined_rep: usize,
        msg: *mut basic_string<i8>,
        loc: SourceLocation,
    ) -> usize {
        MakeStatusRepImpl_string_ref(inlined_rep, msg, loc)
    }

    /// An out-of-line AddSourceLocation that mutates rep directly.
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

    pub unsafe fn WithContextImpl(rep: usize, context: basic_string_view<i8, char_traits_i8>) -> usize {
        if context.empty() {
            return rep;
        }
        let rep_ptr = Self::PrepareToModify(rep);
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*rep_ptr).message_) {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_string_view_0(t_1.p(), context, rt::zeroed!(allocator<i8>));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*rep_ptr).message_, t_1.live());
            }
        } else {
            StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref(
                &raw mut (*rep_ptr).message_,
                &AlphaNum::new(c"; ".as_ptr()),
                &AlphaNum::new_string_view(context),
            );
        }
        Self::PointerToRep(rep_ptr)
    }

    /// REQUIRES: !ok()
    /// Ensures rep is not inlined or shared with any other Status.
    pub unsafe fn PrepareToModify(rep: usize) -> *mut StatusRep {
        if Self::IsInlined(rep) {
            let p_1 = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
            StatusRep::ctor(
                p_1,
                Self::InlinedRepToCode(rep),
                basic_string_view::<i8, char_traits_i8>::new(),
                unique_ptr_Payloads::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
            return p_1;
        }
        StatusRep::CloneAndUnref(Self::RepToPointer(rep))
    }

    pub unsafe fn ToStringSlow(ret: *mut basic_string<i8>, rep: usize, mode: StatusToStringMode) {
        if Self::IsInlined(rep) {
            {
                rt::temp!(t_1, basic_string<i8>);
                StatusCodeToString(t_1.p(), Self::InlinedRepToCode(rep));
                StrCat(ret, &AlphaNum::new_allocator_i8(t_1.live()), &AlphaNum::new(c": ".as_ptr()));
            }
            return;
        }
        StatusRep::ToString(ret, Self::RepToPointer(rep), mode);
    }
}

/// operator<<()
///
/// Prints a human-readable representation of `x` to `os`.
pub unsafe fn op_shl_Status_ref(os: *mut ostream, x: *const Status) -> *mut ostream {
    {
        rt::temp!(t_1, basic_string<i8>);
        Status::ToString(t_1.p(), x, status_to_string_mode::kWithEverything);
        op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live());
    }
    os
}

/// We use an int in the template parameter to shorten mangled names.
pub unsafe fn MakeErrorStringViewImpl<const ERROR_CODE: i32>(
    ret: *mut Status,
    message: basic_string_view<i8, char_traits_i8>,
    loc: SourceLocation,
) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(ERROR_CODE, message, loc);
}

// Same as above, but for rvalue std::string.

// Same as above, but for rvalue strings.

/// We use an int in the template parameter to shorten mangled names.
pub unsafe fn MakeErrorStringRvalueImpl<const ERROR_CODE: i32>(
    ret: *mut Status,
    message: *mut basic_string<i8>,
    loc: SourceLocation,
) {
    *ret = Status::new_string_void(ERROR_CODE, message, loc);
}

/// IsAborted()
/// IsAlreadyExists()
/// IsCancelled()
/// IsDataLoss()
/// IsDeadlineExceeded()
/// IsFailedPrecondition()
/// IsInternal()
/// IsInvalidArgument()
/// IsNotFound()
/// IsOutOfRange()
/// IsPermissionDenied()
/// IsResourceExhausted()
/// IsUnauthenticated()
/// IsUnavailable()
/// IsUnimplemented()
/// IsUnknown()
///
/// These convenience functions return `true` if a given status matches the
/// `absl::StatusCode` error code of its associated function.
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

/// ErrnoToStatusCode()
///
/// Returns the StatusCode for `error_number`, which should be an `errno` value.
/// See https://en.cppreference.com/w/cpp/error/errno_macros and similar
/// references.
pub unsafe fn ErrnoToStatusCode(error_number: i32) -> StatusCode {
    match error_number {
        0 => status_code::kOk,
        // Invalid argument
        // Filename too long
        // Argument list too long
        // Destination address required
        // Mathematics argument out of domain of function
        // Bad address
        // Illegal byte sequence
        // Protocol not available
        // Not a socket
        // Inappropriate I/O control operation
        // Protocol wrong type for socket
        // Invalid seek
        22 | 36 | 7 | 89 | 33 | 14 | 84 | 92 | 88 | 25 | 91 | 29 => status_code::kInvalidArgument,
        // Connection timed out
        110 => status_code::kDeadlineExceeded,
        // No such device
        // No such file or directory
        // No medium found
        // No such device or address
        // No such process
        19 | 2 | 123 | 6 | 3 => status_code::kNotFound,
        // File exists
        // Address not available
        // Connection already in progress
        // Name not unique on network
        17 | 99 | 114 | 76 => status_code::kAlreadyExists,
        // Operation not permitted
        // Permission denied
        // Required key not available
        // Read only file system
        1 | 13 | 126 | 30 => status_code::kPermissionDenied,
        // Directory not empty
        // Is a directory
        // Not a directory
        // Address already in use
        // Invalid file descriptor
        // File descriptor in bad state
        // Device or resource busy
        // No child processes
        // Socket is connected
        // Is a named type file
        // Block device required
        // The socket is not connected
        // Broken pipe
        // Cannot send after transport endpoint shutdown
        // Text file busy
        // Protocol driver not attached
        39 | 21 | 20 | 98 | 9 | 77 | 16 | 10 | 106 | 120 | 15 | 107 | 32 | 108 | 26 | 49 => {
            status_code::kFailedPrecondition
        }
        // No space left on device
        // Disk quota exceeded
        // Too many open files
        // Too many links
        // Too many open files in system
        // No buffer space available
        // Not enough space
        // Too many users
        28 | 122 | 24 | 31 | 23 | 105 | 12 | 87 => status_code::kResourceExhausted,
        // Channel number out of range
        // File too large
        // Value too large to be stored in data type
        // Result too large
        44 | 27 | 75 | 34 => status_code::kOutOfRange,
        // Package not installed
        // Function not implemented
        // Operation not supported
        // Address family not supported
        // Protocol family not supported
        // Protocol not supported
        // Socket type not supported
        // Improper link
        65 | 38 | 95 | 97 | 96 | 93 | 94 | 18 => status_code::kUnimplemented,
        // Resource temporarily unavailable
        // Communication error on send
        // Connection refused
        // Connection aborted
        // Connection reset
        // Interrupted function call
        // Host is down
        // Host is unreachable
        // Network is down
        // Connection aborted by network
        // Network unreachable
        // No locks available
        // Link has been severed
        // Machine is not on the network
        11 | 70 | 111 | 103 | 104 | 4 | 112 | 113 | 100 | 102 | 101 | 37 | 67 | 64 => status_code::kUnavailable,
        // Resource deadlock avoided
        // Stale file handle
        35 | 116 => status_code::kAborted,
        // Operation cancelled
        125 => status_code::kCancelled,
        _ => status_code::kUnknown,
    }
}

pub unsafe fn MessageForErrnoToStatus(
    ret: *mut basic_string<i8>,
    error_number: i32,
    message: basic_string_view<i8, char_traits_i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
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

/// ErrnoToStatus()
///
/// Convenience function that creates a `absl::Status` using an `error_number`,
/// which should be an `errno` value.
pub unsafe fn ErrnoToStatus(
    ret: *mut Status,
    error_number: i32,
    message: basic_string_view<i8, char_traits_i8>,
    loc: SourceLocation,
) {
    *ret = {
        rt::temp!(t_1, basic_string<i8>);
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

/// Retrieves a message's status as a null terminated C string. The lifetime of
/// this string is tied to the lifetime of the status object itself.
///
/// If the status's message is empty, the empty string is returned.
///
/// StatusMessageAsCStr exists for C support. Use `status.message()` in C++.
pub unsafe fn StatusMessageAsCStr(status: *const Status) -> *const i8 {
    // As an internal implementation detail, we guarantee that if status.message()
    // is non-empty, then the resulting string_view is null terminated.
    let sv_message = Status::message(status);
    if sv_message.empty() { rt::EMPTY.as_ptr() } else { sv_message.data() }
}

// The following canonical error codes should always be in sync with
// https://github.com/googleapis/googleapis/blob/master/google/rpc/code.proto.

/// absl::StatusCode
///
/// An `absl::StatusCode` is an enumerated type indicating either no error ("OK")
/// or an error condition. In most cases, an `absl::Status` indicates a
/// recoverable error, and the purpose of signalling an error is to indicate what
/// action to take in response to that error. These error codes map to the proto
/// RPC error codes indicated in https://cloud.google.com/apis/design/errors.
///
/// The errors listed below are the canonical errors associated with
/// `absl::Status` and are used throughout the codebase. As a result, these
/// error codes are somewhat generic.
///
/// In general, try to return the most specific error that applies if more than
/// one error may pertain. For example, prefer `kOutOfRange` over
/// `kFailedPrecondition` if both codes apply. Similarly prefer `kNotFound` or
/// `kAlreadyExists` over `kFailedPrecondition`.
///
/// Because these errors may cross RPC boundaries, these codes are tied to the
/// `google.rpc.Code` definitions within
/// https://github.com/googleapis/googleapis/blob/master/google/rpc/code.proto
/// The string value of these RPC codes is denoted within each enum below.
///
/// If your error handling code requires more context, you can attach payloads
/// to your status. See `absl::Status::SetPayload()` and
/// `absl::Status::GetPayload()` below.
pub type StatusCode = i32;
pub mod status_code {
    /// StatusCode::kOk
    ///
    /// kOK (gRPC code "OK") does not indicate an error; this value is returned on
    /// success. It is typical to check for this value before proceeding on any
    /// given call across an API or RPC boundary. To check this value, use the
    /// `absl::Status::ok()` member function rather than inspecting the raw code.
    pub const kOk: i32 = 0;
    /// StatusCode::kCancelled
    ///
    /// kCancelled (gRPC code "CANCELLED") indicates the operation was cancelled,
    /// typically by the caller.
    pub const kCancelled: i32 = 1;
    /// StatusCode::kUnknown
    ///
    /// kUnknown (gRPC code "UNKNOWN") indicates an unknown error occurred. In
    /// general, more specific errors should be raised, if possible. Errors raised
    /// by APIs that do not return enough error information may be converted to
    /// this error.
    pub const kUnknown: i32 = 2;
    /// StatusCode::kInvalidArgument
    ///
    /// kInvalidArgument (gRPC code "INVALID_ARGUMENT") indicates the caller
    /// specified an invalid argument, such as a malformed filename. Note that use
    /// of such errors should be narrowly limited to indicate the invalid nature of
    /// the arguments themselves. Errors with validly formed arguments that may
    /// cause errors with the state of the receiving system should be denoted with
    /// `kFailedPrecondition` instead.
    pub const kInvalidArgument: i32 = 3;
    /// StatusCode::kDeadlineExceeded
    ///
    /// kDeadlineExceeded (gRPC code "DEADLINE_EXCEEDED") indicates a deadline
    /// expired before the operation could complete. For operations that may change
    /// state within a system, this error may be returned even if the operation has
    /// completed successfully. For example, a successful response from a server
    /// could have been delayed long enough for the deadline to expire.
    pub const kDeadlineExceeded: i32 = 4;
    /// StatusCode::kNotFound
    ///
    /// kNotFound (gRPC code "NOT_FOUND") indicates some requested entity (such as
    /// a file or directory) was not found.
    ///
    /// `kNotFound` is useful if a request should be denied for an entire class of
    /// users, such as during a gradual feature rollout or undocumented allow list.
    /// If a request should be denied for specific sets of users, such as through
    /// user-based access control, use `kPermissionDenied` instead.
    pub const kNotFound: i32 = 5;
    /// StatusCode::kAlreadyExists
    ///
    /// kAlreadyExists (gRPC code "ALREADY_EXISTS") indicates that the entity a
    /// caller attempted to create (such as a file or directory) is already
    /// present.
    pub const kAlreadyExists: i32 = 6;
    /// StatusCode::kPermissionDenied
    ///
    /// kPermissionDenied (gRPC code "PERMISSION_DENIED") indicates that the caller
    /// does not have permission to execute the specified operation. Note that this
    /// error is different than an error due to an *un*authenticated user. This
    /// error code does not imply the request is valid or the requested entity
    /// exists or satisfies any other pre-conditions.
    ///
    /// `kPermissionDenied` must not be used for rejections caused by exhausting
    /// some resource. Instead, use `kResourceExhausted` for those errors.
    /// `kPermissionDenied` must not be used if the caller cannot be identified.
    /// Instead, use `kUnauthenticated` for those errors.
    pub const kPermissionDenied: i32 = 7;
    /// StatusCode::kResourceExhausted
    ///
    /// kResourceExhausted (gRPC code "RESOURCE_EXHAUSTED") indicates some resource
    /// has been exhausted, perhaps a per-user quota, or perhaps the entire file
    /// system is out of space.
    pub const kResourceExhausted: i32 = 8;
    /// StatusCode::kFailedPrecondition
    ///
    /// kFailedPrecondition (gRPC code "FAILED_PRECONDITION") indicates that the
    /// operation was rejected because the system is not in a state required for
    /// the operation's execution. For example, a directory to be deleted may be
    /// non-empty, an "rmdir" operation is applied to a non-directory, etc.
    ///
    /// Some guidelines that may help a service implementer in deciding between
    /// `kFailedPrecondition`, `kAborted`, and `kUnavailable`:
    ///
    ///  (a) Use `kUnavailable` if the client can retry just the failing call.
    ///  (b) Use `kAborted` if the client should retry at a higher transaction
    ///      level (such as when a client-specified test-and-set fails, indicating
    ///      the client should restart a read-modify-write sequence).
    ///  (c) Use `kFailedPrecondition` if the client should not retry until
    ///      the system state has been explicitly fixed. For example, if a "rmdir"
    ///      fails because the directory is non-empty, `kFailedPrecondition`
    ///      should be returned since the client should not retry unless
    ///      the files are deleted from the directory.
    pub const kFailedPrecondition: i32 = 9;
    /// StatusCode::kAborted
    ///
    /// kAborted (gRPC code "ABORTED") indicates the operation was aborted,
    /// typically due to a concurrency issue such as a sequencer check failure or a
    /// failed transaction.
    ///
    /// See the guidelines above for deciding between `kFailedPrecondition`,
    /// `kAborted`, and `kUnavailable`.
    pub const kAborted: i32 = 10;
    /// StatusCode::kOutOfRange
    ///
    /// kOutOfRange (gRPC code "OUT_OF_RANGE") indicates the operation was
    /// attempted past the valid range, such as seeking or reading past an
    /// end-of-file.
    ///
    /// Unlike `kInvalidArgument`, this error indicates a problem that may
    /// be fixed if the system state changes. For example, a 32-bit file
    /// system will generate `kInvalidArgument` if asked to read at an
    /// offset that is not in the range [0,2^32-1], but it will generate
    /// `kOutOfRange` if asked to read from an offset past the current
    /// file size.
    ///
    /// There is a fair bit of overlap between `kFailedPrecondition` and
    /// `kOutOfRange`.  We recommend using `kOutOfRange` (the more specific
    /// error) when it applies so that callers who are iterating through
    /// a space can easily look for an `kOutOfRange` error to detect when
    /// they are done.
    pub const kOutOfRange: i32 = 11;
    /// StatusCode::kUnimplemented
    ///
    /// kUnimplemented (gRPC code "UNIMPLEMENTED") indicates the operation is not
    /// implemented or supported in this service. In this case, the operation
    /// should not be re-attempted.
    pub const kUnimplemented: i32 = 12;
    /// StatusCode::kInternal
    ///
    /// kInternal (gRPC code "INTERNAL") indicates an internal error has occurred
    /// and some invariants expected by the underlying system have not been
    /// satisfied. This error code is reserved for serious errors.
    pub const kInternal: i32 = 13;
    /// StatusCode::kUnavailable
    ///
    /// kUnavailable (gRPC code "UNAVAILABLE") indicates the service is currently
    /// unavailable and that this is most likely a transient condition. An error
    /// such as this can be corrected by retrying with a backoff scheme. Note that
    /// it is not always safe to retry non-idempotent operations.
    ///
    /// See the guidelines above for deciding between `kFailedPrecondition`,
    /// `kAborted`, and `kUnavailable`.
    pub const kUnavailable: i32 = 14;
    /// StatusCode::kDataLoss
    ///
    /// kDataLoss (gRPC code "DATA_LOSS") indicates that unrecoverable data loss or
    /// corruption has occurred. As this error is serious, proper alerting should
    /// be attached to errors such as this.
    pub const kDataLoss: i32 = 15;
    /// StatusCode::kUnauthenticated
    ///
    /// kUnauthenticated (gRPC code "UNAUTHENTICATED") indicates that the request
    /// does not have valid authentication credentials for the operation. Correct
    /// the authentication and try again.
    pub const kUnauthenticated: i32 = 16;
    /// StatusCode::DoNotUseReservedForFutureExpansionUseDefaultInSwitchInstead_
    ///
    /// NOTE: this error code entry should not be used and you should not rely on
    /// its value, which may change.
    ///
    /// The purpose of this enumerated value is to force people who handle status
    /// codes with `switch()` statements to *not* simply enumerate all possible
    /// values, but instead provide a "default:" case. Providing such a default
    /// case ensures that code will compile when new codes are added.
    pub const kDoNotUseReservedForFutureExpansionUseDefaultInSwitchInstead_: i32 = 20;
}

/// absl::StatusToStringMode
///
/// An `absl::StatusToStringMode` is an enumerated type indicating how
/// `absl::Status::ToString()` should construct the output string for a non-ok
/// status.
pub type StatusToStringMode = i32;
pub mod status_to_string_mode {
    /// ToString will not contain any extra data (such as payloads). It will only
    /// contain the error code and message, if any.
    pub const kWithNoExtraData: i32 = 0;
    /// ToString will contain the payloads.
    pub const kWithPayload: i32 = 1 << 0;
    /// ToString will contain the source locations.
    pub const kWithSourceLocation: i32 = 1 << 1;
    /// ToString will include all the extra data this Status has.
    pub const kWithEverything: i32 = !kWithNoExtraData;
    /// Default mode used by ToString. Its exact value might change in the future.
    pub const kDefault: i32 = kWithPayload;
}

/// absl::StatusToStringMode is specified as a bitmask type, which means the
/// following operations must be provided:
#[inline]
pub unsafe fn op_and(lhs: StatusToStringMode, rhs: StatusToStringMode) -> StatusToStringMode { lhs & rhs }

/// absl::Status
///
/// The `absl::Status` class is generally used to gracefully handle errors
/// across API boundaries (and in particular across RPC boundaries). Some of
/// these errors may be recoverable, but others may not. Most
/// functions which can produce a recoverable error should be designed to return
/// either an `absl::Status` (or the similar `absl::StatusOr<T>`, which holds
/// either an object of type `T` or an error).
///
/// API developers should construct their functions to return `absl::OkStatus()`
/// upon success, or an `absl::StatusCode` upon another type of error (e.g
/// an `absl::StatusCode::kInvalidArgument` error). The API provides convenience
/// functions to construct each status code.
///
/// Example:
///
/// absl::Status myFunction(absl::string_view fname, ...) {
///   ...
///   // encounter error
///   if (error condition) {
///     // Construct an absl::StatusCode::kInvalidArgument error
///     return absl::InvalidArgumentError("bad mode");
///   }
///   // else, return OK
///   return absl::OkStatus();
/// }
///
/// Users handling status error codes should prefer checking for an OK status
/// using the `ok()` member function. Handling multiple error codes may justify
/// use of switch statement, but only check for error codes you know how to
/// handle; do not try to exhaustively match against all canonical error codes.
/// Errors that cannot be handled should be logged and/or propagated for higher
/// levels to deal with. If you do use a switch statement, make sure that you
/// also provide a `default:` switch case, so that code does not break as other
/// canonical codes are added to the API.
///
/// Example:
///
///   absl::Status result = DoSomething();
///   if (!result.ok()) {
///     LOG(ERROR) << result;
///   }
///
///   // Provide a default if switching on multiple error codes
///   switch (result.code()) {
///     // The user hasn't authenticated. Ask them to reauth
///     case absl::StatusCode::kUnauthenticated:
///       DoReAuth();
///       break;
///     // The user does not have permission. Log an error.
///     case absl::StatusCode::kPermissionDenied:
///       LOG(ERROR) << result;
///       break;
///     // Propagate the error otherwise.
///     default:
///       return true;
///   }
///
/// An `absl::Status` can optionally include a payload with more information
/// about the error. Typically, this payload serves one of several purposes:
///
///   * It may provide more fine-grained semantic information about the error to
///     facilitate actionable remedies.
///   * It may provide human-readable contextual information that is more
///     appropriate to display to an end user.
///
/// Example:
///
///   absl::Status result = DoSomething();
///   // Inform user to retry after 30 seconds
///   // See more error details in googleapis/google/rpc/error_details.proto
///   if (absl::IsResourceExhausted(result)) {
///     google::rpc::RetryInfo info;
///     info.retry_delay().seconds() = 30;
///     // Payloads require a unique key (a URL to ensure no collisions with
///     // other payloads), and an `absl::Cord` to hold the encoded data.
///     absl::string_view url = "type.googleapis.com/google.rpc.RetryInfo";
///     result.SetPayload(url, info.SerializeAsCord());
///     return result;
///   }
///
/// For documentation see https://abseil.io/docs/cpp/guides/status.
///
/// Returned Status objects may not be ignored. status_internal.h has a forward
/// declaration of the form
/// class ABSL_MUST_USE_RESULT Status;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Status {
    /// Status supports two different representations.
    ///  - When the low bit is set it is an inlined representation.
    ///    It uses the canonical error space, no message or payload.
    ///    The error code is (rep_ >> 2).
    ///    The (rep_ & 2) bit is the "moved from" indicator, used in IsMovedFrom().
    ///  - When the low bit is off it is an external representation.
    ///    In this case all the data comes from a heap allocated Rep object.
    ///    rep_ is a status_internal::StatusRep* pointer to that structure.
    pub rep_: usize,
}

impl rt::Destroy for Status {
    #[inline(always)]
    unsafe fn destroy(this: *mut Status) { Status::dtor(this) }
}

impl Status {
    /// Appends the `loc` to the current location chain inside the status, iff the
    /// status is non-ok and contains a non-empty message.
    #[inline]
    pub unsafe fn AddSourceLocation(this: *mut Self, loc: SourceLocation) {
        if Self::ok(this) {
            return;
        }
        (*this).rep_ = Self::AddSourceLocationImpl((*this).rep_, loc);
        // This hint tells the optimizer that the status is still not ok after the
        // AddSourceLocation() call. This is useful when passing a known !ok status
        // to StatusOr. StatusOr checks for ok() on its constructor and this assume
        // helps the optimizer remove that check.
    }

    /// Status::WithSourceLocation()
    ///
    /// Appends the `loc` to the current location chain inside the status iff the
    /// status is non-ok and contains a non-empty message, and returns an rvalue
    /// reference to `*this`.
    ///
    /// Example:
    ///
    ///   Status Finalize(...);
    ///
    ///   Status DoSomething(...) {
    ///     ...
    ///     return Finalize().WithSourceLocation();
    ///   }
    #[inline]
    pub unsafe fn WithSourceLocation(this: *mut Self, loc: SourceLocation) -> *mut Self {
        Self::AddSourceLocation(this, loc);
        this
    }

    /// Underlying constructor for status from a rep_.
    #[inline]
    pub unsafe fn new_usize(rep: usize) -> Self { Self { rep_: rep } }
}

/// MSVC 14.0 limitation requires the const.
pub static Status_kMovedFromString: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"Status accessed after move."));

impl Status {
    // Constructors

    // ------------------------------------------------------------------------------
    // Implementation details follow
    // ------------------------------------------------------------------------------

    /// This default constructor creates an OK status with no message or payload.
    /// Avoid this constructor and prefer explicit construction of an OK status
    /// with `absl::OkStatus()`.
    #[inline]
    pub unsafe fn new() -> Self { Self::new_StatusCode(status_code::kOk) }

    /// Creates a status in the canonical error space with the specified
    /// code, and an empty error message.
    #[inline]
    pub unsafe fn new_StatusCode(code: StatusCode) -> Self { Self::new_usize(Self::CodeToInlinedRep(code)) }

    /// Creates a status in the canonical error space with the specified
    /// `absl::StatusCode` and error message.  If `code == absl::StatusCode::kOk`,
    /// `msg` is ignored and an object identical to an OK status is constructed.
    ///
    /// The `msg` string must be in UTF-8. The implementation may complain (e.g.,
    /// by printing a warning) if it is not.
    ///
    /// The `loc` is the SourceLocation of the callsite. It will be stored in the
    /// Status iff `code != absl::StatusCode::kOk` and `!msg.empty()`.
    #[inline]
    pub unsafe fn new_StatusCode_string_view_SourceLocation(
        code: StatusCode,
        msg: basic_string_view<i8, char_traits_i8>,
        loc: SourceLocation,
    ) -> Self {
        Self::new_usize(Self::MakeRepFromStringView(Self::CodeToInlinedRep(code), msg, loc))
    }

    /// Same as above but for rvalue string.
    /// Note: using a template to disambiguate the case of matching string_view and
    /// string&& (e.g. char*) as a template lowers the priority of the overload.
    #[inline]
    pub unsafe fn new_string_void(code: StatusCode, msg: *mut basic_string<i8>, loc: SourceLocation) -> Self {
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

    // Move operators

    /// The moved-from state is valid but unspecified.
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

    /// Status::ok()
    ///
    /// Returns `true` if `this->code()` == `absl::StatusCode::kOk`,
    /// indicating the absence of an error.
    /// Prefer checking for an OK status using this member function.
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { (*this).rep_ == Self::CodeToInlinedRep(status_code::kOk) }

    /// Status::code()
    ///
    /// Returns the canonical error code of type `absl::StatusCode` of this status.
    #[inline]
    pub unsafe fn code(this: *const Self) -> StatusCode { MapToLocalCode(Self::raw_code(this)) }

    /// Status::raw_code()
    ///
    /// Returns a raw (canonical) error code corresponding to the enum value of
    /// `google.rpc.Code` definitions within
    /// https://github.com/googleapis/googleapis/blob/master/google/rpc/code.proto.
    /// These values could be out of the range of canonical `absl::StatusCode`
    /// enum values.
    ///
    /// NOTE: This function should only be called when converting to an associated
    /// wire format. Use `Status::code()` for error handling.
    #[inline]
    pub unsafe fn raw_code(this: *const Self) -> i32 {
        if Self::IsInlined((*this).rep_) {
            return Self::InlinedRepToCode((*this).rep_);
        }
        StatusRep::code(Self::RepToPointer((*this).rep_))
    }

    /// Status::message()
    ///
    /// Returns the error message associated with this error code, if available.
    /// Note that this message rarely describes the error code.  It is not unusual
    /// for the error message to be the empty string. As a result, prefer
    /// `operator<<` or `Status::ToString()` for debug logging.
    #[inline]
    pub unsafe fn message(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        if !Self::IsInlined((*this).rep_) {
            <basic_string<i8>>::to_string_view(StatusRep::message(Self::RepToPointer((*this).rep_)))
        } else if Self::IsMovedFrom((*this).rep_) {
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Status_kMovedFromString.p() as *const i8)
        } else {
            basic_string_view::<i8, char_traits_i8>::new()
        }
    }

    // `ToString` has stubs in SWIG to remain backward compatible with the old
    // format by calling `util::StatusToString`, to save migration cost.

    /// Status::ToString()
    ///
    /// Returns a string based on the `mode`. By default, it returns combination of
    /// the error code name, the message and any associated payload messages. This
    /// string is designed simply to be human readable and its exact format should
    /// not be load bearing. Do not depend on the exact format of the result of
    /// `ToString()` which is subject to change.
    ///
    /// The printed code name and the message are generally substrings of the
    /// result, and the payloads to be printed use the status payload printer
    /// mechanism (which is internal).
    #[inline]
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self, mode: StatusToStringMode) {
        if Self::ok(this) {
            <basic_string<i8>>::ctor_0(ret, c"OK".as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            Self::ToStringSlow(ret, (*this).rep_, mode);
        }
    }

    // ----------------------------------------------------------------------------
    // Payload Management APIs
    // ----------------------------------------------------------------------------

    // A payload may be attached to a status to provide additional context to an
    // error that may not be satisfied by an existing `absl::StatusCode`.
    // Typically, this payload serves one of several purposes:
    //
    //   * It may provide more fine-grained semantic information about the error
    //     to facilitate actionable remedies.
    //   * It may provide human-readable contextual information that is more
    //     appropriate to display to an end user.
    //
    // A payload consists of a [key,value] pair, where the key is a string
    // referring to a unique "type URL" and the value is an object of type
    // `absl::Cord` to hold the contextual data.
    //
    // The "type URL" should be unique and follow the format of a URL
    // (https://en.wikipedia.org/wiki/URL) and, ideally, provide some
    // documentation or schema on how to interpret its associated data. For
    // example, the default type URL for a protobuf message type is
    // "type.googleapis.com/packagename.messagename". Other custom wire formats
    // should define the format of type URL in a similar practice so as to
    // minimize the chance of conflict between type URLs.
    // Users should ensure that the type URL can be mapped to a concrete
    // C++ type if they want to deserialize the payload and read it effectively.
    //
    // To attach a payload to a status object, call `Status::SetPayload()`,
    // passing it the type URL and an `absl::Cord` of associated data. Similarly,
    // to extract the payload from a status, call `Status::GetPayload()`. You
    // may attach multiple payloads (with differing type URLs) to any given
    // status object, provided that the status is currently exhibiting an error
    // code (i.e. is not OK).

    /// Status::GetPayload()
    ///
    /// Gets the payload of a status given its unique `type_url` key, if present.
    #[inline]
    pub unsafe fn GetPayload(
        ret: *mut __Cr_optional_695cf<Cord, __optional_move_base_Cord_0>,
        this: *const Self,
        type_url: basic_string_view<i8, char_traits_i8>,
    ) {
        if Self::IsInlined((*this).rep_) {
            *ret = __Cr_optional_695cf::<Cord, __optional_move_base_Cord_0>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        StatusRep::GetPayload(ret, Self::RepToPointer((*this).rep_), type_url);
    }

    /// Status::SetPayload()
    ///
    /// Sets the payload for a non-ok status using a `type_url` key, overwriting
    /// any existing payload for that `type_url`.
    ///
    /// NOTE: This function does nothing if the Status is ok.
    #[inline]
    pub unsafe fn SetPayload(this: *mut Self, type_url: basic_string_view<i8, char_traits_i8>, payload: *mut Cord) {
        if Self::ok(this) {
            return;
        }
        let rep = Self::PrepareToModify((*this).rep_);
        StatusRep::SetPayload(rep, type_url, &mut rt::scoped(Cord::new(payload)).0);
        (*this).rep_ = Self::PointerToRep(rep);
    }

    // Status::ForEachPayload()
    //
    // Iterates over the stored payloads and calls the
    // `visitor(type_key, payload)` callable for each one.
    //
    // NOTE: The order of calls to `visitor()` is not specified and may change at
    // any time.
    //
    // NOTE: Any mutation on the same 'absl::Status' object during visitation is
    // forbidden and could result in undefined behavior.
    // FunctionRef doesn't work nicely with Swig.
    // TODO(b/189736749): Consider making this available once FunctionRef is
    // supported.

    #[inline]
    pub unsafe fn ForEachPayload(this: *const Self, visitor: absl_FunctionRef_fn_99a9d) {
        if Self::IsInlined((*this).rep_) {
            return;
        }
        StatusRep::ForEachPayload(Self::RepToPointer((*this).rep_), visitor);
    }

    /// Returns whether rep contains an inlined representation.
    /// See rep_ for details.
    #[inline]
    pub unsafe fn IsInlined(rep: usize) -> bool { (rep & 1) != 0 }

    /// Indicates whether this Status was the rhs of a move operation. See rep_
    /// for details.
    #[inline]
    pub unsafe fn IsMovedFrom(rep: usize) -> bool { (rep & 2) != 0 }

    /// Convert between error::Code and the inlined uintptr_t representation used
    /// by rep_. See rep_ for details.
    #[inline]
    pub unsafe fn CodeToInlinedRep(code: StatusCode) -> usize { ((code as usize) << 2).wrapping_add(1) }

    #[inline]
    pub unsafe fn InlinedRepToCode(rep: usize) -> StatusCode { (rep >> 2) as StatusCode }

    #[inline]
    pub unsafe fn MovedFromRep() -> usize { Self::CodeToInlinedRep(status_code::kInternal) | 2 }

    #[inline]
    pub unsafe fn RepToPointer(rep: usize) -> *const StatusRep { rep as *const StatusRep }

    /// Converts between StatusRep* and the external uintptr_t representation used
    /// by rep_. See rep_ for details.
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

/// OkStatus()
///
/// Returns an OK status, equivalent to a default constructed instance. Prefer
/// usage of `absl::OkStatus()` when constructing such an OK status.
#[inline]
pub unsafe fn OkStatus(ret: *mut Status) { *ret = Status::new(); }

pub unsafe fn MakeErrorFromStringView<const ERROR_CODE: i32>(
    ret: *mut Status,
    message: basic_string_view<i8, char_traits_i8>,
    loc: SourceLocation,
) {
    MakeErrorStringViewImpl::<ERROR_CODE>(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    core::mem::forget(_out);
}

pub unsafe fn MakeErrorFromStringRvalue<const ERROR_CODE: i32>(
    ret: *mut Status,
    message: *mut basic_string<i8>,
    loc: SourceLocation,
) {
    MakeErrorStringRvalueImpl::<ERROR_CODE>(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    core::mem::forget(_out);
}

/// FailedPreconditionError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn FailedPreconditionError(
    ret: *mut Status,
    message: basic_string_view<i8, char_traits_i8>,
    loc: SourceLocation,
) {
    MakeErrorFromStringView::<9>(ret, message, loc);
}

/// InternalError
#[inline]
pub unsafe fn InternalError(ret: *mut Status, message: basic_string_view<i8, char_traits_i8>, loc: SourceLocation) {
    MakeErrorFromStringView::<13>(ret, message, loc);
}

/// InvalidArgumentError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn InvalidArgumentError(
    ret: *mut Status,
    message: basic_string_view<i8, char_traits_i8>,
    loc: SourceLocation,
) {
    MakeErrorFromStringView::<3>(ret, message, loc);
}

/// OutOfRangeError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn OutOfRangeError(ret: *mut Status, message: basic_string_view<i8, char_traits_i8>, loc: SourceLocation) {
    MakeErrorFromStringView::<11>(ret, message, loc);
}

/// ResourceExhaustedError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn ResourceExhaustedError(
    ret: *mut Status,
    message: basic_string_view<i8, char_traits_i8>,
    loc: SourceLocation,
) {
    MakeErrorFromStringView::<8>(ret, message, loc);
}

/// UnknownError
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn UnknownError(ret: *mut Status, message: basic_string_view<i8, char_traits_i8>, loc: SourceLocation) {
    MakeErrorFromStringView::<2>(ret, message, loc);
}
