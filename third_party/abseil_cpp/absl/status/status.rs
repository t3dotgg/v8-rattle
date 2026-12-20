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

use crate::imports::{str_append_with_b, str_cat, str_cat_with_c, str_error};
use crate::lib::absl::base::no_destructor::NoDestructor;
use crate::lib::absl::functional::function_ref::FunctionRef_17;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::memory::{UniquePtrPayloads, allocator};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseCord, optional_2};
use crate::lib::ostream::{basic_ostream, print_string};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::{StatusRep, map_to_local_code};
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::log_message::StringifySink;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::absl_stringify;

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
/// one error may pertain. For example, prefer `OutOfRange` over
/// `FailedPrecondition` if both codes apply. Similarly prefer `kNotFound` or
/// `AlreadyExists` over `FailedPrecondition`.
///
/// Because these errors may cross RPC boundaries, these codes are tied to the
/// `google.rpc.Code` definitions within
/// https://github.com/googleapis/googleapis/blob/master/google/rpc/code.proto
/// The string value of these RPC codes is denoted within each enum below.
///
/// If your error handling code requires more context, you can attach payloads
/// to your status. See `absl::Status::set_payload()` and
/// `absl::Status::get_payload()` below.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusCode {
    /// StatusCode::Ok
    ///
    /// OK (gRPC code "OK") does not indicate an error; this value is returned on
    /// success. It is typical to check for this value before proceeding on any
    /// given call across an API or RPC boundary. To check this value, use the
    /// `absl::Status::ok()` member function rather than inspecting the raw code.
    Ok = 0,
    /// StatusCode::Cancelled
    ///
    /// Cancelled (gRPC code "CANCELLED") indicates the operation was cancelled,
    /// typically by the caller.
    Cancelled = 1,
    /// StatusCode::kUnknown
    ///
    /// kUnknown (gRPC code "UNKNOWN") indicates an unknown error occurred. In
    /// general, more specific errors should be raised, if possible. Errors raised
    /// by APIs that do not return enough error information may be converted to
    /// this error.
    Unknown = 2,
    /// StatusCode::InvalidArgument
    ///
    /// InvalidArgument (gRPC code "INVALID_ARGUMENT") indicates the caller
    /// specified an invalid argument, such as a malformed filename. Note that use
    /// of such errors should be narrowly limited to indicate the invalid nature of
    /// the arguments themselves. Errors with validly formed arguments that may
    /// cause errors with the state of the receiving system should be denoted with
    /// `FailedPrecondition` instead.
    InvalidArgument = 3,
    /// StatusCode::DeadlineExceeded
    ///
    /// DeadlineExceeded (gRPC code "DEADLINE_EXCEEDED") indicates a deadline
    /// expired before the operation could complete. For operations that may change
    /// state within a system, this error may be returned even if the operation has
    /// completed successfully. For example, a successful response from a server
    /// could have been delayed long enough for the deadline to expire.
    DeadlineExceeded = 4,
    /// StatusCode::kNotFound
    ///
    /// kNotFound (gRPC code "NOT_FOUND") indicates some requested entity (such as
    /// a file or directory) was not found.
    ///
    /// `kNotFound` is useful if a request should be denied for an entire class of
    /// users, such as during a gradual feature rollout or undocumented allow list.
    /// If a request should be denied for specific sets of users, such as through
    /// user-based access control, use `PermissionDenied` instead.
    NotFound = 5,
    /// StatusCode::AlreadyExists
    ///
    /// AlreadyExists (gRPC code "ALREADY_EXISTS") indicates that the entity a
    /// caller attempted to create (such as a file or directory) is already
    /// present.
    AlreadyExists = 6,
    /// StatusCode::PermissionDenied
    ///
    /// PermissionDenied (gRPC code "PERMISSION_DENIED") indicates that the caller
    /// does not have permission to execute the specified operation. Note that this
    /// error is different than an error due to an *un*authenticated user. This
    /// error code does not imply the request is valid or the requested entity
    /// exists or satisfies any other pre-conditions.
    ///
    /// `PermissionDenied` must not be used for rejections caused by exhausting
    /// some resource. Instead, use `ResourceExhausted` for those errors.
    /// `PermissionDenied` must not be used if the caller cannot be identified.
    /// Instead, use `Unauthenticated` for those errors.
    PermissionDenied = 7,
    /// StatusCode::ResourceExhausted
    ///
    /// ResourceExhausted (gRPC code "RESOURCE_EXHAUSTED") indicates some resource
    /// has been exhausted, perhaps a per-user quota, or perhaps the entire file
    /// system is out of space.
    ResourceExhausted = 8,
    /// StatusCode::FailedPrecondition
    ///
    /// FailedPrecondition (gRPC code "FAILED_PRECONDITION") indicates that the
    /// operation was rejected because the system is not in a state required for
    /// the operation's execution. For example, a directory to be deleted may be
    /// non-empty, an "rmdir" operation is applied to a non-directory, etc.
    ///
    /// Some guidelines that may help a service implementer in deciding between
    /// `FailedPrecondition`, `Aborted`, and `Unavailable`:
    ///
    ///  (a) Use `Unavailable` if the client can retry just the failing call.
    ///  (b) Use `Aborted` if the client should retry at a higher transaction
    ///      level (such as when a client-specified test-and-set fails, indicating
    ///      the client should restart a read-modify-write sequence).
    ///  (c) Use `FailedPrecondition` if the client should not retry until
    ///      the system state has been explicitly fixed. For example, if a "rmdir"
    ///      fails because the directory is non-empty, `FailedPrecondition`
    ///      should be returned since the client should not retry unless
    ///      the files are deleted from the directory.
    FailedPrecondition = 9,
    /// StatusCode::Aborted
    ///
    /// Aborted (gRPC code "ABORTED") indicates the operation was aborted,
    /// typically due to a concurrency issue such as a sequencer check failure or a
    /// failed transaction.
    ///
    /// See the guidelines above for deciding between `FailedPrecondition`,
    /// `Aborted`, and `Unavailable`.
    Aborted = 10,
    /// StatusCode::OutOfRange
    ///
    /// OutOfRange (gRPC code "OUT_OF_RANGE") indicates the operation was
    /// attempted past the valid range, such as seeking or reading past an
    /// end-of-file.
    ///
    /// Unlike `InvalidArgument`, this error indicates a problem that may
    /// be fixed if the system state changes. For example, a 32-bit file
    /// system will generate `InvalidArgument` if asked to read at an
    /// offset that is not in the range [0,2^32-1], but it will generate
    /// `OutOfRange` if asked to read from an offset past the current
    /// file size.
    ///
    /// There is a fair bit of overlap between `FailedPrecondition` and
    /// `OutOfRange`.  We recommend using `OutOfRange` (the more specific
    /// error) when it applies so that callers who are iterating through
    /// a space can easily look for an `OutOfRange` error to detect when
    /// they are done.
    OutOfRange = 11,
    /// StatusCode::Unimplemented
    ///
    /// Unimplemented (gRPC code "UNIMPLEMENTED") indicates the operation is not
    /// implemented or supported in this service. In this case, the operation
    /// should not be re-attempted.
    Unimplemented = 12,
    /// StatusCode::kInternal
    ///
    /// kInternal (gRPC code "INTERNAL") indicates an internal error has occurred
    /// and some invariants expected by the underlying system have not been
    /// satisfied. This error code is reserved for serious errors.
    Internal = 13,
    /// StatusCode::Unavailable
    ///
    /// Unavailable (gRPC code "UNAVAILABLE") indicates the service is currently
    /// unavailable and that this is most likely a transient condition. An error
    /// such as this can be corrected by retrying with a backoff scheme. Note that
    /// it is not always safe to retry non-idempotent operations.
    ///
    /// See the guidelines above for deciding between `FailedPrecondition`,
    /// `Aborted`, and `Unavailable`.
    Unavailable = 14,
    /// StatusCode::DataLoss
    ///
    /// DataLoss (gRPC code "DATA_LOSS") indicates that unrecoverable data loss or
    /// corruption has occurred. As this error is serious, proper alerting should
    /// be attached to errors such as this.
    DataLoss = 15,
    /// StatusCode::Unauthenticated
    ///
    /// Unauthenticated (gRPC code "UNAUTHENTICATED") indicates that the request
    /// does not have valid authentication credentials for the operation. Correct
    /// the authentication and try again.
    Unauthenticated = 16,
    /// StatusCode::DoNotUseReservedForFutureExpansionUseDefaultInSwitchInstead_
    ///
    /// NOTE: this error code entry should not be used and you should not rely on
    /// its value, which may change.
    ///
    /// The purpose of this enumerated value is to force people who handle status
    /// codes with `switch()` statements to *not* simply enumerate all possible
    /// values, but instead provide a "default:" case. Providing such a default
    /// case ensures that code will compile when new codes are added.
    DoNotUseReservedForFutureExpansionUseDefaultInSwitchInstead_ = 20,
}

