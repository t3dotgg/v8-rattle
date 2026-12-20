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

use crate::imports;
use crate::imports::{
    __errno_location, construct_with_file, construct_with_file_and_failure_msg, fclose, fflush, fopen, fseek, ftell,
    fwrite, globfree, message, setvbuf, shl, str_cat, str_cat_with_c, str_cat_with_c_and_d, strerror, utimes,
};
use crate::lib::filesystem;
use crate::lib::absl::log::internal::check_op::check_eq_impl_v1_usize;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::time::time::{Time, from_time_t};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::filesystem::{
    begin_recursive_directory_iterator, copy, copy_options_, create_directories_with_ec, directory_entry,
    directory_iterator, directory_options_, end_recursive_directory_iterator, exists_path, is_directory_path, ne,
    ne_recursive_directory_iterator, path, recursive_directory_iterator, remove, remove_all, rename,
};
use crate::lib::glob::glob_t;
use crate::lib::memory::{UniquePtrI8Array, allocator, make_unique_with_n};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::system_error::error_code;
use crate::lib::vector::{VectorStringAllocator, VectorWasmType};
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::src::copies::lib::memory::eq_i8;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalRemoteFile {
    pub path: basic_string<i8>,
    pub file: *mut IOFILE,
    pub write_buf: UniquePtrI8Array,
}

