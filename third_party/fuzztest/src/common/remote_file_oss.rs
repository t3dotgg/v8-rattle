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
// From third_party/fuzztest/src/common/remote_file_oss.cc

use std::ptr;
use crate::imports;
use crate::imports::{
    __errno_location, construct_with_file, construct_with_file_and_failure_msg, fclose, fflush, fopen, fseek, ftell,
    fwrite, globfree, message, setvbuf, shl, str_cat, str_cat_with_alpha_num, str_cat_with_alpha_num_and_alpha_num,
    strerror, utimes,
};
use crate::lib::filesystem;
use crate::lib::absl::log::internal::check_op::check_eq_impl_v1_usize;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::nullguard::NullGuardStr;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::time::time::{Time, from_time_t};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::filesystem::{
    begin_recursive_directory_iterator, copy, copy_options_, create_directories_with_ec, directory_iterator,
    directory_options_, end_recursive_directory_iterator, exists_path, is_directory_path, ne,
    ne_recursive_directory_iterator, path, recursive_directory_iterator, remove, remove_all, rename,
};
use crate::lib::glob::glob_t;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, eq_unique_ptr_i8, make_unique_with_n};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::system_error::error_code;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::test_::unittests::copies::lib::absl::strings::str_cat::{str_cat_alpha_num, str_cat_string};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::{
    internal_error, not_found_error, unknown_error,
};
use crate::third_party::abseil_cpp::absl::status::status;
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, failed_precondition_error, invalid_argument_error, ok_status,
};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalRemoteFile {
    pub path: string,
    pub file: Ptr<IOFILE>,
    pub write_buf: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
}

impl LocalRemoteFile {
    #[inline]
    pub unsafe fn create(ret: Ptr<StatusOr<Ptr<Self>>>, path: Ptr<string>, mode: string_view) {
        let file = Ptr::new(fopen(path.c_str().raw(), mode.data().raw()));
        if file.is_null() {
            {
                let mut t = AlphaNum::new(c"fopen() failed, path: ".p());
                let mut t_3 = AlphaNum::from_string(path);
                let mut t_4 = AlphaNum::new(c", errno: ".p());
                let mut t_5 = AlphaNum::new(Ptr::new(strerror(*__errno_location())));
                rt::temp!(t_2, string);
                str_cat_with_alpha_num_and_alpha_num(
                    t_2.p().raw(),
                    t.p().raw(),
                    t_3.p().raw(),
                    t_4.p().raw(),
                    t_5.p().raw(),
                );
                rt::object!(
                    Status,
                    t_6 = unknown_error(
                        t_2.live(),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            69,
                            c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p()
                        )
                    )
                );
                ret.construct_from_status(t_6);
            }
            return;
        }
        ret.construct_from_value_3(rt::new_at(
            rt::operator_new(size_of::<Self>()).cast::<Self>(),
            Self::new(Ptr::to(&mut rt::scoped(string::new_move(path)).0), file),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.file.is_null() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                76,
                c"file_ == nullptr".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                (*shl(
                    t.live()
                        .internal_stream()
                        .shl_i8::<29>(Ptr::new(rt::literal(b"Dtor called before Close(): \0")))
                        .shl_i8::<8>(Ptr::new(rt::literal(b"path_: \0")))
                        .raw(),
                    self.path.p().raw(),
                ))
                .shl_i8::<2>(Ptr::new(rt::literal(b" \0"))),
            );
        }
        self.write_buf.destroy();
        self.path.destroy();
    }

    #[inline]
    pub unsafe fn set_write_buf_size(&self, ret: Ptr<Status>, size: usize) {
        if !eq_unique_ptr_i8(self.write_buf, Ptr::null()) {
            failed_precondition_error(
                ret,
                string_view::of(c"SetWriteBufCapacity called twice"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    88,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                ),
            );
            return;
        }
        self.write_buf.assign_move(Ptr::to(&mut rt::scoped(make_unique_with_n::<i8>(size)).0));
        if setvbuf(self.file.raw(), self.write_buf.get().raw(), 0, size) != 0 {
            {
                let mut t = AlphaNum::new(c"std::setvbuf failed, path: ".p());
                let mut t_2 = AlphaNum::from_string(self.path.p());
                let mut t_3 = AlphaNum::new(c", errno: ".p());
                let mut t_4 = AlphaNum::new(Ptr::new(strerror(*__errno_location())));
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(
                    t_5.p().raw(),
                    t.p().raw(),
                    t_2.p().raw(),
                    t_3.p().raw(),
                    t_4.p().raw(),
                );
                unknown_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        92,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                    ),
                );
            }
            return;
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn write(&self, ret: Ptr<Status>, contents: Span<u8>) {
        let elts_to_write = contents.size();
        let elts_written = fwrite(contents.data().raw() as *const rt::c_void, ELT_SIZE, elts_to_write, self.file.raw());
        if elts_written != elts_to_write {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"fwrite() wrote less elements that expected, wrote: ".p());
                t.construct_from_usize(elts_written);
                let mut t_4 = AlphaNum::new(c", expected: ".p());
                t_2.construct_from_usize(elts_to_write);
                let mut t_5 = AlphaNum::new(c", path: ".p());
                rt::object!(string, t_6 = str_cat_string(t_3.p(), t, t_4.p(), t_2, t_5.p(), self.path.p()));
                unknown_error(
                    ret,
                    t_6,
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        105,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                    ),
                );
            }
            return;
        }
        ok_status(ret);
    }
}