impl StatusCode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn status_code(number: i32) -> Self {
        if !matches!(number, 0..=16 | 20) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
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
    pub const WITH_NO_EXTRA_DATA: i32 = 0;
    /// ToString will contain the payloads.
    pub const WITH_PAYLOAD: i32 = 1 << 0;
    /// ToString will contain the source locations.
    pub const WITH_SOURCE_LOCATION: i32 = 1 << 1;
    /// ToString will include all the extra data this Status has.
    pub const WITH_EVERYTHING: i32 = !WITH_NO_EXTRA_DATA;
    /// Default mode used by ToString. Its exact value might change in the future.
    pub const DEFAULT: i32 = WITH_PAYLOAD;
}

/// absl::StatusToStringMode is specified as a bitmask type, which means the
/// following operations must be provided:
#[inline]
pub unsafe fn bitand(lhs: StatusToStringMode, rhs: StatusToStringMode) -> StatusToStringMode { lhs & rhs }

/// absl::Status
///
/// The `absl::Status` class is generally used to gracefully handle errors
/// across API boundaries (and in particular across RPC boundaries). Some of
/// these errors may be recoverable, but others may not. Most
/// functions which can produce a recoverable error should be designed to return
/// either an `absl::Status` (or the similar `absl::StatusOr<T>`, which holds
/// either an object of type `T` or an error).
///
/// API developers should construct their functions to return `absl::ok_status()`
/// upon success, or an `absl::StatusCode` upon another type of error (e.g
/// an `absl::StatusCode::InvalidArgument` error). The API provides convenience
/// functions to construct each status code.
///
/// Example:
///
/// absl::Status myFunction(absl::string_view fname, ...) {
///   ...
///   // encounter error
///   if (error condition) {
///     // Construct an absl::StatusCode::InvalidArgument error
///     return absl::invalid_argument_error("bad mode");
///   }
///   // else, return OK
///   return absl::ok_status();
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
///     case absl::StatusCode::Unauthenticated:
///       DoReAuth();
///       break;
///     // The user does not have permission. Log an error.
///     case absl::StatusCode::PermissionDenied:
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
///   if (absl::is_resource_exhausted(result)) {
///     google::rpc::RetryInfo info;
///     info.retry_delay().seconds() = 30;
///     // Payloads require a unique key (a URL to ensure no collisions with
///     // other payloads), and an `absl::Cord` to hold the encoded data.
///     absl::string_view url = "type.googleapis.com/google.rpc.RetryInfo";
///     result.set_payload(url, info.SerializeAsCord());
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
    ///    The error code is (rep >> 2).
    ///    The (rep & 2) bit is the "moved from" indicator, used in is_moved_from().
    ///  - When the low bit is off it is an external representation.
    ///    In this case all the data comes from a heap allocated Rep object.
    ///    rep is a status_internal::StatusRep* pointer to that structure.
    pub rep: usize,
}