impl LocalRemoteFile {
    #[inline]
    pub unsafe fn create(
        ret: *mut StatusOr<*mut Self>,
        path: *mut basic_string<i8>,
        mode: basic_string_view<i8, CharTraitsI8>,
    ) {
        let file = fopen(<basic_string<i8>>::c_str(path), mode.data());
        if file.is_null() {
            {
                let mut t = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_6, Status);
                unknown_error(
                    t_6.p(),
                    {
                        str_cat_with_c_and_d(
                            t_2.p(),
                            {
                                t = AlphaNum::new(c"fopen() failed, path: ".as_ptr());
                                &raw const t
                            },
                            {
                                t_3 = AlphaNum::from_string(path);
                                &raw const t_3
                            },
                            {
                                t_4 = AlphaNum::new(c", errno: ".as_ptr());
                                &raw const t_4
                            },
                            {
                                t_5 = AlphaNum::new(strerror(*__errno_location()));
                                &raw const t_5
                            },
                        );
                        t_2.live()
                    },
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        69,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
                <StatusOr<*mut Self>>::construct_from_status(ret, t_6.live());
            }
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            <basic_string<i8>>::construct_move(t.p(), path);
            Self::construct(p, t.live(), file);
            <StatusOr<*mut Self>>::construct_from_u_2(ret, p);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::temp!(t, LogMessageFatal);
            if !(*this).file.is_null() {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    76,
                    c"file_ == nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
                    shl(
                        LogMessage::shl_i8::<8>(
                            LogMessage::shl_i8::<29>(
                                LogMessage::internal_stream(t.live() as *mut LogMessage),
                                rt::literal(b"Dtor called before Close(): \0"),
                            ),
                            rt::literal(b"path_: \0"),
                        ),
                        &raw const (*this).path,
                    ),
                    rt::literal(b" \0"),
                ));
            }
        }
        UniquePtrI8Array::destroy(&raw mut (*this).write_buf);
        <basic_string<i8>>::destroy(&raw mut (*this).path);
    }

    #[inline]
    pub unsafe fn set_write_buf_size(ret: *mut Status, this: *mut Self, size: usize) {
        if !eq_i8((*this).write_buf, std::ptr::null_mut::<rt::c_void>()) {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"SetWriteBufCapacity called twice".as_ptr(),
                    __size: 32,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    88,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            return;
        }
        UniquePtrI8Array::assign_move(&raw mut (*this).write_buf, &mut rt::scoped(make_unique_with_n::<i8>(size)).0);
        if setvbuf((*this).file, (*this).write_buf.get(), 0, size) != 0 {
            {
                let mut t = rt::room!(AlphaNum);
                let mut t_2 = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t = AlphaNum::new(c"std::setvbuf failed, path: ".as_ptr());
                        &raw const t
                    },
                    {
                        t_2 = AlphaNum::from_string(&raw const (*this).path);
                        &raw const t_2
                    },
                    {
                        t_3 = AlphaNum::new(c", errno: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        t_4 = AlphaNum::new(strerror(*__errno_location()));
                        &raw const t_4
                    },
                );
                unknown_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        92,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn write(ret: *mut Status, this: *mut Self, contents: Span<u8>) {
        let elts_to_write = contents.size();
        let elts_written = fwrite(contents.data() as *const rt::c_void, ELT_SIZE, elts_to_write, (*this).file);
        if elts_written != elts_to_write {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_6, basic_string<i8>);
                str_cat_string(
                    t_6.p(),
                    {
                        t_3 = AlphaNum::new(c"fwrite() wrote less elements that expected, wrote: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, elts_written);
                        t
                    },
                    {
                        t_4 = AlphaNum::new(c", expected: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::construct_from_usize(t_2, elts_to_write);
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c", path: ".as_ptr());
                        &raw const t_5
                    },
                    &raw const (*this).path,
                );
                unknown_error(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        105,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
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
    pub unsafe fn flush(ret: *mut Status, this: *mut Self) {
        if fflush((*this).file) != 0 {
            status::unknown_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"fflush() failed".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    114,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            return;
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn read(ret: *mut Status, this: *mut Self, ba: *mut VectorWasmType) {
        // Compute the file size as a difference between the end and start offsets.
        fseek((*this).file, 0, 2);
        if false {
            {
                let mut t = rt::room!(AlphaNum);
                let mut t_2 = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t = AlphaNum::new(c"fseek() failed on path: ".as_ptr());
                        &raw const t
                    },
                    {
                        t_2 = AlphaNum::from_string(&raw const (*this).path);
                        &raw const t_2
                    },
                    {
                        t_3 = AlphaNum::new(c": ".as_ptr());
                        &raw const t_3
                    },
                    {
                        t_4 = AlphaNum::new(strerror(*__errno_location()));
                        &raw const t_4
                    },
                );
                unknown_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        122,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        let file_size = ftell((*this).file);
        fseek((*this).file, 0, 0);
        if 0i32 != 0 {
            {
                let mut t = rt::room!(AlphaNum);
                let mut t_2 = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t = AlphaNum::new(c"fseek() failed on path: ".as_ptr());
                        &raw const t
                    },
                    {
                        t_2 = AlphaNum::from_string(&raw const (*this).path);
                        &raw const t_2
                    },
                    {
                        t_3 = AlphaNum::new(c": ".as_ptr());
                        &raw const t_3
                    },
                    {
                        t_4 = AlphaNum::new(strerror(*__errno_location()));
                        &raw const t_4
                    },
                );
                unknown_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        127,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        loop {
            let absl_log_internal_check_op_result = check_eq_impl_v1_usize(
                &(file_size as usize % READ_ELT_SIZE),
                &0,
                c"file_size % elt_size == 0".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    131,
                    absl_log_internal_check_op_result,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
                    shl(
                        LogMessage::shl_i8::<8>(
                            LogMessage::shl_i8::<2>(
                                LogMessage::shl_usize(
                                    LogMessage::shl_i8::<11>(
                                        LogMessage::shl_i8::<2>(
                                            LogMessage::shl_isize(
                                                LogMessage::shl_i8::<12>(
                                                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                                                    rt::literal(b"file_size: \0"),
                                                ),
                                                file_size,
                                            ),
                                            rt::literal(b" \0"),
                                        ),
                                        rt::literal(b"elt_size: \0"),
                                    ),
                                    READ_ELT_SIZE,
                                ),
                                rt::literal(b" \0"),
                            ),
                            rt::literal(b"path_: \0"),
                        ),
                        &raw const (*this).path,
                    ),
                    rt::literal(b" \0"),
                ));
            }
        }
        if file_size as usize % READ_ELT_SIZE != 0 {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_6, basic_string<i8>);
                str_cat_string(
                    t_6.p(),
                    {
                        t_3 = AlphaNum::new(c"Attempting to read a file with inconsistent element (".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, READ_ELT_SIZE);
                        t
                    },
                    {
                        t_4 = AlphaNum::new(c") and file size (".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::construct_from_isize(t_2, file_size);
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c"): ".as_ptr());
                        &raw const t_5
                    },
                    &raw const (*this).path,
                );
                crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::failed_precondition_error(ret, t_6.live(), SourceLocation::current(rt::zeroed!(PrivateTag), 134, c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr()));
            }
            return;
        }
        let elts_to_read = file_size as usize;
        VectorWasmType::resize_usize_4(ba, elts_to_read);
        let elts_read = fread(VectorWasmType::data(ba) as *mut rt::c_void, READ_ELT_SIZE, elts_to_read, (*this).file);
        if elts_read != elts_to_read {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_6, basic_string<i8>);
                str_cat_string(
                    t_6.p(),
                    {
                        t_3 = AlphaNum::new(c"fread() read less elements that expected, wrote: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, elts_read);
                        t
                    },
                    {
                        t_4 = AlphaNum::new(c", expected: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::construct_from_usize(t_2, elts_to_read);
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c", path: ".as_ptr());
                        &raw const t_5
                    },
                    &raw const (*this).path,
                );
                unknown_error(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        142,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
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
    pub unsafe fn close(ret: *mut Status, this: *mut Self) {
        if fclose((*this).file) != 0 {
            {
                let mut t = rt::room!(AlphaNum);
                let mut t_2 = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t = AlphaNum::new(c"fclose() failed on path: ".as_ptr());
                        &raw const t
                    },
                    {
                        t_2 = AlphaNum::from_string(&raw const (*this).path);
                        &raw const t_2
                    },
                    {
                        t_3 = AlphaNum::new(c": ".as_ptr());
                        &raw const t_3
                    },
                    {
                        t_4 = AlphaNum::new(strerror(*__errno_location()));
                        &raw const t_4
                    },
                );
                unknown_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        151,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        (*this).file = std::ptr::null_mut::<IOFILE>();
        UniquePtrI8Array::assign_mutrtcvoid(&raw mut (*this).write_buf, std::ptr::null_mut::<rt::c_void>());
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, path: *mut basic_string<i8>, file: *mut IOFILE) {
        <basic_string<i8>>::construct_move(&raw mut (*this).path, path);
        (*this).file = file;
        (*this).write_buf = UniquePtrI8Array::new();
    }
}

/// Creates a (potentially remote) directory 'dir_path', as well as any missing
/// parent directories. No-op if the directory already exists.
pub unsafe fn remote_mkdir(ret: *mut Status, path: basic_string_view<i8, CharTraitsI8>) {
    if path.empty() {
        invalid_argument_error(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Unable to RemoteMkdir() an empty path".as_ptr(),
                __size: 37,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                209,
                c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
            ),
        );
        return;
    }
    let mut error = error_code::new();
    {
        rt::temp!(t, path);
        path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            t.p(),
            path,
        );
        create_directories_with_ec(t.live(), &raw mut error);
    }
    if error.to_bool() {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_5 = rt::room!(AlphaNum);
            let mut t_6 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            str_cat_with_c_and_d(
                t_2.p(),
                {
                    t = AlphaNum::new(c"create_directories() failed, path: ".as_ptr());
                    &raw const t
                },
                {
                    <basic_string<i8>>::construct_with_t(t_3.p(), path, rt::zeroed!(allocator<i8>));
                    t_5 = AlphaNum::from_string(t_3.live());
                    &raw const t_5
                },
                {
                    t_6 = AlphaNum::new(c", error: ".as_ptr());
                    &raw const t_6
                },
                {
                    message(t_4.p(), &raw const error);
                    t_7 = AlphaNum::from_string(t_4.live());
                    &raw const t_7
                },
            );
            unknown_error(
                ret,
                t_2.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    214,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    ok_status(ret);
}

/// Returns true if `path` exists.
pub unsafe fn remote_path_exists(path: basic_string_view<i8, CharTraitsI8>) -> bool {
    rt::temp!(t, path);
    path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(t.p(), path);
    exists_path(t.live())
}

/// Returns true if `path` is a directory.
pub unsafe fn remote_path_is_directory(path: basic_string_view<i8, CharTraitsI8>) -> bool {
    rt::temp!(t, path);
    path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(t.p(), path);
    is_directory_path(t.live())
}

/// Lists all files within `path`, recursively expanding subdirectories if
/// `recursively` is true. Does not return any directories. Returns an empty
/// vector if `path` is an empty directory, or `path` does not exist. Returns
/// `{path}` if `path` is a non-directory.
pub unsafe fn remote_list_files(
    ret: *mut StatusOr<VectorStringAllocator>,
    path: basic_string_view<i8, CharTraitsI8>,
    recursively: bool,
) {
    if {
        rt::temp!(t, path);
        path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            t.p(),
            path,
        );
        !exists_path(t.live())
    } {
        <StatusOr<VectorStringAllocator>>::construct_from_u(ret, &mut rt::scoped(VectorStringAllocator::new()).0);
        return;
    }
    let list_files = RemoteListFilesClosure { _empty: 0 };
    {
        rt::temp!(t, path);
        rt::temp!(t_3, path);
        rt::temp!(t_2, VectorStringAllocator);
        if recursively {
            RemoteListFilesClosure::call_recursive_directory_iterator(t_2.p(), &raw const list_files, {
                rt::local!(v, recursive_directory_iterator);
                path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                    t.p(),
                    path,
                );
                recursive_directory_iterator::construct(v, t.live(), directory_options_::NONE);
                *v
            });
        } else {
            RemoteListFilesClosure::call_directory_iterator(t_2.p(), &raw const list_files, {
                rt::local!(v, directory_iterator);
                path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                    t_3.p(),
                    path,
                );
                directory_iterator::construct(v, t_3.live());
                *v
            });
        }
        <StatusOr<VectorStringAllocator>>::construct_from_u(ret, t_2.live());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteListFilesClosure {
    pub _empty: u8,
}

impl RemoteListFilesClosure {
    #[inline]
    pub unsafe fn call_directory_iterator(
        ret: *mut VectorStringAllocator,
        this: *const Self,
        mut dir_iter: directory_iterator,
    ) {
        let _dir_iter = rt::guard(&raw mut dir_iter);
        rt::scoped!(VectorStringAllocator, ret_ = VectorStringAllocator::new());
        {
            rt::scoped!(directory_iterator, begin = filesystem::begin(directory_iterator::new_copy(dir_iter)));
            rt::scoped!(directory_iterator, end = filesystem::end(directory_iterator::new_copy(dir_iter)));
            while ne(begin, end) {
                'next: {
                    let entry = directory_iterator::deref(&raw const begin);
                    if directory_entry::is_directory(entry) {
                        break 'next;
                    }
                    // On Windows, there's no implicit conversion from `std::filesystem::path`
                    // to `std::string`.
                    {
                        rt::temp!(t, basic_string<i8>);
                        path::string(t.p(), directory_entry::path(entry));
                        VectorStringAllocator::push_back_move_string_basic_string(&raw mut ret_, t.live());
                    }
                }
                directory_iterator::inc(&raw mut begin);
            }
        }
        *ret = VectorStringAllocator::new_move(&raw mut ret_);
    }

    #[inline]
    pub unsafe fn call_recursive_directory_iterator(
        ret: *mut VectorStringAllocator,
        this: *const Self,
        mut dir_iter: recursive_directory_iterator,
    ) {
        let _dir_iter = rt::guard(&raw mut dir_iter);
        rt::scoped!(VectorStringAllocator, ret_ = VectorStringAllocator::new());
        {
            rt::scoped!(
                recursive_directory_iterator,
                begin = begin_recursive_directory_iterator(recursive_directory_iterator::new_copy(&raw const dir_iter))
            );
            rt::scoped!(
                recursive_directory_iterator,
                end = end_recursive_directory_iterator(recursive_directory_iterator::new_copy(&raw const dir_iter))
            );
            while ne_recursive_directory_iterator(&raw const begin, &raw const end) {
                'next: {
                    let entry = recursive_directory_iterator::deref(&raw const begin);
                    if directory_entry::is_directory(entry) {
                        break 'next;
                    }
                    // On Windows, there's no implicit conversion from `std::filesystem::path`
                    // to `std::string`.
                    {
                        rt::temp!(t, basic_string<i8>);
                        path::string(t.p(), directory_entry::path(entry));
                        VectorStringAllocator::push_back_move_string_basic_string(&raw mut ret_, t.live());
                    }
                }
                recursive_directory_iterator::inc(&raw mut begin);
            }
        }
        *ret = VectorStringAllocator::new_move(&raw mut ret_);
    }
}

/// Renames a file from `from` to `to`.
pub unsafe fn remote_file_rename(
    ret: *mut Status,
    from: basic_string_view<i8, CharTraitsI8>,
    to: basic_string_view<i8, CharTraitsI8>,
) {
    let mut error = error_code::new();
    {
        rt::temp!(t, path);
        rt::temp!(t_2, path);
        path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            t.p(),
            from,
        );
        rename(
            t.live(),
            {
                path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                    t_2.p(),
                    to,
                );
                t_2.live()
            },
            &raw mut error,
        );
    }
    if error.to_bool() {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_8 = rt::room!(AlphaNum);
            let mut t_9 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            str_cat_string(
                t_3.p(),
                {
                    t = AlphaNum::new(c"filesystem::rename() failed, from: ".as_ptr());
                    &raw const t
                },
                {
                    <basic_string<i8>>::construct_with_t(t_2.p(), from, rt::zeroed!(allocator<i8>));
                    t_4 = AlphaNum::from_string(t_2.live());
                    &raw const t_4
                },
                {
                    t_7 = AlphaNum::new(c", to: ".as_ptr());
                    &raw const t_7
                },
                {
                    <basic_string<i8>>::construct_with_t(t_5.p(), to, rt::zeroed!(allocator<i8>));
                    t_8 = AlphaNum::from_string(t_5.live());
                    &raw const t_8
                },
                {
                    t_9 = AlphaNum::new(c", error: ".as_ptr());
                    &raw const t_9
                },
                {
                    message(t_6.p(), &raw const error);
                    t_6.live()
                },
            );
            unknown_error(
                ret,
                t_3.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    251,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    ok_status(ret);
}

/// Copies a file from `from` to `to`.
pub unsafe fn remote_file_copy(
    ret: *mut Status,
    from: basic_string_view<i8, CharTraitsI8>,
    to: basic_string_view<i8, CharTraitsI8>,
) {
    let mut error = error_code::new();
    {
        rt::temp!(t, path);
        rt::temp!(t_2, path);
        path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            t.p(),
            from,
        );
        copy(
            t.live(),
            {
                path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                    t_2.p(),
                    to,
                );
                t_2.live()
            },
            copy_options_::OVERWRITE_EXISTING,
            &raw mut error,
        );
    }
    if error.to_bool() {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_8 = rt::room!(AlphaNum);
            let mut t_9 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            str_cat_string(
                t_3.p(),
                {
                    t = AlphaNum::new(c"filesystem::copy() failed, from: ".as_ptr());
                    &raw const t
                },
                {
                    <basic_string<i8>>::construct_with_t(t_2.p(), from, rt::zeroed!(allocator<i8>));
                    t_4 = AlphaNum::from_string(t_2.live());
                    &raw const t_4
                },
                {
                    t_7 = AlphaNum::new(c", to: ".as_ptr());
                    &raw const t_7
                },
                {
                    <basic_string<i8>>::construct_with_t(t_5.p(), to, rt::zeroed!(allocator<i8>));
                    t_8 = AlphaNum::from_string(t_5.live());
                    &raw const t_8
                },
                {
                    t_9 = AlphaNum::new(c", error: ".as_ptr());
                    &raw const t_9
                },
                {
                    message(t_6.p(), &raw const error);
                    t_6.live()
                },
            );
            unknown_error(
                ret,
                t_3.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    263,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    ok_status(ret);
}

/// Updates the last-modified time of `path` to the current time.
pub unsafe fn remote_path_touch_existing_file(ret: *mut Status, path: basic_string_view<i8, CharTraitsI8>) {
    if !remote_path_exists(path) {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_5, basic_string<i8>);
            str_cat_with_c(
                t_5.p(),
                {
                    t = AlphaNum::new(c"path: ".as_ptr());
                    &raw const t
                },
                {
                    <basic_string<i8>>::construct_with_t(t_2.p(), path, rt::zeroed!(allocator<i8>));
                    t_3 = AlphaNum::from_string(t_2.live());
                    &raw const t_3
                },
                {
                    t_4 = AlphaNum::new(c" does not exist.".as_ptr());
                    &raw const t_4
                },
            );
            crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error(
                ret,
                t_5.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    272,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    if 0 != utimes(path.data(), std::ptr::null::<timeval>()) {
        {
            rt::local!(t, AlphaNum);
            let mut t_2 = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_5 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            str_cat_alpha_num(
                t_6.p(),
                {
                    t_2 = AlphaNum::new(c"Failed to set mtime for ".as_ptr());
                    &raw const t_2
                },
                {
                    t_3 = AlphaNum::from_string_view(path);
                    &raw const t_3
                },
                {
                    t_4 = AlphaNum::new(c" (errno ".as_ptr());
                    &raw const t_4
                },
                {
                    AlphaNum::construct(t, *__errno_location());
                    t
                },
                {
                    t_5 = AlphaNum::new(c").".as_ptr());
                    &raw const t_5
                },
            );
            internal_error(
                ret,
                t_6.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    292,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    ok_status(ret);
}

/// Deletes `path`. If `path` is a directory and `recursively` is true,
/// recursively deletes all files and subdirectories within `path`.
pub unsafe fn remote_path_delete(ret: *mut Status, path: basic_string_view<i8, CharTraitsI8>, recursively: bool) {
    let mut error = error_code::new();
    if recursively {
        {
            rt::temp!(t, path);
            path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                t.p(),
                path,
            );
            remove_all(t.live(), &raw mut error);
        }
    } else {
        {
            rt::temp!(t, path);
            path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                t.p(),
                path,
            );
            remove(t.live(), &raw mut error);
        }
    }
    if error.to_bool() {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_6 = rt::room!(AlphaNum);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            str_cat_with_c_and_d(
                t_3.p(),
                {
                    t = AlphaNum::new(c"filesystem::remove() or remove_all() failed, path: ".as_ptr());
                    &raw const t
                },
                {
                    <basic_string<i8>>::construct_with_t(t_2.p(), path, rt::zeroed!(allocator<i8>));
                    t_4 = AlphaNum::from_string(t_2.live());
                    &raw const t_4
                },
                {
                    t_6 = AlphaNum::new(c", error: ".as_ptr());
                    &raw const t_6
                },
                {
                    message(t_5.p(), &raw const error);
                    t_7 = AlphaNum::from_string(t_5.live());
                    &raw const t_7
                },
            );
            unknown_error(
                ret,
                t_3.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    307,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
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
pub unsafe fn remote_file_open(
    ret: *mut StatusOr<*mut RemoteFile>,
    path: basic_string_view<i8, CharTraitsI8>,
    mode: *const i8,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, StatusOr<*mut LocalRemoteFile>);
        LocalRemoteFile::create(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_t(t.p(), path, rt::zeroed!(allocator<i8>));
                t.live()
            },
            basic_string_view::<i8, CharTraitsI8>::from_s(mode),
        );
        <StatusOr<*mut RemoteFile>>::construct::<*mut LocalRemoteFile>(ret, t_2.live());
    }
}

/// Closes the file previously opened by remote_file_open.
pub unsafe fn remote_file_close(ret: *mut Status, f: *mut RemoteFile) {
    let file = f as *mut LocalRemoteFile;
    {
        LocalRemoteFile::close(ret, file);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    if !file.is_null() {
        LocalRemoteFile::destroy(file);
        rt::operator_delete(file as *mut rt::c_void);
    }
    ok_status(ret);
}

/// Adjusts the buffered I/O capacity for a file opened for writing. By default,
/// the internal buffer of size `BUFSIZ` is used. May only be used after opening
/// a file, but before performing any other operations on it. Violating this
/// requirement in general can cause undefined behavior.
pub unsafe fn remote_file_set_write_buffer_size(ret: *mut Status, f: *mut RemoteFile, size: usize) {
    LocalRemoteFile::set_write_buf_size(ret, f as *mut LocalRemoteFile, size);
}

/// Appends bytes from 'contents' to 'f'.
pub unsafe fn remote_file_append(ret: *mut Status, f: *mut RemoteFile, contents: Span<u8>) {
    LocalRemoteFile::write(ret, f as *mut LocalRemoteFile, contents);
}

/// Flushes the file's internal buffer. Some dynamic results of a running
/// pipeline are consumed by itself (e.g. shard cross-pollination) and can be
/// consumed by external processes (e.g. monitoring): for such files, call this
/// API after every write to ensure that they are in a valid state.
pub unsafe fn remote_file_flush(ret: *mut Status, f: *mut RemoteFile) {
    LocalRemoteFile::flush(ret, f as *mut LocalRemoteFile);
}

/// Reads all current contents of 'f' into 'ba'.
pub unsafe fn remote_file_read(ret: *mut Status, f: *mut RemoteFile, ba: *mut VectorWasmType) {
    LocalRemoteFile::read(ret, f as *mut LocalRemoteFile, ba);
}

/// Returns the size of the file at `path` in bytes. The file must exist.
pub unsafe fn remote_file_get_size(ret: *mut StatusOr<isize>, path: basic_string_view<i8, CharTraitsI8>) {
    let f = fopen(path.data(), c"r".as_ptr());
    if f.is_null() {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_5 = rt::room!(AlphaNum);
            let mut t_6 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_7, Status);
            unknown_error(
                t_7.p(),
                {
                    str_cat_with_c_and_d(
                        t_2.p(),
                        {
                            t = AlphaNum::new(c"fopen() failed, path: ".as_ptr());
                            &raw const t
                        },
                        {
                            <basic_string<i8>>::construct_with_t(t_3.p(), path, rt::zeroed!(allocator<i8>));
                            t_4 = AlphaNum::from_string(t_3.live());
                            &raw const t_4
                        },
                        {
                            t_5 = AlphaNum::new(c", errno: ".as_ptr());
                            &raw const t_5
                        },
                        {
                            t_6 = AlphaNum::new(strerror(*__errno_location()));
                            &raw const t_6
                        },
                    );
                    t_2.live()
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    351,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            <StatusOr<isize>>::construct_from_status(ret, t_7.live());
        }
        return;
    }
    if fseek(f, 0, 2) != 0 {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_5 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, Status);
            unknown_error(
                t_7.p(),
                {
                    str_cat_with_c_and_d(
                        t_6.p(),
                        {
                            t = AlphaNum::new(c"fseek() failed, path: ".as_ptr());
                            &raw const t
                        },
                        {
                            <basic_string<i8>>::construct_with_t(t_2.p(), path, rt::zeroed!(allocator<i8>));
                            t_3 = AlphaNum::from_string(t_2.live());
                            &raw const t_3
                        },
                        {
                            t_4 = AlphaNum::new(c", errno: ".as_ptr());
                            &raw const t_4
                        },
                        {
                            t_5 = AlphaNum::new(strerror(*__errno_location()));
                            &raw const t_5
                        },
                    );
                    t_6.live()
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    356,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            <StatusOr<isize>>::construct_from_status(ret, t_7.live());
        }
        return;
    }
    let sz = ftell(f);
    if sz == -1 {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_5 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, Status);
            unknown_error(
                t_7.p(),
                {
                    str_cat_with_c_and_d(
                        t_6.p(),
                        {
                            t = AlphaNum::new(c"ftell() failed, path: ".as_ptr());
                            &raw const t
                        },
                        {
                            <basic_string<i8>>::construct_with_t(t_2.p(), path, rt::zeroed!(allocator<i8>));
                            t_3 = AlphaNum::from_string(t_2.live());
                            &raw const t_3
                        },
                        {
                            t_4 = AlphaNum::new(c", errno: ".as_ptr());
                            &raw const t_4
                        },
                        {
                            t_5 = AlphaNum::new(strerror(*__errno_location()));
                            &raw const t_5
                        },
                    );
                    t_6.live()
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    362,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            <StatusOr<isize>>::construct_from_status(ret, t_7.live());
        }
        return;
    }
    fclose(f);
    <StatusOr<isize>>::construct_from_u_2(ret, sz);
}

/// Returns the last modification time of the file at `path`.
/// The file must exist.
pub unsafe fn remote_file_get_m_time(ret: *mut StatusOr<Time>, path: basic_string_view<i8, CharTraitsI8>) {
    rt::local!(st, stat);
    if {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t.p(), path, rt::zeroed!(allocator<i8>));
        crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::c_str(t.live()), st) != 0
    } {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_5 = rt::room!(AlphaNum);
            let mut t_6 = rt::room!(AlphaNum);
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, Status);
            unknown_error(
                t_2.p(),
                {
                    str_cat_with_c_and_d(
                        t_3.p(),
                        {
                            t = AlphaNum::new(c"stat() failed, path: ".as_ptr());
                            &raw const t
                        },
                        {
                            <basic_string<i8>>::construct_with_t(t_4.p(), path, rt::zeroed!(allocator<i8>));
                            t_5 = AlphaNum::from_string(t_4.live());
                            &raw const t_5
                        },
                        {
                            t_6 = AlphaNum::new(c", errno: ".as_ptr());
                            &raw const t_6
                        },
                        {
                            t_7 = AlphaNum::new(strerror(*__errno_location()));
                            &raw const t_7
                        },
                    );
                    t_3.live()
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    373,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            <StatusOr<Time>>::construct_from_status(ret, t_2.live());
        }
        return;
    }
    <StatusOr<Time>>::construct_from_u_2(ret, from_time_t((*st).st_mtim.tv_sec));
}

pub unsafe fn handle_glob_error(epath: *const i8, eerrno: i32) -> i32 {
    if eerrno == 2 {
        return 0;
    }
    {
        rt::temp!(t, LogMessageFatal);
        construct_with_file(t.p(), c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(), 385);
        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
            LogMessage::shl_i32(
                LogMessage::shl_i8::<9>(
                    LogMessage::shl_i8::<2>(
                        LogMessage::shl_v_str(
                            LogMessage::shl_i8::<8>(
                                LogMessage::shl_i8::<28>(
                                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                                    rt::literal(b"Error while globbing path: \0"),
                                ),
                                rt::literal(b"epath: \0"),
                            ),
                            &raw const epath,
                        ),
                        rt::literal(b" \0"),
                    ),
                    rt::literal(b"eerrno: \0"),
                ),
                eerrno,
            ),
            rt::literal(b" \0"),
        ));
    }
    -1
}

pub unsafe fn remote_glob_match(
    ret: *mut Status,
    glob: basic_string_view<i8, CharTraitsI8>,
    matches: *mut VectorStringAllocator,
) {
    // See `man glob.3`.
    let mut glob_ret = glob_t {
        gl_pathc: 0,
        gl_pathv: std::ptr::null_mut::<*mut i8>(),
        gl_offs: 0,
        gl_flags: 0,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let ret_: i32 = {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t.p(), glob, rt::zeroed!(allocator<i8>));
        imports::glob(
            <basic_string<i8>>::c_str(t.live()),
            1 << 12,
            rt::c_callback(Some(handle_glob_error as unsafe fn(*const i8, i32) -> i32)),
            &raw mut glob_ret,
        )
    };
    if ret_ != 0 {
        if ret_ == 3 {
            {
                let mut t = rt::room!(AlphaNum);
                rt::temp!(t_3, basic_string<i8>);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_2, basic_string<i8>);
                str_cat(
                    t_2.p(),
                    {
                        t = AlphaNum::new(c"glob() returned NOMATCH for pattern: ".as_ptr());
                        &raw const t
                    },
                    {
                        <basic_string<i8>>::construct_with_t(t_3.p(), glob, rt::zeroed!(allocator<i8>));
                        t_4 = AlphaNum::from_string(t_3.live());
                        &raw const t_4
                    },
                );
                not_found_error(
                    ret,
                    t_2.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        402,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        {
            rt::local!(t, AlphaNum);
            let mut t_2 = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_5 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            str_cat_with_c_and_d(
                t_6.p(),
                {
                    t_2 = AlphaNum::new(c"glob() failed, pattern: ".as_ptr());
                    &raw const t_2
                },
                {
                    <basic_string<i8>>::construct_with_t(t_3.p(), glob, rt::zeroed!(allocator<i8>));
                    t_4 = AlphaNum::from_string(t_3.live());
                    &raw const t_4
                },
                {
                    t_5 = AlphaNum::new(c", returned: ".as_ptr());
                    &raw const t_5
                },
                {
                    AlphaNum::construct(t, ret_);
                    t
                },
            );
            unknown_error(
                ret,
                t_6.live(),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    405,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    let mut i: i32 = 0;
    while (i as usize) < glob_ret.gl_pathc {
        VectorStringAllocator::emplace_back_10(matches, glob_ret.gl_pathv.offset(i as isize));
        i = i.wrapping_add(1);
    }
    globfree(&raw mut glob_ret);
    ok_status(ret);
}