pub const ELT_SIZE: usize = size_of::<u8>();

impl LocalRemoteFile {
    #[inline]
    pub unsafe fn flush(&self, ret: Ptr<Status>) {
        if fflush(self.file.raw()) != 0 {
            status::unknown_error(
                ret,
                string_view::of(c"fflush() failed"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    114,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                ),
            );
            return;
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn read(&self, ret: Ptr<Status>, ba: Ptr<vector<u8, allocator<u8>>>) {
        // Compute the file size as a difference between the end and start offsets.
        fseek(self.file.raw(), 0, 2);
        if false {
            {
                let mut t = AlphaNum::new(c"fseek() failed on path: ".p());
                let mut t_2 = AlphaNum::from_string(self.path.p());
                let mut t_3 = AlphaNum::new(c": ".p());
                let mut t_4 = AlphaNum::new(Ptr::new(strerror(*__errno_location())));
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(
                    t_5.p().raw(),
                    t.p().raw(),
                    t_2.p().raw(),
                    t_3.p().raw(),
                    t_4.p().raw(),
                );
                unknown_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        122,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                    ),
                );
            }
            return;
        }
        let file_size = ftell(self.file.raw());
        fseek(self.file.raw(), 0, 0);
        if 0i32 != 0 {
            {
                let mut t = AlphaNum::new(c"fseek() failed on path: ".p());
                let mut t_2 = AlphaNum::from_string(self.path.p());
                let mut t_3 = AlphaNum::new(c": ".p());
                let mut t_4 = AlphaNum::new(Ptr::new(strerror(*__errno_location())));
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(
                    t_5.p().raw(),
                    t.p().raw(),
                    t_2.p().raw(),
                    t_3.p().raw(),
                    t_4.p().raw(),
                );
                unknown_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        127,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                    ),
                );
            }
            return;
        }
        loop {
            let absl_log_internal_check_op_result = check_eq_impl_v1_usize(
                Ptr::to(&mut (file_size as usize % READ_ELT_SIZE)),
                Ptr::to(&mut 0),
                c"file_size % elt_size == 0".p(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                131,
                absl_log_internal_check_op_result.raw(),
            );
            rt::zeroed!(Voidify).and(
                (*shl(
                    t.live()
                        .internal_stream()
                        .shl_i8::<12>(Ptr::new(rt::literal(b"file_size: \0")))
                        .shl_isize(file_size)
                        .shl_i8::<2>(Ptr::new(rt::literal(b" \0")))
                        .shl_i8::<11>(Ptr::new(rt::literal(b"elt_size: \0")))
                        .shl_usize(READ_ELT_SIZE)
                        .shl_i8::<2>(Ptr::new(rt::literal(b" \0")))
                        .shl_i8::<8>(Ptr::new(rt::literal(b"path_: \0")))
                        .raw(),
                    self.path.p().raw(),
                ))
                .shl_i8::<2>(Ptr::new(rt::literal(b" \0"))),
            );
        }
        if file_size as usize % READ_ELT_SIZE != 0 {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Attempting to read a file with inconsistent element (".p());
                t.construct_from_usize(READ_ELT_SIZE);
                let mut t_4 = AlphaNum::new(c") and file size (".p());
                t_2.construct_from_isize(file_size);
                let mut t_5 = AlphaNum::new(c"): ".p());
                rt::object!(string, t_6 = str_cat_string(t_3.p(), t, t_4.p(), t_2, t_5.p(), self.path.p()));
                crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::failed_precondition_error(ret, t_6, SourceLocation::current(rt::zeroed!(PrivateTag), 134, c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p()));
            }
            return;
        }
        let elts_to_read = file_size as usize;
        ba.resize(elts_to_read);
        let elts_read = fread(ba.data_mut().raw() as *mut rt::c_void, READ_ELT_SIZE, elts_to_read, self.file.raw());
        if elts_read != elts_to_read {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"fread() read less elements that expected, wrote: ".p());
                t.construct_from_usize(elts_read);
                let mut t_4 = AlphaNum::new(c", expected: ".p());
                t_2.construct_from_usize(elts_to_read);
                let mut t_5 = AlphaNum::new(c", path: ".p());
                rt::object!(string, t_6 = str_cat_string(t_3.p(), t, t_4.p(), t_2, t_5.p(), self.path.p()));
                unknown_error(
                    ret,
                    t_6,
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        142,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                    ),
                );
            }
            return;
        }
        ok_status(ret);
    }
}

