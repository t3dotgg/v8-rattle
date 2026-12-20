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

use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::StringifySink;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::third_party::abseil_cpp::absl::status::status::{
    MakeErrorStringRvalueImpl_13, MakeErrorStringRvalueImpl_2, MakeErrorStringRvalueImpl_3,
    MakeErrorStringRvalueImpl_5, MakeErrorStringRvalueImpl_8, MakeErrorStringRvalueImpl_9, MakeErrorStringViewImpl_11,
    MakeErrorStringViewImpl_2, MakeErrorStringViewImpl_3, MakeErrorStringViewImpl_8, MakeErrorStringViewImpl_9, Status,
    status_to_string_mode,
};

// Support `absl::StrCat`, `absl::StrFormat`, etc.
#[inline]
pub unsafe fn AbslStringify_StringifySink(sink: *mut StringifySink, status: *const Status) {
    {
        rt::temp!(t_1, string);
        Status::ToString(t_1.p(), status, status_to_string_mode::kWithEverything);
        StringifySink::Append(sink, string::to_string_view(t_1.live()));
    }
}

pub unsafe fn MakeErrorFromStringView_9(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorStringViewImpl_9(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringView_3(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorStringViewImpl_3(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringView_11(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorStringViewImpl_11(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringView_8(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorStringViewImpl_8(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringView_2(ret: *mut Status, message: string_view, loc: SourceLocation) {
    MakeErrorStringViewImpl_2(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringRvalue_9_string(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorStringRvalueImpl_9(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringRvalue_13_string(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorStringRvalueImpl_13(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringRvalue_3_string(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorStringRvalueImpl_3(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringRvalue_5_string(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorStringRvalueImpl_5(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringRvalue_8_string(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorStringRvalueImpl_8(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn MakeErrorFromStringRvalue_2_string(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorStringRvalueImpl_2(ret, message, loc);
    let _out = rt::guard(ret);
    // -Wassume warning complains about potential side effects of `ok()`, so use a
    // local to avoid that.
    let ok = Status::ok(ret);
    _out.forget();
}

pub unsafe fn FailedPreconditionError_string_void(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorFromStringRvalue_9_string(ret, message, loc);
}

pub unsafe fn InternalError_string_void(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorFromStringRvalue_13_string(ret, message, loc);
}

pub unsafe fn InvalidArgumentError_string_void(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorFromStringRvalue_3_string(ret, message, loc);
}

pub unsafe fn NotFoundError_string_void(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorFromStringRvalue_5_string(ret, message, loc);
}

pub unsafe fn ResourceExhaustedError_string_void(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorFromStringRvalue_8_string(ret, message, loc);
}

pub unsafe fn UnknownError_string_void(ret: *mut Status, message: *mut string, loc: SourceLocation) {
    MakeErrorFromStringRvalue_2_string(ret, message, loc);
}
