//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sort.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::copies::lib::__bit::bit_log2::__bit_log2_usize;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_pair_i32_i32_ptr, __wrap_iter_pair_u32_u32_ptr};
use crate::src::copies::lib::__type_traits::make_unsigned::__to_unsigned_like_isize;
use crate::src::copies::lib::__utility::pair::{pair_i32_u32, pair_u32_u32};
use crate::test_::common::copies::lib::__algorithm::partial_sort::{
    __partial_sort_21b9, __partial_sort_a980, __partial_sort_aedf,
};
use crate::test_::common::copies::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_23d3, __unwrap_iter_e64b, __unwrap_iter_eab0,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Entry_ptr, __wrap_iter_TestInfo_ptr_ptr, op_eq___wrap_iter_TestInfo_ptr_ptr_ref,
};
use crate::test_::common::copies::lib::__utility::pair::{
    make_pair_Entry_ptr_ref_bool_ref, make_pair_pair_i32_i32_ptr_ref_bool_ref, make_pair_pair_u32_u32_ptr_ref_bool_ref,
    pair_Entry_ptr_bool, pair_pair_i32_i32_ptr_bool, pair_pair_u32_u32_ptr_bool,
};
use crate::third_party::googletest::src::googletest::src::gtest::TestSuite_Run_Lambda;
use crate::tools::wasm::module_inspector::{
    InstructionStatistics_Entry, InstructionStatistics_WriteTo_Lambda_148, InstructionStatistics_WriteTo_Lambda_205,
};

#[inline]
pub unsafe fn __sort3_a88e(
    __x: *mut InstructionStatistics_Entry,
    __y: *mut InstructionStatistics_Entry,
    __z: *mut InstructionStatistics_Entry,
    __c: *mut InstructionStatistics_WriteTo_Lambda_148,
) -> bool {
    if !InstructionStatistics_WriteTo_Lambda_148::call(__c, *__y, *__x) {
        if !InstructionStatistics_WriteTo_Lambda_148::call(__c, *__z, *__y) {
            return false;
        }
        // x <= y && y > z
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(
            __y, __z,
        );
        if InstructionStatistics_WriteTo_Lambda_148::call(__c, *__y, *__x) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(__x, __y);
        }
        return true;
    }
    if InstructionStatistics_WriteTo_Lambda_148::call(__c, *__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(
            __x, __z,
        );
        return true;
    }
    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(
        __x, __y,
    );
    // x < y && x <= z
    if InstructionStatistics_WriteTo_Lambda_148::call(__c, *__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(
            __y, __z,
        );
    }
    true
}

#[inline]
pub unsafe fn __sort3_9c22(
    __x: *mut pair_i32_i32,
    __y: *mut pair_i32_i32,
    __z: *mut pair_i32_i32,
    __c: *mut InstructionStatistics_WriteTo_Lambda_205,
) -> bool {
    if !InstructionStatistics_WriteTo_Lambda_205::call(
        __c,
        pair_i32_u32::new_i32_i32_0(*__y),
        pair_i32_u32::new_i32_i32_0(*__x),
    ) {
        if !InstructionStatistics_WriteTo_Lambda_205::call(
            __c,
            pair_i32_u32::new_i32_i32_0(*__z),
            pair_i32_u32::new_i32_i32_0(*__y),
        ) {
            return false;
        }
        // x <= y && y > z
        _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__y, __z);
        if InstructionStatistics_WriteTo_Lambda_205::call(
            __c,
            pair_i32_u32::new_i32_i32_0(*__y),
            pair_i32_u32::new_i32_i32_0(*__x),
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x, __y);
        }
        return true;
    }
    if InstructionStatistics_WriteTo_Lambda_205::call(
        __c,
        pair_i32_u32::new_i32_i32_0(*__z),
        pair_i32_u32::new_i32_i32_0(*__y),
    ) {
        _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x, __z);
        return true;
    }
    _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x, __y);
    // x < y && x <= z
    if InstructionStatistics_WriteTo_Lambda_205::call(
        __c,
        pair_i32_u32::new_i32_i32_0(*__z),
        pair_i32_u32::new_i32_i32_0(*__y),
    ) {
        _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__y, __z);
    }
    true
}

