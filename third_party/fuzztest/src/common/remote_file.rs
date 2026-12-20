// Copyright 2022 The Centipede Authors.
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
// From third_party/fuzztest/src/common/remote_file.cc, third_party/fuzztest/src/common/remote_file.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status, UnknownError};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::defs::AsByteSpan_string;
use crate::third_party::fuzztest::src::common::remote_file_oss::{RemoteFileClose, RemoteFileOpen};

// Implementation of the function from remote_file.h that don't directly depend
// a specific file system.

/// Appends characters from 'contents' to 'f'.
pub unsafe fn RemoteFileAppend(ret: *mut Status, f: *mut RemoteFile, contents: *const basic_string<i8>) {
    crate::third_party::fuzztest::src::common::remote_file_oss::RemoteFileAppend(ret, f, AsByteSpan_string(contents));
}

/// Reads all current contents of 'f' into 'contents'.
pub unsafe fn RemoteFileRead(ret: *mut Status, f: *mut RemoteFile, contents: *mut basic_string<i8>) {
    let mut contents_ba = vector_JsType::new();
    let _contents_ba = rt::guard(&raw mut contents_ba);
    {
        crate::third_party::fuzztest::src::common::remote_file_oss::RemoteFileRead(ret, f, &raw mut contents_ba);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    <basic_string<i8>>::assign___wrap_iter_const_u8_ptr_0(
        contents,
        vector_JsType::cbegin(&raw const contents_ba),
        vector_JsType::cend(&raw const contents_ba),
    );
    OkStatus(ret);
}

/// Sets the contents of the file at 'path' to 'contents'.
pub unsafe fn RemoteFileSetContents(
    ret: *mut Status,
    path: basic_string_view<i8, char_traits_i8>,
    contents: *const basic_string<i8>,
) {
    RemoteFileSetContents_Span_const_u8(ret, path, AsByteSpan_string(contents));
}

/// Sets the contents of the file at 'path' to 'contents'.
pub unsafe fn RemoteFileSetContents_Span_const_u8(
    ret: *mut Status,
    path: basic_string_view<i8, char_traits_i8>,
    contents: Span<u8>,
) {
    let mut value_or_49 = rt::room!(StatusOr<*mut RemoteFile>);
    RemoteFileOpen(&raw mut value_or_49, path, c"w".as_ptr());
    let _value_or_49 = rt::guard(&raw mut value_or_49);
    if !<StatusOr<*mut RemoteFile>>::absl_ok_const_2a577(&raw const value_or_49) {
        <StatusOr<*mut RemoteFile>>::absl_status_97f4b(ret, &raw mut value_or_49);
        return;
    }
    let file = *OperatorBase::<*mut RemoteFile>::internal_statusor_value_171c7(
        &raw mut value_or_49 as *mut OperatorBase<*mut RemoteFile>,
    );
    if file.is_null() {
        UnknownError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*".as_ptr(),
                __size_: 62,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                51,
                c"../../third_party/fuzztest/src/common/remote_file.cc".as_ptr(),
            ),
        );
        return;
    }
    {
        crate::third_party::fuzztest::src::common::remote_file_oss::RemoteFileAppend(ret, file, contents);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    {
        RemoteFileClose(ret, file);
        let _status_value_2 = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value_2);
            return;
        }
    }
    OkStatus(ret);
}

/// Reads the contents of the file at 'path' into 'contents'.
pub unsafe fn RemoteFileGetContents_vector_u8_ref(
    ret: *mut Status,
    path: basic_string_view<i8, char_traits_i8>,
    contents: *mut vector_JsType,
) {
    let mut value_or_60 = rt::room!(StatusOr<*mut RemoteFile>);
    RemoteFileOpen(&raw mut value_or_60, path, c"r".as_ptr());
    let _value_or_60 = rt::guard(&raw mut value_or_60);
    if !<StatusOr<*mut RemoteFile>>::absl_ok_const_2a577(&raw const value_or_60) {
        <StatusOr<*mut RemoteFile>>::absl_status_97f4b(ret, &raw mut value_or_60);
        return;
    }
    let file = *OperatorBase::<*mut RemoteFile>::internal_statusor_value_171c7(
        &raw mut value_or_60 as *mut OperatorBase<*mut RemoteFile>,
    );
    if file.is_null() {
        UnknownError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*".as_ptr(),
                __size_: 62,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                62,
                c"../../third_party/fuzztest/src/common/remote_file.cc".as_ptr(),
            ),
        );
        return;
    }
    {
        crate::third_party::fuzztest::src::common::remote_file_oss::RemoteFileRead(ret, file, contents);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    RemoteFileClose(ret, file);
}

/// Reads the contents of the file at 'path' into 'contents'.
pub unsafe fn RemoteFileGetContents(
    ret: *mut Status,
    path: basic_string_view<i8, char_traits_i8>,
    contents: *mut basic_string<i8>,
) {
    let mut value_or_71 = rt::room!(StatusOr<*mut RemoteFile>);
    RemoteFileOpen(&raw mut value_or_71, path, c"r".as_ptr());
    let _value_or_71 = rt::guard(&raw mut value_or_71);
    if !<StatusOr<*mut RemoteFile>>::absl_ok_const_2a577(&raw const value_or_71) {
        <StatusOr<*mut RemoteFile>>::absl_status_97f4b(ret, &raw mut value_or_71);
        return;
    }
    let file = *OperatorBase::<*mut RemoteFile>::internal_statusor_value_171c7(
        &raw mut value_or_71 as *mut OperatorBase<*mut RemoteFile>,
    );
    if file.is_null() {
        UnknownError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*".as_ptr(),
                __size_: 62,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                73,
                c"../../third_party/fuzztest/src/common/remote_file.cc".as_ptr(),
            ),
        );
        return;
    }
    {
        RemoteFileRead(ret, file, contents);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    RemoteFileClose(ret, file);
}

// std::filesystem requires macOS 10.15+ or iOS 13+ or tvOS 13+.
// Use this macro to stub out code that depends on std::filesystem.

/// An opaque file handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteFile {
    pub _empty: u8,
}
