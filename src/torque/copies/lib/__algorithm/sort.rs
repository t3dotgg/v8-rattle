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
use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::__Cr___unwrap_iter_T_62_94129;
use crate::lib::__bit::bit_log2::__bit_log2;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::make_unsigned::__to_unsigned_like_isize;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair, pair_string_ptr_bool};
use crate::lib::string::basic_string;
use crate::src::torque::copies::lib::__algorithm::partial_sort::{__partial_sort_1239, __partial_sort_c611};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1474;
use crate::src::torque::types::ObjectSlotKind;

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3_0199(
    __x: *mut basic_string<i8>,
    __y: *mut basic_string<i8>,
    __z: *mut basic_string<i8>,
    __c: *mut __Cr___less_9257e,
) -> bool {
    // if x <= y
    if !(*__c).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__y, __x) {
        // if y <= z
        if !(*__c).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__y, __x) {
            _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__z, __y) {
        _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x, __z); // x < y && y < z
        return true;
    }
    _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__z, __y) {
        _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_fada(
    __x: *mut ObjectSlotKind,
    __y: *mut ObjectSlotKind,
    __z: *mut ObjectSlotKind,
    __c: *mut __Cr___less_9257e,
) -> bool {
    // if x <= y
    if !(*__c).__Cr_call_T_T_const_42_177b5(*__y, *__x) {
        // if y <= z
        if !(*__c).__Cr_call_T_T_const_42_177b5(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).__Cr_call_T_T_const_42_177b5(*__y, *__x) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).__Cr_call_T_T_const_42_177b5(*__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x, __z); // x < y && y < z
        return true;
    }
    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).__Cr_call_T_T_const_42_177b5(*__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4_b682(
    __x1: *mut basic_string<i8>,
    __x2: *mut basic_string<i8>,
    __x3: *mut basic_string<i8>,
    __x4: *mut basic_string<i8>,
    __c: *mut __Cr___less_9257e,
) {
    __sort3_0199(__x1, __x2, __x3, __c);
    if (*__c).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__x4, __x3) {
        _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x3, __x4);
        if (*__c).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__x3, __x2) {
            _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x2, __x3);
            if (*__c).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__x2, __x1) {
                _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_521a(
    __x1: *mut ObjectSlotKind,
    __x2: *mut ObjectSlotKind,
    __x3: *mut ObjectSlotKind,
    __x4: *mut ObjectSlotKind,
    __c: *mut __Cr___less_9257e,
) {
    __sort3_fada(__x1, __x2, __x3, __c);
    if (*__c).__Cr_call_T_T_const_42_177b5(*__x4, *__x3) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x3, __x4);
        if (*__c).__Cr_call_T_T_const_42_177b5(*__x3, *__x2) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x2, __x3);
            if (*__c).__Cr_call_T_T_const_42_177b5(*__x2, *__x1) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_4fca(
    __x1: *mut basic_string<i8>,
    __x2: *mut basic_string<i8>,
    __x3: *mut basic_string<i8>,
    __x4: *mut basic_string<i8>,
    __x5: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) {
    __sort4_b682(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__x5, __x4) {
        _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x4, __x5);
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__x4, __x3) {
            _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x3, __x4);
            if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__x3, __x2) {
                _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x2, __x3);
                if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__x2, __x1) {
                    _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_716c(
    __x1: *mut ObjectSlotKind,
    __x2: *mut ObjectSlotKind,
    __x3: *mut ObjectSlotKind,
    __x4: *mut ObjectSlotKind,
    __x5: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
) {
    __sort4_521a(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).__Cr_call_T_T_const_42_177b5(*__x5, *__x4) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x4, __x5);
        if (*__comp).__Cr_call_T_T_const_42_177b5(*__x4, *__x3) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x3, __x4);
            if (*__comp).__Cr_call_T_T_const_42_177b5(*__x3, *__x2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x2, __x3);
                if (*__comp).__Cr_call_T_T_const_42_177b5(*__x2, *__x1) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_8fef(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloads_Lambda_1474,
) {
    if __Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut i);
    while !__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(i, __last) {
        let mut j = i;
        __wrap_iter::<*mut *const ExternMacro>::__Cr_op_dec_62b7f(&raw mut j);
        if NameOverloads_Lambda_1474::call(__comp, *i.op_deref(), *j.op_deref()) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(i);
            let mut k = j;
            j = i;
            loop {
                *j.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(k);
                j = k;
                if !(!__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(j, __first)
                    && NameOverloads_Lambda_1474::call(
                        __comp,
                        t,
                        *(*__wrap_iter::<*mut *const ExternMacro>::__Cr_op_dec_62b7f(&raw mut k)).op_deref(),
                    ))
                {
                    break;
                }
            }
            *j.op_deref() = t;
        }
        __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut i);
    }
}

