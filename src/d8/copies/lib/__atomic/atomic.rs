//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};

impl __Cr_atomic_d82f7<i32> {
    #[inline]
    pub unsafe fn __Cr_new_03a0e() -> Self {
        Self { base: <__Cr___atomic_base_65f19<i32>>::__Cr_new_3206b(), _of: std::marker::PhantomData }
    }
}
