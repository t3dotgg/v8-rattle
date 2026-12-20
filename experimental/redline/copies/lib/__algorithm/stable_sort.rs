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
use crate::experimental::redline::core_::builder::Builder_Slot;
use crate::experimental::redline::corpus::corpus::RarityState_OnAdded_Lambda;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::mutators::explore::ExploreMutator_Mutate_Lambda;
use crate::experimental::redline::mutators::probing::ProbingMutator_Mutate_Lambda_250;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter, __wrap_iter_pair_Slot_Statement_ptr_ptr,
};
use crate::lib::__memory::construct_at::{__Cr___construct_at_T_T_43_03aab, __Cr___construct_at_T_T_43_58845};
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_1363, unique_ptr_84a4, unique_ptr_u32_181a, unique_ptr_u32___destruct_n_ref,
};
use crate::lib::__memory::unique_temporary_buffer::__allocate_unique_temporary_buffer;
use crate::lib::__utility::pair::{pair, pair_52ad};

pub unsafe fn __insertion_sort_move_b281(
    mut __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    __first2: *mut u32,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    if !__Cr_op_eq_T_T_bc68b::<u32>(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_u32___destruct_n_ref::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_58845::<u32>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first1),
        );
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first1) as *const __wrap_iter<*mut u32>;
            __Cr_op_eq_T_T_bc68b::<u32>(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if RarityState_OnAdded_Lambda::call(__comp, *__first1.op_deref(), *i2) {
                __Cr___construct_at_T_T_43_58845::<u32>(j2, *i2);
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
                *j2 = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first1);
            } else {
                __Cr___construct_at_T_T_43_58845::<u32>(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first1),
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
    __first2: *mut pair<Builder_Slot, *mut Statement>,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    if !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_1363::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
            last2,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(__first1),
        );
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first1)
                as *const __wrap_iter_pair_Slot_Statement_ptr_ptr;
            __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first1.op_deref(), i2) {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(j2, i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first1.op_deref(), {
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(j2, i2);
                    j2 = j2.sub(1);
                }
                pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                    j2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
            } else {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    j2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_1363::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_12d9(
    mut __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __first2: *mut pair<Builder_Slot, *mut Statement>,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    if !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_1363::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
            last2,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(__first1),
        );
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first1)
                as *const __wrap_iter_pair_Slot_Statement_ptr_ptr;
            __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first1.op_deref(), i2) {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(j2, i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first1.op_deref(), {
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(j2, i2);
                    j2 = j2.sub(1);
                }
                pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                    j2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
            } else {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    j2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_1363::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct_a924(
    mut __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    mut __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    mut __result: *mut u32,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_u32___destruct_n_ref::new_T___destruct_n_ref_170(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __Cr_op_eq_T_T_bc68b::<u32>(__first1, __last1) {
            while !__Cr_op_eq_T_T_bc68b::<u32>(__first2, __last2) {
                __Cr___construct_at_T_T_43_58845::<u32>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first2),
                );
                __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_u32___destruct_n_ref::release(&raw mut h);
            return;
        }
        if __Cr_op_eq_T_T_bc68b::<u32>(__first2, __last2) {
            while !__Cr_op_eq_T_T_bc68b::<u32>(__first1, __last1) {
                __Cr___construct_at_T_T_43_58845::<u32>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first1),
                );
                __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_u32___destruct_n_ref::release(&raw mut h);
            return;
        }
        if RarityState_OnAdded_Lambda::call(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            __Cr___construct_at_T_T_43_58845::<u32>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first2),
            );
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            __Cr___construct_at_T_T_43_58845::<u32>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first1),
            );
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_2e88(
    mut __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __first2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __result: *mut pair<Builder_Slot, *mut Statement>,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_1363::new_T___destruct_n_ref_170(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first1, __last1) {
            while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first2, __last2) {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __result,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first2,
                    ),
                );
                __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_1363::release(&raw mut h);
            return;
        }
        if __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first2, __last2) {
            while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first1, __last1) {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __result,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
                __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_1363::release(&raw mut h);
            return;
        }
        if ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first2.op_deref(), __first1.op_deref()) {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                ),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                    __first1,
                ),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_ab50(
    mut __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __first2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __result: *mut pair<Builder_Slot, *mut Statement>,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_1363::new_T___destruct_n_ref_170(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first1, __last1) {
            while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first2, __last2) {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __result,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first2,
                    ),
                );
                __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_1363::release(&raw mut h);
            return;
        }
        if __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first2, __last2) {
            while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first1, __last1) {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __result,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
                __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_1363::release(&raw mut h);
            return;
        }
        if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first2.op_deref(), __first1.op_deref()) {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                ),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                    __first1,
                ),
            );
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_add3(
    mut __first1: *mut u32,
    __last1: *mut u32,
    mut __first2: *mut u32,
    __last2: *mut u32,
    mut __result: __wrap_iter<*mut u32>,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first1);
                __first1 = __first1.add(1);
                __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __result);
            }
            return;
        }
        if RarityState_OnAdded_Lambda::call(__comp, *__first2, *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first2);
        __first2 = __first2.add(1);
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __result);
    }
}

