//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/stable_sort.h

use crate::experimental::redline::copies::lib::__algorithm::inplace_merge::{
    __inplace_merge_a2a6, __inplace_merge_ac9e, __inplace_merge_fa1a,
};
use crate::experimental::redline::copies::lib::__algorithm::sort::{
    __insertion_sort_26fd, __insertion_sort_4fb0, __insertion_sort_59bd,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_pair_Slot_Statement_ptr_ptr, op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref,
    op_sub_pair_Slot_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__memory::construct_at::__construct_at_15db;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_1363, unique_ptr_84a4, unique_ptr_u32_181a, unique_ptr_u32___destruct_n_ref,
};
use crate::experimental::redline::copies::lib::__memory::unique_temporary_buffer::{
    __allocate_unique_temporary_buffer_pair_Slot_Statement_ptr, __allocate_unique_temporary_buffer_u32,
};
use crate::experimental::redline::copies::lib::__utility::pair::{pair_52ad, pair_Slot_Statement_ptr, pair_u32_ptr_isize};
use crate::experimental::redline::corpus::corpus::RarityState_OnAdded_Lambda;
use crate::experimental::redline::mutators::explore::ExploreMutator_Mutate_Lambda;
use crate::experimental::redline::mutators::probing::ProbingMutator_Mutate_Lambda_250;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref, op_sub_u32_ptr};
use crate::src::copies::lib::__memory::construct_at::__construct_at_u32_u32_u32_ptr;

