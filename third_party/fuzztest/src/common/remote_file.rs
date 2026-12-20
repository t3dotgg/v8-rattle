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

use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_u8;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase_RemoteFile_ptr;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOr_RemoteFile_ptr;
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status, UnknownError};
use crate::third_party::fuzztest::src::common::defs::AsByteSpan_string;
use crate::third_party::fuzztest::src::common::remote_file_oss::{RemoteFileClose, RemoteFileOpen};

pub unsafe fn RemoteFileAppend(ret: *mut Status, f: *mut RemoteFile, contents: *const string) {
    crate::third_party::fuzztest::src::common::remote_file_oss::RemoteFileAppend(ret, f, AsByteSpan_string(contents));
}

pub unsafe fn RemoteFileRead(ret: *mut Status, f: *mut RemoteFile, contents: *mut string) {
    let mut contents_ba = vector_u8::new();
    let _contents_ba = rt::guard(&raw mut contents_ba);
    {
        crate::third_party::fuzztest::src::common::remote_file_oss::RemoteFileRead(ret, f, &raw mut contents_ba);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            _status_value.forget();
            return;
        }
    }
    string::assign___wrap_iter_const_u8_ptr_0(
        contents,
        vector_u8::cbegin(&raw const contents_ba),
        vector_u8::cend(&raw const contents_ba),
    );
    OkStatus(ret);
}

pub unsafe fn RemoteFileSetContents(ret: *mut Status, path: string_view, contents: *const string) {
    RemoteFileSetContents_Span_const_u8(ret, path, AsByteSpan_string(contents));
}

pub unsafe fn RemoteFileSetContents_Span_const_u8(ret: *mut Status, path: string_view, contents: Span_const_u8) {
    let mut value_or_49 = rt::room!(StatusOr_RemoteFile_ptr);
    RemoteFileOpen(&raw mut value_or_49, path, c"w".as_ptr());
    let _value_or_49 = rt::guard(&raw mut value_or_49);
    if !StatusOr_RemoteFile_ptr::ok(&raw const value_or_49) {
        StatusOr_RemoteFile_ptr::status(ret, &raw mut value_or_49);
        return;
    }
    let file = *OperatorBase_RemoteFile_ptr::value(&raw mut value_or_49 as *mut OperatorBase_RemoteFile_ptr);
    if file.is_null() {
        UnknownError(
            ret,
            string_view {
                __data_: c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*".as_ptr(),
                __size_: 62,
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
            _status_value.forget();
            return;
        }
    }
    {
        RemoteFileClose(ret, file);
        let _status_value_2 = rt::guard(ret);
        if !Status::ok(ret) {
            _status_value_2.forget();
            return;
        }
    }
    OkStatus(ret);
}

pub unsafe fn RemoteFileGetContents_vector_u8_ref(ret: *mut Status, path: string_view, contents: *mut vector_u8) {
    let mut value_or_60 = rt::room!(StatusOr_RemoteFile_ptr);
    RemoteFileOpen(&raw mut value_or_60, path, c"r".as_ptr());
    let _value_or_60 = rt::guard(&raw mut value_or_60);
    if !StatusOr_RemoteFile_ptr::ok(&raw const value_or_60) {
        StatusOr_RemoteFile_ptr::status(ret, &raw mut value_or_60);
        return;
    }
    let file = *OperatorBase_RemoteFile_ptr::value(&raw mut value_or_60 as *mut OperatorBase_RemoteFile_ptr);
    if file.is_null() {
        UnknownError(
            ret,
            string_view {
                __data_: c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*".as_ptr(),
                __size_: 62,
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
            _status_value.forget();
            return;
        }
    }
    RemoteFileClose(ret, file);
}

pub unsafe fn RemoteFileGetContents(ret: *mut Status, path: string_view, contents: *mut string) {
    let mut value_or_71 = rt::room!(StatusOr_RemoteFile_ptr);
    RemoteFileOpen(&raw mut value_or_71, path, c"r".as_ptr());
    let _value_or_71 = rt::guard(&raw mut value_or_71);
    if !StatusOr_RemoteFile_ptr::ok(&raw const value_or_71) {
        StatusOr_RemoteFile_ptr::status(ret, &raw mut value_or_71);
        return;
    }
    let file = *OperatorBase_RemoteFile_ptr::value(&raw mut value_or_71 as *mut OperatorBase_RemoteFile_ptr);
    if file.is_null() {
        UnknownError(
            ret,
            string_view {
                __data_: c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*".as_ptr(),
                __size_: 62,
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
            _status_value.forget();
            return;
        }
    }
    RemoteFileClose(ret, file);
}

// An opaque file handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteFile {
    pub _empty: u8,
}
