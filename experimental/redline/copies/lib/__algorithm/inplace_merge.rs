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
use crate::experimental::redline::copies::lib::__algorithm::upper_bound::{
    __upper_bound_653e, __upper_bound_6756, __upper_bound_f0e9,
};
use crate::experimental::redline::core_::builder::Builder_Slot;
use crate::experimental::redline::corpus::corpus::RarityState_OnAdded_Lambda;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::mutators::explore::ExploreMutator_Mutate_Lambda;
use crate::experimental::redline::mutators::probing::ProbingMutator_Mutate_Lambda_250;
use crate::lib::__algorithm::inplace_merge::__invert;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::{
    __Cr___move_T_T_T_111_3bad7, __Cr___move_T_T_T_111_576a1, __Cr___move_T_T_T_111_c0a51, __Cr___move_T_T_T_111_ec8a3,
};
use crate::lib::__algorithm::rotate::{__Cr___rotate_T_T_T_163_aa3f1, __Cr___rotate_T_T_T_163_fd285};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::reverse_iterator::{
    __Cr_op_eq_T_T_198_c4199, __Cr_op_ne_T_T_222_178e3, reverse_iterator, reverse_iterator_pair_Slot_Statement_ptr_ptr,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_pair_Slot_Statement_ptr_ptr};
use crate::lib::__memory::construct_at::{__Cr___construct_at_T_T_43_03aab, __Cr___construct_at_T_T_43_58845};
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_b539b, unique_ptr_1363};
use crate::lib::__utility::pair::pair;

impl __invert<*mut RarityState_OnAdded_Lambda> {
    #[inline]
    pub unsafe fn call_u32_u32(this: *mut Self, __x: u32, __y: u32) -> bool {
        RarityState_OnAdded_Lambda::call((*this).__p_, __y, __x)
    }
}

impl __invert<*mut ExploreMutator_Mutate_Lambda> {
    #[inline]
    pub unsafe fn call_d6d5(
        this: *mut Self,
        __x: *const pair<Builder_Slot, *mut Statement>,
        __y: *const pair<Builder_Slot, *mut Statement>,
    ) -> bool {
        ExploreMutator_Mutate_Lambda::call_ed11((*this).__p_, __y, __x)
    }
}

impl __invert<*mut ProbingMutator_Mutate_Lambda_250> {
    #[inline]
    pub unsafe fn call_002c(
        this: *mut Self,
        __x: *const pair<Builder_Slot, *mut Statement>,
        __y: *const pair<Builder_Slot, *mut Statement>,
    ) -> bool {
        ProbingMutator_Mutate_Lambda_250::call_d3ce((*this).__p_, __y, __x)
    }
}