impl Status {
    /// Appends the `loc` to the current location chain inside the status, iff the
    /// status is non-ok and contains a non-empty message.
    #[inline]
    pub unsafe fn add_source_location(this: *mut Self, loc: SourceLocation) {
        if Self::ok(this) {
            return;
        }
        (*this).rep = Self::add_source_location_impl((*this).rep, loc);
        // This hint tells the optimizer that the status is still not ok after the
        // add_source_location() call. This is useful when passing a known !ok status
        // to StatusOr. StatusOr checks for ok() on its constructor and this assume
        // helps the optimizer remove that check.
    }

    /// Status::with_source_location()
    ///
    /// Appends the `loc` to the current location chain inside the status iff the
    /// status is non-ok and contains a non-empty message, and returns an rvalue
    /// reference to `*this`.
    ///
    /// Example:
    ///
    ///   Status finalize(...);
    ///
    ///   Status DoSomething(...) {
    ///     ...
    ///     return finalize().with_source_location();
    ///   }
    #[inline]
    pub unsafe fn with_source_location(this: *mut Self, loc: SourceLocation) -> *mut Self {
        Self::add_source_location(this, loc);
        this
    }

    /// Underlying constructor for status from a rep.
    #[inline]
    pub unsafe fn with_rep(rep: usize) -> Self { Self { rep } }
}

/// MSVC 14.0 limitation requires the const.
pub static MOVED_FROM_STRING: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"Status accessed after move."));

impl rt::Destroy for Status {
    #[inline(always)]
    unsafe fn destroy(this: *mut Status) { Status::destroy(this) }
}

#[cfg(feature = "unittests")]
pub trait AbslStringify<T>: Sized {
    unsafe fn absl_stringify(sink: *mut StringifySink, status: T);
}

#[cfg(feature = "unittests")]
impl AbslStringify<*const Status> for *mut StringifySink {
    #[inline(always)]
    unsafe fn absl_stringify(sink: Self, status: *const Status) { absl_stringify(sink, status) }
}

impl Status {
    // Constructors

    // ------------------------------------------------------------------------------
    // Implementation details follow
    // ------------------------------------------------------------------------------

    /// This default constructor creates an OK status with no message or payload.
    /// Avoid this constructor and prefer explicit construction of an OK status
    /// with `absl::ok_status()`.
    #[inline]
    pub unsafe fn new() -> Self { Self::with_code(StatusCode::Ok) }

    /// Creates a status in the canonical error space with the specified
    /// code, and an empty error message.
    #[inline]
    pub unsafe fn with_code(code: StatusCode) -> Self { Self::with_rep(Self::code_to_inlined_rep(code)) }

    /// Creates a status in the canonical error space with the specified
    /// `absl::StatusCode` and error message.  If `code == absl::StatusCode::Ok`,
    /// `msg` is ignored and an object identical to an OK status is constructed.
    ///
    /// The `msg` string must be in UTF-8. The implementation may complain (e.g.,
    /// by printing a warning) if it is not.
    ///
    /// The `loc` is the SourceLocation of the callsite. It will be stored in the
    /// Status iff `code != absl::StatusCode::Ok` and `!msg.empty()`.
    #[inline]
    pub unsafe fn with_code_and_msg(
        code: StatusCode,
        msg: basic_string_view<i8, CharTraitsI8>,
        loc: SourceLocation,
    ) -> Self {
        Self::with_rep(Self::make_rep_from_string_view(Self::code_to_inlined_rep(code), msg, loc))
    }

    /// Same as above but for rvalue string.
    /// Note: using a template to disambiguate the case of matching string_view and
    /// string&& (e.g. char*) as a template lowers the priority of the overload.
    #[inline]
    pub unsafe fn with_code_and_msg_string(code: StatusCode, msg: *mut basic_string<i8>, loc: SourceLocation) -> Self {
        Self::with_rep(Self::make_rep_from_string_rvalue(Self::code_to_inlined_rep(code), msg, loc))
    }
}

pub trait NewCopy<T>: Sized {
    unsafe fn new_copy(x: T) -> Status;
}