pub const READ_ELT_SIZE: usize = size_of::<u8>();

impl LocalRemoteFile {
    #[inline]
    pub unsafe fn close(&self, ret: Ptr<Status>) {
        if fclose(self.file.raw()) != 0 {
            {
                let mut t = AlphaNum::new(c"fclose() failed on path: ".p());
                let mut t_2 = AlphaNum::from_string(self.path.p());
                let mut t_3 = AlphaNum::new(c": ".p());
                let mut t_4 = AlphaNum::new(Ptr::new(strerror(*__errno_location())));
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(
                    t_5.p().raw(),
                    t.p().raw(),
                    t_2.p().raw(),
                    t_3.p().raw(),
                    t_4.p().raw(),
                );
                unknown_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        151,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                    ),
                );
            }
            return;
        }
        self.m().file = Ptr::null();
        self.write_buf.assign_ptrrtcvoid(Ptr::null());
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn new(path: Ptr<string>, file: Ptr<IOFILE>) -> Self {
        Self { path: string::new_move(path), file, write_buf: UniquePtrArray::new() }
    }
}

/// Creates a (potentially remote) directory 'dir_path', as well as any missing
/// parent directories. No-op if the directory already exists.
pub unsafe fn remote_mkdir(ret: Ptr<Status>, path: string_view) {
    if path.empty() {
        invalid_argument_error(
            ret,
            string_view::of(c"Unable to RemoteMkdir() an empty path"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                209,
                c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
            ),
        );
        return;
    }
    let mut error = error_code::new();
    {
        rt::object!(path, t = path::construct::<string_view, string_view>(path));
        create_directories_with_ec(t, error.p());
    }
    if error.to_bool() {
        {
            let mut t = AlphaNum::new(c"create_directories() failed, path: ".p());
            rt::scoped!(string, t_4 = string::with_string_view(path, rt::zeroed!(allocator<i8>)));
            let mut t_5 = AlphaNum::from_string(t_4.p());
            let mut t_6 = AlphaNum::new(c", error: ".p());
            rt::temp!(t_3, string);
            message(t_3.p().raw(), error.p().raw());
            let mut t_7 = AlphaNum::from_string(t_3.live());
            rt::temp!(t_2, string);
            str_cat_with_alpha_num_and_alpha_num(
                t_2.p().raw(),
                t.p().raw(),
                t_5.p().raw(),
                t_6.p().raw(),
                t_7.p().raw(),
            );
            unknown_error(
                ret,
                t_2.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    214,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                ),
            );
        }
        return;
    }
    ok_status(ret);
}