pub unsafe fn __merge_move_assign_a420(
    mut __first1: *mut pair<Builder_Slot, *mut Statement>,
    __last1: *mut pair<Builder_Slot, *mut Statement>,
    mut __first2: *mut pair<Builder_Slot, *mut Statement>,
    __last2: *mut pair<Builder_Slot, *mut Statement>,
    mut __result: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                    __result.op_deref(),
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
                __first1 = __first1.add(1);
                __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __result);
            }
            return;
        }
        if ExploreMutator_Mutate_Lambda::call_ed11(__comp, __first2, __first1) {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                ),
            );
            __first2 = __first2.add(1);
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
    while __first2 != __last2 {
        pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
            __result.op_deref(),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<Builder_Slot, *mut Statement>>(__first2),
        );
        __first2 = __first2.add(1);
        __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __result);
    }
}

pub unsafe fn __merge_move_assign_837e(
    mut __first1: *mut pair<Builder_Slot, *mut Statement>,
    __last1: *mut pair<Builder_Slot, *mut Statement>,
    mut __first2: *mut pair<Builder_Slot, *mut Statement>,
    __last2: *mut pair<Builder_Slot, *mut Statement>,
    mut __result: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                    __result.op_deref(),
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
                __first1 = __first1.add(1);
                __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __result);
            }
            return;
        }
        if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, __first2, __first1) {
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                ),
            );
            __first2 = __first2.add(1);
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
    while __first2 != __last2 {
        pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
            __result.op_deref(),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<Builder_Slot, *mut Statement>>(__first2),
        );
        __first2 = __first2.add(1);
        __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut __result);
    }
}

