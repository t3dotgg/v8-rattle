//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__algorithm::half_positive::__half_positive_isize_0;
use crate::src::copies::lib::__type_traits::invoke::__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb;
use crate::test_::shared::copies::lib::__type_traits::invoke::__invoke___less_ref_u32_ref_u32_ref;

#[inline]
pub unsafe fn __upper_bound_1ffe(
    mut __first: *const u32,
    __last: *const u32,
    __value: *const u32,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *const u32 {
    let mut len = _IterOps__ClassicAlgPolicy::distance_const_u32_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_u32_ptr_ref(__first, half_len);
        if __invoke___less_ref_u32_ref_u32_ref(
            *__comp,
            *__value,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb(*__proj, mid),
        ) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn upper_bound_const_u32_ptr_u32___less(
    __first: *const u32,
    __last: *const u32,
    __value: *const u32,
    mut __comp: __less,
) -> *const u32 {
    __upper_bound_1ffe(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_const_u32_ptr_u32(
    __first: *const u32,
    __last: *const u32,
    __value: *const u32,
) -> *const u32 {
    upper_bound_const_u32_ptr_u32___less(__first, __last, __value, rt::zeroed!(__less))
}
