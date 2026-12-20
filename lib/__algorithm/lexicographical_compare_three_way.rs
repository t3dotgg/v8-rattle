//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/lexicographical_compare_three_way.h

use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::__compare::synth_three_way::Lambda;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_d2053, __wrap_iter};

/// Fast path for random access iterators which computes the number of loop iterations up-front and
/// then skips the iterator comparisons inside the loop.
#[inline]
pub unsafe fn __lexicographical_compare_three_way_fast_path_47cd(
    mut __first1: __wrap_iter<*const u16>,
    __last1: __wrap_iter<*const u16>,
    mut __first2: __wrap_iter<*const u16>,
    __last2: __wrap_iter<*const u16>,
    __comp: *mut Lambda,
) -> strong_ordering {
    let len1 = __Cr_op_sub_T_T_218_d2053::<u16>(__last1, __first1);
    let len2 = __Cr_op_sub_T_T_218_d2053::<u16>(__last2, __first2);
    let min_len = len1.min(len2);
    for _ in 0..min_len {
        let c = Lambda::call_u16_u16(__comp, *__first1.op_deref(), *__first2.op_deref());
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
            return c;
        }
        __wrap_iter::<*const u16>::__Cr_op_inc_9f5ff(&raw mut __first1);
        __wrap_iter::<*const u16>::__Cr_op_inc_9f5ff(&raw mut __first2);
    }
    if len1 < len2 {
        strong_ordering::less
    } else if len1 > len2 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn lexicographical_compare_three_way_2e01(
    __first1: __wrap_iter<*const u16>,
    __last1: __wrap_iter<*const u16>,
    __first2: __wrap_iter<*const u16>,
    __last2: __wrap_iter<*const u16>,
    mut __comp: Lambda,
) -> strong_ordering {
    let wrapped_comp_ref = &raw mut __comp;
    __lexicographical_compare_three_way_fast_path_47cd(__first1, __last1, __first2, __last2, wrapped_comp_ref)
}