pub unsafe fn __insertion_sort_2f29(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(i, j) {
            rt::local!(t, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(i),
            );
            let _t = rt::guard(t);
            let mut k = j;
            j = i;
            loop {
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(k),
                );
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a_1 = k as *const basic_string<i8>;
                    (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(t, a_1)
                }) {
                    break;
                }
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(j, t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_b869(
    __first: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if (*__comp).__Cr_call_T_T_const_42_177b5(*i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p_2 = k as *const ObjectSlotKind;
                    (*__comp).__Cr_call_T_T_const_42_177b5(t, *p_2)
                }) {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded_5199(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(i, j) {
            rt::local!(t, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(i),
            );
            let _t = rt::guard(t);
            let mut k = j;
            j = i;
            loop {
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(k),
                );
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let a_1 = k as *const basic_string<i8>;
                if !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(t, a_1) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(j, t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_dacc(
    __first: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if (*__comp).__Cr_call_T_T_const_42_177b5(*i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let p_2 = k as *const ObjectSlotKind;
                if !(*__comp).__Cr_call_T_T_const_42_177b5(t, *p_2) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete_ed75(
    __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a_1 = __last as *const basic_string<i8>;
            if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(a_1, __first) {
                _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_0199(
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
            __sort4_b682(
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
            __sort5_4fca(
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
    __sort3_0199(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(i, j) {
            rt::local!(t, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(i),
            );
            let _t = rt::guard(t);
            let mut k = j;
            j = i;
            loop {
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(k),
                );
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a_2 = k as *const basic_string<i8>;
                    (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(t, a_2)
                }) {
                    break;
                }
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(j, t);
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

pub unsafe fn __insertion_sort_incomplete_5b93(
    __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const ObjectSlotKind;
            let p_2 = __first as *const ObjectSlotKind;
            if (*__comp).__Cr_call_T_T_const_42_177b5(*p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_fada(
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
            __sort4_521a(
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
            __sort5_716c(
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
    __sort3_fada(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if (*__comp).__Cr_call_T_T_const_42_177b5(*i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p_4 = k as *const ObjectSlotKind;
                    (*__comp).__Cr_call_T_T_const_42_177b5(t, *p_4)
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

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right_df57(
    mut __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) -> pair_string_ptr_bool {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::local!(pivot, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
        pivot,
        _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__first),
    );
    let _pivot = rt::guard(pivot);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a_1 = __last as *const basic_string<i8>;
                (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(a_1, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__last, pivot) {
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
        _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            begin,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(pivot_pos),
        );
    }
    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(pivot_pos, pivot);
    __Cr_make_pair_T_T_525_9be21::<*mut basic_string<i8>, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_da03(
    mut __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
) -> pair<*mut u8, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !(*__comp).__Cr_call_T_T_const_42_177b5(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p_1 = __last as *const ObjectSlotKind;
                (*__comp).__Cr_call_T_T_const_42_177b5(*p_1, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).__Cr_call_T_T_const_42_177b5(*__last, pivot) {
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
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !(*__comp).__Cr_call_T_T_const_42_177b5(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).__Cr_call_T_T_const_42_177b5(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(pivot_pos);
    }
    *pivot_pos = pivot;
    __Cr_make_pair_T_T_525_9be21::<*mut ObjectSlotKind, bool>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_7c07(
    mut __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) -> *mut basic_string<i8> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::local!(pivot, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
        pivot,
        _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__first),
    );
    let _pivot = rt::guard(pivot);
    if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(pivot, __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            begin,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(pivot_pos),
        );
    }
    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(pivot_pos, pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_4c44(
    mut __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
) -> *mut ObjectSlotKind {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(__first);
    if (*__comp).__Cr_call_T_T_const_42_177b5(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).__Cr_call_T_T_const_42_177b5(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !(*__comp).__Cr_call_T_T_const_42_177b5(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).__Cr_call_T_T_const_42_177b5(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).__Cr_call_T_T_const_42_177b5(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).__Cr_call_T_T_const_42_177b5(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort_74f8(
    mut __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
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
                let a_1 = __last as *const basic_string<i8>;
                if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(a_1, __first) {
                    _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_0199(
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
                __sort4_b682(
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
                __sort5_4fca(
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
                __insertion_sort_2f29(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_5199(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_1239(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_0199(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_0199(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_0199(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_0199(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(__first, __first.offset(half_len));
        } else {
            __sort3_0199(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            && !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(__first.sub(1), __first)
        {
            __first = __partition_with_equals_on_left_7c07(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_: pair_string_ptr_bool = __partition_with_equals_on_right_df57(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs: bool = __insertion_sort_incomplete_ed75(__first, i, __comp);
            if __insertion_sort_incomplete_ed75(i.add(1), __last, __comp) {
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
        __introsort_74f8(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_16a6(
    mut __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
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
                let p_1 = __last as *const ObjectSlotKind;
                let p_2 = __first as *const ObjectSlotKind;
                if (*__comp).__Cr_call_T_T_const_42_177b5(*p_1, *p_2) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_fada(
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
                __sort4_521a(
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
                __sort5_716c(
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
                __insertion_sort_b869(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_dacc(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_c611(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_fada(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_fada(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_fada(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_fada(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectSlotKind>(
                __first,
                __first.offset(half_len),
            );
        } else {
            __sort3_fada(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !(*__comp).__Cr_call_T_T_const_42_177b5(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_4c44(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_: pair<*mut u8, bool> = __partition_with_equals_on_right_da03(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs: bool = __insertion_sort_incomplete_5b93(__first, i, __comp);
            if __insertion_sort_incomplete_5b93(i.add(1), __last, __comp) {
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
        __introsort_16a6(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[inline]
pub unsafe fn __sort_dispatch_3297(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_74f8(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_4815(
    __first: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_16a6(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_impl_a3f7(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __comp: *mut __Cr___less_9257e,
) {
    __sort_dispatch_3297(
        __Cr___unwrap_iter_T_62_94129::<*mut basic_string<i8>>(__first),
        __Cr___unwrap_iter_T_62_94129::<*mut basic_string<i8>>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_d544(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __comp: *mut __Cr___less_9257e,
) {
    __sort_dispatch_4815(
        __Cr___unwrap_iter_T_62_94129::<*mut ObjectSlotKind>(__first),
        __Cr___unwrap_iter_T_62_94129::<*mut ObjectSlotKind>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn sort___wrap_iter_string_ptr___less(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    mut __comp: __Cr___less_9257e,
) {
    __sort_impl_a3f7(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_70dc(__first: __wrap_iter<*mut u8>, __last: __wrap_iter<*mut u8>, mut __comp: __Cr___less_9257e) {
    __sort_impl_d544(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort___wrap_iter_string_ptr(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
) {
    sort___wrap_iter_string_ptr___less(__first, __last, rt::zeroed!(__Cr___less_9257e));
}

#[inline]
pub unsafe fn sort___wrap_iter_ObjectSlotKind_ptr(__first: __wrap_iter<*mut u8>, __last: __wrap_iter<*mut u8>) {
    sort_70dc(__first, __last, rt::zeroed!(__Cr___less_9257e));
}
