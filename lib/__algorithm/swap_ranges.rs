//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/swap_ranges.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__utility::pair::pair;

#[inline]
pub unsafe fn __Cr___swap_ranges_T_T_T_50_5d655<T: Copy>(
    mut __first1: *mut T,
    __last1: *mut T,
    mut __first2: *mut T,
) -> pair<*mut T, *mut T> {
    while __first1 != __last1 {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<T>(__first1, __first2);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    pair::<*mut T, *mut T>::__Cr_new_T_T_155_a811d(__first1, __first2)
}

#[inline]
pub unsafe fn __Cr___swap_ranges_T_T_T_50_41027<T: Copy>(
    mut __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    mut __first2: __wrap_iter<*mut T>,
) -> pair<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
    while !__Cr_op_eq_T_T_bc68b::<T>(__first1, __last1) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<T>(__first1, __first2);
        __wrap_iter::<*mut T>::__Cr_op_inc_0be8d(&raw mut __first1);
        __wrap_iter::<*mut T>::__Cr_op_inc_0be8d(&raw mut __first2);
    }
    pair::<__wrap_iter<*mut T>, __wrap_iter<*mut T>>::__Cr_new_T_T_155_a811d(__first1, __first2)
}
