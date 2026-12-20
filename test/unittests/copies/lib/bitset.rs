// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/bitset

use crate::lib::bitset::{__Cr___bitset_eb375, bitset_16383};

impl __Cr___bitset_eb375<256, 16383> {
    #[inline]
    pub unsafe fn __Cr_ctor_7daab(this: *mut Self) {
        let mut v_1: [usize; 256] = [0; 256];
        v_1[0] = 0;
        (*this).__first_ = v_1;
    }
}

impl bitset_16383 {
    /// 23.3.5.1 constructors:
    #[inline]
    pub unsafe fn __Cr_ctor_3823c(this: *mut Self) {
        __Cr___bitset_eb375::<256, 16383>::__Cr_ctor_7daab(this as *mut __Cr___bitset_eb375<256, 16383>);
    }
}