impl Status {
    #[inline]
    pub unsafe fn new_copy(x: *const Self) -> Self {
        let this = Self::with_rep((*x).rep);
        Self::ref_(this.rep);
        this
    }
}

impl NewCopy<*const Status> for Status {
    #[inline(always)]
    unsafe fn new_copy(x: *const Self) -> Self { Status::new_copy(x) }
}

impl Status {
    #[inline]
    pub unsafe fn assign(this: *mut Self, x: *const Self) -> *mut Self {
        let old_rep = (*this).rep;
        if (*x).rep != old_rep {
            Self::ref_((*x).rep);
            (*this).rep = (*x).rep;
            Self::unref(old_rep);
        }
        this
    }

    // Move operators

    /// The moved-from state is valid but unspecified.
    #[inline]
    pub unsafe fn new_move(x: *mut Self) -> Self {
        let this = Self::with_rep((*x).rep);
        (*x).rep = Self::moved_from_rep();
        this
    }
}

impl NewCopy<*mut Status> for Status {
    #[inline(always)]
    unsafe fn new_copy(x: *mut Self) -> Self { Status::new_move(x) }
}

impl Status {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, x: *mut Self) -> *mut Self {
        let old_rep = (*this).rep;
        if (*x).rep != old_rep {
            (*this).rep = (*x).rep;
            (*x).rep = Self::moved_from_rep();
            Self::unref(old_rep);
        }
        this
    }

    #[inline]
    pub unsafe fn update(this: *mut Self, new_status: *mut Self) {
        if Self::ok(this) {
            Self::assign_move(this, new_status);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::unref((*this).rep); }

    /// Status::ok()
    ///
    /// Returns `true` if `this->code()` == `absl::StatusCode::Ok`,
    /// indicating the absence of an error.
    /// Prefer checking for an OK status using this member function.
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { (*this).rep == Self::code_to_inlined_rep(StatusCode::Ok) }

    /// Status::code()
    ///
    /// Returns the canonical error code of type `absl::StatusCode` of this status.
    #[inline]
    pub unsafe fn code(this: *const Self) -> StatusCode { map_to_local_code(Self::raw_code(this)) }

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
        if Self::is_inlined((*this).rep) {
            return Self::inlined_rep_to_code((*this).rep) as i32;
        }
        StatusRep::code(Self::rep_to_pointer((*this).rep)) as i32
    }

    /// Status::message()
    ///
    /// Returns the error message associated with this error code, if available.
    /// Note that this message rarely describes the error code.  It is not unusual
    /// for the error message to be the empty string. As a result, prefer
    /// `operator<<` or `Status::ToString()` for debug logging.
    #[inline]
    pub unsafe fn message(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        if !Self::is_inlined((*this).rep) {
            <basic_string<i8>>::to_string_view(StatusRep::message(Self::rep_to_pointer((*this).rep)))
        } else if Self::is_moved_from((*this).rep) {
            basic_string_view::<i8, CharTraitsI8>::from_s(MOVED_FROM_STRING.p() as *const i8)
        } else {
            basic_string_view::<i8, CharTraitsI8>::new()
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
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self, mode: StatusToStringMode) {
        if Self::ok(this) {
            <basic_string<i8>>::construct_with_s(ret, c"OK".as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            Self::to_string_slow(ret, (*this).rep, mode);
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
    // To attach a payload to a status object, call `Status::set_payload()`,
    // passing it the type URL and an `absl::Cord` of associated data. Similarly,
    // to extract the payload from a status, call `Status::get_payload()`. You
    // may attach multiple payloads (with differing type URLs) to any given
    // status object, provided that the status is currently exhibiting an error
    // code (i.e. is not OK).

    /// Status::get_payload()
    ///
    /// Gets the payload of a status given its unique `type_url` key, if present.
    #[inline]
    pub unsafe fn get_payload(
        ret: *mut optional_2<Cord, OptionalMoveBaseCord>,
        this: *const Self,
        type_url: basic_string_view<i8, CharTraitsI8>,
    ) {
        if Self::is_inlined((*this).rep) {
            *ret = optional_2::<Cord, OptionalMoveBaseCord>::from_nullopt_t(NULLOPT);
            return;
        }
        StatusRep::get_payload(ret, Self::rep_to_pointer((*this).rep), type_url);
    }

    /// Status::set_payload()
    ///
    /// Sets the payload for a non-ok status using a `type_url` key, overwriting
    /// any existing payload for that `type_url`.
    ///
    /// NOTE: This function does nothing if the Status is ok.
    #[inline]
    pub unsafe fn set_payload(this: *mut Self, type_url: basic_string_view<i8, CharTraitsI8>, payload: *mut Cord) {
        if Self::ok(this) {
            return;
        }
        let rep = Self::prepare_to_modify((*this).rep);
        StatusRep::set_payload(rep, type_url, &mut rt::scoped(Cord::new_move(payload)).0);
        (*this).rep = Self::pointer_to_rep(rep);
    }

    // Status::for_each_payload()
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
    pub unsafe fn for_each_payload(this: *const Self, visitor: FunctionRef_17) {
        if Self::is_inlined((*this).rep) {
            return;
        }
        StatusRep::for_each_payload(Self::rep_to_pointer((*this).rep), visitor);
    }

    /// Returns whether rep contains an inlined representation.
    /// See rep for details.
    #[inline]
    pub unsafe fn is_inlined(rep: usize) -> bool { (rep & 1) != 0 }

    /// Indicates whether this Status was the rhs of a move operation. See rep
    /// for details.
    #[inline]
    pub unsafe fn is_moved_from(rep: usize) -> bool { (rep & 2) != 0 }

    /// Convert between error::Code and the inlined uintptr_t representation used
    /// by rep. See rep for details.
    #[inline]
    pub unsafe fn code_to_inlined_rep(code: StatusCode) -> usize { ((code as usize) << 2).wrapping_add(1) }

    #[inline]
    pub unsafe fn inlined_rep_to_code(rep: usize) -> StatusCode { StatusCode::status_code((rep >> 2) as i32) }

    #[inline]
    pub unsafe fn moved_from_rep() -> usize { Self::code_to_inlined_rep(StatusCode::Internal) | 2 }

    #[inline]
    pub unsafe fn rep_to_pointer(rep: usize) -> *const StatusRep { rep as *const StatusRep }

    /// Converts between StatusRep* and the external uintptr_t representation used
    /// by rep. See rep for details.
    #[inline]
    pub unsafe fn pointer_to_rep(rep: *mut StatusRep) -> usize { rep as usize }

    #[inline]
    pub unsafe fn ref_(rep: usize) {
        if !Self::is_inlined(rep) {
            StatusRep::ref_(Self::rep_to_pointer(rep));
        }
    }

    #[inline]
    pub unsafe fn unref(rep: usize) {
        if !Self::is_inlined(rep) {
            StatusRep::unref(Self::rep_to_pointer(rep));
        }
    }
}

/// ok_status()
///
/// Returns an OK status, equivalent to a default constructed instance. Prefer
/// usage of `absl::ok_status()` when constructing such an OK status.
#[inline]
pub unsafe fn ok_status(ret: *mut Status) { *ret = Status::new(); }

pub unsafe fn make_error_from_string_view<const ERROR_CODE: i32>(
    ret: *mut Status,
    message: basic_string_view<i8, CharTraitsI8>,
    loc: SourceLocation,
) {
    make_error_string_view_impl::<ERROR_CODE>(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    core::mem::forget(_out);
}

pub unsafe fn make_error_from_string_rvalue<const ERROR_CODE: i32>(
    ret: *mut Status,
    message: *mut basic_string<i8>,
    loc: SourceLocation,
) {
    make_error_string_rvalue_impl::<ERROR_CODE>(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    core::mem::forget(_out);
}

/// failed_precondition_error
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn failed_precondition_error(
    ret: *mut Status,
    message: basic_string_view<i8, CharTraitsI8>,
    loc: SourceLocation,
) {
    make_error_from_string_view::<{ StatusCode::FailedPrecondition as i32 }>(ret, message, loc);
}

/// internal_error
#[inline]
pub unsafe fn internal_error(ret: *mut Status, message: basic_string_view<i8, CharTraitsI8>, loc: SourceLocation) {
    make_error_from_string_view::<{ StatusCode::Internal as i32 }>(ret, message, loc);
}

/// invalid_argument_error
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn invalid_argument_error(
    ret: *mut Status,
    message: basic_string_view<i8, CharTraitsI8>,
    loc: SourceLocation,
) {
    make_error_from_string_view::<{ StatusCode::InvalidArgument as i32 }>(ret, message, loc);
}

/// out_of_range_error
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn out_of_range_error(ret: *mut Status, message: basic_string_view<i8, CharTraitsI8>, loc: SourceLocation) {
    make_error_from_string_view::<{ StatusCode::OutOfRange as i32 }>(ret, message, loc);
}

/// resource_exhausted_error
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn resource_exhausted_error(
    ret: *mut Status,
    message: basic_string_view<i8, CharTraitsI8>,
    loc: SourceLocation,
) {
    make_error_from_string_view::<{ StatusCode::ResourceExhausted as i32 }>(ret, message, loc);
}

/// unknown_error
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn unknown_error(ret: *mut Status, message: basic_string_view<i8, CharTraitsI8>, loc: SourceLocation) {
    make_error_from_string_view::<{ StatusCode::Unknown as i32 }>(ret, message, loc);
}

const _: () =
    assert!(align_of::<StatusRep>() >= 4, "absl::Status assumes it can use the bottom 2 bits of a StatusRep*.");

/// status_code_to_string()
///
/// Returns the name for the status code, or "" if it is an unknown value.
pub unsafe fn status_code_to_string(ret: *mut basic_string<i8>, code: StatusCode) {
    <basic_string<i8>>::construct_with_t(ret, status_code_to_string_view(code), rt::zeroed!(allocator<i8>));
}

/// status_code_to_string_view()
///
/// Same as status_code_to_string(), but returns a string_view.
pub unsafe fn status_code_to_string_view(code: StatusCode) -> basic_string_view<i8, CharTraitsI8> {
    match code {
        StatusCode::Ok => {
            basic_string_view::<i8, CharTraitsI8> { __data: c"OK".as_ptr(), __size: 2, _of: std::marker::PhantomData }
        }
        StatusCode::Cancelled => basic_string_view::<i8, CharTraitsI8> {
            __data: c"CANCELLED".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        StatusCode::Unknown => basic_string_view::<i8, CharTraitsI8> {
            __data: c"UNKNOWN".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        StatusCode::InvalidArgument => basic_string_view::<i8, CharTraitsI8> {
            __data: c"INVALID_ARGUMENT".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        StatusCode::DeadlineExceeded => basic_string_view::<i8, CharTraitsI8> {
            __data: c"DEADLINE_EXCEEDED".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        StatusCode::NotFound => basic_string_view::<i8, CharTraitsI8> {
            __data: c"NOT_FOUND".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        StatusCode::AlreadyExists => basic_string_view::<i8, CharTraitsI8> {
            __data: c"ALREADY_EXISTS".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        StatusCode::PermissionDenied => basic_string_view::<i8, CharTraitsI8> {
            __data: c"PERMISSION_DENIED".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        StatusCode::Unauthenticated => basic_string_view::<i8, CharTraitsI8> {
            __data: c"UNAUTHENTICATED".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        StatusCode::ResourceExhausted => basic_string_view::<i8, CharTraitsI8> {
            __data: c"RESOURCE_EXHAUSTED".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        StatusCode::FailedPrecondition => basic_string_view::<i8, CharTraitsI8> {
            __data: c"FAILED_PRECONDITION".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        StatusCode::Aborted => basic_string_view::<i8, CharTraitsI8> {
            __data: c"ABORTED".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        StatusCode::OutOfRange => basic_string_view::<i8, CharTraitsI8> {
            __data: c"OUT_OF_RANGE".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        StatusCode::Unimplemented => basic_string_view::<i8, CharTraitsI8> {
            __data: c"UNIMPLEMENTED".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        StatusCode::Internal => basic_string_view::<i8, CharTraitsI8> {
            __data: c"INTERNAL".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        StatusCode::Unavailable => basic_string_view::<i8, CharTraitsI8> {
            __data: c"UNAVAILABLE".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        StatusCode::DataLoss => basic_string_view::<i8, CharTraitsI8> {
            __data: c"DATA_LOSS".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        _ => basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
    }
}

/// operator<<
///
/// Streams status_code_to_string(code) to `os`.
pub unsafe fn print_status_code(os: *mut basic_ostream, code: StatusCode) -> *mut basic_ostream {
    rt::temp!(t, basic_string<i8>);
    status_code_to_string(t.p(), code);
    print_string(os, t.live())
}

impl Status {
    pub unsafe fn empty_string() -> *const basic_string<i8> {
        if EMPTY_STRING_EMPTY_GUARD.begin() {
            NoDestructor::<basic_string<i8>>::construct(EMPTY_STRING_EMPTY.start());
            EMPTY_STRING_EMPTY_GUARD.end();
        }
        NoDestructor::<basic_string<i8>>::get_const(EMPTY_STRING_EMPTY.p())
    }
}

pub static EMPTY_STRING_EMPTY: rt::Late<NoDestructor<basic_string<i8>>> = rt::Late::zeroed();

pub static EMPTY_STRING_EMPTY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Status {
    pub unsafe fn moved_from_string() -> *const basic_string<i8> {
        if MOVED_FROM_GUARD.begin() {
            NoDestructor::<basic_string<i8>>::construct_from_i8(MOVED_FROM.start(), MOVED_FROM_STRING.p());
            MOVED_FROM_GUARD.end();
        }
        NoDestructor::<basic_string<i8>>::get_const(MOVED_FROM.p())
    }
}

pub static MOVED_FROM: rt::Late<NoDestructor<basic_string<i8>>> = rt::Late::zeroed();

pub static MOVED_FROM_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Status {
    /// Returns a `Status` object which is not `ok()` but
    /// `code() == absl::StatusCode::Ok`. This is necessary to be compatible with
    /// `Status` objects created with an error code in a custom `ErrorSpace` that
    /// is mapped to the canonical code `absl::StatusCode::Ok`.
    pub unsafe fn make_non_ok_status_with_ok_code(ret: *mut Self, message: basic_string_view<i8, CharTraitsI8>) {
        let p = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
        StatusRep::construct(
            p,
            StatusCode::Ok,
            message,
            UniquePtrPayloads::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        *ret = Self::with_rep(Self::pointer_to_rep(p));
    }
}

pub unsafe fn make_status_rep_impl_string(
    inlined_rep: usize,
    msg: *mut basic_string<i8>,
    loc: SourceLocation,
) -> usize {
    let ok = inlined_rep == Status::code_to_inlined_rep(StatusCode::Ok);
    if ok {
        return inlined_rep;
    }
    if <basic_string<i8>>::empty(msg) {
        return inlined_rep;
    }
    let rep = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
    StatusRep::construct_string(
        rep,
        Status::inlined_rep_to_code(inlined_rep),
        msg,
        UniquePtrPayloads::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
    );
    if *loc.file_name().add(0) != 0 {
        StatusRep::add_source_location(rep, loc);
    }
    Status::pointer_to_rep(rep)
}

pub unsafe fn make_status_rep_impl_string_view(
    inlined_rep: usize,
    msg: basic_string_view<i8, CharTraitsI8>,
    loc: SourceLocation,
) -> usize {
    let ok = inlined_rep == Status::code_to_inlined_rep(StatusCode::Ok);
    if ok {
        return inlined_rep;
    }
    if msg.empty() {
        return inlined_rep;
    }
    let rep = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
    StatusRep::construct(
        rep,
        Status::inlined_rep_to_code(inlined_rep),
        msg,
        UniquePtrPayloads::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
    );
    if *loc.file_name().add(0) != 0 {
        StatusRep::add_source_location(rep, loc);
    }
    Status::pointer_to_rep(rep)
}

impl Status {
    /// Delegate factory in header that ensures code_to_inlined_rep is inlined
    /// where possible.
    pub unsafe fn make_rep_from_string_view(
        inlined_rep: usize,
        msg: basic_string_view<i8, CharTraitsI8>,
        loc: SourceLocation,
    ) -> usize {
        make_status_rep_impl_string_view(inlined_rep, msg, loc)
    }

    /// Same as above but for rvalue string.
    pub unsafe fn make_rep_from_string_rvalue(
        inlined_rep: usize,
        msg: *mut basic_string<i8>,
        loc: SourceLocation,
    ) -> usize {
        make_status_rep_impl_string(inlined_rep, msg, loc)
    }

    /// An out-of-line add_source_location that mutates rep directly.
    pub unsafe fn add_source_location_impl(rep: usize, loc: SourceLocation) -> usize {
        if Self::is_inlined(rep) {
            return rep;
        }
        if *loc.file_name().add(0) == 0 {
            return rep;
        }
        let rep_ptr = Self::prepare_to_modify(rep);
        StatusRep::add_source_location(rep_ptr, loc);
        Self::pointer_to_rep(rep_ptr)
    }

    pub unsafe fn with_context_impl(rep: usize, context: basic_string_view<i8, CharTraitsI8>) -> usize {
        if context.empty() {
            return rep;
        }
        let rep_ptr = Self::prepare_to_modify(rep);
        if <basic_string<i8>>::empty(&raw const (*rep_ptr).message) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_t(t.p(), context, rt::zeroed!(allocator<i8>));
                <basic_string<i8>>::assign_move(&raw mut (*rep_ptr).message, t.live());
            }
        } else {
            str_append_with_b(
                &raw mut (*rep_ptr).message,
                &AlphaNum::new(c"; ".as_ptr()),
                &AlphaNum::from_string_view(context),
            );
        }
        Self::pointer_to_rep(rep_ptr)
    }

    /// REQUIRES: !ok()
    /// Ensures rep is not inlined or shared with any other Status.
    pub unsafe fn prepare_to_modify(rep: usize) -> *mut StatusRep {
        if Self::is_inlined(rep) {
            let p = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
            StatusRep::construct(
                p,
                Self::inlined_rep_to_code(rep),
                basic_string_view::<i8, CharTraitsI8>::new(),
                UniquePtrPayloads::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
            return p;
        }
        StatusRep::clone_and_unref(Self::rep_to_pointer(rep))
    }

    pub unsafe fn to_string_slow(ret: *mut basic_string<i8>, rep: usize, mode: StatusToStringMode) {
        if Self::is_inlined(rep) {
            {
                rt::temp!(t, basic_string<i8>);
                status_code_to_string(t.p(), Self::inlined_rep_to_code(rep));
                str_cat(ret, &AlphaNum::from_string(t.live()), &AlphaNum::new(c": ".as_ptr()));
            }
            return;
        }
        StatusRep::to_string(ret, Self::rep_to_pointer(rep), mode);
    }
}

/// operator<<()
///
/// Prints a human-readable representation of `x` to `os`.
pub unsafe fn print_status(os: *mut basic_ostream, x: *const Status) -> *mut basic_ostream {
    {
        rt::temp!(t, basic_string<i8>);
        Status::to_string(t.p(), x, status_to_string_mode::WITH_EVERYTHING);
        print_string(os, t.live());
    }
    os
}

/// We use an int in the template parameter to shorten mangled names.
pub unsafe fn make_error_string_view_impl<const N: i32>(
    ret: *mut Status,
    message: basic_string_view<i8, CharTraitsI8>,
    loc: SourceLocation,
) {
    *ret = Status::with_code_and_msg(StatusCode::status_code(N), message, loc);
}

// Same as above, but for rvalue std::string.

// Same as above, but for rvalue strings.

/// We use an int in the template parameter to shorten mangled names.
pub unsafe fn make_error_string_rvalue_impl<const N: i32>(
    ret: *mut Status,
    message: *mut basic_string<i8>,
    loc: SourceLocation,
) {
    *ret = Status::with_code_and_msg_string(StatusCode::status_code(N), message, loc);
}

/// is_aborted()
/// is_already_exists()
/// is_cancelled()
/// is_data_loss()
/// is_deadline_exceeded()
/// is_failed_precondition()
/// is_internal()
/// is_invalid_argument()
/// is_not_found()
/// is_out_of_range()
/// is_permission_denied()
/// is_resource_exhausted()
/// is_unauthenticated()
/// is_unavailable()
/// is_unimplemented()
/// is_unknown()
///
/// These convenience functions return `true` if a given status matches the
/// `absl::StatusCode` error code of its associated function.
pub unsafe fn is_aborted(status: *const Status) -> bool { matches!(Status::code(status), StatusCode::Aborted) }

pub unsafe fn is_already_exists(status: *const Status) -> bool {
    matches!(Status::code(status), StatusCode::AlreadyExists)
}

pub unsafe fn is_cancelled(status: *const Status) -> bool { matches!(Status::code(status), StatusCode::Cancelled) }

pub unsafe fn is_data_loss(status: *const Status) -> bool { matches!(Status::code(status), StatusCode::DataLoss) }

pub unsafe fn is_deadline_exceeded(status: *const Status) -> bool {
    matches!(Status::code(status), StatusCode::DeadlineExceeded)
}

pub unsafe fn is_failed_precondition(status: *const Status) -> bool {
    matches!(Status::code(status), StatusCode::FailedPrecondition)
}

pub unsafe fn is_internal(status: *const Status) -> bool { matches!(Status::code(status), StatusCode::Internal) }

pub unsafe fn is_invalid_argument(status: *const Status) -> bool {
    matches!(Status::code(status), StatusCode::InvalidArgument)
}

pub unsafe fn is_not_found(status: *const Status) -> bool { matches!(Status::code(status), StatusCode::NotFound) }

pub unsafe fn is_out_of_range(status: *const Status) -> bool { matches!(Status::code(status), StatusCode::OutOfRange) }

pub unsafe fn is_permission_denied(status: *const Status) -> bool {
    matches!(Status::code(status), StatusCode::PermissionDenied)
}

pub unsafe fn is_resource_exhausted(status: *const Status) -> bool {
    matches!(Status::code(status), StatusCode::ResourceExhausted)
}

pub unsafe fn is_unauthenticated(status: *const Status) -> bool {
    matches!(Status::code(status), StatusCode::Unauthenticated)
}

pub unsafe fn is_unavailable(status: *const Status) -> bool { matches!(Status::code(status), StatusCode::Unavailable) }

pub unsafe fn is_unimplemented(status: *const Status) -> bool {
    matches!(Status::code(status), StatusCode::Unimplemented)
}

pub unsafe fn is_unknown(status: *const Status) -> bool { matches!(Status::code(status), StatusCode::Unknown) }

/// errno_to_status_code()
///
/// Returns the StatusCode for `error_number`, which should be an `errno` value.
/// See https://en.cppreference.com/w/cpp/error/errno_macros and similar
/// references.
pub unsafe fn errno_to_status_code(error_number: i32) -> StatusCode {
    match error_number {
        0 => StatusCode::Ok,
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
        22 | 36 | 7 | 89 | 33 | 14 | 84 | 92 | 88 | 25 | 91 | 29 => StatusCode::InvalidArgument,
        // Connection timed out
        110 => StatusCode::DeadlineExceeded,
        // No such device
        // No such file or directory
        // No medium found
        // No such device or address
        // No such process
        19 | 2 | 123 | 6 | 3 => StatusCode::NotFound,
        // File exists
        // Address not available
        // Connection already in progress
        // Name not unique on network
        17 | 99 | 114 | 76 => StatusCode::AlreadyExists,
        // Operation not permitted
        // Permission denied
        // Required key not available
        // Read only file system
        1 | 13 | 126 | 30 => StatusCode::PermissionDenied,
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
            StatusCode::FailedPrecondition
        }
        // No space left on device
        // Disk quota exceeded
        // Too many open files
        // Too many links
        // Too many open files in system
        // No buffer space available
        // Not enough space
        // Too many users
        28 | 122 | 24 | 31 | 23 | 105 | 12 | 87 => StatusCode::ResourceExhausted,
        // Channel number out of range
        // File too large
        // Value too large to be stored in data type
        // Result too large
        44 | 27 | 75 | 34 => StatusCode::OutOfRange,
        // Package not installed
        // Function not implemented
        // Operation not supported
        // Address family not supported
        // Protocol family not supported
        // Protocol not supported
        // Socket type not supported
        // Improper link
        65 | 38 | 95 | 97 | 96 | 93 | 94 | 18 => StatusCode::Unimplemented,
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
        11 | 70 | 111 | 103 | 104 | 4 | 112 | 113 | 100 | 102 | 101 | 37 | 67 | 64 => StatusCode::Unavailable,
        // Resource deadlock avoided
        // Stale file handle
        35 | 116 => StatusCode::Aborted,
        // Operation cancelled
        125 => StatusCode::Cancelled,
        _ => StatusCode::Unknown,
    }
}

pub unsafe fn message_for_errno_to_status(
    ret: *mut basic_string<i8>,
    error_number: i32,
    message: basic_string_view<i8, CharTraitsI8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        str_cat_with_c(
            ret,
            &AlphaNum::from_string_view(message),
            &AlphaNum::new(c": ".as_ptr()),
            &AlphaNum::from_string({
                str_error(t.p(), error_number);
                t.live()
            }),
        );
    }
}

/// errno_to_status()
///
/// Convenience function that creates a `absl::Status` using an `error_number`,
/// which should be an `errno` value.
pub unsafe fn errno_to_status(
    ret: *mut Status,
    error_number: i32,
    message: basic_string_view<i8, CharTraitsI8>,
    loc: SourceLocation,
) {
    *ret = {
        rt::temp!(t, basic_string<i8>);
        Status::with_code_and_msg_string(
            errno_to_status_code(error_number),
            {
                message_for_errno_to_status(t.p(), error_number, message);
                t.live()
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
/// status_message_as_c_str exists for C support. Use `status.message()` in C++.
pub unsafe fn status_message_as_c_str(status: *const Status) -> *const i8 {
    // As an internal implementation detail, we guarantee that if status.message()
    // is non-empty, then the resulting string_view is null terminated.
    let sv_message = Status::message(status);
    if sv_message.empty() { rt::EMPTY.as_ptr() } else { sv_message.data() }
}
