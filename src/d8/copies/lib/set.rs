// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::src::d8::copies::lib::__functional::operations::less_shared_ptr_Worker;
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_Worker;
use crate::src::d8::copies::lib::__tree::{__tree_1433, __tree_const_iterator_33fb, op_ne___tree_const_iterator_33fb_ref};
use crate::src::d8::copies::lib::__utility::pair::pair_78cd;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_shared_ptr_Worker {
    pub __tree_: __tree_1433,
}

impl set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_1433::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_shared_ptr_Worker));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_1433::dtor(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_33fb {
        __tree_1433::end_const(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut shared_ptr_Worker) -> pair_78cd {
        pair_78cd::new_f587(__tree_1433::__emplace_unique_shared_ptr_Worker(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const shared_ptr_Worker) -> usize {
        __tree_1433::__erase_unique_shared_ptr_Worker(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const shared_ptr_Worker) -> __tree_const_iterator_33fb {
        __tree_1433::find_shared_ptr_Worker_const(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const shared_ptr_Worker) -> bool {
        op_ne___tree_const_iterator_33fb_ref(Self::find(this, __k), Self::end(this))
    }
}
