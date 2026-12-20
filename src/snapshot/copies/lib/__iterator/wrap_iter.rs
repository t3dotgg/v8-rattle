// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::src::snapshot::copies::lib::__memory::pointer_traits::__to_address_const_LabelInfo;
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_LabelInfo_ptr {
    pub __i_: *const LabelInfo,
}

impl __wrap_iter_const_LabelInfo_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const LabelInfo { __to_address_const_LabelInfo(self.__i_) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }

    #[inline]
    pub unsafe fn new(__x: *const LabelInfo) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_const_LabelInfo_ptr, p2: __wrap_iter_const_LabelInfo_ptr) -> bool {
    p1.__i_ == p2.__i_
}
