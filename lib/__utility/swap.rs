//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::lib::__functional::operations::{__Cr_equal_to_7c429, __Cr_less_755af};
#[cfg(feature = "v8")]
use crate::src::compiler::node_matchers::IntMatcher;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;

#[inline]
pub unsafe fn __Cr_swap_T_T_41_4e003<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_T_T_41_18827<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {}

#[inline]
pub unsafe fn __Cr_swap_T_T_41_b1c91<T: Copy>(__x: *mut __Cr_equal_to_7c429<T>, __y: *mut __Cr_equal_to_7c429<T>) {
    let t = *__x;
    __Cr_equal_to_7c429::<T>::__Cr_op_assign_T_7a8e3(__x, *__y);
    __Cr_equal_to_7c429::<T>::__Cr_op_assign_T_7a8e3(__y, t);
}

#[inline]
pub unsafe fn __Cr_swap_T_T_41_33367<T: Copy>(__x: *mut __Cr_less_755af<T>, __y: *mut __Cr_less_755af<T>) {
    let t = *__x;
    __Cr_less_755af::<T>::__Cr_op_assign_T_73195(__x, *__y);
    __Cr_less_755af::<T>::__Cr_op_assign_T_73195(__y, t);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_swap_T_T_41_242e7<T: Copy>(__x: *mut ZoneVector<T>, __y: *mut ZoneVector<T>) {
    rt::local!(t, ZoneVector<T>);
    ZoneVector::<T>::internal_ctor_T_526a1(t, __x);
    ZoneVector::<T>::internal_op_assign_T_d2e55(__x, __y);
    ZoneVector::<T>::internal_op_assign_T_d2e55(__y, t);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_swap_T_T_41_32cc5<T: Copy, const N: u32>(__x: *mut IntMatcher<T, N>, __y: *mut IntMatcher<T, N>) {
    let mut t = *__x;
    IntMatcher::<T, N>::op_assign(__x, __y);
    IntMatcher::<T, N>::op_assign(__y, &raw mut t);
}
