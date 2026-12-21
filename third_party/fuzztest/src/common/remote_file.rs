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
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status, unknown_error};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::remote_file_oss;
use crate::third_party::fuzztest::src::common::defs::as_byte_span_string;
use crate::third_party::fuzztest::src::common::remote_file_oss::{remote_file_close, remote_file_open};
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn remote_file_append(ret: Ptr<Status>, f: Ptr<RemoteFile>, contents: Ptr<string>) {
    remote_file_oss::remote_file_append(ret, f, as_byte_span_string(contents));
}

/// Reads all current contents of 'f' into 'contents'.
pub unsafe fn remote_file_read(ret: Ptr<Status>, f: Ptr<RemoteFile>, contents: Ptr<string>) {
    rt::scoped!(vector<u8, allocator<u8>>, contents_ba = vector::<u8, allocator<u8>>::new());
    {
        remote_file_oss::remote_file_read(ret, f, contents_ba.p());
        let _status_value = rt::guard(ret);
        if !ret.ok() {
            core::mem::forget(_status_value);
            return;
        }
    }
    contents.assign_str_wrap_iter(contents_ba.cbegin(), contents_ba.cend());
    ok_status(ret);
}

/// Sets the contents of the file at 'path' to 'contents'.
pub unsafe fn remote_file_set_contents(ret: Ptr<Status>, path: string_view, contents: Ptr<string>) {
    remote_file_set_contents_u8(ret, path, as_byte_span_string(contents));
}

/// Sets the contents of the file at 'path' to 'contents'.
pub unsafe fn remote_file_set_contents_u8(ret: Ptr<Status>, path: string_view, contents: Span<u8>) {
    rt::object!(StatusOr<Ptr<RemoteFile>>, mut value_or = remote_file_open(path, c"w".p()));
    if !value_or.ok() {
        value_or.status_move(ret);
        return;
    }
    let file = *value_or.p().cast::<OperatorBase<Ptr<RemoteFile>>>().value();
    if file.is_null() {
        unknown_error(
            ret,
            string_view::of(c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                51,
                c"../../third_party/fuzztest/src/common/remote_file.cc".p(),
            ),
        );
        return;
    }
    {
        remote_file_oss::remote_file_append(ret, file, contents);
        let _status_value = rt::guard(ret);
        if !ret.ok() {
            core::mem::forget(_status_value);
            return;
        }
    }
    {
        remote_file_close(ret, file);
        let _status_value = rt::guard(ret);
        if !ret.ok() {
            core::mem::forget(_status_value);
            return;
        }
    }
    ok_status(ret);
}

/// Reads the contents of the file at 'path' into 'contents'.
pub unsafe fn remote_file_get_contents(ret: Ptr<Status>, path: string_view, contents: Ptr<vector<u8, allocator<u8>>>) {
    rt::object!(StatusOr<Ptr<RemoteFile>>, mut value_or = remote_file_open(path, c"r".p()));
    if !value_or.ok() {
        value_or.status_move(ret);
        return;
    }
    let file = *value_or.p().cast::<OperatorBase<Ptr<RemoteFile>>>().value();
    if file.is_null() {
        unknown_error(
            ret,
            string_view::of(c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                62,
                c"../../third_party/fuzztest/src/common/remote_file.cc".p(),
            ),
        );
        return;
    }
    {
        remote_file_oss::remote_file_read(ret, file, contents);
        let _status_value = rt::guard(ret);
        if !ret.ok() {
            core::mem::forget(_status_value);
            return;
        }
    }
    remote_file_close(ret, file);
}

/// Reads the contents of the file at 'path' into 'contents'.
pub unsafe fn remote_file_get_contents_string(ret: Ptr<Status>, path: string_view, contents: Ptr<string>) {
    rt::object!(StatusOr<Ptr<RemoteFile>>, mut value_or = remote_file_open(path, c"r".p()));
    if !value_or.ok() {
        value_or.status_move(ret);
        return;
    }
    let file = *value_or.p().cast::<OperatorBase<Ptr<RemoteFile>>>().value();
    if file.is_null() {
        unknown_error(
            ret,
            string_view::of(c"RemoteFileOpen returned an OK status but a nullptr RemoteFile*"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                73,
                c"../../third_party/fuzztest/src/common/remote_file.cc".p(),
            ),
        );
        return;
    }
    {
        remote_file_read(ret, file, contents);
        let _status_value = rt::guard(ret);
        if !ret.ok() {
            core::mem::forget(_status_value);
            return;
        }
    }
    remote_file_close(ret, file);
}
