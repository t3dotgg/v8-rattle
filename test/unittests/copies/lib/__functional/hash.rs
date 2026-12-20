//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

use crate::lib::__functional::hash::{__Cr___hash_impl_caa6d, __Cr_hash_27b25};

impl __Cr___hash_impl_caa6d<i32> {
    #[inline]
    pub unsafe fn op_assign___hash_impl_i32_ref(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl __Cr_hash_27b25<i32> {
    #[inline]
    pub unsafe fn op_assign_hash_i32_ref(this: *mut Self, p1: Self) -> *mut Self {
        __Cr___hash_impl_caa6d::<i32>::op_assign___hash_impl_i32_ref(
            this as *mut __Cr___hash_impl_caa6d<i32>,
            __Cr___hash_impl_caa6d::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }
}
