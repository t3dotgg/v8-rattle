// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/directory_entry.h

use crate::imports::__status;
use crate::lib::__chrono::duration::duration_i128_nano;
use crate::lib::__chrono::file_clock::_FilesystemClock;
use crate::lib::__chrono::time_point::time_point;
use crate::lib::__filesystem::file_status::file_status;
use crate::lib::__filesystem::file_type::{file_type, file_type_};
use crate::lib::__filesystem::operations::exists_file_status;
use crate::lib::__filesystem::path::path;
use crate::lib::__filesystem::perms::{perms, perms_};
use crate::lib::__system_error::errc::errc_;
use crate::lib::__system_error::error_code::{error_code, make_error_code};
use crate::lib::__utility::unreachable::__libcpp_unreachable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct directory_entry {
    pub __p_: path,
    pub __data_: directory_entry___cached_data,
}

impl directory_entry {
    #[inline]
    pub unsafe fn path(this: *const Self) -> *const path { &raw const (*this).__p_ }

    #[inline]
    pub unsafe fn to_path_ref(this: *const Self) -> *const path { &raw const (*this).__p_ }

    #[inline]
    pub unsafe fn is_directory(this: *const Self) -> bool {
        Self::__get_ft(this, std::ptr::null_mut::<error_code>()) == file_type_::directory
    }

    #[inline]
    pub unsafe fn is_regular_file(this: *const Self) -> bool {
        Self::__get_ft(this, std::ptr::null_mut::<error_code>()) == file_type_::regular
    }
}

pub type directory_entry__CacheType = u8;
impl directory_entry {
    pub const _Empty: directory_entry__CacheType = 0;
    pub const _IterSymlink: directory_entry__CacheType = 1;
    pub const _IterNonSymlink: directory_entry__CacheType = 2;
    pub const _RefreshSymlink: directory_entry__CacheType = 3;
    pub const _RefreshSymlinkUnresolved: directory_entry__CacheType = 4;
    pub const _RefreshNonSymlink: directory_entry__CacheType = 5;
    pub const _IterCachedSymlink: directory_entry__CacheType = 6;
    pub const _IterCachedNonSymlink: directory_entry__CacheType = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct directory_entry___cached_data {
    pub __size_: usize,
    pub __nlink_: usize,
    pub __write_time_: time_point<_FilesystemClock, duration_i128_nano>,
    pub __sym_perms_: perms,
    pub __non_sym_perms_: perms,
    pub __type_: file_type,
    pub __cache_type_: directory_entry__CacheType,
}

impl directory_entry {
    #[inline]
    pub unsafe fn __get_ft(this: *const Self, __ec: *mut error_code) -> file_type {
        match (*this).__data_.__cache_type_ {
            Self::_Empty | Self::_IterSymlink | Self::_IterCachedSymlink | Self::_RefreshSymlinkUnresolved => {
                return {
                    rt::local!(t_1, file_status);
                    __status(t_1, &raw const (*this).__p_, __ec);
                    file_status::type_(t_1)
                };
            }
            Self::_IterCachedNonSymlink | Self::_IterNonSymlink | Self::_RefreshNonSymlink | Self::_RefreshSymlink => {
                let st = file_status::new((*this).__data_.__type_, perms_::unknown);
                if !__ec.is_null() && !exists_file_status(&mut { st }) {
                    *__ec = make_error_code(errc_::no_such_file_or_directory);
                } else if !__ec.is_null() {
                    error_code::clear(__ec);
                }
                return (*this).__data_.__type_;
            }
            _ => {}
        }
        __libcpp_unreachable()
    }
}
