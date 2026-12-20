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
// From third_party/abseil-cpp/absl/status/status.h

use crate::lib::absl::log::internal::log_message::StringifySink;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::string::basic_string;
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, StatusCode, make_error_from_string_rvalue, status_to_string_mode,
};

/// Support `absl::str_cat`, `absl::str_format`, etc.
#[inline]
pub unsafe fn absl_stringify(sink: *mut StringifySink, status: *const Status) {
    {
        rt::temp!(t, basic_string<i8>);
        Status::to_string(t.p(), status, status_to_string_mode::WITH_EVERYTHING);
        StringifySink::append(sink, <basic_string<i8>>::to_string_view(t.live()));
    }
}

pub unsafe fn failed_precondition_error(ret: *mut Status, message: *mut basic_string<i8>, loc: SourceLocation) {
    make_error_from_string_rvalue::<{ StatusCode::FailedPrecondition as i32 }>(ret, message, loc);
}

pub unsafe fn internal_error(ret: *mut Status, message: *mut basic_string<i8>, loc: SourceLocation) {
    make_error_from_string_rvalue::<{ StatusCode::Internal as i32 }>(ret, message, loc);
}

pub unsafe fn invalid_argument_error(ret: *mut Status, message: *mut basic_string<i8>, loc: SourceLocation) {
    make_error_from_string_rvalue::<{ StatusCode::InvalidArgument as i32 }>(ret, message, loc);
}

pub unsafe fn not_found_error(ret: *mut Status, message: *mut basic_string<i8>, loc: SourceLocation) {
    make_error_from_string_rvalue::<{ StatusCode::NotFound as i32 }>(ret, message, loc);
}

pub unsafe fn resource_exhausted_error(ret: *mut Status, message: *mut basic_string<i8>, loc: SourceLocation) {
    make_error_from_string_rvalue::<{ StatusCode::ResourceExhausted as i32 }>(ret, message, loc);
}

pub unsafe fn unknown_error(ret: *mut Status, message: *mut basic_string<i8>, loc: SourceLocation) {
    make_error_from_string_rvalue::<{ StatusCode::Unknown as i32 }>(ret, message, loc);
}
