//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/inplace_merge.h

use crate::experimental::redline::copies::lib::__algorithm::lower_bound::{
    lower_bound_4062, lower_bound_4962, lower_bound___wrap_iter_u32_ptr_u32_Lambda,
};
use crate::experimental::redline::copies::lib::__algorithm::move_::{__move_748a, __move_812e, __move_8432, __move_a022};
use crate::experimental::redline::copies::lib::__algorithm::rotate::{__rotate_909a, __rotate_ef44};
use crate::experimental::redline::copies::lib::__algorithm::upper_bound::{
    __upper_bound_653e, __upper_bound_6756, __upper_bound_f0e9,
};
use crate::experimental::redline::copies::lib::__iterator::reverse_iterator::{
    op_eq_65f2, op_eq_847b, op_ne_a3b7, op_ne_u32_ptr_u32_ptr, reverse_iterator_5dc6,
    reverse_iterator___wrap_iter_u32_ptr, reverse_iterator_pair_Slot_Statement_ptr_ptr, reverse_iterator_u32_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_pair_Slot_Statement_ptr_ptr, op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::construct_at::__construct_at_15db;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{unique_ptr_1363, unique_ptr_u32___destruct_n_ref};
use crate::experimental::redline::copies::lib::__utility::pair::pair_Slot_Statement_ptr;
use crate::experimental::redline::corpus::corpus::RarityState_OnAdded_Lambda;
use crate::experimental::redline::mutators::explore::ExploreMutator_Mutate_Lambda;
use crate::experimental::redline::mutators::probing::ProbingMutator_Mutate_Lambda_250;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref};
use crate::src::copies::lib::__memory::construct_at::__construct_at_u32_u32_u32_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_37a86 {
    pub __p_: *mut RarityState_OnAdded_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_b417a {
    pub __p_: *mut ExploreMutator_Mutate_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_7b331 {
    pub __p_: *mut ProbingMutator_Mutate_Lambda_250,
}

impl __Cr___invert_Lambda_ref_37a86 {
    #[inline]
    pub unsafe fn new(__p: *mut RarityState_OnAdded_Lambda) -> Self { Self { __p_: __p } }
}

impl __Cr___invert_Lambda_ref_b417a {
    #[inline]
    pub unsafe fn new(__p: *mut ExploreMutator_Mutate_Lambda) -> Self { Self { __p_: __p } }
}

impl __Cr___invert_Lambda_ref_7b331 {
    #[inline]
    pub unsafe fn new(__p: *mut ProbingMutator_Mutate_Lambda_250) -> Self { Self { __p_: __p } }
}

impl __Cr___invert_Lambda_ref_37a86 {
    #[inline]
    pub unsafe fn call_u32_u32(this: *mut Self, __x: u32, __y: u32) -> bool {
        RarityState_OnAdded_Lambda::call((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_b417a {
    #[inline]
    pub unsafe fn call_d6d5(
        this: *mut Self,
        __x: *const pair_Slot_Statement_ptr,
        __y: *const pair_Slot_Statement_ptr,
    ) -> bool {
        ExploreMutator_Mutate_Lambda::call_ed11((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_7b331 {
    #[inline]
    pub unsafe fn call_002c(
        this: *mut Self,
        __x: *const pair_Slot_Statement_ptr,
        __y: *const pair_Slot_Statement_ptr,
    ) -> bool {
        ProbingMutator_Mutate_Lambda_250::call_d3ce((*this).__p_, __y, __x)
    }
}

pub unsafe fn __half_inplace_merge_1f63(
    mut __first1: *mut u32,
    __last1: *mut u32,
    mut __first2: __wrap_iter_u32_ptr,
    __last2: __wrap_iter_u32_ptr,
    mut __result: __wrap_iter_u32_ptr,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    while __first1 != __last1 {
        if op_eq___wrap_iter_u32_ptr_ref(__first2, __last2) {
            __move_a022(__first1, __last1, __result);
            return;
        }
        if RarityState_OnAdded_Lambda::call(__comp, *__first2.op_deref(), *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first2);
            __wrap_iter_u32_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter_u32_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_a30e(
    mut __first1: *mut pair_Slot_Statement_ptr,
    __last1: *mut pair_Slot_Statement_ptr,
    mut __first2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __result: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    while __first1 != __last1 {
        if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first2, __last2) {
            __move_748a(__first1, __last1, __result);
            return;
        }
        if ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first2.op_deref(), __first1) {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_d072(__first2),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_9ec8(
    mut __first1: *mut pair_Slot_Statement_ptr,
    __last1: *mut pair_Slot_Statement_ptr,
    mut __first2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __result: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    while __first1 != __last1 {
        if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first2, __last2) {
            __move_748a(__first1, __last1, __result);
            return;
        }
        if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first2.op_deref(), __first1) {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_d072(__first2),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_2afa(
    mut __first1: reverse_iterator_u32_ptr,
    __last1: reverse_iterator_u32_ptr,
    mut __first2: reverse_iterator___wrap_iter_u32_ptr,
    __last2: reverse_iterator___wrap_iter_u32_ptr,
    mut __result: reverse_iterator___wrap_iter_u32_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_37a86,
) {
    while op_ne_u32_ptr_u32_ptr(__first1, __last1) {
        if op_eq_65f2(__first2, __last2) {
            __move_8432(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_37a86::call_u32_u32(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_9aba(__first2);
            reverse_iterator___wrap_iter_u32_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_reverse_iterator_u32_ptr_ref_0(__first1);
            reverse_iterator_u32_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator___wrap_iter_u32_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_03b8(
    mut __first1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __last1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    mut __first2: reverse_iterator_5dc6,
    __last2: reverse_iterator_5dc6,
    mut __result: reverse_iterator_5dc6,
    __comp: *mut __Cr___invert_Lambda_ref_b417a,
) {
    while op_ne_a3b7(__first1, __last1) {
        if op_eq_847b(__first2, __last2) {
            __move_812e(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_b417a::call_d6d5(__comp, __first2.op_deref(), __first1.op_deref()) {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_b55d(__first2),
            );
            reverse_iterator_5dc6::op_inc(&raw mut __first2);
        } else {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_4bcf(__first1),
            );
            reverse_iterator_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_5dc6::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_01d0(
    mut __first1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __last1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    mut __first2: reverse_iterator_5dc6,
    __last2: reverse_iterator_5dc6,
    mut __result: reverse_iterator_5dc6,
    __comp: *mut __Cr___invert_Lambda_ref_7b331,
) {
    while op_ne_a3b7(__first1, __last1) {
        if op_eq_847b(__first2, __last2) {
            __move_812e(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_7b331::call_002c(__comp, __first2.op_deref(), __first1.op_deref()) {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_b55d(__first2),
            );
            reverse_iterator_5dc6::op_inc(&raw mut __first2);
        } else {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_4bcf(__first1),
            );
            reverse_iterator_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_5dc6::op_inc(&raw mut __result);
    }
}

pub unsafe fn __buffered_inplace_merge_8ef8(
    __first: __wrap_iter_u32_ptr,
    __middle: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __comp: *mut RarityState_OnAdded_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut u32,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_u32___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !op_eq___wrap_iter_u32_ptr_ref(i, __middle) {
            __construct_at_u32_u32_u32_ptr(p, *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(i));
            __wrap_iter_u32_ptr::op_inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_1f63(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !op_eq___wrap_iter_u32_ptr_ref(i_2, __last) {
            __construct_at_u32_u32_u32_ptr(
                p_2,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(i_2),
            );
            __wrap_iter_u32_ptr::op_inc(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_2afa(
            reverse_iterator_u32_ptr::new(p_2),
            reverse_iterator_u32_ptr::new(__buff),
            reverse_iterator___wrap_iter_u32_ptr::new(__middle),
            reverse_iterator___wrap_iter_u32_ptr::new(__first),
            reverse_iterator___wrap_iter_u32_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_37a86::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_6197(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __middle: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_Slot_Statement_ptr,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_1363::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(i, __middle) {
            __construct_at_15db(p, _IterOps__ClassicAlgPolicy::__iter_move_d072(i));
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_a30e(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(i_2, __last) {
            __construct_at_15db(p_2, _IterOps__ClassicAlgPolicy::__iter_move_d072(i_2));
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_03b8(
            reverse_iterator_pair_Slot_Statement_ptr_ptr::new(p_2),
            reverse_iterator_pair_Slot_Statement_ptr_ptr::new(__buff),
            reverse_iterator_5dc6::new(__middle),
            reverse_iterator_5dc6::new(__first),
            reverse_iterator_5dc6::new(__last),
            &mut __Cr___invert_Lambda_ref_b417a::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_cc1b(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __middle: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_Slot_Statement_ptr,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_1363::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(i, __middle) {
            __construct_at_15db(p, _IterOps__ClassicAlgPolicy::__iter_move_d072(i));
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_9ec8(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(i_2, __last) {
            __construct_at_15db(p_2, _IterOps__ClassicAlgPolicy::__iter_move_d072(i_2));
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_01d0(
            reverse_iterator_pair_Slot_Statement_ptr_ptr::new(p_2),
            reverse_iterator_pair_Slot_Statement_ptr_ptr::new(__buff),
            reverse_iterator_5dc6::new(__middle),
            reverse_iterator_5dc6::new(__first),
            reverse_iterator_5dc6::new(__last),
            &mut __Cr___invert_Lambda_ref_7b331::new(__comp),
        );
    }
}

pub unsafe fn __inplace_merge_a2a6(
    mut __first: __wrap_iter_u32_ptr,
    mut __middle: __wrap_iter_u32_ptr,
    mut __last: __wrap_iter_u32_ptr,
    __comp: *mut RarityState_OnAdded_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut u32,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_8ef8(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if RarityState_OnAdded_Lambda::call(__comp, *__middle.op_deref(), *__first.op_deref()) {
                break;
            }
            __wrap_iter_u32_ptr::op_inc(&raw mut __first);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        let mut m1 = __wrap_iter_u32_ptr::new();
        let mut m2 = __wrap_iter_u32_ptr::new();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance___wrap_iter_u32_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_f0e9(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance___wrap_iter_u32_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_4b3b(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance___wrap_iter_u32_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound___wrap_iter_u32_ptr_u32_Lambda(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance___wrap_iter_u32_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_ef44(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_a2a6(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_a2a6(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_fa1a(
    mut __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __middle: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_Slot_Statement_ptr,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_6197(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if ExploreMutator_Mutate_Lambda::call_ed11(__comp, __middle.op_deref(), __first.op_deref()) {
                break;
            }
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        let mut m1 = __wrap_iter_pair_Slot_Statement_ptr_ptr::new();
        let mut m2 = __wrap_iter_pair_Slot_Statement_ptr_ptr::new();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_5940(&raw mut m2, len21);
            m1 = __upper_bound_653e(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_fc73(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_95e2(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_5940(&raw mut m1, len11);
            m2 = lower_bound_4962(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_fc73(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_909a(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_fa1a(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_fa1a(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_ac9e(
    mut __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __middle: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_Slot_Statement_ptr,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_cc1b(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __middle.op_deref(), __first.op_deref()) {
                break;
            }
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        let mut m1 = __wrap_iter_pair_Slot_Statement_ptr_ptr::new();
        let mut m2 = __wrap_iter_pair_Slot_Statement_ptr_ptr::new();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_5940(&raw mut m2, len21);
            m1 = __upper_bound_6756(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_fc73(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_95e2(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_5940(&raw mut m1, len11);
            m2 = lower_bound_4062(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_fc73(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_909a(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_ac9e(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_ac9e(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}