/// Returns true if `path` exists.
pub unsafe fn remote_path_exists(path: string_view) -> bool {
    rt::object!(path, t = path::construct::<string_view, string_view>(path));
    exists_path(t)
}

/// Returns true if `path` is a directory.
pub unsafe fn remote_path_is_directory(path: string_view) -> bool {
    rt::object!(path, t = path::construct::<string_view, string_view>(path));
    is_directory_path(t)
}

/// Lists all files within `path`, recursively expanding subdirectories if
/// `recursively` is true. Does not return any directories. Returns an empty
/// vector if `path` is an empty directory, or `path` does not exist. Returns
/// `{path}` if `path` is a non-directory.
pub unsafe fn remote_list_files(
    ret: Ptr<StatusOr<vector<string, allocator<string>>>>,
    path: string_view,
    recursively: bool,
) {
    if {
        rt::object!(path, t = path::construct::<string_view, string_view>(path));
        !exists_path(t)
    } {
        ret.construct_from_value(Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0));
        return;
    }
    let list_files = RemoteListFilesClosure { _empty: 0 };
    rt::temp!(t, path);
    rt::temp!(t_3, path);
    rt::temp!(t_2, vector<string, allocator<string>>);
    ret.construct_from_value({
        if recursively {
            list_files.call_recursive_directory_iterator(t_2.p(), {
                rt::local!(v, recursive_directory_iterator);
                t.p().construct(path);
                v.construct(t.live(), directory_options_::NONE);
                *v
            });
        } else {
            list_files.call_directory_iterator(t_2.p(), {
                rt::local!(v, directory_iterator);
                t_3.p().construct(path);
                v.construct(t_3.live());
                *v
            });
        }
        t_2.live()
    });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteListFilesClosure {
    pub _empty: u8,
}

impl RemoteListFilesClosure {
    #[inline]
    pub unsafe fn call_directory_iterator(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        mut dir_iter: directory_iterator,
    ) {
        let _dir_iter = rt::guard(dir_iter.p());
        rt::scoped!(vector<string, allocator<string>>, ret_ = vector::<string, allocator<string>>::new());
        {
            rt::scoped!(directory_iterator, begin = filesystem::begin(directory_iterator::new_copy(dir_iter)));
            rt::scoped!(directory_iterator, end = filesystem::end(directory_iterator::new_copy(dir_iter)));
            while ne(begin, end) {
                'next: {
                    let entry = begin.deref();
                    if entry.is_directory() {
                        break 'next;
                    }
                    // On Windows, there's no implicit conversion from `std::filesystem::path`
                    // to `std::string`.
                    rt::object!(string, t = entry.path().string());
                    ret_.push_back(t);
                }
                begin.inc();
            }
        }
        *ret.m() = vector::new_move(ret_.p());
    }

    #[inline]
    pub unsafe fn call_recursive_directory_iterator(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        mut dir_iter: recursive_directory_iterator,
    ) {
        let _dir_iter = rt::guard(dir_iter.p());
        rt::scoped!(vector<string, allocator<string>>, ret_ = vector::<string, allocator<string>>::new());
        {
            rt::scoped!(
                recursive_directory_iterator,
                begin = begin_recursive_directory_iterator(recursive_directory_iterator::new_copy(dir_iter.p()))
            );
            rt::scoped!(
                recursive_directory_iterator,
                end = end_recursive_directory_iterator(recursive_directory_iterator::new_copy(dir_iter.p()))
            );
            while ne_recursive_directory_iterator(begin.p(), end.p()) {
                'next: {
                    let entry = begin.deref();
                    if entry.is_directory() {
                        break 'next;
                    }
                    // On Windows, there's no implicit conversion from `std::filesystem::path`
                    // to `std::string`.
                    rt::object!(string, t = entry.path().string());
                    ret_.push_back(t);
                }
                begin.inc();
            }
        }
        *ret.m() = vector::new_move(ret_.p());
    }
}

