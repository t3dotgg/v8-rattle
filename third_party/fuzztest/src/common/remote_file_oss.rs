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

use crate::imports::{
    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum,
    __errno_location, ctor_i8_ptr_i32, ctor_i8_ptr_i32_i8_ptr, fclose, fflush, fopen, fseek, ftell, fwrite, globfree,
    message, op_shl, setvbuf, strerror, utimes,
};
use crate::lib::__filesystem::copy_options::copy_options_;
use crate::lib::__filesystem::directory_entry::directory_entry;
use crate::lib::__filesystem::directory_iterator::{begin, directory_iterator, end, op_ne};
use crate::lib::__filesystem::directory_options::directory_options_;
use crate::lib::__filesystem::operations::{
    copy, create_directories_error_code_ref, exists, is_directory, remove, remove_all, rename,
};
use crate::lib::__filesystem::path::path;
use crate::lib::__filesystem::recursive_directory_iterator::recursive_directory_iterator;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_usize, unique_ptr_i8_array};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__system_error::error_code::error_code;
use crate::lib::__vector::vector::{vector_JsType, vector_string};
use crate::lib::glob::glob_t;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::check_op::Check_EQImpl_usize_i32;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::time::time::{FromTimeT, Time};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::src::copies::lib::__memory::unique_ptr::op_eq_i8_array_default_delete_i8_array;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_cat::{StrCat, StrCat_string};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::{
    FailedPreconditionError_string_void, InternalError_string_void, InvalidArgumentError_string_void,
    NotFoundError_string_void, UnknownError_string_void,
};
use crate::third_party::abseil_cpp::absl::status::status::{
    FailedPreconditionError, InvalidArgumentError, OkStatus, Status, UnknownError,
};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalRemoteFile {
    pub path_: basic_string<i8>,
    pub file_: *mut _IO_FILE,
    pub write_buf_: unique_ptr_i8_array,
}