#[inline]
pub unsafe fn __sort3_82ae(
    __x: *mut pair_u32_u32,
    __y: *mut pair_u32_u32,
    __z: *mut pair_u32_u32,
    __c: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> bool {
    if !rt::known(*__c)(rt::same_bytes(*__y), rt::same_bytes(*__x)) {
        if !rt::known(*__c)(rt::same_bytes(*__z), rt::same_bytes(*__y)) {
            return false;
        }
        // x <= y && y > z
        _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__y, __z);
        if rt::known(*__c)(rt::same_bytes(*__y), rt::same_bytes(*__x)) {
            _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x, __y);
        }
        return true;
    }
    if rt::known(*__c)(rt::same_bytes(*__z), rt::same_bytes(*__y)) {
        _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x, __z);
        return true;
    }
    _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x, __y);
    // x < y && x <= z
    if rt::known(*__c)(rt::same_bytes(*__z), rt::same_bytes(*__y)) {
        _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__y, __z);
    }
    true
}

#[inline]
pub unsafe fn __sort4_809c(
    __x1: *mut InstructionStatistics_Entry,
    __x2: *mut InstructionStatistics_Entry,
    __x3: *mut InstructionStatistics_Entry,
    __x4: *mut InstructionStatistics_Entry,
    __c: *mut InstructionStatistics_WriteTo_Lambda_148,
) {
    __sort3_a88e(__x1, __x2, __x3, __c);
    if InstructionStatistics_WriteTo_Lambda_148::call(__c, *__x4, *__x3) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(
            __x3, __x4,
        );
        if InstructionStatistics_WriteTo_Lambda_148::call(__c, *__x3, *__x2) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(__x2, __x3);
            if InstructionStatistics_WriteTo_Lambda_148::call(__c, *__x2, *__x1) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_a750(
    __x1: *mut pair_i32_i32,
    __x2: *mut pair_i32_i32,
    __x3: *mut pair_i32_i32,
    __x4: *mut pair_i32_i32,
    __c: *mut InstructionStatistics_WriteTo_Lambda_205,
) {
    __sort3_9c22(__x1, __x2, __x3, __c);
    if InstructionStatistics_WriteTo_Lambda_205::call(
        __c,
        pair_i32_u32::new_i32_i32_0(*__x4),
        pair_i32_u32::new_i32_i32_0(*__x3),
    ) {
        _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x3, __x4);
        if InstructionStatistics_WriteTo_Lambda_205::call(
            __c,
            pair_i32_u32::new_i32_i32_0(*__x3),
            pair_i32_u32::new_i32_i32_0(*__x2),
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x2, __x3);
            if InstructionStatistics_WriteTo_Lambda_205::call(
                __c,
                pair_i32_u32::new_i32_i32_0(*__x2),
                pair_i32_u32::new_i32_i32_0(*__x1),
            ) {
                _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_11ea(
    __x1: *mut pair_u32_u32,
    __x2: *mut pair_u32_u32,
    __x3: *mut pair_u32_u32,
    __x4: *mut pair_u32_u32,
    __c: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    __sort3_82ae(__x1, __x2, __x3, __c);
    if rt::known(*__c)(rt::same_bytes(*__x4), rt::same_bytes(*__x3)) {
        _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x3, __x4);
        if rt::known(*__c)(rt::same_bytes(*__x3), rt::same_bytes(*__x2)) {
            _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x2, __x3);
            if rt::known(*__c)(rt::same_bytes(*__x2), rt::same_bytes(*__x1)) {
                _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_4b1c(
    __x1: *mut InstructionStatistics_Entry,
    __x2: *mut InstructionStatistics_Entry,
    __x3: *mut InstructionStatistics_Entry,
    __x4: *mut InstructionStatistics_Entry,
    __x5: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) {
    __sort4_809c(__x1, __x2, __x3, __x4, __comp);
    if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__x5, *__x4) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(
            __x4, __x5,
        );
        if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__x4, *__x3) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(__x3, __x4);
            if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__x3, *__x2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(__x2, __x3);
                if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__x2, *__x1) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_9db6(
    __x1: *mut pair_i32_i32,
    __x2: *mut pair_i32_i32,
    __x3: *mut pair_i32_i32,
    __x4: *mut pair_i32_i32,
    __x5: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) {
    __sort4_a750(__x1, __x2, __x3, __x4, __comp);
    if InstructionStatistics_WriteTo_Lambda_205::call(
        __comp,
        pair_i32_u32::new_i32_i32_0(*__x5),
        pair_i32_u32::new_i32_i32_0(*__x4),
    ) {
        _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x4, __x5);
        if InstructionStatistics_WriteTo_Lambda_205::call(
            __comp,
            pair_i32_u32::new_i32_i32_0(*__x4),
            pair_i32_u32::new_i32_i32_0(*__x3),
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x3, __x4);
            if InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(*__x3),
                pair_i32_u32::new_i32_i32_0(*__x2),
            ) {
                _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x2, __x3);
                if InstructionStatistics_WriteTo_Lambda_205::call(
                    __comp,
                    pair_i32_u32::new_i32_i32_0(*__x2),
                    pair_i32_u32::new_i32_i32_0(*__x1),
                ) {
                    _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_283f(
    __x1: *mut pair_u32_u32,
    __x2: *mut pair_u32_u32,
    __x3: *mut pair_u32_u32,
    __x4: *mut pair_u32_u32,
    __x5: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    __sort4_11ea(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(rt::same_bytes(*__x5), rt::same_bytes(*__x4)) {
        _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x4, __x5);
        if rt::known(*__comp)(rt::same_bytes(*__x4), rt::same_bytes(*__x3)) {
            _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x3, __x4);
            if rt::known(*__comp)(rt::same_bytes(*__x3), rt::same_bytes(*__x2)) {
                _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x2, __x3);
                if rt::known(*__comp)(rt::same_bytes(*__x2), rt::same_bytes(*__x1)) {
                    _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__x1, __x2);
                }
            }
        }
    }
}

// Sort the iterator range [__first, __last) using the comparator __comp using
// the insertion sort algorithm.
pub unsafe fn __insertion_sort_9afe(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    __comp: *mut TestSuite_Run_Lambda,
) {
    if op_eq___wrap_iter_TestInfo_ptr_ptr_ref(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut i);
    while !op_eq___wrap_iter_TestInfo_ptr_ptr_ref(i, __last) {
        let mut j = i;
        __wrap_iter_TestInfo_ptr_ptr::op_dec(&raw mut j);
        if TestSuite_Run_Lambda::call(__comp, *i.op_deref(), *j.op_deref()) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_08fc(i);
            let mut k = j;
            j = i;
            loop {
                *j.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_08fc(k);
                j = k;
                if !(!op_eq___wrap_iter_TestInfo_ptr_ptr_ref(j, __first)
                    && TestSuite_Run_Lambda::call(
                        __comp,
                        t,
                        *(*__wrap_iter_TestInfo_ptr_ptr::op_dec(&raw mut k)).op_deref(),
                    ))
                {
                    break;
                }
            }
            *j.op_deref() = t;
        }
        __wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut i);
    }
}

