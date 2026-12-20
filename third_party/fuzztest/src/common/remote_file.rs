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

use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorWasmType;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status, unknown_error};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::remote_file_oss;
use crate::third_party::fuzztest::src::common::defs::as_byte_span_string;
use crate::third_party::fuzztest::src::common::remote_file_oss::{remote_file_close, remote_file_open};

// std::filesystem requires macOS 10.15+ or iOS 13+ or tvOS 13+.
// Use this macro to stub out code that depends on std::filesystem.

/// An opaque file handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteFile {
    pub _empty: u8,
}

// Implementation of the function from remote_file.h that don't directly depend
// a specific file system.

/// Appends characters from 'contents' to 'f'.
pub unsafe fn remote_file_append(ret: *mut Status, f: *mut RemoteFile, contents: *const basic_string<i8>) {
    remote_file_oss::remote_file_append(ret, f, as_byte_span_string(contents));
}

/// Reads all current contents of 'f' into 'contents'.
pub unsafe fn remote_file_read(ret: *mut Status, f: *mut RemoteFile, contents: *mut basic_string<i8>) {
    rt::scoped!(VectorWasmType, contents_ba = VectorWasmType::new());
    {
        remote_file_oss::remote_file_read(ret, f, &raw mut contents_ba);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    <basic_string<i8>>::assign_str_wrap_iter::<u8>(
        contents,
        VectorWasmType::cbegin(&raw const contents_ba),
        VectorWasmType::cend(&raw const contents_ba),
    );
    ok_status(ret);
}

/// Sets the contents of the file at 'path' to 'contents'.
pub unsafe fn remote_file_set_contents(
    ret: *mut Status,
    path: basic_string_view<i8, CharTraitsI8>,
    contents: *const basic_string<i8>,
) {
    remote_file_set_contents_u8(ret, path, as_byte_span_string(contents));
}

/// Sets the contents of the file at 'path' to 'contents'.
pub unsafe fn remote_file_set_contents_u8(
    ret: *mut Status,
    path: basic_string_view<i8, CharTraitsI8>,
    contents: Span<u8>,
) {
    let mut value_or = rt::room!(StatusOr<*mut RemoteFile>);
    remote_file_open(&raw mut value_or, path, c"w".as_ptr());
    let _value_or = rt::guard(&raw mut value_or);
    if !<StatusOr<*mut RemoteFile>>::ok(&raw const value_or) {
        <StatusOr<*mut RemoteFile>>::status_mut(ret, &raw mut value_or);
        return;
    }
    let file = *OperatorBase::<*mut RemoteFile>::value(&raw mut value_or as *mut OperatorBase<*mut RemoteFile>);
    if file.is_null() {
        unknown_error(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*".as_ptr(),
                __size: 62,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                51,
                c"../../third_party/fuzztest/src/common/remote_file.cc".as_ptr(),
            ),
        );
        return;
    }
    {
        remote_file_oss::remote_file_append(ret, file, contents);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    {
        remote_file_close(ret, file);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    ok_status(ret);
}

/// Reads the contents of the file at 'path' into 'contents'.
pub unsafe fn remote_file_get_contents(
    ret: *mut Status,
    path: basic_string_view<i8, CharTraitsI8>,
    contents: *mut VectorWasmType,
) {
    let mut value_or = rt::room!(StatusOr<*mut RemoteFile>);
    remote_file_open(&raw mut value_or, path, c"r".as_ptr());
    let _value_or = rt::guard(&raw mut value_or);
    if !<StatusOr<*mut RemoteFile>>::ok(&raw const value_or) {
        <StatusOr<*mut RemoteFile>>::status_mut(ret, &raw mut value_or);
        return;
    }
    let file = *OperatorBase::<*mut RemoteFile>::value(&raw mut value_or as *mut OperatorBase<*mut RemoteFile>);
    if file.is_null() {
        unknown_error(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*".as_ptr(),
                __size: 62,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                62,
                c"../../third_party/fuzztest/src/common/remote_file.cc".as_ptr(),
            ),
        );
        return;
    }
    {
        remote_file_oss::remote_file_read(ret, file, contents);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    remote_file_close(ret, file);
}

/// Reads the contents of the file at 'path' into 'contents'.
pub unsafe fn remote_file_get_contents_string(
    ret: *mut Status,
    path: basic_string_view<i8, CharTraitsI8>,
    contents: *mut basic_string<i8>,
) {
    let mut value_or = rt::room!(StatusOr<*mut RemoteFile>);
    remote_file_open(&raw mut value_or, path, c"r".as_ptr());
    let _value_or = rt::guard(&raw mut value_or);
    if !<StatusOr<*mut RemoteFile>>::ok(&raw const value_or) {
        <StatusOr<*mut RemoteFile>>::status_mut(ret, &raw mut value_or);
        return;
    }
    let file = *OperatorBase::<*mut RemoteFile>::value(&raw mut value_or as *mut OperatorBase<*mut RemoteFile>);
    if file.is_null() {
        unknown_error(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*".as_ptr(),
                __size: 62,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                73,
                c"../../third_party/fuzztest/src/common/remote_file.cc".as_ptr(),
            ),
        );
        return;
    }
    {
        remote_file_read(ret, file, contents);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    remote_file_close(ret, file);
}
