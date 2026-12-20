//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/lower_bound.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__algorithm::half_positive::__half_positive_isize_0;
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_usize_1501, op_eq___tree_const_iterator_usize_1501_ref,
    op_ne___tree_const_iterator_usize_1501_ref,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc, __invoke___less_ref_usize_ref_usize_ref,
};
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::copies::lib::__vector::vector::vector_i16;
use crate::src::copies::lib::span::span_const_u8;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_StateTransition_ptr, __wrap_iter_fb81, __wrap_iter_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_96a4, __invoke_Lambda_ref_c82a, __invoke___identity_ref_033d, __invoke___identity_ref_b832,
    __invoke___identity_ref_d597, __invoke___identity_ref_i32_ptr_ref, __invoke___less_ref_0a3a,
    __invoke___less_ref_17b7, __invoke___less_ref_6428,
};
use crate::test_::unittests::copies::third_party::inspector_protocol::crdtp::find_by_first::FindByFirst_TestObject_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_NextState_Lambda;

#[inline]
pub unsafe fn __lower_bound_bisecting_0876(
    mut __first: *mut *mut i32,
    __value: *const *const i32,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut *mut i32 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_i32_ptr_ptr_isize(&raw mut m, l2);
        if __invoke___less_ref_17b7(*__comp, *__invoke___identity_ref_i32_ptr_ref(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_13f2(
    mut __first: *mut *mut i32,
    __value: *const *mut i32,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut *mut i32 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_i32_ptr_ptr_isize(&raw mut m, l2);
        if __invoke___less_ref_0a3a(*__comp, *__invoke___identity_ref_i32_ptr_ref(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_81f6(
    mut __first: __tree_const_iterator_usize_1501,
    __value: *const usize,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __tree_const_iterator_usize_1501 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_594e(&raw mut m, l2);
        if __invoke___less_ref_usize_ref_usize_ref(
            *__comp,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(
                *__proj,
                __tree_const_iterator_usize_1501::op_deref(&raw const m),
            ),
            *__value,
        ) {
            __first = *__tree_const_iterator_usize_1501::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_cabe(
    mut __first: __wrap_iter_const_StateTransition_ptr,
    __value: *const vector_i16,
    mut __len: isize,
    __comp: *mut RegexpDFA_NextState_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_StateTransition_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_44fa(&raw mut m, l2);
        if __invoke_Lambda_ref_96a4(__comp, __invoke___identity_ref_d597(*__proj, m.op_deref()), __value) {
            __first = *__wrap_iter_const_StateTransition_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_8f2c(
    mut __first: __wrap_iter_fb81,
    __value: *const span_const_u8,
    mut __len: isize,
    __comp: *mut FindByFirst_TestObject_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_fb81 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_8fcc(&raw mut m, l2);
        if __invoke_Lambda_ref_c82a(__comp, __invoke___identity_ref_033d(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_fb81::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_92d9(
    mut __first: __wrap_iter_pair_usize_i32_ptr,
    __value: *const pair_usize_i32,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __wrap_iter_pair_usize_i32_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_0eb2(&raw mut m, l2);
        if __invoke___less_ref_6428(*__comp, *__invoke___identity_ref_b832(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_pair_usize_i32_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

// One-sided binary search, aka meta binary search, has been in the public domain for decades, and has the general
// advantage of being \Omega(1) rather than the classic algorithm's \Omega(log(n)), with the downside of executing at
// most 2*log(n) comparisons vs the classic algorithm's exact log(n). There are two scenarios in which it really shines:
// the first one is when operating over non-random-access iterators, because the classic algorithm requires knowing the
// container's size upfront, which adds \Omega(n) iterator increments to the complexity. The second one is when you're
// traversing the container in order, trying to fast-forward to the next value: in that case, the classic algorithm
// would yield \Omega(n*log(n)) comparisons and, for non-random-access iterators, \Omega(n^2) iterator increments,
// whereas the one-sided version will yield O(n) operations on both counts, with a \Omega(log(n)) bound on the number of
// comparisons.
#[inline]
pub unsafe fn __lower_bound_onesided_16b3(
    mut __first: __tree_const_iterator_usize_1501,
    __last: __tree_const_iterator_usize_1501,
    __value: *const usize,
    __comp: *mut __less,
) -> __tree_const_iterator_usize_1501 {
    // step = 0, ensuring we can always short-circuit when distance is 1 later on
    if op_eq___tree_const_iterator_usize_1501_ref(__first, __last)
        || !__invoke___less_ref_usize_ref_usize_ref(
            *__comp,
            *__tree_const_iterator_usize_1501::op_deref(&raw const __first),
            *__value,
        )
    {
        return __first;
    }
    let mut step: isize = 1;
    while op_ne___tree_const_iterator_usize_1501_ref(__first, __last) {
        let mut it = __first;
        let dist: isize =
            step.wrapping_sub(_IterOps__ClassicAlgPolicy::__advance_to_c954(&raw mut it, step, &raw const __last));
        // once we reach the last range where needle can be we must start
        // looking inwards, bisecting that range
        if op_eq___tree_const_iterator_usize_1501_ref(it, __last)
            || !__invoke___less_ref_usize_ref_usize_ref(
                *__comp,
                *__tree_const_iterator_usize_1501::op_deref(&raw const it),
                *__value,
            )
        {
            // we've already checked the previous value and it was less, we can save
            // one comparison by skipping bisection
            if dist == 1 {
                return it;
            }
            let mut proj = rt::room!(__identity);
            return __lower_bound_bisecting_81f6(__first, __value, dist, __comp, &raw mut proj);
        }
        // range not found, move forward!
        __first = it;
        step <<= 1;
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_e1ea(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __value: *const *const i32,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut *mut i32 {
    let dist = _IterOps__ClassicAlgPolicy::distance_i32_ptr_ptr(__first, __last);
    __lower_bound_bisecting_0876(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_b4eb(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __value: *const *mut i32,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut *mut i32 {
    let dist = _IterOps__ClassicAlgPolicy::distance_i32_ptr_ptr(__first, __last);
    __lower_bound_bisecting_13f2(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_f399(
    __first: __wrap_iter_const_StateTransition_ptr,
    __last: __wrap_iter_const_StateTransition_ptr,
    __value: *const vector_i16,
    __comp: *mut RegexpDFA_NextState_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_StateTransition_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_5df2(__first, __last);
    __lower_bound_bisecting_cabe(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_1e11(
    __first: __wrap_iter_fb81,
    __last: __wrap_iter_fb81,
    __value: *const span_const_u8,
    __comp: *mut FindByFirst_TestObject_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_fb81 {
    let dist = _IterOps__ClassicAlgPolicy::distance_a269(__first, __last);
    __lower_bound_bisecting_8f2c(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_6449(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    __value: *const pair_usize_i32,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __wrap_iter_pair_usize_i32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance___wrap_iter_pair_usize_i32_ptr(__first, __last);
    __lower_bound_bisecting_92d9(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound_i32_ptr_ptr_const_i32_ptr___less(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __value: *const *const i32,
    mut __comp: __less,
) -> *mut *mut i32 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_e1ea(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_i32_ptr_ptr_i32_ptr___less_ref(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __value: *const *mut i32,
    __comp: *mut __less,
) -> *mut *mut i32 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_b4eb(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_i32_ptr_ptr_i32_ptr___less(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __value: *const *mut i32,
    mut __comp: __less,
) -> *mut *mut i32 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_b4eb(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_7de0(
    __first: __wrap_iter_const_StateTransition_ptr,
    __last: __wrap_iter_const_StateTransition_ptr,
    __value: *const vector_i16,
    mut __comp: RegexpDFA_NextState_Lambda,
) -> __wrap_iter_const_StateTransition_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_f399(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_f81b(
    __first: __wrap_iter_fb81,
    __last: __wrap_iter_fb81,
    __value: *const span_const_u8,
    mut __comp: FindByFirst_TestObject_Lambda,
) -> __wrap_iter_fb81 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_1e11(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_4f59(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    __value: *const pair_usize_i32,
    mut __comp: __less,
) -> __wrap_iter_pair_usize_i32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_6449(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_i32_ptr_ptr_const_i32_ptr(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __value: *const *const i32,
) -> *mut *mut i32 {
    lower_bound_i32_ptr_ptr_const_i32_ptr___less(__first, __last, __value, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn lower_bound_i32_ptr_ptr_i32_ptr(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __value: *const *mut i32,
) -> *mut *mut i32 {
    lower_bound_i32_ptr_ptr_i32_ptr___less(__first, __last, __value, rt::zeroed!(__less))
}
