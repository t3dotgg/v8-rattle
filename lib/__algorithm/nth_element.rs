//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/nth_element.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185, op_ge_strong_ordering,
};
use crate::lib::__debug_utils::randomize_range::__debug_randomize_range_1164;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_cmp_T_T_200_76589, __Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter,
};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::sort::{__selection_sort_a602, __sort3_969b};

#[inline]
pub unsafe fn __nth_element_find_guard___less_ref___wrap_iter_f64_ptr(
    __i: *mut __wrap_iter<*mut f64>,
    __j: *mut __wrap_iter<*mut f64>,
    __m: __wrap_iter<*mut f64>,
    __comp: *mut __Cr___less_9257e,
) -> bool {
    // manually guard downward moving __j against __i
    loop {
        let p_1 = __i as *const __wrap_iter<*mut f64>;
        let p_2 = __wrap_iter::<*mut f64>::__Cr_op_dec_62b7f(__j) as *const __wrap_iter<*mut f64>;
        if __Cr_op_eq_T_T_bc68b::<f64>(*p_1, *p_2) {
            return false;
        }
        if (*__comp).call_f64_f64(*(*__j).op_deref(), *__m.op_deref()) {
            // found guard for downward moving __j, now use unguarded partition
            return true;
        }
    }
}

#[inline]
pub unsafe fn __nth_element_d5da(
    mut __first: __wrap_iter<*mut f64>,
    __nth: __wrap_iter<*mut f64>,
    mut __last: __wrap_iter<*mut f64>,
    __comp: *mut __Cr___less_9257e,
) {
    // _Compare is known to be a reference type
    let limit: isize = 7;
    loop {
        if __Cr_op_eq_T_T_bc68b::<f64>(__nth, __last) {
            return;
        }
        let len = __Cr_op_sub_T_T_218_cf9af::<f64>(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                let p_1 = (*__wrap_iter::<*mut f64>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref() as *const f64;
                let p_2 = __first.op_deref() as *const f64;
                if (*__comp).call_f64_f64(*p_1, *p_2) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<f64>(__first, __last);
                }
                return;
            }
            3 => {
                let mut m = __first;
                __sort3_969b(
                    __first,
                    *__wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut m),
                    *__wrap_iter::<*mut f64>::__Cr_op_dec_62b7f(&raw mut __last),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        if len <= limit {
            __selection_sort_a602(__first, __last, __comp);
            return;
        }
        // __len > __limit >= 3
        let mut m_2 = __first.__Cr_op_add_isize_const_972f5(len / 2);
        let mut lm1 = __last;
        let mut n_swaps =
            __sort3_969b(__first, m_2, *__wrap_iter::<*mut f64>::__Cr_op_dec_62b7f(&raw mut lm1), __comp) as u32;
        // *__m is median
        // partition [__first, __m) < *__m and *__m <= [__m, __last)
        // (this inhibits tossing elements equivalent to __m around unnecessarily)
        let mut i = __first;
        let mut j = lm1;
        // j points beyond range to be tested, *__lm1 is known to be <= *__m
        // The search going up is known to be guarded but the search coming down isn't.
        // Prime the downward search with a guard.
        // if *__first == *__m
        if !(*__comp).call_f64_f64(*i.op_deref(), *m_2.op_deref()) {
            // *__first == *__m, *__first doesn't go in first part
            if __nth_element_find_guard___less_ref___wrap_iter_f64_ptr(&raw mut i, &raw mut j, m_2, __comp) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<f64>(i, j);
                n_swaps = n_swaps.wrapping_add(1);
            } else {
                // *__first == *__m, *__m <= all other elements
                // Partition instead into [__first, __i) == *__first and *__first < [__i, __last)
                __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i); // __first + 1
                j = __last;
                let p_3 = __first.op_deref() as *const f64;
                let p_4 = (*__wrap_iter::<*mut f64>::__Cr_op_dec_62b7f(&raw mut j)).op_deref() as *const f64;
                if !(*__comp).call_f64_f64(*p_3, *p_4) {
                    // we need a guard if *__first == *(__last-1)
                    loop {
                        if __Cr_op_eq_T_T_bc68b::<f64>(i, j) {
                            // [__first, __last) all equivalent elements
                            return;
                        } else if (*__comp).call_f64_f64(*__first.op_deref(), *i.op_deref()) {
                            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<f64>(i, j);
                            n_swaps = n_swaps.wrapping_add(1);
                            __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i);
                            break;
                        }
                        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i);
                    }
                }
                // [__first, __i) == *__first and *__first < [__j, __last) and __j == __last - 1
                if __Cr_op_eq_T_T_bc68b::<f64>(i, j) {
                    return;
                }
                loop {
                    while !(*__comp).call_f64_f64(*__first.op_deref(), *i.op_deref()) {
                        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i);
                        rt::check!(!__Cr_op_eq_T_T_bc68b::<f64>(i, __last), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"nth_element.h:122: libc++ Hardening assertion __i != __last failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                    }
                    loop {
                        rt::check!(!__Cr_op_eq_T_T_bc68b::<f64>(j, __first), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"nth_element.h:127: libc++ Hardening assertion __j != __first failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                        __wrap_iter::<*mut f64>::__Cr_op_dec_62b7f(&raw mut j);
                        if !(*__comp).call_f64_f64(*__first.op_deref(), *j.op_deref()) {
                            break;
                        }
                    }
                    if op_ge_strong_ordering(__Cr_op_cmp_T_T_200_76589::<f64>(i, j), _CmpUnspecifiedParam { _empty: 0 })
                    {
                        break;
                    }
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<f64>(i, j);
                    n_swaps = n_swaps.wrapping_add(1);
                    __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i);
                }
                // [__first, __i) == *__first and *__first < [__i, __last)
                // The first part is sorted,
                if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    __Cr_op_cmp_T_T_200_76589::<f64>(__nth, i),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    return;
                }
                // __nth_element the second part
                // std::__nth_element<_Compare>(__i, __nth, __last, __comp);
                __first = i;
                continue;
            }
        }
        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i);
        // j points beyond range to be tested, *__lm1 is known to be <= *__m
        // if not yet partitioned...
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            __Cr_op_cmp_T_T_200_76589::<f64>(i, j),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            // known that *(__i - 1) < *__m
            loop {
                // __m still guards upward moving __i
                while (*__comp).call_f64_f64(*i.op_deref(), *m_2.op_deref()) {
                    __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i);
                    rt::check!(!__Cr_op_eq_T_T_bc68b::<f64>(i, __last), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"nth_element.h:158: libc++ Hardening assertion __i != __last failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                }
                // It is now known that a guard exists for downward moving __j
                loop {
                    rt::check!(!__Cr_op_eq_T_T_bc68b::<f64>(j, __first), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"nth_element.h:164: libc++ Hardening assertion __j != __first failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                    __wrap_iter::<*mut f64>::__Cr_op_dec_62b7f(&raw mut j);
                    if (*__comp).call_f64_f64(*j.op_deref(), *m_2.op_deref()) {
                        break;
                    }
                }
                if op_ge_strong_ordering(__Cr_op_cmp_T_T_200_76589::<f64>(i, j), _CmpUnspecifiedParam { _empty: 0 }) {
                    break;
                }
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<f64>(i, j);
                n_swaps = n_swaps.wrapping_add(1);
                // It is known that __m != __j
                // If __m just moved, follow it
                if __Cr_op_eq_T_T_bc68b::<f64>(m_2, i) {
                    m_2 = j;
                }
                __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i);
            }
        }
        // [__first, __i) < *__m and *__m <= [__i, __last)
        if !__Cr_op_eq_T_T_bc68b::<f64>(i, m_2) && (*__comp).call_f64_f64(*m_2.op_deref(), *i.op_deref()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<f64>(i, m_2);
            n_swaps = n_swaps.wrapping_add(1);
        }
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        if __Cr_op_eq_T_T_bc68b::<f64>(__nth, i) {
            return;
        }
        if n_swaps == 0 {
            // We were given a perfectly partitioned sequence.  Coincidence?
            if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                __Cr_op_cmp_T_T_200_76589::<f64>(__nth, i),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                // Check for [__first, __i) already sorted
                m_2 = __first;
                j = m_2;
                loop {
                    if __Cr_op_eq_T_T_bc68b::<f64>(*__wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut j), i) {
                        // [__first, __i) sorted
                        return;
                    }
                    if (*__comp).call_f64_f64(*j.op_deref(), *m_2.op_deref()) {
                        // not yet sorted, so sort
                        break;
                    }
                    m_2 = j;
                }
            } else {
                // Check for [__i, __last) already sorted
                m_2 = i;
                j = m_2;
                loop {
                    if __Cr_op_eq_T_T_bc68b::<f64>(*__wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut j), __last) {
                        // [__i, __last) sorted
                        return;
                    }
                    if (*__comp).call_f64_f64(*j.op_deref(), *m_2.op_deref()) {
                        // not yet sorted, so sort
                        break;
                    }
                    m_2 = j;
                }
            }
        }
        // __nth_element on range containing __nth
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            __Cr_op_cmp_T_T_200_76589::<f64>(__nth, i),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            // std::__nth_element<_Compare>(__first, __nth, __i, __comp);
            __last = i;
        } else {
            // std::__nth_element<_Compare>(__i+1, __nth, __last, __comp);
            __first = *__wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i);
        }
    }
}

#[inline]
pub unsafe fn __nth_element_impl_33da(
    __first: __wrap_iter<*mut f64>,
    mut __nth: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: *mut __Cr___less_9257e,
) {
    if __Cr_op_eq_T_T_bc68b::<f64>(__nth, __last) {
        return;
    }
    __nth_element_d5da(__first, __nth, __last, __comp);
    if !__Cr_op_eq_T_T_bc68b::<f64>(__nth, __last) {
        __debug_randomize_range_1164(*__wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __nth), __last);
    }
}

#[inline]
pub unsafe fn nth_element___wrap_iter_f64_ptr___less(
    __first: __wrap_iter<*mut f64>,
    __nth: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    mut __comp: __Cr___less_9257e,
) {
    __nth_element_impl_33da(__first, __nth, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn nth_element___wrap_iter_f64_ptr(
    __first: __wrap_iter<*mut f64>,
    __nth: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
) {
    nth_element___wrap_iter_f64_ptr___less(__first, __nth, __last, rt::zeroed!(__Cr___less_9257e));
}
