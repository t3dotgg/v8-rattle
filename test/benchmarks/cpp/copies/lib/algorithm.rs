// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/max_element.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/nth_element.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/transform.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm;
use crate::lib::algorithm::{IterOpsClassicAlgPolicy, LessVoid, __sort3, __unwrap_iter_2, __unwrap_iter_impl};
use crate::lib::compare::{CmpUnspecifiedParam, ge, lt_strong_ordering_2};
use crate::lib::debug_utils::__debug_randomize_range;
use crate::lib::functional::__identity;
use crate::lib::iterator::{
    __wrap_iter, back_insert_iterator, cmp_ptr, eq_wrap_iter, eq_wrap_iter_wrap_iter, sub_wrap_iter_ptr_ptr,
};
use crate::lib::memory::{__assume_valid_range, allocator};
use crate::lib::type_traits::__invoke_identity;
use crate::lib::vector::vector;
use crate::test_::benchmarks::cpp::copies::lib::type_traits::{__invoke_benchmark_reporter_run, __invoke_i8, __invoke_void};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;

#[inline]
pub unsafe fn __count_if(
    mut __first: __wrap_iter<*const BenchmarkReporterRun>,
    __last: __wrap_iter<*const BenchmarkReporterRun>,
    __pred: impl Fn(*const BenchmarkReporterRun) -> bool + Copy,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !eq_wrap_iter_wrap_iter::<BenchmarkReporterRun>(__first, __last) {
        if __invoke_benchmark_reporter_run(
            __pred,
            __invoke_identity::<*const BenchmarkReporterRun>(__proj, __first.deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter::<*const BenchmarkReporterRun>::inc(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if(
    __first: __wrap_iter<*const BenchmarkReporterRun>,
    __last: __wrap_iter<*const BenchmarkReporterRun>,
    __pred: impl Fn(*const BenchmarkReporterRun) -> bool + Copy,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn __equal_iter_impl(
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *const i8,
    __pred: impl Fn(i8, i8) -> bool + Copy,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_i8(
            __pred,
            *__invoke_identity::<*const i8>(__proj1, __first1),
            *__invoke_identity::<*const i8>(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn equal(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: __wrap_iter<*const i8>,
    __pred: impl Fn(i8, i8) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl(
        __unwrap_iter_2::<__wrap_iter<*const i8>, *const i8, __unwrap_iter_impl<__wrap_iter<*const i8>>>(__first1),
        __unwrap_iter_2::<__wrap_iter<*const i8>, *const i8, __unwrap_iter_impl<__wrap_iter<*const i8>>>(__last1),
        __unwrap_iter_2::<__wrap_iter<*const i8>, *const i8, __unwrap_iter_impl<__wrap_iter<*const i8>>>(__first2),
        __pred,
        proj,
        proj,
    )
}

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n(
    mut __first: back_insert_iterator<vector<usize, allocator<usize>>>,
    mut __n: i32,
    __value: *const usize,
) -> back_insert_iterator<vector<usize, allocator<usize>>> {
    while __n > 0 {
        back_insert_iterator::<vector<usize, allocator<usize>>>::assign_copy_usize(
            back_insert_iterator::<vector<usize, allocator<usize>>>::deref(&raw mut __first),
            *__value,
        );
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __find_if(
    mut __first: __wrap_iter<*const BenchmarkReporterRun>,
    mut __last: __wrap_iter<*const BenchmarkReporterRun>,
    __pred: impl Fn(*const BenchmarkReporterRun) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*const BenchmarkReporterRun> {
    __assume_valid_range::<*const BenchmarkReporterRun>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter::<BenchmarkReporterRun>(__first, __last) {
        if __invoke_benchmark_reporter_run(
            __pred,
            __invoke_identity::<*const BenchmarkReporterRun>(__proj, __first.deref()),
        ) {
            break;
        }
        __wrap_iter::<*const BenchmarkReporterRun>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn find_if(
    __first: __wrap_iter<*const BenchmarkReporterRun>,
    __last: __wrap_iter<*const BenchmarkReporterRun>,
    __pred: impl Fn(*const BenchmarkReporterRun) -> bool + Copy,
) -> __wrap_iter<*const BenchmarkReporterRun> {
    __find_if(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __max_element(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: LessVoid,
) -> __wrap_iter<*mut f64> {
    if !eq_wrap_iter::<f64>(__first, __last) {
        let mut i = __first;
        while !eq_wrap_iter::<f64>(*__wrap_iter::<*mut f64>::inc(&raw mut i), __last) {
            if __comp.call_f64_f64(*__first.deref(), *i.deref()) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: LessVoid,
    __proj: __identity,
) -> __wrap_iter<*mut f64> {
    if eq_wrap_iter::<f64>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !eq_wrap_iter::<f64>(*__wrap_iter::<*mut f64>::inc(&raw mut i), __last) {
        if __invoke_void(
            __comp,
            *__invoke_identity::<*mut f64>(__proj, i.deref()),
            *__invoke_identity::<*mut f64>(__proj, __first.deref()),
        ) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __nth_element_find_guard(
    __i: *mut __wrap_iter<*mut f64>,
    __j: *mut __wrap_iter<*mut f64>,
    __m: __wrap_iter<*mut f64>,
    __comp: *mut LessVoid,
) -> bool {
    // manually guard downward moving __j against __i
    loop {
        let p = __i as *const __wrap_iter<*mut f64>;
        let p_2 = __wrap_iter::<*mut f64>::dec(__j) as *const __wrap_iter<*mut f64>;
        if eq_wrap_iter::<f64>(*p, *p_2) {
            return false;
        }
        if (*__comp).call_f64_f64(*(*__j).deref(), *__m.deref()) {
            // found guard for downward moving __j, now use unguarded partition
            return true;
        }
    }
}

#[inline]
pub unsafe fn __nth_element(
    mut __first: __wrap_iter<*mut f64>,
    __nth: __wrap_iter<*mut f64>,
    mut __last: __wrap_iter<*mut f64>,
    __comp: *mut LessVoid,
) {
    // _Compare is known to be a reference type
    let limit: isize = 7;
    loop {
        if eq_wrap_iter::<f64>(__nth, __last) {
            return;
        }
        let len = sub_wrap_iter_ptr_ptr::<f64>(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                let p = (*__wrap_iter::<*mut f64>::dec(&raw mut __last)).deref() as *const f64;
                let p_2 = __first.deref() as *const f64;
                if (*__comp).call_f64_f64(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut f64>>(__first, __last);
                }
                return;
            }
            3 => {
                let mut m = __first;
                __sort3::<__wrap_iter<*mut f64>, LessVoid>(
                    __first,
                    *__wrap_iter::<*mut f64>::inc(&raw mut m),
                    *__wrap_iter::<*mut f64>::dec(&raw mut __last),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        if len <= limit {
            __selection_sort(__first, __last, __comp);
            return;
        }
        // __len > __limit >= 3
        let mut m = __first.add(len / 2);
        let mut lm1 = __last;
        let mut n_swaps =
            __sort3::<__wrap_iter<*mut f64>, LessVoid>(__first, m, *__wrap_iter::<*mut f64>::dec(&raw mut lm1), __comp)
                as u32;
        // *__m is median
        // partition [__first, __m) < *__m and *__m <= [__m, __last)
        // (this inhibits tossing elements equivalent to __m around unnecessarily)
        let mut i = __first;
        let mut j = lm1;
        // j points beyond range to be tested, *__lm1 is known to be <= *__m
        // The search going up is known to be guarded but the search coming down isn't.
        // Prime the downward search with a guard.
        // if *__first == *__m
        if !(*__comp).call_f64_f64(*i.deref(), *m.deref()) {
            // *__first == *__m, *__first doesn't go in first part
            if __nth_element_find_guard(&raw mut i, &raw mut j, m, __comp) {
                IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut f64>>(i, j);
                n_swaps = n_swaps.wrapping_add(1);
            } else {
                // *__first == *__m, *__m <= all other elements
                // Partition instead into [__first, __i) == *__first and *__first < [__i, __last)
                __wrap_iter::<*mut f64>::inc(&raw mut i); // __first + 1
                j = __last;
                let p = __first.deref() as *const f64;
                let p_2 = (*__wrap_iter::<*mut f64>::dec(&raw mut j)).deref() as *const f64;
                if !(*__comp).call_f64_f64(*p, *p_2) {
                    // we need a guard if *__first == *(__last-1)
                    loop {
                        if eq_wrap_iter::<f64>(i, j) {
                            // [__first, __last) all equivalent elements
                            return;
                        } else if (*__comp).call_f64_f64(*__first.deref(), *i.deref()) {
                            IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut f64>>(i, j);
                            n_swaps = n_swaps.wrapping_add(1);
                            __wrap_iter::<*mut f64>::inc(&raw mut i);
                            break;
                        }
                        __wrap_iter::<*mut f64>::inc(&raw mut i);
                    }
                }
                // [__first, __i) == *__first and *__first < [__j, __last) and __j == __last - 1
                if eq_wrap_iter::<f64>(i, j) {
                    return;
                }
                loop {
                    while !(*__comp).call_f64_f64(*__first.deref(), *i.deref()) {
                        __wrap_iter::<*mut f64>::inc(&raw mut i);
                        rt::check!(!eq_wrap_iter::<f64>(i, __last), __libcpp_verbose_abort(c"%s".as_ptr(), c"nth_element.h:122: libc++ Hardening assertion __i != __last failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                    }
                    loop {
                        rt::check!(!eq_wrap_iter::<f64>(j, __first), __libcpp_verbose_abort(c"%s".as_ptr(), c"nth_element.h:127: libc++ Hardening assertion __j != __first failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                        __wrap_iter::<*mut f64>::dec(&raw mut j);
                        if !(*__comp).call_f64_f64(*__first.deref(), *j.deref()) {
                            break;
                        }
                    }
                    if ge(cmp_ptr::<f64>(i, j), CmpUnspecifiedParam { _empty: 0 }) {
                        break;
                    }
                    IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut f64>>(i, j);
                    n_swaps = n_swaps.wrapping_add(1);
                    __wrap_iter::<*mut f64>::inc(&raw mut i);
                }
                // [__first, __i) == *__first and *__first < [__i, __last)
                // The first part is sorted,
                if lt_strong_ordering_2(cmp_ptr::<f64>(__nth, i), CmpUnspecifiedParam { _empty: 0 }) {
                    return;
                }
                // __nth_element the second part
                // std::__nth_element<_Compare>(__i, __nth, __last, __comp);
                __first = i;
                continue;
            }
        }
        __wrap_iter::<*mut f64>::inc(&raw mut i);
        // j points beyond range to be tested, *__lm1 is known to be <= *__m
        // if not yet partitioned...
        if lt_strong_ordering_2(cmp_ptr::<f64>(i, j), CmpUnspecifiedParam { _empty: 0 }) {
            // known that *(__i - 1) < *__m
            loop {
                // __m still guards upward moving __i
                while (*__comp).call_f64_f64(*i.deref(), *m.deref()) {
                    __wrap_iter::<*mut f64>::inc(&raw mut i);
                    rt::check!(!eq_wrap_iter::<f64>(i, __last), __libcpp_verbose_abort(c"%s".as_ptr(), c"nth_element.h:158: libc++ Hardening assertion __i != __last failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                }
                // It is now known that a guard exists for downward moving __j
                loop {
                    rt::check!(!eq_wrap_iter::<f64>(j, __first), __libcpp_verbose_abort(c"%s".as_ptr(), c"nth_element.h:164: libc++ Hardening assertion __j != __first failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                    __wrap_iter::<*mut f64>::dec(&raw mut j);
                    if (*__comp).call_f64_f64(*j.deref(), *m.deref()) {
                        break;
                    }
                }
                if ge(cmp_ptr::<f64>(i, j), CmpUnspecifiedParam { _empty: 0 }) {
                    break;
                }
                IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut f64>>(i, j);
                n_swaps = n_swaps.wrapping_add(1);
                // It is known that __m != __j
                // If __m just moved, follow it
                if eq_wrap_iter::<f64>(m, i) {
                    m = j;
                }
                __wrap_iter::<*mut f64>::inc(&raw mut i);
            }
        }
        // [__first, __i) < *__m and *__m <= [__i, __last)
        if !eq_wrap_iter::<f64>(i, m) && (*__comp).call_f64_f64(*m.deref(), *i.deref()) {
            IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut f64>>(i, m);
            n_swaps = n_swaps.wrapping_add(1);
        }
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        if eq_wrap_iter::<f64>(__nth, i) {
            return;
        }
        if n_swaps == 0 {
            // We were given a perfectly partitioned sequence.  Coincidence?
            if lt_strong_ordering_2(cmp_ptr::<f64>(__nth, i), CmpUnspecifiedParam { _empty: 0 }) {
                // Check for [__first, __i) already sorted
                m = __first;
                j = m;
                loop {
                    if eq_wrap_iter::<f64>(*__wrap_iter::<*mut f64>::inc(&raw mut j), i) {
                        // [__first, __i) sorted
                        return;
                    }
                    if (*__comp).call_f64_f64(*j.deref(), *m.deref()) {
                        // not yet sorted, so sort
                        break;
                    }
                    m = j;
                }
            } else {
                // Check for [__i, __last) already sorted
                m = i;
                j = m;
                loop {
                    if eq_wrap_iter::<f64>(*__wrap_iter::<*mut f64>::inc(&raw mut j), __last) {
                        // [__i, __last) sorted
                        return;
                    }
                    if (*__comp).call_f64_f64(*j.deref(), *m.deref()) {
                        // not yet sorted, so sort
                        break;
                    }
                    m = j;
                }
            }
        }
        // __nth_element on range containing __nth
        if lt_strong_ordering_2(cmp_ptr::<f64>(__nth, i), CmpUnspecifiedParam { _empty: 0 }) {
            // std::__nth_element<_Compare>(__first, __nth, __i, __comp);
            __last = i;
        } else {
            // std::__nth_element<_Compare>(__i+1, __nth, __last, __comp);
            __first = *__wrap_iter::<*mut f64>::inc(&raw mut i);
        }
    }
}

#[inline]
pub unsafe fn __nth_element_impl(
    __first: __wrap_iter<*mut f64>,
    mut __nth: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: *mut LessVoid,
) {
    if eq_wrap_iter::<f64>(__nth, __last) {
        return;
    }
    __nth_element(__first, __nth, __last, __comp);
    if !eq_wrap_iter::<f64>(__nth, __last) {
        __debug_randomize_range(*__wrap_iter::<*mut f64>::inc(&raw mut __nth), __last);
    }
}

#[inline]
pub unsafe fn nth_element_with_comp(
    __first: __wrap_iter<*mut f64>,
    __nth: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    mut __comp: LessVoid,
) {
    __nth_element_impl(__first, __nth, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn nth_element(__first: __wrap_iter<*mut f64>, __nth: __wrap_iter<*mut f64>, __last: __wrap_iter<*mut f64>) {
    nth_element_with_comp(__first, __nth, __last, rt::zeroed!(LessVoid));
}

/// Ensures that __c(*__x, *__y) is true by swapping *__x and *__y if necessary.
#[inline]
pub unsafe fn __cond_swap(__x: __wrap_iter<*mut f64>, __y: __wrap_iter<*mut f64>, __c: LessVoid) -> bool {
    // Note: this function behaves correctly even with proxy iterators (because it relies on `value_type`).
    let r = __c.call_f64_f64(*__x.deref(), *__y.deref());
    let tmp: f64 = if r { *__x.deref() } else { *__y.deref() };
    *__y.deref() = if r { *__y.deref() } else { *__x.deref() };
    *__x.deref() = tmp;
    !r
}

/// Ensures that *__x, *__y and *__z are ordered according to the comparator __c,
/// under the assumption that *__y and *__z are already ordered.
#[inline]
pub unsafe fn __partially_sorted_swap(
    __x: __wrap_iter<*mut f64>,
    __y: __wrap_iter<*mut f64>,
    __z: __wrap_iter<*mut f64>,
    __c: *mut LessVoid,
) -> bool {
    // Note: this function behaves correctly even with proxy iterators (because it relies on `value_type`).
    let r1 = (*__c).call_f64_f64(*__z.deref(), *__x.deref());
    let tmp: f64 = if r1 { *__z.deref() } else { *__x.deref() };
    *__z.deref() = if r1 { *__x.deref() } else { *__z.deref() };
    let r2 = (*__c).call_f64_f64(tmp, *__y.deref());
    *__x.deref() = if r2 { *__x.deref() } else { *__y.deref() };
    *__y.deref() = if r2 { *__y.deref() } else { tmp };
    !r1 || !r2
}

/// Assumes size > 0
#[inline]
pub unsafe fn __selection_sort(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: *mut LessVoid,
) {
    let mut lm1 = __last;
    __wrap_iter::<*mut f64>::dec(&raw mut lm1);
    while !eq_wrap_iter::<f64>(__first, lm1) {
        let i = algorithm::__min_element::<__wrap_iter<*mut f64>>(__first, __last, *__comp);
        if !eq_wrap_iter::<f64>(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut f64>>(__first, i);
        }
        __wrap_iter::<*mut f64>::inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn transform(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: impl Fn(i8) -> i8 + Copy,
) -> __wrap_iter<*mut i8> {
    while !eq_wrap_iter::<i8>(__first, __last) {
        *__result.deref() = __op(*__first.deref());
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
        __wrap_iter::<*mut i8>::inc(&raw mut __result);
    }
    __result
}