pub unsafe fn __insertion_sort_move_b281(
    mut __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    __first2: *mut u32,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    if !op_eq___wrap_iter_u32_ptr_ref(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_u32___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_u32_u32_u32_ptr(
            last2,
            *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first1),
        );
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter_u32_ptr::op_inc(&raw mut __first1) as *const __wrap_iter_u32_ptr;
            op_eq___wrap_iter_u32_ptr_ref(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if RarityState_OnAdded_Lambda::call(__comp, *__first1.op_deref(), *i2) {
                __construct_at_u32_u32_u32_ptr(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && RarityState_OnAdded_Lambda::call(__comp, *__first1.op_deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first1);
            } else {
                __construct_at_u32_u32_u32_ptr(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first1),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_u32___destruct_n_ref::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_3282(
    mut __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __first2: *mut pair_Slot_Statement_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    if !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_1363::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_15db(last2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first1)
                as *const __wrap_iter_pair_Slot_Statement_ptr_ptr;
            op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first1.op_deref(), i2) {
                __construct_at_15db(j2, i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first1.op_deref(), {
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair_Slot_Statement_ptr::op_assign(j2, i2);
                    j2 = j2.sub(1);
                }
                pair_Slot_Statement_ptr::op_assign(j2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            } else {
                __construct_at_15db(j2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_1363::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_12d9(
    mut __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __first2: *mut pair_Slot_Statement_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    if !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_1363::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_15db(last2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first1)
                as *const __wrap_iter_pair_Slot_Statement_ptr_ptr;
            op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first1.op_deref(), i2) {
                __construct_at_15db(j2, i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first1.op_deref(), {
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair_Slot_Statement_ptr::op_assign(j2, i2);
                    j2 = j2.sub(1);
                }
                pair_Slot_Statement_ptr::op_assign(j2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            } else {
                __construct_at_15db(j2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_1363::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct_a924(
    mut __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    mut __first2: __wrap_iter_u32_ptr,
    __last2: __wrap_iter_u32_ptr,
    mut __result: *mut u32,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_u32___destruct_n_ref::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if op_eq___wrap_iter_u32_ptr_ref(__first1, __last1) {
            while !op_eq___wrap_iter_u32_ptr_ref(__first2, __last2) {
                __construct_at_u32_u32_u32_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first2),
                );
                __wrap_iter_u32_ptr::op_inc(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_u32___destruct_n_ref::release(&raw mut h);
            return;
        }
        if op_eq___wrap_iter_u32_ptr_ref(__first2, __last2) {
            while !op_eq___wrap_iter_u32_ptr_ref(__first1, __last1) {
                __construct_at_u32_u32_u32_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first1),
                );
                __wrap_iter_u32_ptr::op_inc(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_u32___destruct_n_ref::release(&raw mut h);
            return;
        }
        if RarityState_OnAdded_Lambda::call(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            __construct_at_u32_u32_u32_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first2),
            );
            __wrap_iter_u32_ptr::op_inc(&raw mut __first2);
        } else {
            __construct_at_u32_u32_u32_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first1),
            );
            __wrap_iter_u32_ptr::op_inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_2e88(
    mut __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __first2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __result: *mut pair_Slot_Statement_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_1363::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first1, __last1) {
            while !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first2, __last2) {
                __construct_at_15db(__result, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first2));
                __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_1363::release(&raw mut h);
            return;
        }
        if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first2, __last2) {
            while !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first1, __last1) {
                __construct_at_15db(__result, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
                __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_1363::release(&raw mut h);
            return;
        }
        if ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first2.op_deref(), __first1.op_deref()) {
            __construct_at_15db(__result, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first2));
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            __construct_at_15db(__result, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_ab50(
    mut __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __first2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __result: *mut pair_Slot_Statement_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_1363::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first1, __last1) {
            while !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first2, __last2) {
                __construct_at_15db(__result, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first2));
                __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_1363::release(&raw mut h);
            return;
        }
        if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first2, __last2) {
            while !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first1, __last1) {
                __construct_at_15db(__result, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
                __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_1363::release(&raw mut h);
            return;
        }
        if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first2.op_deref(), __first1.op_deref()) {
            __construct_at_15db(__result, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first2));
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            __construct_at_15db(__result, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_add3(
    mut __first1: *mut u32,
    __last1: *mut u32,
    mut __first2: *mut u32,
    __last2: *mut u32,
    mut __result: __wrap_iter_u32_ptr,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__first1);
                __first1 = __first1.add(1);
                __wrap_iter_u32_ptr::op_inc(&raw mut __result);
            }
            return;
        }
        if RarityState_OnAdded_Lambda::call(__comp, *__first2, *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter_u32_ptr::op_inc(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__first2);
        __first2 = __first2.add(1);
        __wrap_iter_u32_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __merge_move_assign_a420(
    mut __first1: *mut pair_Slot_Statement_ptr,
    __last1: *mut pair_Slot_Statement_ptr,
    mut __first2: *mut pair_Slot_Statement_ptr,
    __last2: *mut pair_Slot_Statement_ptr,
    mut __result: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair_Slot_Statement_ptr::op_assign(
                    __result.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first1),
                );
                __first1 = __first1.add(1);
                __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __result);
            }
            return;
        }
        if ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first2, __first1) {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __result);
    }
    while __first2 != __last2 {
        pair_Slot_Statement_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first2));
        __first2 = __first2.add(1);
        __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __merge_move_assign_837e(
    mut __first1: *mut pair_Slot_Statement_ptr,
    __last1: *mut pair_Slot_Statement_ptr,
    mut __first2: *mut pair_Slot_Statement_ptr,
    __last2: *mut pair_Slot_Statement_ptr,
    mut __result: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair_Slot_Statement_ptr::op_assign(
                    __result.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first1),
                );
                __first1 = __first1.add(1);
                __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __result);
            }
            return;
        }
        if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first2, __first1) {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __result);
    }
    while __first2 != __last2 {
        pair_Slot_Statement_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first2));
        __first2 = __first2.add(1);
        __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __stable_sort_move_713b(
    __first1: __wrap_iter_u32_ptr,
    mut __last1: __wrap_iter_u32_ptr,
    __comp: *mut RarityState_OnAdded_Lambda,
    __len: isize,
    mut __first2: *mut u32,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_u32_u32_u32_ptr(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_u32___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            if RarityState_OnAdded_Lambda::call(
                __comp,
                *(*__wrap_iter_u32_ptr::op_dec(&raw mut __last1)).op_deref(),
                *__first1.op_deref(),
            ) {
                __construct_at_u32_u32_u32_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_u32_u32_u32_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_u32_u32_u32_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_u32_u32_u32_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__last1),
                );
            }
            unique_ptr_u32___destruct_n_ref::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_b281(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_u32_ptr = __first1.op_add(l2);
    __stable_sort_c8fb(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_c8fb(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_a924(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_aea4(
    __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
    __len: isize,
    mut __first2: *mut pair_Slot_Statement_ptr,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_1363::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            if ExploreMutator_Mutate_Lambda::call_ed11(
                __comp,
                (*__wrap_iter_pair_Slot_Statement_ptr_ptr::op_dec(&raw mut __last1)).op_deref(),
                __first1.op_deref(),
            ) {
                __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__last1));
                __first2 = __first2.add(1);
                __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            } else {
                __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
                __first2 = __first2.add(1);
                __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__last1));
            }
            unique_ptr_1363::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_3282(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_pair_Slot_Statement_ptr_ptr = __first1.op_add(l2);
    __stable_sort_d4d4(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_d4d4(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_2e88(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_5de3(
    __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
    __len: isize,
    mut __first2: *mut pair_Slot_Statement_ptr,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_1363::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            if ProbingMutator_Mutate_Lambda_250::call_d3ce(
                __comp,
                (*__wrap_iter_pair_Slot_Statement_ptr_ptr::op_dec(&raw mut __last1)).op_deref(),
                __first1.op_deref(),
            ) {
                __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__last1));
                __first2 = __first2.add(1);
                __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
            } else {
                __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__first1));
                __first2 = __first2.add(1);
                __construct_at_15db(__first2, _IterOps__ClassicAlgPolicy::__iter_move_d072(__last1));
            }
            unique_ptr_1363::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_12d9(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_pair_Slot_Statement_ptr_ptr = __first1.op_add(l2);
    __stable_sort_80dc(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_80dc(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_ab50(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_c8fb(
    __first: __wrap_iter_u32_ptr,
    mut __last: __wrap_iter_u32_ptr,
    __comp: *mut RarityState_OnAdded_Lambda,
    __len: isize,
    __buff: *mut u32,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if RarityState_OnAdded_Lambda::call(
                __comp,
                *(*__wrap_iter_u32_ptr::op_dec(&raw mut __last)).op_deref(),
                *__first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::iter_swap_4b3b(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_26fd(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_u32_ptr = __first.op_add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_u32___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_713b(__first, m, __comp, l2, __buff);
        __stable_sort_move_713b(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_add3(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_c8fb(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_c8fb(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_a2a6(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_d4d4(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
    __len: isize,
    __buff: *mut pair_Slot_Statement_ptr,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if ExploreMutator_Mutate_Lambda::call_ed11(
                __comp,
                (*__wrap_iter_pair_Slot_Statement_ptr_ptr::op_dec(&raw mut __last)).op_deref(),
                __first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::iter_swap_95e2(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_59bd(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_pair_Slot_Statement_ptr_ptr = __first.op_add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_1363::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_aea4(__first, m, __comp, l2, __buff);
        __stable_sort_move_aea4(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_a420(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_d4d4(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_d4d4(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_fa1a(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_80dc(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
    __len: isize,
    __buff: *mut pair_Slot_Statement_ptr,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if ProbingMutator_Mutate_Lambda_250::call_d3ce(
                __comp,
                (*__wrap_iter_pair_Slot_Statement_ptr_ptr::op_dec(&raw mut __last)).op_deref(),
                __first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::iter_swap_95e2(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_4fb0(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_pair_Slot_Statement_ptr_ptr = __first.op_add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_1363::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_5de3(__first, m, __comp, l2, __buff);
        __stable_sort_move_5de3(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_837e(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_80dc(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_80dc(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_ac9e(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_impl_318b(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    let len = op_sub_pair_Slot_Statement_ptr_ptr(__last, __first);
    let mut unique_buf = unique_ptr_84a4::new_9ffc();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_52ad::new_c4d3(std::ptr::null_mut::<pair_Slot_Statement_ptr>(), 0);
    if len > 0 {
        unique_ptr_84a4::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_pair_Slot_Statement_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_84a4::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_d4d4(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_be33(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    let len = op_sub_pair_Slot_Statement_ptr_ptr(__last, __first);
    let mut unique_buf = unique_ptr_84a4::new_9ffc();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_52ad::new_c4d3(std::ptr::null_mut::<pair_Slot_Statement_ptr>(), 0);
    if len > 0 {
        unique_ptr_84a4::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_pair_Slot_Statement_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_84a4::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_80dc(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_0f63(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    let len = op_sub_u32_ptr(__last, __first);
    let mut unique_buf = unique_ptr_u32_181a::new___temporary_buffer_deleter_u32_0();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_u32_ptr_isize::new_2f91(std::ptr::null_mut::<u32>(), 0);
    if len > 128 {
        unique_ptr_u32_181a::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_u32(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_u32_181a::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_c8fb(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn stable_sort_779f(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __comp: ExploreMutator_Mutate_Lambda,
) {
    __stable_sort_impl_318b(__first, __last, &raw mut __comp);
}

pub unsafe fn stable_sort_825a(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __comp: ProbingMutator_Mutate_Lambda_250,
) {
    __stable_sort_impl_be33(__first, __last, &raw mut __comp);
}

pub unsafe fn stable_sort___wrap_iter_u32_ptr_Lambda(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    mut __comp: RarityState_OnAdded_Lambda,
) {
    __stable_sort_impl_0f63(__first, __last, &raw mut __comp);
}
