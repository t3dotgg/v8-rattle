//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sort.h

use crate::experimental::redline::copies::lib::__algorithm::partial_sort::{__partial_sort_05d7, __partial_sort_c970};
use crate::experimental::redline::core_::builder::Builder_Slot;
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry_All_Lambda};
use crate::experimental::redline::corpus::corpus::RarityState_OnAdded_Lambda;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::minimizer::minimizer::DataflowReducer_Reduce_Lambda;
use crate::experimental::redline::mutators::explore::ExploreMutator_Mutate_Lambda;
use crate::experimental::redline::mutators::probing::ProbingMutator_Mutate_Lambda_250;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::__Cr___unwrap_iter_T_62_94129;
use crate::lib::__bit::bit_log2::__bit_log2;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_pair_Slot_Statement_ptr_ptr};
use crate::lib::__type_traits::make_unsigned::__to_unsigned_like_isize;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3_8b19(
    __x: *mut *const Tunable,
    __y: *mut *const Tunable,
    __z: *mut *const Tunable,
    __c: *mut TunableRegistry_All_Lambda,
) -> bool {
    // if x <= y
    if !TunableRegistry_All_Lambda::call(__c, *__y, *__x) {
        // if y <= z
        if !TunableRegistry_All_Lambda::call(__c, *__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__y, __z); // x <= z && y < z
        // if x > y
        if TunableRegistry_All_Lambda::call(__c, *__y, *__x) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if TunableRegistry_All_Lambda::call(__c, *__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x, __z); // x < y && y < z
        return true;
    }
    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if TunableRegistry_All_Lambda::call(__c, *__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_dca8(
    __x: *mut vector_ElementOfImplCorpusType,
    __y: *mut vector_ElementOfImplCorpusType,
    __z: *mut vector_ElementOfImplCorpusType,
    __c: *mut DataflowReducer_Reduce_Lambda,
) -> bool {
    // if x <= y
    if !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__c, __y, __x) {
        // if y <= z
        if !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__c, __z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__y, __z); // x <= z && y < z
        // if x > y
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__c, __y, __x) {
            _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__c, __z, __y) {
        _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x, __z); // x < y && y < z
        return true;
    }
    _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__c, __z, __y) {
        _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4_bfdb(
    __x1: *mut *const Tunable,
    __x2: *mut *const Tunable,
    __x3: *mut *const Tunable,
    __x4: *mut *const Tunable,
    __c: *mut TunableRegistry_All_Lambda,
) {
    __sort3_8b19(__x1, __x2, __x3, __c);
    if TunableRegistry_All_Lambda::call(__c, *__x4, *__x3) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x3, __x4);
        if TunableRegistry_All_Lambda::call(__c, *__x3, *__x2) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x2, __x3);
            if TunableRegistry_All_Lambda::call(__c, *__x2, *__x1) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_9231(
    __x1: *mut vector_ElementOfImplCorpusType,
    __x2: *mut vector_ElementOfImplCorpusType,
    __x3: *mut vector_ElementOfImplCorpusType,
    __x4: *mut vector_ElementOfImplCorpusType,
    __c: *mut DataflowReducer_Reduce_Lambda,
) {
    __sort3_dca8(__x1, __x2, __x3, __c);
    if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__c, __x4, __x3) {
        _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x3, __x4);
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__c, __x3, __x2) {
            _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x2, __x3);
            if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__c, __x2, __x1) {
                _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_802a(
    __x1: *mut *const Tunable,
    __x2: *mut *const Tunable,
    __x3: *mut *const Tunable,
    __x4: *mut *const Tunable,
    __x5: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) {
    __sort4_bfdb(__x1, __x2, __x3, __x4, __comp);
    if TunableRegistry_All_Lambda::call(__comp, *__x5, *__x4) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x4, __x5);
        if TunableRegistry_All_Lambda::call(__comp, *__x4, *__x3) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x3, __x4);
            if TunableRegistry_All_Lambda::call(__comp, *__x3, *__x2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x2, __x3);
                if TunableRegistry_All_Lambda::call(__comp, *__x2, *__x1) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_b183(
    __x1: *mut vector_ElementOfImplCorpusType,
    __x2: *mut vector_ElementOfImplCorpusType,
    __x3: *mut vector_ElementOfImplCorpusType,
    __x4: *mut vector_ElementOfImplCorpusType,
    __x5: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) {
    __sort4_9231(__x1, __x2, __x3, __x4, __comp);
    if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __x5, __x4) {
        _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x4, __x5);
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __x4, __x3) {
            _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x3, __x4);
            if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __x3, __x2) {
                _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x2, __x3);
                if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __x2, __x1) {
                    _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_654b(
    __first: *mut *const Tunable,
    __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if TunableRegistry_All_Lambda::call(__comp, *i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(k);
                j = k;
                if !(j != __first
                    && TunableRegistry_All_Lambda::call(__comp, t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_26fd(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __comp: *mut RarityState_OnAdded_Lambda,
) {
    if __Cr_op_eq_T_T_bc68b::<u32>(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut i);
    while !__Cr_op_eq_T_T_bc68b::<u32>(i, __last) {
        let mut j = i;
        __wrap_iter::<*mut u32>::__Cr_op_dec_62b7f(&raw mut j);
        if RarityState_OnAdded_Lambda::call(__comp, *i.op_deref(), *j.op_deref()) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(i);
            let mut k = j;
            j = i;
            loop {
                *j.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(k);
                j = k;
                if !(!__Cr_op_eq_T_T_bc68b::<u32>(j, __first)
                    && RarityState_OnAdded_Lambda::call(
                        __comp,
                        t,
                        *(*__wrap_iter::<*mut u32>::__Cr_op_dec_62b7f(&raw mut k)).op_deref(),
                    ))
                {
                    break;
                }
            }
            *j.op_deref() = t;
        }
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut i);
    }
}

pub unsafe fn __insertion_sort_b6f6(
    __first: *mut vector_ElementOfImplCorpusType,
    __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, i, j) {
            let mut t = vector_ElementOfImplCorpusType::__Cr_new_T_8c437(
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(i),
            );
            let _t = rt::guard(&raw mut t);
            let mut k = j;
            j = i;
            loop {
                vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(k),
                );
                j = k;
                if !(j != __first
                    && DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, &raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_59bd(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
) {
    if __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut i);
    while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(i, __last) {
        let mut j = i;
        __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_dec_62b7f(&raw mut j);
        if ExploreMutator_Mutate_Lambda::call_ed11(__comp, i.op_deref(), j.op_deref()) {
            let mut t =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                    j.op_deref(),
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(k),
                );
                j = k;
                if !(!__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(j, __first)
                    && ExploreMutator_Mutate_Lambda::call_ed11(
                        __comp,
                        &raw const t,
                        (*__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_dec_62b7f(&raw mut k)).op_deref(),
                    ))
                {
                    break;
                }
            }
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(j.op_deref(), &raw mut t);
        }
        __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut i);
    }
}

pub unsafe fn __insertion_sort_4fb0(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
) {
    if __Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut i);
    while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(i, __last) {
        let mut j = i;
        __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_dec_62b7f(&raw mut j);
        if ProbingMutator_Mutate_Lambda_250::call_d3ce(__comp, i.op_deref(), j.op_deref()) {
            let mut t =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(
                    j.op_deref(),
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<Builder_Slot, *mut Statement>>(k),
                );
                j = k;
                if !(!__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(j, __first)
                    && ProbingMutator_Mutate_Lambda_250::call_d3ce(
                        __comp,
                        &raw const t,
                        (*__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_dec_62b7f(&raw mut k)).op_deref(),
                    ))
                {
                    break;
                }
            }
            pair::<Builder_Slot, *mut Statement>::__Cr_op_assign_T_a1b69(j.op_deref(), &raw mut t);
        }
        __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut i);
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded_82cd(
    __first: *mut *const Tunable,
    __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if TunableRegistry_All_Lambda::call(__comp, *i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !TunableRegistry_All_Lambda::call(__comp, t, *{
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_aab4(
    __first: *mut vector_ElementOfImplCorpusType,
    __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, i, j) {
            let mut t = vector_ElementOfImplCorpusType::__Cr_new_T_8c437(
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(i),
            );
            let _t = rt::guard(&raw mut t);
            let mut k = j;
            j = i;
            loop {
                vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(k),
                );
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                if !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, &raw const t, k) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete_0751(
    __first: *mut *const Tunable,
    mut __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if TunableRegistry_All_Lambda::call(__comp, *__last, *__first) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_8b19(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_bfdb(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_802a(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_8b19(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if TunableRegistry_All_Lambda::call(__comp, *i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(k);
                j = k;
                if !(j != __first
                    && TunableRegistry_All_Lambda::call(__comp, t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_d3c0(
    __first: *mut vector_ElementOfImplCorpusType,
    mut __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __last, __first) {
                _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_dca8(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_9231(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_b183(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_dca8(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, i, j) {
            let mut t = vector_ElementOfImplCorpusType::__Cr_new_T_8c437(
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(i),
            );
            let _t = rt::guard(&raw mut t);
            let mut k = j;
            j = i;
            loop {
                vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(k),
                );
                j = k;
                if !(j != __first
                    && DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, &raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(j, &raw mut t);
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right_dae6(
    mut __first: *mut *const Tunable,
    mut __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) -> pair<*mut *const Tunable, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !TunableRegistry_All_Lambda::call(__comp, *__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !TunableRegistry_All_Lambda::call(
                __comp,
                *{
                    __last = __last.sub(1);
                    __last
                },
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if TunableRegistry_All_Lambda::call(__comp, *__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !TunableRegistry_All_Lambda::call(__comp, *__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if TunableRegistry_All_Lambda::call(__comp, *__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(pivot_pos);
    }
    *pivot_pos = pivot;
    __Cr_make_pair_T_T_525_9be21::<*mut *const Tunable, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_4cfe(
    mut __first: *mut vector_ElementOfImplCorpusType,
    mut __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) -> pair<*mut vector_ElementOfImplCorpusType, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot =
        vector_ElementOfImplCorpusType::__Cr_new_T_8c437(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
            vector_ElementOfImplCorpusType,
        >(__first));
    let _pivot = rt::guard(&raw mut pivot);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __first, &raw const pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(
                __comp,
                {
                    __last = __last.sub(1);
                    __last
                },
                &raw const pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __last, &raw const pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __first, &raw const pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __last, &raw const pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(
            begin,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(pivot_pos),
        );
    }
    vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(pivot_pos, &raw mut pivot);
    __Cr_make_pair_T_T_525_9be21::<*mut vector_ElementOfImplCorpusType, bool>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_fac5(
    mut __first: *mut *const Tunable,
    mut __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) -> *mut *const Tunable {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(__first);
    if TunableRegistry_All_Lambda::call(__comp, pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if TunableRegistry_All_Lambda::call(__comp, pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !TunableRegistry_All_Lambda::call(__comp, pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !TunableRegistry_All_Lambda::call(__comp, pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if TunableRegistry_All_Lambda::call(__comp, pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !TunableRegistry_All_Lambda::call(__comp, pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_5f03(
    mut __first: *mut vector_ElementOfImplCorpusType,
    mut __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) -> *mut vector_ElementOfImplCorpusType {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot =
        vector_ElementOfImplCorpusType::__Cr_new_T_8c437(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
            vector_ElementOfImplCorpusType,
        >(__first));
    let _pivot = rt::guard(&raw mut pivot);
    if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, &raw const pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, &raw const pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, &raw const pivot, __first)
        {
        }
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, &raw const pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, &raw const pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, &raw const pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(
            begin,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(pivot_pos),
        );
    }
    vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(pivot_pos, &raw mut pivot);
    __first
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort_59fc(
    mut __first: *mut *const Tunable,
    mut __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if TunableRegistry_All_Lambda::call(__comp, *__last, *__first) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_8b19(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_bfdb(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_802a(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_654b(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_82cd(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_05d7(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_8b19(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_8b19(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_8b19(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_8b19(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(
                __first,
                __first.offset(half_len),
            );
        } else {
            __sort3_8b19(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !TunableRegistry_All_Lambda::call(__comp, *__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_fac5(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_dae6(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_0751(__first, i, __comp);
            if __insertion_sort_incomplete_0751(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_59fc(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_a52e(
    mut __first: *mut vector_ElementOfImplCorpusType,
    mut __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __last, __first) {
                    _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_dca8(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_9231(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_b183(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_b6f6(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_aab4(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_c970(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_dca8(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_dca8(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_dca8(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_dca8(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(__first, __first.offset(half_len));
        } else {
            __sort3_dca8(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost
            && !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __first.sub(1), __first)
        {
            __first = __partition_with_equals_on_left_5f03(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_4cfe(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_d3c0(__first, i, __comp);
            if __insertion_sort_incomplete_d3c0(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_a52e(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[inline]
pub unsafe fn __sort_dispatch_dbd2(
    __first: *mut *const Tunable,
    __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_59fc(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_e327(
    __first: *mut vector_ElementOfImplCorpusType,
    __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_a52e(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_impl_72cd(
    __first: __wrap_iter<*mut *const Tunable>,
    __last: __wrap_iter<*mut *const Tunable>,
    __comp: *mut TunableRegistry_All_Lambda,
) {
    __sort_dispatch_dbd2(
        __Cr___unwrap_iter_T_62_94129::<*mut *const Tunable>(__first),
        __Cr___unwrap_iter_T_62_94129::<*mut *const Tunable>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_43af(
    __first: __wrap_iter<*mut vector_ElementOfImplCorpusType>,
    __last: __wrap_iter<*mut vector_ElementOfImplCorpusType>,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) {
    __sort_dispatch_e327(
        __Cr___unwrap_iter_T_62_94129::<*mut vector_ElementOfImplCorpusType>(__first),
        __Cr___unwrap_iter_T_62_94129::<*mut vector_ElementOfImplCorpusType>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn sort_03d2(
    __first: __wrap_iter<*mut *const Tunable>,
    __last: __wrap_iter<*mut *const Tunable>,
    mut __comp: TunableRegistry_All_Lambda,
) {
    __sort_impl_72cd(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_e51e(
    __first: __wrap_iter<*mut vector_ElementOfImplCorpusType>,
    __last: __wrap_iter<*mut vector_ElementOfImplCorpusType>,
    mut __comp: DataflowReducer_Reduce_Lambda,
) {
    __sort_impl_43af(__first, __last, &raw mut __comp);
}
