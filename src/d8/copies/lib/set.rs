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

use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__tree::{
    __Cr_op_ne_T_T_76893, __tree_1433, __tree_const_iterator_33fb, __tree_node_shared_ptr_Worker_void_ptr,
};
use crate::lib::set::set_shared_ptr_Worker;
use crate::src::d8::d8::Worker;

impl set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn erase_shared_ptr_Worker_ref(this: *mut Self, __k: *const shared_ptr<Worker, *mut Worker>) -> usize {
        __tree_1433::__Cr___erase_unique_shared_ptr_Worker_shared_ptr_Worker_ref_2222_c51d0(
            &raw mut (*this).__tree_,
            __k,
        )
    }

    #[inline]
    pub unsafe fn find_shared_ptr_Worker_ref(
        this: *const Self,
        __k: *const shared_ptr<Worker, *mut Worker>,
    ) -> __tree_const_iterator_33fb {
        __tree_1433::__Cr_find_shared_ptr_Worker_shared_ptr_Worker_ref_const_1267_34305(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn contains_shared_ptr_Worker_ref(
        this: *const Self,
        __k: *const shared_ptr<Worker, *mut Worker>,
    ) -> bool {
        __Cr_op_ne_T_T_76893::<shared_ptr<Worker, *mut Worker>, __tree_node_shared_ptr_Worker_void_ptr>(
            Self::find_shared_ptr_Worker_ref(this, __k),
            Self::__Cr_end_const_3a711::<__tree_node_shared_ptr_Worker_void_ptr>(this),
        )
    }
}
