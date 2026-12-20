// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/prev.h

use crate::lib::__iterator::advance::{
    __Cr_advance_T_isize_65_16805, __Cr_advance_T_isize_65_2bbe3, __Cr_advance_T_isize_65_85423,
    __Cr_advance_T_isize_65_f86cd,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator};
#[cfg(feature = "v8")]
use crate::lib::__iterator::advance::advance_WriteIterator_ref;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_WriteIterator;

#[inline]
pub unsafe fn __Cr_prev_T_isize_32_6e16b<T: Copy>(mut __x: *mut T, __n: isize) -> *mut T {
    __Cr_advance_T_isize_65_2bbe3::<T>(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn __Cr_prev_T_isize_32_ff6fd<T: Copy>(mut __x: *const T, __n: isize) -> *const T {
    __Cr_advance_T_isize_65_16805::<T>(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn __Cr_prev_T_isize_32_1a3ed<T: Copy, U: Copy>(
    mut __x: __tree_const_iterator<T, *mut U>,
    __n: isize,
) -> __tree_const_iterator<T, *mut U> {
    __Cr_advance_T_isize_65_f86cd::<T, U>(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn __Cr_prev_T_isize_32_fc787<T: Copy>(mut __x: __wrap_iter<*mut T>, __n: isize) -> __wrap_iter<*mut T> {
    __Cr_advance_T_isize_65_85423::<T>(&raw mut __x, __n.wrapping_neg());
    __x
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn prev_WriteIterator_isize_32<T: Copy, const N: usize>(
    mut __x: SegmentedTable_WriteIterator<T, N>,
    __n: isize,
) -> SegmentedTable_WriteIterator<T, N> {
    advance_WriteIterator_ref::<T, N>(&raw mut __x, __n.wrapping_neg());
    __x
}

/// LWG 3197
/// It is unclear what the implications of "BidirectionalIterator" in the standard are.
/// However, calling std::prev(non-bidi-iterator) is obviously an error and we should catch it at compile time.
#[inline]
pub unsafe fn __Cr_prev_T_41_58827<T: Copy>(__it: *const T) -> *const T { __Cr_prev_T_isize_32_ff6fd::<T>(__it, 1) }

#[inline]
pub unsafe fn __Cr_prev_T_41_9bb1b<T: Copy>(__it: *mut T) -> *mut T { __Cr_prev_T_isize_32_6e16b::<T>(__it, 1) }

#[inline]
pub unsafe fn __Cr_prev_T_41_11109<T: Copy>(
    __it: __tree_const_iterator<T, *mut __Cr___tree_node_c55ed<T, T>>,
) -> __tree_const_iterator<T, *mut __Cr___tree_node_c55ed<T, T>> {
    __Cr_prev_T_isize_32_1a3ed::<T, __Cr___tree_node_c55ed<T, T>>(__it, 1)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn prev_WriteIterator_41<T: Copy, const N: usize>(
    __it: SegmentedTable_WriteIterator<T, N>,
) -> SegmentedTable_WriteIterator<T, N> {
    prev_WriteIterator_isize_32::<T, N>(__it, 1)
}