pub unsafe fn __half_inplace_merge_1f63(
    mut __first1: *mut u32,
    __last1: *mut u32,
    mut __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    mut __result: __wrap_iter<*mut u32>,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    while __first1 != __last1 {
        if __Cr_op_eq_T_T_bc68b::<u32>(__first2, __last2) {
            __Cr___move_T_T_T_111_c0a51::<u32>(__first1, __last1, __result);
            return;
        }
        if RarityState_OnAdded_Lambda::call(__comp, *__first2.op_deref(), *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first2);
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_a30e(
    mut __first1: *mut pair<Builder_Slot, *mut Statement>,
    __last1: *mut pair<Builder_Slot, *mut Statement>,
    mut __first2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __result: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    while __first1 != __last1 {
        if __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first2, __last2) {
            __Cr___move_T_T_T_111_576a1::<Builder_Slot, *mut Statement>(__first1, __last1, __result);
            return;
        }
        if ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first2.op_deref(), __first1) {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                ),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<Builder_Slot, *mut Statement>>(
                    __first1,
                ),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_9ec8(
    mut __first1: *mut pair<Builder_Slot, *mut Statement>,
    __last1: *mut pair<Builder_Slot, *mut Statement>,
    mut __first2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __result: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    while __first1 != __last1 {
        if __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first2, __last2) {
            __Cr___move_T_T_T_111_576a1::<Builder_Slot, *mut Statement>(__first1, __last1, __result);
            return;
        }
        if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first2.op_deref(), __first1) {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                ),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<Builder_Slot, *mut Statement>>(
                    __first1,
                ),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_2afa(
    mut __first1: reverse_iterator<*mut u32>,
    __last1: reverse_iterator<*mut u32>,
    mut __first2: reverse_iterator<__wrap_iter<*mut u32>>,
    __last2: reverse_iterator<__wrap_iter<*mut u32>>,
    mut __result: reverse_iterator<__wrap_iter<*mut u32>>,
    __comp: *mut __invert<*mut RarityState_OnAdded_Lambda>,
) {
    while __Cr_op_ne_T_T_222_178e3::<u32>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_c4199::<u32>(__first2, __last2) {
            __Cr___move_T_T_T_111_ec8a3::<u32>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut RarityState_OnAdded_Lambda>::call_u32_u32(
            __comp,
            *__first2.__Cr_op_deref_const_390b9(),
            *__first1.__Cr_op_deref_const_71233(),
        ) {
            *__result.__Cr_op_deref_const_390b9() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_3dc09::<u32>(__first2);
            reverse_iterator::<__wrap_iter<*mut u32>>::__Cr_op_inc_993af(&raw mut __first2);
        } else {
            *__result.__Cr_op_deref_const_390b9() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<u32>(__first1);
            reverse_iterator::<*mut u32>::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut u32>>::__Cr_op_inc_993af(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_03b8(
    mut __first1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __last1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    mut __first2: reverse_iterator<__wrap_iter_pair_Slot_Statement_ptr_ptr>,
    __last2: reverse_iterator<__wrap_iter_pair_Slot_Statement_ptr_ptr>,
    mut __result: reverse_iterator<__wrap_iter_pair_Slot_Statement_ptr_ptr>,
    __comp: *mut __invert<*mut ExploreMutator_Mutate_Lambda>,
) {
    while __Cr_op_ne_T_T_222_178e3::<pair<Builder_Slot, *mut Statement>>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_c4199::<pair<Builder_Slot, *mut Statement>>(__first2, __last2) {
            __Cr___move_T_T_T_111_3bad7::<Builder_Slot, *mut Statement>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut ExploreMutator_Mutate_Lambda>::call_d6d5(
            __comp,
            __first2.__Cr_op_deref_const_390b9(),
            __first1.__Cr_op_deref_const_71233(),
        ) {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_3dc09::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                ),
            );
            reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::__Cr_op_inc_993af(&raw mut __first2);
        } else {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair<Builder_Slot, *mut Statement>>(
                    __first1,
                ),
            );
            reverse_iterator_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::__Cr_op_inc_993af(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_01d0(
    mut __first1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __last1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    mut __first2: reverse_iterator<__wrap_iter_pair_Slot_Statement_ptr_ptr>,
    __last2: reverse_iterator<__wrap_iter_pair_Slot_Statement_ptr_ptr>,
    mut __result: reverse_iterator<__wrap_iter_pair_Slot_Statement_ptr_ptr>,
    __comp: *mut __invert<*mut ProbingMutator_Mutate_Lambda_250>,
) {
    while __Cr_op_ne_T_T_222_178e3::<pair<Builder_Slot, *mut Statement>>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_c4199::<pair<Builder_Slot, *mut Statement>>(__first2, __last2) {
            __Cr___move_T_T_T_111_3bad7::<Builder_Slot, *mut Statement>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut ProbingMutator_Mutate_Lambda_250>::call_002c(
            __comp,
            __first2.__Cr_op_deref_const_390b9(),
            __first1.__Cr_op_deref_const_71233(),
        ) {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_3dc09::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                ),
            );
            reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::__Cr_op_inc_993af(&raw mut __first2);
        } else {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair<Builder_Slot, *mut Statement>>(
                    __first1,
                ),
            );
            reverse_iterator_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::__Cr_op_inc_993af(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __buffered_inplace_merge_8ef8(
    __first: __wrap_iter<*mut u32>,
    __middle: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __comp: *mut RarityState_OnAdded_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut u32,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 =
        rt::scoped(<__Cr_unique_ptr_b539b<u32, *mut __destruct_n>>::new_T___destruct_n_ref_170(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !__Cr_op_eq_T_T_bc68b::<u32>(i, __middle) {
            __Cr___construct_at_T_T_43_58845::<u32>(
                p,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(i),
            );
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_1f63(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !__Cr_op_eq_T_T_bc68b::<u32>(i_2, __last) {
            __Cr___construct_at_T_T_43_58845::<u32>(
                p_2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(i_2),
            );
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_2afa(
            reverse_iterator::<*mut u32>::new(p_2),
            reverse_iterator::<*mut u32>::new(__buff),
            reverse_iterator::<__wrap_iter<*mut u32>>::new(__middle),
            reverse_iterator::<__wrap_iter<*mut u32>>::new(__first),
            reverse_iterator::<__wrap_iter<*mut u32>>::new(__last),
            &mut __invert::<*mut RarityState_OnAdded_Lambda>::new(__comp),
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
    __buff: *mut pair<Builder_Slot, *mut Statement>,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_1363::new_T___destruct_n_ref_170(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(i, __middle) {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                p,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(i),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_a30e(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(i_2, __last) {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                p_2,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(i_2),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_03b8(
            reverse_iterator_pair_Slot_Statement_ptr_ptr::new(p_2),
            reverse_iterator_pair_Slot_Statement_ptr_ptr::new(__buff),
            reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::new(__middle),
            reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::new(__first),
            reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::new(__last),
            &mut __invert::<*mut ExploreMutator_Mutate_Lambda>::new(__comp),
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
    __buff: *mut pair<Builder_Slot, *mut Statement>,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_1363::new_T___destruct_n_ref_170(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(i, __middle) {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                p,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(i),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_9ec8(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(i_2, __last) {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                p_2,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(i_2),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_01d0(
            reverse_iterator_pair_Slot_Statement_ptr_ptr::new(p_2),
            reverse_iterator_pair_Slot_Statement_ptr_ptr::new(__buff),
            reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::new(__middle),
            reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::new(__first),
            reverse_iterator::<__wrap_iter_pair_Slot_Statement_ptr_ptr>::new(__last),
            &mut __invert::<*mut ProbingMutator_Mutate_Lambda_250>::new(__comp),
        );
    }
}

pub unsafe fn __inplace_merge_a2a6(
    mut __first: __wrap_iter<*mut u32>,
    mut __middle: __wrap_iter<*mut u32>,
    mut __last: __wrap_iter<*mut u32>,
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
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first);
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
        // binary search smaller range
        let mut m1: __wrap_iter<*mut u32>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut u32>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<u32>(&raw mut m2, len21);
            m1 = __upper_bound_f0e9(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<u32>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<u32>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<u32>(&raw mut m1, len11);
            m2 = lower_bound___wrap_iter_u32_ptr_u32_Lambda(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<u32>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_fd285::<u32>(m1, __middle, m2).first;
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
    __buff: *mut pair<Builder_Slot, *mut Statement>,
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
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first);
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
        // binary search smaller range
        let mut m1: __wrap_iter_pair_Slot_Statement_ptr_ptr; // "median" of [__first, __middle)
        let mut m2: __wrap_iter_pair_Slot_Statement_ptr_ptr; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<Builder_Slot, *mut Statement>>(
                &raw mut m2,
                len21,
            );
            m1 = __upper_bound_653e(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<Builder_Slot, *mut Statement>>(
                __first, m1,
            );
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_6094b::<Builder_Slot, *mut Statement>(
                    __first, __middle,
                );
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<Builder_Slot, *mut Statement>>(
                &raw mut m1,
                len11,
            );
            m2 = lower_bound_4962(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<Builder_Slot, *mut Statement>>(
                __middle, m2,
            );
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_aa3f1::<Builder_Slot, *mut Statement>(m1, __middle, m2).first;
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
    __buff: *mut pair<Builder_Slot, *mut Statement>,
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
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first);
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
        // binary search smaller range
        let mut m1: __wrap_iter_pair_Slot_Statement_ptr_ptr; // "median" of [__first, __middle)
        let mut m2: __wrap_iter_pair_Slot_Statement_ptr_ptr; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<Builder_Slot, *mut Statement>>(
                &raw mut m2,
                len21,
            );
            m1 = __upper_bound_6756(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<Builder_Slot, *mut Statement>>(
                __first, m1,
            );
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_6094b::<Builder_Slot, *mut Statement>(
                    __first, __middle,
                );
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<Builder_Slot, *mut Statement>>(
                &raw mut m1,
                len11,
            );
            m2 = lower_bound_4062(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<Builder_Slot, *mut Statement>>(
                __middle, m2,
            );
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_aa3f1::<Builder_Slot, *mut Statement>(m1, __middle, m2).first;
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