/// Renames a file from `from` to `to`.
pub unsafe fn remote_file_rename(ret: Ptr<Status>, from: string_view, to: string_view) {
    let mut error = error_code::new();
    {
        rt::object!(path, t = path::construct::<string_view, string_view>(from));
        rt::object!(path, t_2 = path::construct::<string_view, string_view>(to));
        rename(t, t_2, error.p());
    }
    if error.to_bool() {
        {
            let mut t = AlphaNum::new(c"filesystem::rename() failed, from: ".p());
            rt::scoped!(string, t_2 = string::with_string_view(from, rt::zeroed!(allocator<i8>)));
            let mut t_5 = AlphaNum::from_string(t_2.p());
            let mut t_6 = AlphaNum::new(c", to: ".p());
            rt::scoped!(string, t_7 = string::with_string_view(to, rt::zeroed!(allocator<i8>)));
            let mut t_8 = AlphaNum::from_string(t_7.p());
            let mut t_9 = AlphaNum::new(c", error: ".p());
            rt::temp!(t_4, string);
            message(t_4.p().raw(), error.p().raw());
            rt::object!(string, t_3 = str_cat_string(t.p(), t_5.p(), t_6.p(), t_8.p(), t_9.p(), t_4.live()));
            unknown_error(
                ret,
                t_3,
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    251,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                ),
            );
        }
        return;
    }
    ok_status(ret);
}

/// Copies a file from `from` to `to`.
pub unsafe fn remote_file_copy(ret: Ptr<Status>, from: string_view, to: string_view) {
    let mut error = error_code::new();
    {
        rt::object!(path, t = path::construct::<string_view, string_view>(from));
        rt::object!(path, t_2 = path::construct::<string_view, string_view>(to));
        copy(t, t_2, copy_options_::OVERWRITE_EXISTING, error.p());
    }
    if error.to_bool() {
        {
            let mut t = AlphaNum::new(c"filesystem::copy() failed, from: ".p());
            rt::scoped!(string, t_2 = string::with_string_view(from, rt::zeroed!(allocator<i8>)));
            let mut t_5 = AlphaNum::from_string(t_2.p());
            let mut t_6 = AlphaNum::new(c", to: ".p());
            rt::scoped!(string, t_7 = string::with_string_view(to, rt::zeroed!(allocator<i8>)));
            let mut t_8 = AlphaNum::from_string(t_7.p());
            let mut t_9 = AlphaNum::new(c", error: ".p());
            rt::temp!(t_4, string);
            message(t_4.p().raw(), error.p().raw());
            rt::object!(string, t_3 = str_cat_string(t.p(), t_5.p(), t_6.p(), t_8.p(), t_9.p(), t_4.live()));
            unknown_error(
                ret,
                t_3,
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    263,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                ),
            );
        }
        return;
    }
    ok_status(ret);
}

/// Updates the last-modified time of `path` to the current time.
pub unsafe fn remote_path_touch_existing_file(ret: Ptr<Status>, path: string_view) {
    if !remote_path_exists(path) {
        {
            let mut t = AlphaNum::new(c"path: ".p());
            rt::scoped!(string, t_2 = string::with_string_view(path, rt::zeroed!(allocator<i8>)));
            let mut t_3 = AlphaNum::from_string(t_2.p());
            let mut t_4 = AlphaNum::new(c" does not exist.".p());
            rt::temp!(t_5, string);
            str_cat_with_alpha_num(t_5.p().raw(), t.p().raw(), t_3.p().raw(), t_4.p().raw());
            crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error(
                ret,
                t_5.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    272,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                ),
            );
        }
        return;
    }
    if 0 != utimes(path.data().raw(), ptr::null()) {
        {
            rt::local!(t, AlphaNum);
            let mut t_2 = AlphaNum::new(c"Failed to set mtime for ".p());
            let mut t_3 = AlphaNum::from_string_view(path);
            let mut t_4 = AlphaNum::new(c" (errno ".p());
            t.construct(*__errno_location());
            let mut t_5 = AlphaNum::new(c").".p());
            rt::object!(string, t_6 = str_cat_alpha_num(t_2.p(), t_3.p(), t_4.p(), t, t_5.p()));
            internal_error(
                ret,
                t_6,
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    292,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                ),
            );
        }
        return;
    }
    ok_status(ret);
}

