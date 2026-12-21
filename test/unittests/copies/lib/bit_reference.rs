// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit_reference

use crate::lib::bit_reference::{__bit_const_reference, __bit_iterator, __bit_reference, __specialized_algorithm};
use crate::opaque::__single_iterator;
use crate::src::copies::lib::vector::VectorBool;
use rt::{Place as _, Ptr, Text as _};

impl __bit_iterator<VectorBool, false> {
    #[inline]
    pub unsafe fn deref(self) -> __bit_reference<VectorBool> {
        __bit_reference::new(self.__seg, 1usize.wrapping_shl(self.__ctz))
    }
}

impl __bit_iterator<VectorBool, true> {
    #[inline]
    pub unsafe fn deref(self) -> bool {
        __bit_const_reference::<VectorBool>::new(self.__seg, 1usize.wrapping_shl(self.__ctz)).to_bool()
    }
}

impl __specialized_algorithm<__single_iterator<__bit_iterator<VectorBool, false>>> {
    #[inline]
    pub unsafe fn call_u32(
        __first: __bit_iterator<VectorBool, false>,
        __n: u32,
        __value: Ptr<i32>,
    ) -> __bit_iterator<VectorBool, false> {
        if __n <= 0 {
            return __first;
        }
        if *__value != 0 {
            Self::__impl_fill_val(__first, __n as usize);
        } else {
            Self::__impl(__first, __n as usize);
        }
        __first.add(__n as isize)
    }
}
