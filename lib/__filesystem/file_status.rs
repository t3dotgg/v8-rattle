// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/file_status.h

use crate::lib::__filesystem::file_type::file_type;
use crate::lib::__filesystem::perms::perms;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct file_status {
    pub __ft_: file_type,
    pub __prms_: perms,
}

impl file_status {
    #[inline]
    pub unsafe fn new(__ft: file_type, __prms: perms) -> Self { Self { __ft_: __ft, __prms_: __prms } }

    /// observers
    #[inline]
    pub unsafe fn type_(this: *const Self) -> file_type { (*this).__ft_ }
}