/// Deletes `path`. If `path` is a directory and `recursively` is true,
/// recursively deletes all files and subdirectories within `path`.
pub unsafe fn remote_path_delete(ret: Ptr<Status>, path: string_view, recursively: bool) {
    let mut error = error_code::new();
    if recursively {
        rt::object!(path, t = path::construct::<string_view, string_view>(path));
        remove_all(t, error.p());
    } else {
        rt::object!(path, t = path::construct::<string_view, string_view>(path));
        remove(t, error.p());
    }
    if error.to_bool() {
        {
            let mut t = AlphaNum::new(c"filesystem::remove() or remove_all() failed, path: ".p());
            rt::scoped!(string, t_2 = string::with_string_view(path, rt::zeroed!(allocator<i8>)));
            let mut t_5 = AlphaNum::from_string(t_2.p());
            let mut t_6 = AlphaNum::new(c", error: ".p());
            rt::temp!(t_4, string);
            message(t_4.p().raw(), error.p().raw());
            let mut t_7 = AlphaNum::from_string(t_4.live());
            rt::temp!(t_3, string);
            str_cat_with_alpha_num_and_alpha_num(
                t_3.p().raw(),
                t.p().raw(),
                t_5.p().raw(),
                t_6.p().raw(),
                t_7.p().raw(),
            );
            unknown_error(
                ret,
                t_3.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    307,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                ),
            );
        }
        return;
    }
    ok_status(ret);
}

/// Opens a (potentially remote) file 'file_path' and returns a handle to it.
/// Supported modes: "r", "a", "w", same as in C FILE API.
/// TODO(ussuri): For now, simulate the old behavior, where a failure to open
///  a file returned nullptr. Adjust the clients to expect non-null and use a
///  normal ctor with a FUZZTEST_CHECK instead of `Create()` here instead.
pub unsafe fn remote_file_open(ret: Ptr<StatusOr<Ptr<RemoteFile>>>, path: string_view, mode: Ptr<i8>) {
    rt::scoped!(string, t = string::with_string_view(path, rt::zeroed!(allocator<i8>)));
    rt::object!(StatusOr<Ptr<LocalRemoteFile>>, t_2 = LocalRemoteFile::create(t.p(), string_view::from_value(mode)));
    ret.construct(t_2);
}

/// Closes the file previously opened by remote_file_open.
pub unsafe fn remote_file_close(ret: Ptr<Status>, f: Ptr<RemoteFile>) {
    let file = f.cast::<LocalRemoteFile>();
    {
        file.close(ret);
        let _status_value = rt::guard(ret);
        if !ret.ok() {
            core::mem::forget(_status_value);
            return;
        }
    }
    if !file.is_null() {
        file.destroy();
        rt::operator_delete(file.cast::<rt::c_void>());
    }
    ok_status(ret);
}

/// Adjusts the buffered I/O capacity for a file opened for writing. By default,
/// the internal buffer of size `BUFSIZ` is used. May only be used after opening
/// a file, but before performing any other operations on it. Violating this
/// requirement in general can cause undefined behavior.
pub unsafe fn remote_file_set_write_buffer_size(ret: Ptr<Status>, f: Ptr<RemoteFile>, size: usize) {
    f.cast::<LocalRemoteFile>().set_write_buf_size(ret, size);
}

/// Appends bytes from 'contents' to 'f'.
pub unsafe fn remote_file_append(ret: Ptr<Status>, f: Ptr<RemoteFile>, contents: Span<u8>) {
    f.cast::<LocalRemoteFile>().write(ret, contents);
}

/// Flushes the file's internal buffer. Some dynamic results of a running
/// pipeline are consumed by itself (e.g. shard cross-pollination) and can be
/// consumed by external processes (e.g. monitoring): for such files, call this
/// API after every write to ensure that they are in a valid state.
pub unsafe fn remote_file_flush(ret: Ptr<Status>, f: Ptr<RemoteFile>) { f.cast::<LocalRemoteFile>().flush(ret); }

