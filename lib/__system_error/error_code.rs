// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__system_error/error_code.h

use crate::imports::{generic_category, system_category};
use crate::lib::__system_error::errc::errc;
use crate::lib::__system_error::error_category::error_category;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct error_code {
    pub __val_: i32,
    pub __cat_: *const error_category,
}

impl error_code {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: 0, __cat_: system_category() } }

    #[inline]
    pub unsafe fn new_i32(__val: i32, __cat: *const error_category) -> Self { Self { __val_: __val, __cat_: __cat } }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).__val_ = 0;
        (*this).__cat_ = system_category();
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.__val_ != 0 }
}

#[inline]
pub unsafe fn make_error_code(__e: errc) -> error_code { error_code::new_i32(__e, generic_category()) }
