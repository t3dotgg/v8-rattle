// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/operations.h

use crate::imports::__status;
use crate::lib::__filesystem::file_status::file_status;
use crate::lib::__filesystem::file_type::file_type_;
use crate::lib::__filesystem::path::path;
use crate::lib::__system_error::error_code::error_code;
#[cfg(feature = "unittests")]
use crate::imports::{__copy, __create_directories, __remove, __remove_all, __rename, __temp_directory_path};
#[cfg(feature = "unittests")]
use crate::lib::__filesystem::copy_options::copy_options;

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn copy(__from: *const path, __to: *const path, __opt: copy_options, __ec: *mut error_code) {
    __copy(__from, __to, __opt, __ec);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn create_directories(__p: *const path) -> bool {
    __create_directories(__p, std::ptr::null_mut::<error_code>())
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn create_directories_error_code_ref(__p: *const path, __ec: *mut error_code) -> bool {
    __create_directories(__p, __ec)
}

#[inline]
pub unsafe fn status_known(__s: *mut file_status) -> bool { file_status::type_(__s) != file_type_::none }

#[inline]
pub unsafe fn exists_file_status(__s: *mut file_status) -> bool {
    status_known(&mut { *__s }) && file_status::type_(__s) != file_type_::not_found
}

#[inline]
pub unsafe fn exists(__p: *const path) -> bool {
    let mut t_1 = rt::room!(file_status);
    __status(&raw mut t_1, __p, std::ptr::null_mut::<error_code>());
    exists_file_status(&raw mut t_1)
}

#[inline]
pub unsafe fn is_directory_file_status(__s: *mut file_status) -> bool {
    file_status::type_(__s) == file_type_::directory
}

#[inline]
pub unsafe fn is_directory(__p: *const path) -> bool {
    let mut t_1 = rt::room!(file_status);
    __status(&raw mut t_1, __p, std::ptr::null_mut::<error_code>());
    is_directory_file_status(&raw mut t_1)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn remove_all(__p: *const path, __ec: *mut error_code) -> usize { __remove_all(__p, __ec) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn remove(__p: *const path, __ec: *mut error_code) -> bool { __remove(__p, __ec) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn rename(__from: *const path, __to: *const path, __ec: *mut error_code) { __rename(__from, __to, __ec); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn temp_directory_path(ret: *mut path, __ec: *mut error_code) { __temp_directory_path(ret, __ec); }