/// Reads all current contents of 'f' into 'ba'.
pub unsafe fn remote_file_read(ret: Ptr<Status>, f: Ptr<RemoteFile>, ba: Ptr<vector<u8, allocator<u8>>>) {
    f.cast::<LocalRemoteFile>().read(ret, ba);
}

/// Returns the size of the file at `path` in bytes. The file must exist.
pub unsafe fn remote_file_get_size(ret: Ptr<StatusOr<isize>>, path: string_view) {
    let f = Ptr::new(fopen(path.data().raw(), c"r".as_ptr()));
    if f.is_null() {
        {
            let mut t = AlphaNum::new(c"fopen() failed, path: ".p());
            rt::scoped!(string, t_3 = string::with_string_view(path, rt::zeroed!(allocator<i8>)));
            let mut t_4 = AlphaNum::from_string(t_3.p());
            let mut t_5 = AlphaNum::new(c", errno: ".p());
            let mut t_6 = AlphaNum::new(Ptr::new(strerror(*__errno_location())));
            rt::temp!(t_2, string);
            str_cat_with_alpha_num_and_alpha_num(
                t_2.p().raw(),
                t.p().raw(),
                t_4.p().raw(),
                t_5.p().raw(),
                t_6.p().raw(),
            );
            rt::object!(
                Status,
                t_7 = unknown_error(
                    t_2.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        351,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p()
                    )
                )
            );
            ret.construct_from_status(t_7);
        }
        return;
    }
    if fseek(f.raw(), 0, 2) != 0 {
        {
            let mut t = AlphaNum::new(c"fseek() failed, path: ".p());
            rt::scoped!(string, t_2 = string::with_string_view(path, rt::zeroed!(allocator<i8>)));
            let mut t_3 = AlphaNum::from_string(t_2.p());
            let mut t_4 = AlphaNum::new(c", errno: ".p());
            let mut t_5 = AlphaNum::new(Ptr::new(strerror(*__errno_location())));
            rt::temp!(t_6, string);
            str_cat_with_alpha_num_and_alpha_num(
                t_6.p().raw(),
                t.p().raw(),
                t_3.p().raw(),
                t_4.p().raw(),
                t_5.p().raw(),
            );
            rt::object!(
                Status,
                t_7 = unknown_error(
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        356,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p()
                    )
                )
            );
            ret.construct_from_status(t_7);
        }
        return;
    }
    let sz = ftell(f.raw());
    if sz == -1 {
        {
            let mut t = AlphaNum::new(c"ftell() failed, path: ".p());
            rt::scoped!(string, t_2 = string::with_string_view(path, rt::zeroed!(allocator<i8>)));
            let mut t_3 = AlphaNum::from_string(t_2.p());
            let mut t_4 = AlphaNum::new(c", errno: ".p());
            let mut t_5 = AlphaNum::new(Ptr::new(strerror(*__errno_location())));
            rt::temp!(t_6, string);
            str_cat_with_alpha_num_and_alpha_num(
                t_6.p().raw(),
                t.p().raw(),
                t_3.p().raw(),
                t_4.p().raw(),
                t_5.p().raw(),
            );
            rt::object!(
                Status,
                t_7 = unknown_error(
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        362,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p()
                    )
                )
            );
            ret.construct_from_status(t_7);
        }
        return;
    }
    fclose(f.raw());
    ret.construct_from_value_3(sz);
}

