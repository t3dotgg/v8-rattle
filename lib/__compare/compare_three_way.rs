// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/compare_three_way.h

use crate::lib::__compare::ordering::strong_ordering;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compare_three_way {
    pub _empty: u8,
}

impl compare_three_way {
    #[inline]
    pub unsafe fn call<T: Copy>(self, __t: *mut T, __u: *mut T) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }
}