pub unsafe fn __insertion_sort_4a04(
    __first: *mut InstructionStatistics_Entry,
    __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p_2 = k as *const InstructionStatistics_Entry;
                    InstructionStatistics_WriteTo_Lambda_148::call(__comp, t, *p_2)
                }) {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_fe38(
    __first: *mut pair_i32_i32,
    __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if InstructionStatistics_WriteTo_Lambda_205::call(
            __comp,
            pair_i32_u32::new_i32_i32_0(*i),
            pair_i32_u32::new_i32_i32_0(*j),
        ) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(i);
            let mut k = j;
            j = i;
            loop {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    j,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(k),
                );
                j = k;
                if !(j != __first
                    && InstructionStatistics_WriteTo_Lambda_205::call(
                        __comp,
                        pair_i32_u32::new_i32_i32_0(t),
                        pair_i32_u32::new_i32_i32_0(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_89f9(
    __first: *mut pair_u32_u32,
    __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(rt::same_bytes(*i), rt::same_bytes(*j)) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(i);
            let mut k = j;
            j = i;
            loop {
                pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
                    j,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(k),
                );
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        rt::same_bytes(t),
                        rt::same_bytes(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(j, &raw mut t);
        }
        i = i.add(1);
    }
}

// Sort the iterator range [__first, __last) using the comparator __comp using
// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
// The implementation below has no bounds check (unguarded) for the inner loop.
// Assumes that there is an element in the position (__first - 1) and that each
// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded_6f2a(
    __first: *mut InstructionStatistics_Entry,
    __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) {
    if __first == __last {
        return;
    }
    let leftmost: *mut InstructionStatistics_Entry = __first.sub(1);
    let mut i: *mut InstructionStatistics_Entry = __first.add(1);
    while i != __last {
        let mut j: *mut InstructionStatistics_Entry = i.sub(1);
        if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let p_2 = k as *const InstructionStatistics_Entry;
                if !InstructionStatistics_WriteTo_Lambda_148::call(__comp, t, *p_2) {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_2795(
    __first: *mut pair_i32_i32,
    __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) {
    if __first == __last {
        return;
    }
    let leftmost: *mut pair_i32_i32 = __first.sub(1);
    let mut i: *mut pair_i32_i32 = __first.add(1);
    while i != __last {
        let mut j: *mut pair_i32_i32 = i.sub(1);
        if InstructionStatistics_WriteTo_Lambda_205::call(
            __comp,
            pair_i32_u32::new_i32_i32_0(*i),
            pair_i32_u32::new_i32_i32_0(*j),
        ) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(i);
            let mut k = j;
            j = i;
            loop {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    j,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(k),
                );
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !InstructionStatistics_WriteTo_Lambda_205::call(
                    __comp,
                    pair_i32_u32::new_i32_i32_0(t),
                    pair_i32_u32::new_i32_i32_0(*{
                        k = k.sub(1);
                        k
                    }),
                ) {
                    break;
                }
            }
            pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_9d31(
    __first: *mut pair_u32_u32,
    __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    if __first == __last {
        return;
    }
    let leftmost: *mut pair_u32_u32 = __first.sub(1);
    let mut i: *mut pair_u32_u32 = __first.add(1);
    while i != __last {
        let mut j: *mut pair_u32_u32 = i.sub(1);
        if rt::known(*__comp)(rt::same_bytes(*i), rt::same_bytes(*j)) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(i);
            let mut k = j;
            j = i;
            loop {
                pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
                    j,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(k),
                );
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !rt::known(*__comp)(
                    rt::same_bytes(t),
                    rt::same_bytes(*{
                        k = k.sub(1);
                        k
                    }),
                ) {
                    break;
                }
            }
            pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete_54f5(
    __first: *mut InstructionStatistics_Entry,
    mut __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const InstructionStatistics_Entry;
            let p_2 = __first as *const InstructionStatistics_Entry;
            if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_a88e(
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
            __sort4_809c(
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
            __sort5_4b1c(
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
    let mut j: *mut InstructionStatistics_Entry = __first.add(2);
    __sort3_a88e(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i: *mut InstructionStatistics_Entry = j.add(1);
    while i != __last {
        if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p_4 = k as *const InstructionStatistics_Entry;
                    InstructionStatistics_WriteTo_Lambda_148::call(__comp, t, *p_4)
                }) {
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

pub unsafe fn __insertion_sort_incomplete_39b3(
    __first: *mut pair_i32_i32,
    mut __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(*__last),
                pair_i32_u32::new_i32_i32_0(*__first),
            ) {
                _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_9c22(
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
            __sort4_a750(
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
            __sort5_9db6(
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
    let mut j: *mut pair_i32_i32 = __first.add(2);
    __sort3_9c22(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i: *mut pair_i32_i32 = j.add(1);
    while i != __last {
        if InstructionStatistics_WriteTo_Lambda_205::call(
            __comp,
            pair_i32_u32::new_i32_i32_0(*i),
            pair_i32_u32::new_i32_i32_0(*j),
        ) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(i);
            let mut k = j;
            j = i;
            loop {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    j,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(k),
                );
                j = k;
                if !(j != __first
                    && InstructionStatistics_WriteTo_Lambda_205::call(
                        __comp,
                        pair_i32_u32::new_i32_i32_0(t),
                        pair_i32_u32::new_i32_i32_0(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(j, &raw mut t);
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

pub unsafe fn __insertion_sort_incomplete_43b7(
    __first: *mut pair_u32_u32,
    mut __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                rt::same_bytes(*{
                    __last = __last.sub(1);
                    __last
                }),
                rt::same_bytes(*__first),
            ) {
                _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_82ae(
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
            __sort4_11ea(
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
            __sort5_283f(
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
    let mut j: *mut pair_u32_u32 = __first.add(2);
    __sort3_82ae(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i: *mut pair_u32_u32 = j.add(1);
    while i != __last {
        if rt::known(*__comp)(rt::same_bytes(*i), rt::same_bytes(*j)) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(i);
            let mut k = j;
            j = i;
            loop {
                pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
                    j,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(k),
                );
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        rt::same_bytes(t),
                        rt::same_bytes(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(j, &raw mut t);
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

// Partition [__first, __last) using the comparator __comp.  *__first has the
// chosen pivot.  Elements that are equivalent are kept to the right of the
// pivot.  Returns the iterator for the pivot and a bool value which is true if
// the provided range is already sorted, false otherwise.  We assume that the
// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right_18f7(
    mut __first: *mut pair_i32_i32,
    mut __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) -> pair_pair_i32_i32_ptr_bool {
    let begin = __first;
    let end = __last;
    let mut pivot = *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !InstructionStatistics_WriteTo_Lambda_205::call(
            __comp,
            pair_i32_u32::new_i32_i32_0(*__first),
            pair_i32_u32::new_i32_i32_0(pivot),
        ) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(*{
                    __last = __last.sub(1);
                    __last
                }),
                pair_i32_u32::new_i32_i32_0(pivot),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(*__last),
                pair_i32_u32::new_i32_i32_0(pivot),
            ) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned: bool = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(*__first),
                pair_i32_u32::new_i32_i32_0(pivot),
            ) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(*__last),
                pair_i32_u32::new_i32_i32_0(pivot),
            ) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos: *mut pair_i32_i32 = __first.sub(1);
    if begin != pivot_pos {
        pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
            begin,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(pivot_pos),
        );
    }
    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(pivot_pos, &raw mut pivot);
    make_pair_pair_i32_i32_ptr_ref_bool_ref(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_ddaa(
    mut __first: *mut pair_u32_u32,
    mut __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> pair_pair_u32_u32_ptr_bool {
    let begin = __first;
    let end = __last;
    let mut pivot = *_IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !rt::known(*__comp)(rt::same_bytes(*__first), rt::same_bytes(pivot)) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                rt::same_bytes(*{
                    __last = __last.sub(1);
                    __last
                }),
                rt::same_bytes(pivot),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(rt::same_bytes(*__last), rt::same_bytes(pivot)) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned: bool = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !rt::known(*__comp)(rt::same_bytes(*__first), rt::same_bytes(pivot)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(rt::same_bytes(*__last), rt::same_bytes(pivot)) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos: *mut pair_u32_u32 = __first.sub(1);
    if begin != pivot_pos {
        pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
            begin,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(pivot_pos),
        );
    }
    pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(pivot_pos, &raw mut pivot);
    make_pair_pair_u32_u32_ptr_ref_bool_ref(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_4ef8(
    mut __first: *mut InstructionStatistics_Entry,
    mut __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) -> pair_Entry_ptr_bool {
    let begin = __first;
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p_1 = __last as *const InstructionStatistics_Entry;
                InstructionStatistics_WriteTo_Lambda_148::call(__comp, *p_1, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned: bool = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(
            __first, __last,
        );
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos: *mut InstructionStatistics_Entry = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair_Entry_ptr_ref_bool_ref(pivot_pos, already_partitioned)
}

// Similar to the above function.  Elements equivalent to the pivot are put to
// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_355e(
    mut __first: *mut pair_i32_i32,
    mut __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) -> *mut pair_i32_i32 {
    let begin = __first;
    let end = __last;
    let mut pivot = *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(__first);
    if InstructionStatistics_WriteTo_Lambda_205::call(
        __comp,
        pair_i32_u32::new_i32_i32_0(pivot),
        pair_i32_u32::new_i32_i32_0(*__last.sub(1)),
    ) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(pivot),
                pair_i32_u32::new_i32_i32_0(*__first),
            ) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(pivot),
                pair_i32_u32::new_i32_i32_0(*__first),
            )
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(pivot),
                pair_i32_u32::new_i32_i32_0(*__last),
            ) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(pivot),
                pair_i32_u32::new_i32_i32_0(*__first),
            ) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(pivot),
                pair_i32_u32::new_i32_i32_0(*__last),
            ) {
                break;
            }
        }
    }
    let pivot_pos: *mut pair_i32_i32 = __first.sub(1);
    if begin != pivot_pos {
        pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
            begin,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(pivot_pos),
        );
    }
    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(pivot_pos, &raw mut pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_e71d(
    mut __first: *mut pair_u32_u32,
    mut __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> *mut pair_u32_u32 {
    let begin = __first;
    let end = __last;
    let mut pivot = *_IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(__first);
    if rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__last.sub(1))) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__first)) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__first))
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__last)) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__first)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__last)) {
                break;
            }
        }
    }
    let pivot_pos: *mut pair_u32_u32 = __first.sub(1);
    if begin != pivot_pos {
        pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
            begin,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(pivot_pos),
        );
    }
    pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(pivot_pos, &raw mut pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_3f9e(
    mut __first: *mut InstructionStatistics_Entry,
    mut __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) -> *mut InstructionStatistics_Entry {
    let begin = __first;
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(__first);
    if InstructionStatistics_WriteTo_Lambda_148::call(__comp, pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if InstructionStatistics_WriteTo_Lambda_148::call(__comp, pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !InstructionStatistics_WriteTo_Lambda_148::call(__comp, pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !InstructionStatistics_WriteTo_Lambda_148::call(__comp, pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(
            __first, __last,
        );
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if InstructionStatistics_WriteTo_Lambda_148::call(__comp, pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !InstructionStatistics_WriteTo_Lambda_148::call(__comp, pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos: *mut InstructionStatistics_Entry = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

// The main sorting function.  Implements introsort combined with other ideas:
//  - option of using block quick sort for partitioning,
//  - guarded and unguarded insertion sort for small lengths,
//  - Tuckey's ninther technique for computing the pivot,
//  - check on whether partition was not required.
// The implementation is partly based on Orson Peters' pattern-defeating
// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort_9829(
    mut __first: *mut InstructionStatistics_Entry,
    mut __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    let limit: isize = 24;
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p_1 = __last as *const InstructionStatistics_Entry;
                let p_2 = __first as *const InstructionStatistics_Entry;
                if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *p_1, *p_2) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_a88e(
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
                __sort4_809c(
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
                __sort5_4b1c(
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
                __insertion_sort_4a04(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_6f2a(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_aedf(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len: isize = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_a88e(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_a88e(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_a88e(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_a88e(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_Entry_ptr_ref_Entry_ptr_ref_137_570c8(
                __first,
                __first.offset(half_len),
            );
        } else {
            __sort3_a88e(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_3f9e(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_4ef8(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_54f5(__first, i, __comp);
            if __insertion_sort_incomplete_54f5(i.add(1), __last, __comp) {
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
        __introsort_9829(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_07d7(
    mut __first: *mut pair_i32_i32,
    mut __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    let limit: isize = 24;
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if InstructionStatistics_WriteTo_Lambda_205::call(
                    __comp,
                    pair_i32_u32::new_i32_i32_0(*__last),
                    pair_i32_u32::new_i32_i32_0(*__first),
                ) {
                    _IterOps__ClassicAlgPolicy::iter_swap_d8fe(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_9c22(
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
                __sort4_a750(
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
                __sort5_9db6(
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
                __insertion_sort_fe38(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_2795(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_21b9(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len: isize = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_9c22(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_9c22(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_9c22(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_9c22(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::iter_swap_5922(__first, __first.offset(half_len));
        } else {
            __sort3_9c22(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            && !InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(*__first.sub(1)),
                pair_i32_u32::new_i32_i32_0(*__first),
            )
        {
            __first = __partition_with_equals_on_left_355e(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_18f7(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_39b3(__first, i, __comp);
            if __insertion_sort_incomplete_39b3(i.add(1), __last, __comp) {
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
        __introsort_07d7(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_023b(
    mut __first: *mut pair_u32_u32,
    mut __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    let limit: isize = 24;
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    rt::same_bytes(*{
                        __last = __last.sub(1);
                        __last
                    }),
                    rt::same_bytes(*__first),
                ) {
                    _IterOps__ClassicAlgPolicy::iter_swap_b1d7(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_82ae(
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
                __sort4_11ea(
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
                __sort5_283f(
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
                __insertion_sort_89f9(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_9d31(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_a980(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len: isize = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_82ae(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_82ae(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_82ae(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_82ae(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::iter_swap_2088(__first, __first.offset(half_len));
        } else {
            __sort3_82ae(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(rt::same_bytes(*__first.sub(1)), rt::same_bytes(*__first)) {
            __first = __partition_with_equals_on_left_e71d(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_ddaa(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_43b7(__first, i, __comp);
            if __insertion_sort_incomplete_43b7(i.add(1), __last, __comp) {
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
        __introsort_023b(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[inline]
pub unsafe fn __sort_dispatch_5483(
    __first: *mut pair_i32_i32,
    __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) {
    if __first == __last {
        return;
    }
    let depth_limit =
        2usize.wrapping_mul(__bit_log2_usize(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_07d7(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_436d(
    __first: *mut pair_u32_u32,
    __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    if __first == __last {
        return;
    }
    let depth_limit =
        2usize.wrapping_mul(__bit_log2_usize(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_023b(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_97f4(
    __first: *mut InstructionStatistics_Entry,
    __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) {
    if __first == __last {
        return;
    }
    let depth_limit =
        2usize.wrapping_mul(__bit_log2_usize(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_9829(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_impl_c4aa(
    __first: __wrap_iter_pair_i32_i32_ptr,
    __last: __wrap_iter_pair_i32_i32_ptr,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) {
    __sort_dispatch_5483(__unwrap_iter_23d3(__first), __unwrap_iter_23d3(__last), __comp);
}

#[inline]
pub unsafe fn __sort_impl_888d(
    __first: __wrap_iter_pair_u32_u32_ptr,
    __last: __wrap_iter_pair_u32_u32_ptr,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    __sort_dispatch_436d(__unwrap_iter_eab0(__first), __unwrap_iter_eab0(__last), __comp);
}

#[inline]
pub unsafe fn __sort_impl_cab1(
    __first: __wrap_iter_Entry_ptr,
    __last: __wrap_iter_Entry_ptr,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) {
    __sort_dispatch_97f4(__unwrap_iter_e64b(__first), __unwrap_iter_e64b(__last), __comp);
}

#[inline]
pub unsafe fn sort_66ce(
    __first: __wrap_iter_pair_i32_i32_ptr,
    __last: __wrap_iter_pair_i32_i32_ptr,
    mut __comp: InstructionStatistics_WriteTo_Lambda_205,
) {
    __sort_impl_c4aa(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort___wrap_iter_pair_u32_u32_ptr_fn(
    __first: __wrap_iter_pair_u32_u32_ptr,
    __last: __wrap_iter_pair_u32_u32_ptr,
    mut __comp: Option<unsafe fn(usize, usize) -> bool>,
) {
    __sort_impl_888d(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort___wrap_iter_Entry_ptr_Lambda(
    __first: __wrap_iter_Entry_ptr,
    __last: __wrap_iter_Entry_ptr,
    mut __comp: InstructionStatistics_WriteTo_Lambda_148,
) {
    __sort_impl_cab1(__first, __last, &raw mut __comp);
}
