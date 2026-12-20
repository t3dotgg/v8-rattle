// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::lib::__hash_table::__hash_table_6f07;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::unordered_set::unordered_set_shared_ptr_Worker;
use crate::src::d8::d8::Worker;

impl rt::Destroy for unordered_set_shared_ptr_Worker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_shared_ptr_Worker) {
        unordered_set_shared_ptr_Worker::__Cr_dtor_da333(this)
    }
}

impl unordered_set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn erase_shared_ptr_Worker_ref(this: *mut Self, __k: *const shared_ptr<Worker, *mut Worker>) -> usize {
        __hash_table_6f07::__erase_unique_shared_ptr_Worker(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        __hash_table_6f07::swap(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}