pub unsafe fn __stable_sort_move_713b(
    __first1: __wrap_iter<*mut u32>,
    mut __last1: __wrap_iter<*mut u32>,
    __comp: *mut RarityState_OnAdded_Lambda,
    __len: isize,
    mut __first2: *mut u32,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_58845::<u32>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_u32___destruct_n_ref::new_T___destruct_n_ref_170(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            if RarityState_OnAdded_Lambda::call(
                __comp,
                *(*__wrap_iter::<*mut u32>::__Cr_op_dec_62b7f(&raw mut __last1)).op_deref(),
                *__first1.op_deref(),
            ) {
                __Cr___construct_at_T_T_43_58845::<u32>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__last1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<u32>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<u32>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<u32>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__last1),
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
    let l2 = __len / 2;
    let m = __first1.__Cr_op_add_isize_const_972f5(l2);
    __stable_sort_c8fb(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_c8fb(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_a924(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_aea4(
    __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
    __len: isize,
    mut __first2: *mut pair<Builder_Slot, *mut Statement>,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                __first2,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                    __first1,
                ),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_1363::new_T___destruct_n_ref_170(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            if ExploreMutator_Mutate_Lambda::call_ed11(
                __comp,
                (*__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_dec_62b7f(&raw mut __last1)).op_deref(),
                __first1.op_deref(),
            ) {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __last1,
                    ),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
            } else {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __last1,
                    ),
                );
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
    let l2 = __len / 2;
    let m = __first1.__Cr_op_add_isize_const_972f5(l2);
    __stable_sort_d4d4(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_d4d4(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_2e88(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_5de3(
    __first1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __last1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
    __len: isize,
    mut __first2: *mut pair<Builder_Slot, *mut Statement>,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                __first2,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                    __first1,
                ),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_1363::new_T___destruct_n_ref_170(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            if ProbingMutator_Mutate_Lambda_250::call_d3ce(
                __comp,
                (*__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_dec_62b7f(&raw mut __last1)).op_deref(),
                __first1.op_deref(),
            ) {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __last1,
                    ),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
            } else {
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __first1,
                    ),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_03aab::<pair<Builder_Slot, *mut Statement>>(
                    __first2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(
                        __last1,
                    ),
                );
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
    let l2 = __len / 2;
    let m = __first1.__Cr_op_add_isize_const_972f5(l2);
    __stable_sort_80dc(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_80dc(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_ab50(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_c8fb(
    __first: __wrap_iter<*mut u32>,
    mut __last: __wrap_iter<*mut u32>,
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
                *(*__wrap_iter::<*mut u32>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref(),
                *__first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<u32>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_26fd(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.__Cr_op_add_isize_const_972f5(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_u32___destruct_n_ref::new_T___destruct_n_ref_170(__buff, &raw mut d));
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
    __buff: *mut pair<Builder_Slot, *mut Statement>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if ExploreMutator_Mutate_Lambda::call_ed11(
                __comp,
                (*__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_dec_62b7f(&raw mut __last)).op_deref(),
                __first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_6094b::<Builder_Slot, *mut Statement>(
                    __first, __last,
                );
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_59bd(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.__Cr_op_add_isize_const_972f5(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_1363::new_T___destruct_n_ref_170(__buff, &raw mut d));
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
    __buff: *mut pair<Builder_Slot, *mut Statement>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if ProbingMutator_Mutate_Lambda_250::call_d3ce(
                __comp,
                (*__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_dec_62b7f(&raw mut __last)).op_deref(),
                __first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_6094b::<Builder_Slot, *mut Statement>(
                    __first, __last,
                );
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_4fb0(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.__Cr_op_add_isize_const_972f5(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_1363::new_T___destruct_n_ref_170(__buff, &raw mut d));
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
    let len = __Cr_op_sub_T_T_218_cf9af::<pair<Builder_Slot, *mut Statement>>(__last, __first);
    let mut unique_buf = unique_ptr_84a4::new();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_52ad::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<pair<Builder_Slot, *mut Statement>>(), 0);
    if len > 0 {
        unique_ptr_84a4::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<pair<Builder_Slot, *mut Statement>>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_84a4::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_d4d4(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_be33(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<pair<Builder_Slot, *mut Statement>>(__last, __first);
    let mut unique_buf = unique_ptr_84a4::new();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_52ad::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<pair<Builder_Slot, *mut Statement>>(), 0);
    if len > 0 {
        unique_ptr_84a4::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<pair<Builder_Slot, *mut Statement>>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_84a4::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_80dc(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_0f63(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<u32>(__last, __first);
    let mut unique_buf = unique_ptr_u32_181a::new();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair::<*mut u32, isize>::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<u32>(), 0);
    if len > 128 {
        unique_ptr_u32_181a::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<u32>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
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
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    mut __comp: RarityState_OnAdded_Lambda,
) {
    __stable_sort_impl_0f63(__first, __last, &raw mut __comp);
}