/// Returns the last modification time of the file at `path`.
/// The file must exist.
pub unsafe fn remote_file_get_m_time(ret: Ptr<StatusOr<Time>>, path: string_view) {
    rt::local!(st, stat);
    if crate::lib::x86_64_linux_gnu::sys::stat::stat(
        rt::scoped(string::with_string_view(path, rt::zeroed!(allocator<i8>))).0.c_str().raw(),
        st.raw(),
    ) != 0
    {
        {
            let mut t = AlphaNum::new(c"stat() failed, path: ".p());
            rt::scoped!(string, t_3 = string::with_string_view(path, rt::zeroed!(allocator<i8>)));
            let mut t_4 = AlphaNum::from_string(t_3.p());
            let mut t_5 = AlphaNum::new(c", errno: ".p());
            let mut t_6 = AlphaNum::new(Ptr::new(strerror(*__errno_location())));
            rt::temp!(t_2, string);
            str_cat_with_alpha_num_and_alpha_num(
                t_2.p().raw(),
                t.p().raw(),
                t_4.p().raw(),
                t_5.p().raw(),
                t_6.p().raw(),
            );
            rt::object!(
                Status,
                t_7 = unknown_error(
                    t_2.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        373,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p()
                    )
                )
            );
            ret.construct_from_status(t_7);
        }
        return;
    }
    ret.construct_from_value_3(from_time_t(st.st_mtim.tv_sec));
}

pub unsafe fn handle_glob_error(epath: Ptr<i8>, eerrno: i32) -> i32 {
    if eerrno == 2 {
        return 0;
    }
    {
        rt::temp!(t, LogMessageFatal);
        construct_with_file(t.p().raw(), c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(), 385);
        rt::zeroed!(Voidify).and(
            t.live()
                .internal_stream()
                .shl_i8::<28>(Ptr::new(rt::literal(b"Error while globbing path: \0")))
                .shl_i8::<8>(Ptr::new(rt::literal(b"epath: \0")))
                .shl_value::<NullGuardStr>(epath.p())
                .shl_i8::<2>(Ptr::new(rt::literal(b" \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"eerrno: \0")))
                .shl_i32(eerrno)
                .shl_i8::<2>(Ptr::new(rt::literal(b" \0"))),
        );
    }
    -1
}

pub unsafe fn handle_glob_error_plain(p0: *const i8, p1: i32) -> i32 { handle_glob_error(Ptr::new(p0), p1) }

pub unsafe fn remote_glob_match(ret: Ptr<Status>, glob: string_view, matches: Ptr<vector<string, allocator<string>>>) {
    // See `man glob.3`.
    let mut glob_ret = glob_t {
        gl_pathc: 0,
        gl_pathv: Ptr::null(),
        gl_offs: 0,
        gl_flags: 0,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let ret_ = imports::glob(
        rt::scoped(string::with_string_view(glob, rt::zeroed!(allocator<i8>))).0.c_str().raw(),
        1 << 12,
        rt::c_callback(Some(handle_glob_error_plain as unsafe fn(*const i8, i32) -> i32)),
        glob_ret.p().raw(),
    );
    if ret_ != 0 {
        if ret_ == 3 {
            {
                let mut t = AlphaNum::new(c"glob() returned NOMATCH for pattern: ".p());
                rt::scoped!(string, t_2 = string::with_string_view(glob, rt::zeroed!(allocator<i8>)));
                let mut t_3 = AlphaNum::from_string(t_2.p());
                rt::temp!(t_4, string);
                str_cat(t_4.p().raw(), t.p().raw(), t_3.p().raw());
                not_found_error(
                    ret,
                    t_4.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        402,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                    ),
                );
            }
            return;
        }
        {
            rt::local!(t, AlphaNum);
            let mut t_2 = AlphaNum::new(c"glob() failed, pattern: ".p());
            rt::scoped!(string, t_3 = string::with_string_view(glob, rt::zeroed!(allocator<i8>)));
            let mut t_4 = AlphaNum::from_string(t_3.p());
            let mut t_6 = AlphaNum::new(c", returned: ".p());
            t.construct(ret_);
            rt::temp!(t_5, string);
            str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_2.p().raw(), t_4.p().raw(), t_6.p().raw(), t.raw());
            unknown_error(
                ret,
                t_5.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    405,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".p(),
                ),
            );
        }
        return;
    }
    let mut i: i32 = 0;
    while (i as usize) < glob_ret.gl_pathc {
        matches.emplace_back_with_arg_3::<Ptr<Ptr<i8>>, _>(glob_ret.gl_pathv.offset(i as isize));
        i = i.wrapping_add(1);
    }
    globfree(glob_ret.p().raw());
    ok_status(ret);
}