impl LocalRemoteFile {
    #[inline]
    pub unsafe fn Create(
        ret: *mut StatusOr<*mut Self>,
        path: *mut basic_string<i8>,
        mode: basic_string_view<i8, char_traits_i8>,
    ) {
        let file = fopen(<basic_string<i8>>::__Cr_c_str_const_e0295(path), mode.data());
        if file.is_null() {
            {
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                let mut t_6 = rt::room!(AlphaNum);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                UnknownError_string_void(
                    t_1.p(),
                    {
                        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                            t_2.p(),
                            {
                                t_3 = AlphaNum::new(c"fopen() failed, path: ".as_ptr());
                                &raw const t_3
                            },
                            {
                                t_4 = AlphaNum::new_allocator_i8(path);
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
                        rt::zeroed!(SourceLocation_PrivateTag),
                        69,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
                <StatusOr<*mut Self>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
            }
            return;
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            let p_7 = rt::operator_new(size_of::<Self>()) as *mut Self;
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_8.p(), path);
            Self::ctor(p_7, t_8.live(), file);
            <StatusOr<*mut Self>>::absl_ctor_T_442_15f49(ret, p_7);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(*this).file_.is_null() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    76,
                    c"file_ == nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<2>(
                    op_shl(
                        LogMessage::op_shl_i8_array_ref::<8>(
                            LogMessage::op_shl_i8_array_ref::<29>(
                                LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                c"Dtor called before Close(): ".as_ptr() as *const [i8; 29],
                            ),
                            c"path_: ".as_ptr() as *const [i8; 8],
                        ),
                        &raw const (*this).path_,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ));
            }
        }
        unique_ptr_i8_array::__Cr_dtor_1d923(&raw mut (*this).write_buf_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).path_);
    }

    #[inline]
    pub unsafe fn SetWriteBufSize(ret: *mut Status, this: *mut Self, size: usize) {
        if !op_eq_i8_array_default_delete_i8_array((*this).write_buf_, std::ptr::null_mut::<rt::c_void>()) {
            FailedPreconditionError(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"SetWriteBufCapacity called twice".as_ptr(),
                    __size_: 32,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    88,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            return;
        }
        unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
            &raw mut (*this).write_buf_,
            &mut rt::scoped(make_unique_usize::<i8>(size)).0,
        );
        if setvbuf((*this).file_, (*this).write_buf_.get(), 0, size) != 0 {
            {
                let mut t_2 = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, basic_string<i8>);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_2 = AlphaNum::new(c"std::setvbuf failed, path: ".as_ptr());
                        &raw const t_2
                    },
                    {
                        t_3 = AlphaNum::new_allocator_i8(&raw const (*this).path_);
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
                UnknownError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        92,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn Write(ret: *mut Status, this: *mut Self, contents: Span<u8>) {
        let elts_to_write = contents.size();
        let elts_written =
            fwrite(contents.data() as *const rt::c_void, LocalRemoteFile_Write_elt_size, elts_to_write, (*this).file_);
        if elts_written != elts_to_write {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                let mut t_6 = rt::room!(AlphaNum);
                rt::temp!(t_1, basic_string<i8>);
                StrCat_string(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"fwrite() wrote less elements that expected, wrote: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, elts_written);
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c", expected: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, elts_to_write);
                        t_3
                    },
                    {
                        t_6 = AlphaNum::new(c", path: ".as_ptr());
                        &raw const t_6
                    },
                    &raw const (*this).path_,
                );
                UnknownError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        105,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        OkStatus(ret);
    }
}

pub const LocalRemoteFile_Write_elt_size: usize = size_of::<u8>();

impl LocalRemoteFile {
    #[inline]
    pub unsafe fn Flush(ret: *mut Status, this: *mut Self) {
        if fflush((*this).file_) != 0 {
            UnknownError(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"fflush() failed".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    114,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            return;
        }
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn Read(ret: *mut Status, this: *mut Self, ba: *mut vector_JsType) {
        // Compute the file size as a difference between the end and start offsets.
        fseek((*this).file_, 0, 2);
        if false {
            {
                let mut t_2 = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, basic_string<i8>);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_2 = AlphaNum::new(c"fseek() failed on path: ".as_ptr());
                        &raw const t_2
                    },
                    {
                        t_3 = AlphaNum::new_allocator_i8(&raw const (*this).path_);
                        &raw const t_3
                    },
                    {
                        t_4 = AlphaNum::new(c": ".as_ptr());
                        &raw const t_4
                    },
                    {
                        t_5 = AlphaNum::new(strerror(*__errno_location()));
                        &raw const t_5
                    },
                );
                UnknownError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        122,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        let file_size = ftell((*this).file_);
        fseek((*this).file_, 0, 0);
        if 0i32 != 0 {
            {
                let mut t_7 = rt::room!(AlphaNum);
                let mut t_8 = rt::room!(AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, basic_string<i8>);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_7 = AlphaNum::new(c"fseek() failed on path: ".as_ptr());
                        &raw const t_7
                    },
                    {
                        t_8 = AlphaNum::new_allocator_i8(&raw const (*this).path_);
                        &raw const t_8
                    },
                    {
                        t_9 = AlphaNum::new(c": ".as_ptr());
                        &raw const t_9
                    },
                    {
                        t_10 = AlphaNum::new(strerror(*__errno_location()));
                        &raw const t_10
                    },
                );
                UnknownError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        127,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        loop {
            let absl_log_internal_check_op_result = Check_EQImpl_usize_i32(
                &(file_size as usize % LocalRemoteFile_Read_elt_size),
                &0,
                c"file_size % elt_size == 0".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_11, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_11.p(),
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    131,
                    absl_log_internal_check_op_result,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<2>(
                    op_shl(
                        LogMessage::op_shl_i8_array_ref::<8>(
                            LogMessage::op_shl_i8_array_ref::<2>(
                                LogMessage::op_shl_usize(
                                    LogMessage::op_shl_i8_array_ref::<11>(
                                        LogMessage::op_shl_i8_array_ref::<2>(
                                            LogMessage::op_shl_isize(
                                                LogMessage::op_shl_i8_array_ref::<12>(
                                                    LogMessage::InternalStream(t_11.live() as *mut LogMessage),
                                                    c"file_size: ".as_ptr() as *const [i8; 12],
                                                ),
                                                file_size,
                                            ),
                                            c" ".as_ptr() as *const [i8; 2],
                                        ),
                                        c"elt_size: ".as_ptr() as *const [i8; 11],
                                    ),
                                    LocalRemoteFile_Read_elt_size,
                                ),
                                c" ".as_ptr() as *const [i8; 2],
                            ),
                            c"path_: ".as_ptr() as *const [i8; 8],
                        ),
                        &raw const (*this).path_,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ));
            }
        }
        if file_size as usize % LocalRemoteFile_Read_elt_size != 0 {
            {
                rt::local!(t_13, AlphaNum);
                rt::local!(t_14, AlphaNum);
                let mut t_15 = rt::room!(AlphaNum);
                let mut t_16 = rt::room!(AlphaNum);
                let mut t_17 = rt::room!(AlphaNum);
                rt::temp!(t_12, basic_string<i8>);
                StrCat_string(
                    t_12.p(),
                    {
                        t_15 = AlphaNum::new(c"Attempting to read a file with inconsistent element (".as_ptr());
                        &raw const t_15
                    },
                    {
                        AlphaNum::ctor_usize(t_13, LocalRemoteFile_Read_elt_size);
                        t_13
                    },
                    {
                        t_16 = AlphaNum::new(c") and file size (".as_ptr());
                        &raw const t_16
                    },
                    {
                        AlphaNum::ctor_isize(t_14, file_size);
                        t_14
                    },
                    {
                        t_17 = AlphaNum::new(c"): ".as_ptr());
                        &raw const t_17
                    },
                    &raw const (*this).path_,
                );
                FailedPreconditionError_string_void(
                    ret,
                    t_12.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        134,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        let elts_to_read = file_size as usize;
        vector_JsType::__Cr_resize_usize_cfbe3(ba, elts_to_read);
        let elts_read = fread(
            vector_JsType::data(ba) as *mut rt::c_void,
            LocalRemoteFile_Read_elt_size,
            elts_to_read,
            (*this).file_,
        );
        if elts_read != elts_to_read {
            {
                rt::local!(t_19, AlphaNum);
                rt::local!(t_20, AlphaNum);
                let mut t_21 = rt::room!(AlphaNum);
                let mut t_22 = rt::room!(AlphaNum);
                let mut t_23 = rt::room!(AlphaNum);
                rt::temp!(t_18, basic_string<i8>);
                StrCat_string(
                    t_18.p(),
                    {
                        t_21 = AlphaNum::new(c"fread() read less elements that expected, wrote: ".as_ptr());
                        &raw const t_21
                    },
                    {
                        AlphaNum::ctor_usize(t_19, elts_read);
                        t_19
                    },
                    {
                        t_22 = AlphaNum::new(c", expected: ".as_ptr());
                        &raw const t_22
                    },
                    {
                        AlphaNum::ctor_usize(t_20, elts_to_read);
                        t_20
                    },
                    {
                        t_23 = AlphaNum::new(c", path: ".as_ptr());
                        &raw const t_23
                    },
                    &raw const (*this).path_,
                );
                UnknownError_string_void(
                    ret,
                    t_18.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        142,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        OkStatus(ret);
    }
}

pub const LocalRemoteFile_Read_elt_size: usize = size_of::<u8>();

impl LocalRemoteFile {
    #[inline]
    pub unsafe fn Close(ret: *mut Status, this: *mut Self) {
        if fclose((*this).file_) != 0 {
            {
                let mut t_2 = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, basic_string<i8>);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_2 = AlphaNum::new(c"fclose() failed on path: ".as_ptr());
                        &raw const t_2
                    },
                    {
                        t_3 = AlphaNum::new_allocator_i8(&raw const (*this).path_);
                        &raw const t_3
                    },
                    {
                        t_4 = AlphaNum::new(c": ".as_ptr());
                        &raw const t_4
                    },
                    {
                        t_5 = AlphaNum::new(strerror(*__errno_location()));
                        &raw const t_5
                    },
                );
                UnknownError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        151,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        (*this).file_ = std::ptr::null_mut::<_IO_FILE>();
        unique_ptr_i8_array::op_assign_mutrtcvoid(&raw mut (*this).write_buf_, std::ptr::null_mut::<rt::c_void>());
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, path: *mut basic_string<i8>, file: *mut _IO_FILE) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).path_, path);
        (*this).file_ = file;
        (*this).write_buf_ = unique_ptr_i8_array::__Cr_new_435_2f58f();
    }
}

/// Creates a (potentially remote) directory 'dir_path', as well as any missing
/// parent directories. No-op if the directory already exists.
pub unsafe fn RemoteMkdir(ret: *mut Status, path: basic_string_view<i8, char_traits_i8>) {
    if path.empty() {
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Unable to RemoteMkdir() an empty path".as_ptr(),
                __size_: 37,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                209,
                c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
            ),
        );
        return;
    }
    let mut error = error_code::new();
    {
        rt::temp!(t_1, path);
        path::ctor_string_view_void(t_1.p(), path, path::auto_format);
        create_directories_error_code_ref(t_1.live(), &raw mut error);
    }
    if error.to_bool() {
        {
            let mut t_5 = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_6 = rt::room!(AlphaNum);
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_8 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                t_2.p(),
                {
                    t_5 = AlphaNum::new(c"create_directories() failed, path: ".as_ptr());
                    &raw const t_5
                },
                {
                    <basic_string<i8>>::ctor_string_view_0(t_3.p(), path, rt::zeroed!(allocator<i8>));
                    t_6 = AlphaNum::new_allocator_i8(t_3.live());
                    &raw const t_6
                },
                {
                    t_7 = AlphaNum::new(c", error: ".as_ptr());
                    &raw const t_7
                },
                {
                    message(t_4.p(), &raw const error);
                    t_8 = AlphaNum::new_allocator_i8(t_4.live());
                    &raw const t_8
                },
            );
            UnknownError_string_void(
                ret,
                t_2.live(),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    214,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    OkStatus(ret);
}

/// Returns true if `path` exists.
pub unsafe fn RemotePathExists(path: basic_string_view<i8, char_traits_i8>) -> bool {
    rt::temp!(t_1, path);
    path::ctor_string_view_void(t_1.p(), path, path::auto_format);
    exists(t_1.live())
}

/// Returns true if `path` is a directory.
pub unsafe fn RemotePathIsDirectory(path: basic_string_view<i8, char_traits_i8>) -> bool {
    rt::temp!(t_1, path);
    path::ctor_string_view_void(t_1.p(), path, path::auto_format);
    is_directory(t_1.live())
}

/// Lists all files within `path`, recursively expanding subdirectories if
/// `recursively` is true. Does not return any directories. Returns an empty
/// vector if `path` is an empty directory, or `path` does not exist. Returns
/// `{path}` if `path` is a non-directory.
pub unsafe fn RemoteListFiles(
    ret: *mut StatusOr<vector_string>,
    path: basic_string_view<i8, char_traits_i8>,
    recursively: bool,
) {
    if {
        rt::temp!(t_1, path);
        path::ctor_string_view_void(t_1.p(), path, path::auto_format);
        !exists(t_1.live())
    } {
        <StatusOr<vector_string>>::absl_ctor_T_442_8166d(ret, &mut rt::scoped(vector_string::new()).0);
        return;
    }
    let list_files = RemoteListFiles_Lambda { _empty: 0 };
    {
        rt::temp!(t_4, path);
        rt::temp!(t_6, path);
        rt::temp!(t_2, vector_string);
        if recursively {
            RemoteListFiles_Lambda::call_recursive_directory_iterator(t_2.p(), &raw const list_files, {
                rt::local!(v_3, recursive_directory_iterator);
                path::ctor_string_view_void(t_4.p(), path, path::auto_format);
                recursive_directory_iterator::ctor(v_3, t_4.live(), directory_options_::none);
                *v_3
            });
        } else {
            RemoteListFiles_Lambda::call_directory_iterator(t_2.p(), &raw const list_files, {
                rt::local!(v_5, directory_iterator);
                path::ctor_string_view_void(t_6.p(), path, path::auto_format);
                directory_iterator::ctor(v_5, t_6.live());
                *v_5
            });
        }
        <StatusOr<vector_string>>::absl_ctor_T_442_8166d(ret, t_2.live());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteListFiles_Lambda {
    pub _empty: u8,
}

impl RemoteListFiles_Lambda {
    #[inline]
    pub unsafe fn call_directory_iterator(
        ret: *mut vector_string,
        this: *const Self,
        mut dir_iter: directory_iterator,
    ) {
        let _dir_iter = rt::guard(&raw mut dir_iter);
        let mut ret_ = vector_string::new();
        let _ret = rt::guard(&raw mut ret_);
        {
            let mut begin_1 = begin(directory_iterator::filesystem_new_directory_iterator_ref_42798(dir_iter));
            let _begin_1 = rt::guard(&raw mut begin_1);
            let mut end_1 = end(directory_iterator::filesystem_new_directory_iterator_ref_42798(dir_iter));
            let _end_1 = rt::guard(&raw mut end_1);
            while op_ne(begin_1, end_1) {
                'next: {
                    let entry = directory_iterator::op_deref(&raw const begin_1);
                    if directory_entry::is_directory(entry) {
                        break 'next;
                    }
                    // On Windows, there's no implicit conversion from `std::filesystem::path`
                    // to `std::string`.
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        path::string(t_1.p(), directory_entry::path(entry));
                        vector_string::__Cr_push_back_string_ref_206d1(&raw mut ret_, t_1.live());
                    }
                }
                directory_iterator::op_inc(&raw mut begin_1);
            }
        }
        *ret = vector_string::__Cr_new_T_8c437(&raw mut ret_);
    }

    #[inline]
    pub unsafe fn call_recursive_directory_iterator(
        ret: *mut vector_string,
        this: *const Self,
        mut dir_iter: recursive_directory_iterator,
    ) {
        let _dir_iter = rt::guard(&raw mut dir_iter);
        let mut ret_ = vector_string::new();
        let _ret = rt::guard(&raw mut ret_);
        {
            let mut begin_1 = crate::lib::__filesystem::recursive_directory_iterator::begin(
                recursive_directory_iterator::filesystem_new_recursive_directory_iterator_ref_81a1b(
                    &raw const dir_iter,
                ),
            );
            let _begin_1 = rt::guard(&raw mut begin_1);
            let mut end_1 = crate::lib::__filesystem::recursive_directory_iterator::end(
                recursive_directory_iterator::filesystem_new_recursive_directory_iterator_ref_81a1b(
                    &raw const dir_iter,
                ),
            );
            let _end_1 = rt::guard(&raw mut end_1);
            while crate::lib::__filesystem::recursive_directory_iterator::op_ne(&raw const begin_1, &raw const end_1) {
                'next: {
                    let entry = recursive_directory_iterator::op_deref(&raw const begin_1);
                    if directory_entry::is_directory(entry) {
                        break 'next;
                    }
                    // On Windows, there's no implicit conversion from `std::filesystem::path`
                    // to `std::string`.
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        path::string(t_1.p(), directory_entry::path(entry));
                        vector_string::__Cr_push_back_string_ref_206d1(&raw mut ret_, t_1.live());
                    }
                }
                recursive_directory_iterator::op_inc(&raw mut begin_1);
            }
        }
        *ret = vector_string::__Cr_new_T_8c437(&raw mut ret_);
    }
}

/// Renames a file from `from` to `to`.
pub unsafe fn RemoteFileRename(
    ret: *mut Status,
    from: basic_string_view<i8, char_traits_i8>,
    to: basic_string_view<i8, char_traits_i8>,
) {
    let mut error = error_code::new();
    {
        rt::temp!(t_1, path);
        rt::temp!(t_2, path);
        path::ctor_string_view_void(t_1.p(), from, path::auto_format);
        rename(
            t_1.live(),
            {
                path::ctor_string_view_void(t_2.p(), to, path::auto_format);
                t_2.live()
            },
            &raw mut error,
        );
    }
    if error.to_bool() {
        {
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_8 = rt::room!(AlphaNum);
            let mut t_9 = rt::room!(AlphaNum);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_10 = rt::room!(AlphaNum);
            let mut t_11 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            StrCat_string(
                t_3.p(),
                {
                    t_7 = AlphaNum::new(c"filesystem::rename() failed, from: ".as_ptr());
                    &raw const t_7
                },
                {
                    <basic_string<i8>>::ctor_string_view_0(t_4.p(), from, rt::zeroed!(allocator<i8>));
                    t_8 = AlphaNum::new_allocator_i8(t_4.live());
                    &raw const t_8
                },
                {
                    t_9 = AlphaNum::new(c", to: ".as_ptr());
                    &raw const t_9
                },
                {
                    <basic_string<i8>>::ctor_string_view_0(t_5.p(), to, rt::zeroed!(allocator<i8>));
                    t_10 = AlphaNum::new_allocator_i8(t_5.live());
                    &raw const t_10
                },
                {
                    t_11 = AlphaNum::new(c", error: ".as_ptr());
                    &raw const t_11
                },
                {
                    message(t_6.p(), &raw const error);
                    t_6.live()
                },
            );
            UnknownError_string_void(
                ret,
                t_3.live(),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    251,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    OkStatus(ret);
}

/// Copies a file from `from` to `to`.
pub unsafe fn RemoteFileCopy(
    ret: *mut Status,
    from: basic_string_view<i8, char_traits_i8>,
    to: basic_string_view<i8, char_traits_i8>,
) {
    let mut error = error_code::new();
    {
        rt::temp!(t_1, path);
        rt::temp!(t_2, path);
        path::ctor_string_view_void(t_1.p(), from, path::auto_format);
        copy(
            t_1.live(),
            {
                path::ctor_string_view_void(t_2.p(), to, path::auto_format);
                t_2.live()
            },
            copy_options_::overwrite_existing,
            &raw mut error,
        );
    }
    if error.to_bool() {
        {
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_8 = rt::room!(AlphaNum);
            let mut t_9 = rt::room!(AlphaNum);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_10 = rt::room!(AlphaNum);
            let mut t_11 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            StrCat_string(
                t_3.p(),
                {
                    t_7 = AlphaNum::new(c"filesystem::copy() failed, from: ".as_ptr());
                    &raw const t_7
                },
                {
                    <basic_string<i8>>::ctor_string_view_0(t_4.p(), from, rt::zeroed!(allocator<i8>));
                    t_8 = AlphaNum::new_allocator_i8(t_4.live());
                    &raw const t_8
                },
                {
                    t_9 = AlphaNum::new(c", to: ".as_ptr());
                    &raw const t_9
                },
                {
                    <basic_string<i8>>::ctor_string_view_0(t_5.p(), to, rt::zeroed!(allocator<i8>));
                    t_10 = AlphaNum::new_allocator_i8(t_5.live());
                    &raw const t_10
                },
                {
                    t_11 = AlphaNum::new(c", error: ".as_ptr());
                    &raw const t_11
                },
                {
                    message(t_6.p(), &raw const error);
                    t_6.live()
                },
            );
            UnknownError_string_void(
                ret,
                t_3.live(),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    263,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    OkStatus(ret);
}

/// Updates the last-modified time of `path` to the current time.
pub unsafe fn RemotePathTouchExistingFile(ret: *mut Status, path: basic_string_view<i8, char_traits_i8>) {
    if !RemotePathExists(path) {
        {
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_4 = rt::room!(AlphaNum);
            let mut t_5 = rt::room!(AlphaNum);
            rt::temp!(t_1, basic_string<i8>);
            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                t_1.p(),
                {
                    t_3 = AlphaNum::new(c"path: ".as_ptr());
                    &raw const t_3
                },
                {
                    <basic_string<i8>>::ctor_string_view_0(t_2.p(), path, rt::zeroed!(allocator<i8>));
                    t_4 = AlphaNum::new_allocator_i8(t_2.live());
                    &raw const t_4
                },
                {
                    t_5 = AlphaNum::new(c" does not exist.".as_ptr());
                    &raw const t_5
                },
            );
            InvalidArgumentError_string_void(
                ret,
                t_1.live(),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    272,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    if 0 != utimes(path.data(), std::ptr::null::<timeval>()) {
        {
            rt::local!(t_7, AlphaNum);
            let mut t_8 = rt::room!(AlphaNum);
            let mut t_9 = rt::room!(AlphaNum);
            let mut t_10 = rt::room!(AlphaNum);
            let mut t_11 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            StrCat(
                t_6.p(),
                {
                    t_8 = AlphaNum::new(c"Failed to set mtime for ".as_ptr());
                    &raw const t_8
                },
                {
                    t_9 = AlphaNum::new_string_view(path);
                    &raw const t_9
                },
                {
                    t_10 = AlphaNum::new(c" (errno ".as_ptr());
                    &raw const t_10
                },
                {
                    AlphaNum::ctor(t_7, *__errno_location());
                    t_7
                },
                {
                    t_11 = AlphaNum::new(c").".as_ptr());
                    &raw const t_11
                },
            );
            InternalError_string_void(
                ret,
                t_6.live(),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    292,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    OkStatus(ret);
}

/// Deletes `path`. If `path` is a directory and `recursively` is true,
/// recursively deletes all files and subdirectories within `path`.
pub unsafe fn RemotePathDelete(ret: *mut Status, path: basic_string_view<i8, char_traits_i8>, recursively: bool) {
    let mut error = error_code::new();
    if recursively {
        {
            rt::temp!(t_1, path);
            path::ctor_string_view_void(t_1.p(), path, path::auto_format);
            remove_all(t_1.live(), &raw mut error);
        }
    } else {
        {
            rt::temp!(t_2, path);
            path::ctor_string_view_void(t_2.p(), path, path::auto_format);
            remove(t_2.live(), &raw mut error);
        }
    }
    if error.to_bool() {
        {
            let mut t_6 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_7 = rt::room!(AlphaNum);
            let mut t_8 = rt::room!(AlphaNum);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_9 = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                t_3.p(),
                {
                    t_6 = AlphaNum::new(c"filesystem::remove() or remove_all() failed, path: ".as_ptr());
                    &raw const t_6
                },
                {
                    <basic_string<i8>>::ctor_string_view_0(t_4.p(), path, rt::zeroed!(allocator<i8>));
                    t_7 = AlphaNum::new_allocator_i8(t_4.live());
                    &raw const t_7
                },
                {
                    t_8 = AlphaNum::new(c", error: ".as_ptr());
                    &raw const t_8
                },
                {
                    message(t_5.p(), &raw const error);
                    t_9 = AlphaNum::new_allocator_i8(t_5.live());
                    &raw const t_9
                },
            );
            UnknownError_string_void(
                ret,
                t_3.live(),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    307,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    OkStatus(ret);
}

/// Opens a (potentially remote) file 'file_path' and returns a handle to it.
/// Supported modes: "r", "a", "w", same as in C FILE API.
/// TODO(ussuri): For now, simulate the old behavior, where a failure to open
///  a file returned nullptr. Adjust the clients to expect non-null and use a
///  normal ctor with a FUZZTEST_CHECK instead of `Create()` here instead.
pub unsafe fn RemoteFileOpen(
    ret: *mut StatusOr<*mut RemoteFile>,
    path: basic_string_view<i8, char_traits_i8>,
    mode: *const i8,
) {
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, StatusOr<*mut LocalRemoteFile>);
        LocalRemoteFile::Create(
            t_1.p(),
            {
                <basic_string<i8>>::ctor_string_view_0(t_2.p(), path, rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(mode),
        );
        <StatusOr<*mut RemoteFile>>::ctor_LocalRemoteFile_ptr_0(ret, t_1.live());
    }
}

/// Closes the file previously opened by RemoteFileOpen.
pub unsafe fn RemoteFileClose(ret: *mut Status, f: *mut RemoteFile) {
    let file = f as *mut LocalRemoteFile;
    {
        LocalRemoteFile::Close(ret, file);
        let _status_value = rt::guard(ret);
        if !Status::ok(ret) {
            core::mem::forget(_status_value);
            return;
        }
    }
    if !file.is_null() {
        LocalRemoteFile::dtor(file);
        rt::operator_delete(file as *mut rt::c_void);
    }
    OkStatus(ret);
}

/// Adjusts the buffered I/O capacity for a file opened for writing. By default,
/// the internal buffer of size `BUFSIZ` is used. May only be used after opening
/// a file, but before performing any other operations on it. Violating this
/// requirement in general can cause undefined behavior.
pub unsafe fn RemoteFileSetWriteBufferSize(ret: *mut Status, f: *mut RemoteFile, size: usize) {
    LocalRemoteFile::SetWriteBufSize(ret, f as *mut LocalRemoteFile, size);
}

/// Appends bytes from 'contents' to 'f'.
pub unsafe fn RemoteFileAppend(ret: *mut Status, f: *mut RemoteFile, contents: Span<u8>) {
    LocalRemoteFile::Write(ret, f as *mut LocalRemoteFile, contents);
}

/// Flushes the file's internal buffer. Some dynamic results of a running
/// pipeline are consumed by itself (e.g. shard cross-pollination) and can be
/// consumed by external processes (e.g. monitoring): for such files, call this
/// API after every write to ensure that they are in a valid state.
pub unsafe fn RemoteFileFlush(ret: *mut Status, f: *mut RemoteFile) {
    LocalRemoteFile::Flush(ret, f as *mut LocalRemoteFile);
}

/// Reads all current contents of 'f' into 'ba'.
pub unsafe fn RemoteFileRead(ret: *mut Status, f: *mut RemoteFile, ba: *mut vector_JsType) {
    LocalRemoteFile::Read(ret, f as *mut LocalRemoteFile, ba);
}

/// Returns the size of the file at `path` in bytes. The file must exist.
pub unsafe fn RemoteFileGetSize(ret: *mut StatusOr<isize>, path: basic_string_view<i8, char_traits_i8>) {
    let f = fopen(path.data(), c"r".as_ptr());
    if f.is_null() {
        {
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_5 = rt::room!(AlphaNum);
            let mut t_6 = rt::room!(AlphaNum);
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, Status);
            UnknownError_string_void(
                t_1.p(),
                {
                    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                        t_2.p(),
                        {
                            t_4 = AlphaNum::new(c"fopen() failed, path: ".as_ptr());
                            &raw const t_4
                        },
                        {
                            <basic_string<i8>>::ctor_string_view_0(t_3.p(), path, rt::zeroed!(allocator<i8>));
                            t_5 = AlphaNum::new_allocator_i8(t_3.live());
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
                    t_2.live()
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    351,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            <StatusOr<isize>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
        }
        return;
    }
    if fseek(f, 0, 2) != 0 {
        {
            let mut t_11 = rt::room!(AlphaNum);
            rt::temp!(t_10, basic_string<i8>);
            let mut t_12 = rt::room!(AlphaNum);
            let mut t_13 = rt::room!(AlphaNum);
            let mut t_14 = rt::room!(AlphaNum);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, Status);
            UnknownError_string_void(
                t_8.p(),
                {
                    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                        t_9.p(),
                        {
                            t_11 = AlphaNum::new(c"fseek() failed, path: ".as_ptr());
                            &raw const t_11
                        },
                        {
                            <basic_string<i8>>::ctor_string_view_0(t_10.p(), path, rt::zeroed!(allocator<i8>));
                            t_12 = AlphaNum::new_allocator_i8(t_10.live());
                            &raw const t_12
                        },
                        {
                            t_13 = AlphaNum::new(c", errno: ".as_ptr());
                            &raw const t_13
                        },
                        {
                            t_14 = AlphaNum::new(strerror(*__errno_location()));
                            &raw const t_14
                        },
                    );
                    t_9.live()
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    356,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            <StatusOr<isize>>::absl_ctor_Status_ref_374_99855(ret, t_8.live());
        }
        return;
    }
    let sz = ftell(f);
    if sz == -1 {
        {
            let mut t_18 = rt::room!(AlphaNum);
            rt::temp!(t_17, basic_string<i8>);
            let mut t_19 = rt::room!(AlphaNum);
            let mut t_20 = rt::room!(AlphaNum);
            let mut t_21 = rt::room!(AlphaNum);
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_15, Status);
            UnknownError_string_void(
                t_15.p(),
                {
                    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                        t_16.p(),
                        {
                            t_18 = AlphaNum::new(c"ftell() failed, path: ".as_ptr());
                            &raw const t_18
                        },
                        {
                            <basic_string<i8>>::ctor_string_view_0(t_17.p(), path, rt::zeroed!(allocator<i8>));
                            t_19 = AlphaNum::new_allocator_i8(t_17.live());
                            &raw const t_19
                        },
                        {
                            t_20 = AlphaNum::new(c", errno: ".as_ptr());
                            &raw const t_20
                        },
                        {
                            t_21 = AlphaNum::new(strerror(*__errno_location()));
                            &raw const t_21
                        },
                    );
                    t_16.live()
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    362,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            <StatusOr<isize>>::absl_ctor_Status_ref_374_99855(ret, t_15.live());
        }
        return;
    }
    fclose(f);
    <StatusOr<isize>>::absl_ctor_T_442_15f49(ret, sz);
}

/// Returns the last modification time of the file at `path`.
/// The file must exist.
pub unsafe fn RemoteFileGetMTime(ret: *mut StatusOr<Time>, path: basic_string_view<i8, char_traits_i8>) {
    rt::local!(st, stat);
    if {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(t_1.p(), path, rt::zeroed!(allocator<i8>));
        crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()), st) != 0
    } {
        {
            let mut t_5 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_6 = rt::room!(AlphaNum);
            let mut t_7 = rt::room!(AlphaNum);
            let mut t_8 = rt::room!(AlphaNum);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, Status);
            UnknownError_string_void(
                t_2.p(),
                {
                    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                        t_3.p(),
                        {
                            t_5 = AlphaNum::new(c"stat() failed, path: ".as_ptr());
                            &raw const t_5
                        },
                        {
                            <basic_string<i8>>::ctor_string_view_0(t_4.p(), path, rt::zeroed!(allocator<i8>));
                            t_6 = AlphaNum::new_allocator_i8(t_4.live());
                            &raw const t_6
                        },
                        {
                            t_7 = AlphaNum::new(c", errno: ".as_ptr());
                            &raw const t_7
                        },
                        {
                            t_8 = AlphaNum::new(strerror(*__errno_location()));
                            &raw const t_8
                        },
                    );
                    t_3.live()
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    373,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
            <StatusOr<Time>>::absl_ctor_Status_ref_374_99855(ret, t_2.live());
        }
        return;
    }
    <StatusOr<Time>>::absl_ctor_T_442_15f49(ret, FromTimeT((*st).st_mtim.tv_sec));
}

pub unsafe fn HandleGlobError(epath: *const i8, eerrno: i32) -> i32 {
    if eerrno == 2 {
        return 0;
    }
    {
        rt::temp!(t_1, LogMessageFatal);
        ctor_i8_ptr_i32(t_1.p(), c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(), 385);
        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<2>(
            LogMessage::op_shl_i32(
                LogMessage::op_shl_i8_array_ref::<9>(
                    LogMessage::op_shl_i8_array_ref::<2>(
                        LogMessage::op_shl_const_i8_ptr(
                            LogMessage::op_shl_i8_array_ref::<8>(
                                LogMessage::op_shl_i8_array_ref::<28>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Error while globbing path: ".as_ptr() as *const [i8; 28],
                                ),
                                c"epath: ".as_ptr() as *const [i8; 8],
                            ),
                            &raw const epath,
                        ),
                        c" ".as_ptr() as *const [i8; 2],
                    ),
                    c"eerrno: ".as_ptr() as *const [i8; 9],
                ),
                eerrno,
            ),
            c" ".as_ptr() as *const [i8; 2],
        ));
    }
    -1
}

pub unsafe fn RemoteGlobMatch(
    ret: *mut Status,
    glob: basic_string_view<i8, char_traits_i8>,
    matches: *mut vector_string,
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
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(t_1.p(), glob, rt::zeroed!(allocator<i8>));
        crate::imports::glob(
            <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()),
            1 << 12,
            rt::c_callback(Some(HandleGlobError as unsafe fn(*const i8, i32) -> i32)),
            &raw mut glob_ret,
        )
    };
    if ret_ != 0 {
        if ret_ == 3 {
            {
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_3, basic_string<i8>);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_2, basic_string<i8>);
                crate::imports::StrCat(
                    t_2.p(),
                    {
                        t_4 = AlphaNum::new(c"glob() returned NOMATCH for pattern: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        <basic_string<i8>>::ctor_string_view_0(t_3.p(), glob, rt::zeroed!(allocator<i8>));
                        t_5 = AlphaNum::new_allocator_i8(t_3.live());
                        &raw const t_5
                    },
                );
                NotFoundError_string_void(
                    ret,
                    t_2.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        402,
                        c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                    ),
                );
            }
            return;
        }
        {
            rt::local!(t_8, AlphaNum);
            let mut t_9 = rt::room!(AlphaNum);
            rt::temp!(t_7, basic_string<i8>);
            let mut t_10 = rt::room!(AlphaNum);
            let mut t_11 = rt::room!(AlphaNum);
            rt::temp!(t_6, basic_string<i8>);
            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                t_6.p(),
                {
                    t_9 = AlphaNum::new(c"glob() failed, pattern: ".as_ptr());
                    &raw const t_9
                },
                {
                    <basic_string<i8>>::ctor_string_view_0(t_7.p(), glob, rt::zeroed!(allocator<i8>));
                    t_10 = AlphaNum::new_allocator_i8(t_7.live());
                    &raw const t_10
                },
                {
                    t_11 = AlphaNum::new(c", returned: ".as_ptr());
                    &raw const t_11
                },
                {
                    AlphaNum::ctor(t_8, ret_);
                    t_8
                },
            );
            UnknownError_string_void(
                ret,
                t_6.live(),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    405,
                    c"../../third_party/fuzztest/src/common/remote_file_oss.cc".as_ptr(),
                ),
            );
        }
        return;
    }
    let mut i: i32 = 0;
    while (i as usize) < glob_ret.gl_pathc {
        vector_string::emplace_back_i8_ptr_ref_1091(matches, glob_ret.gl_pathv.offset(i as isize));
        i = i.wrapping_add(1);
    }
    globfree(&raw mut glob_ret);
    OkStatus(ret);
}
