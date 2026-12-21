//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/nth_element.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/transform.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm;
use crate::lib::algorithm::{
    IterOpsClassicAlgPolicy, LessVoid, __copy_impl, __in_out_result, __move_backward_impl, __sort3, __unwrap_iter_2,
    __unwrap_iter_impl,
};
use crate::lib::compare::{CmpUnspecifiedParam, ge, lt_strong_ordering_2};
use crate::lib::debug_utils::__debug_randomize_range;
use crate::lib::functional::__identity;
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, cmp, eq_wrap_iter, sub_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::type_traits::{__invoke, __invoke_identity, __invoke_void};
use crate::lib::vector::vector;
use crate::test_::benchmarks::cpp::copies::lib::type_traits::__invoke_i8;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;
use rt::{Place as _, Ptr, Text as _};

impl __copy_impl {
    #[inline]
    pub unsafe fn call_benchmark_reporter_run(
        self,
        mut __first: Ptr<BenchmarkReporterRun>,
        __last: Ptr<BenchmarkReporterRun>,
        mut __result: Ptr<BenchmarkReporterRun>,
    ) -> __in_out_result<Ptr<BenchmarkReporterRun>, Ptr<BenchmarkReporterRun>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<BenchmarkReporterRun>, Ptr<BenchmarkReporterRun>> { __in: __first, __out: __result }
    }
}

#[inline]
pub unsafe fn __count_if(
    __first: __wrap_iter<Ptr<BenchmarkReporterRun>>,
    __last: __wrap_iter<Ptr<BenchmarkReporterRun>>,
    __pred: impl Fn(Ptr<BenchmarkReporterRun>) -> bool + Copy,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !eq_wrap_iter(__first, __last) {
        if __invoke(__pred, __invoke_identity(__proj, __first.deref())) {
            counter = counter.wrapping_add(1);
        }
        __first.inc();
    }
    counter
}

#[inline]
pub unsafe fn __equal_iter_impl(
    mut __first1: Ptr<i8>,
    __last1: Ptr<i8>,
    mut __first2: Ptr<i8>,
    __pred: impl Fn(i8, i8) -> bool + Copy,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_i8(__pred, *__invoke_identity(__proj1, __first1), *__invoke_identity(__proj2, __first2)) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn equal(
    __first1: __wrap_iter<Ptr<i8>>,
    __last1: __wrap_iter<Ptr<i8>>,
    __first2: __wrap_iter<Ptr<i8>>,
    __pred: impl Fn(i8, i8) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__first2),
        __pred,
        proj,
        proj,
    )
}

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n(
    __first: back_insert_iterator<vector<usize, allocator<usize>>>,
    mut __n: i32,
    __value: Ptr<usize>,
) -> back_insert_iterator<vector<usize, allocator<usize>>> {
    while __n > 0 {
        __first.deref().assign_copy_usize(*__value);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __min_element(
    mut __first: __wrap_iter<Ptr<f64>>,
    __last: __wrap_iter<Ptr<f64>>,
    __comp: LessVoid,
    __proj: __identity,
) -> __wrap_iter<Ptr<f64>> {
    if eq_wrap_iter(__first, __last) {
        return __first;
    }
    let i = __first;
    while !eq_wrap_iter(*i.inc(), __last) {
        if __invoke_void(__comp, *__invoke_identity(__proj, i.deref()), *__invoke_identity(__proj, __first.deref())) {
            __first = i;
        }
    }
    __first
}

impl __move_backward_impl {
    #[inline]
    pub unsafe fn call_benchmark_reporter_run(
        self,
        __first: Ptr<BenchmarkReporterRun>,
        __last: Ptr<BenchmarkReporterRun>,
        mut __result: Ptr<BenchmarkReporterRun>,
    ) -> __in_out_result<Ptr<BenchmarkReporterRun>, Ptr<BenchmarkReporterRun>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<BenchmarkReporterRun>, Ptr<BenchmarkReporterRun>> {
            __in: original_last_iter,
            __out: __result,
        }
    }
}

#[inline]
pub unsafe fn __nth_element_find_guard(
    __i: Ptr<__wrap_iter<Ptr<f64>>>,
    __j: Ptr<__wrap_iter<Ptr<f64>>>,
    __m: __wrap_iter<Ptr<f64>>,
    __comp: Ptr<LessVoid>,
) -> bool {
    // manually guard downward moving __j against __i
    loop {
        let p = __j.dec();
        if eq_wrap_iter(*__i, *p) {
            return false;
        }
        if __comp.call_f64_f64(*(*__j).deref(), *__m.deref()) {
            // found guard for downward moving __j, now use unguarded partition
            return true;
        }
    }
}

#[inline]
pub unsafe fn __nth_element(
    mut __first: __wrap_iter<Ptr<f64>>,
    __nth: __wrap_iter<Ptr<f64>>,
    mut __last: __wrap_iter<Ptr<f64>>,
    __comp: Ptr<LessVoid>,
) {
    // _Compare is known to be a reference type
    let limit: isize = 7;
    loop {
        if eq_wrap_iter(__nth, __last) {
            return;
        }
        let len = sub_wrap_iter(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                let p = (*__last.dec()).deref();
                let p_2 = __first.deref();
                if __comp.call_f64_f64(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                let mut m = __first;
                __sort3(__first, *m.inc(), *__last.dec(), __comp);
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
        let lm1 = __last;
        let mut n_swaps = __sort3(__first, m, *lm1.dec(), __comp) as u32;
        // *__m is median
        // partition [__first, __m) < *__m and *__m <= [__m, __last)
        // (this inhibits tossing elements equivalent to __m around unnecessarily)
        let mut i = __first;
        let mut j = lm1;
        // j points beyond range to be tested, *__lm1 is known to be <= *__m
        // The search going up is known to be guarded but the search coming down isn't.
        // Prime the downward search with a guard.
        // if *__first == *__m
        if !__comp.call_f64_f64(*i.deref(), *m.deref()) {
            // *__first == *__m, *__first doesn't go in first part
            if __nth_element_find_guard(i.p(), j.p(), m, __comp) {
                IterOpsClassicAlgPolicy::iter_swap(i, j);
                n_swaps = n_swaps.wrapping_add(1);
            } else {
                // *__first == *__m, *__m <= all other elements
                // Partition instead into [__first, __i) == *__first and *__first < [__i, __last)
                i.inc(); // __first + 1
                j = __last;
                let p = __first.deref();
                let p_2 = (*j.dec()).deref();
                if !__comp.call_f64_f64(*p, *p_2) {
                    // we need a guard if *__first == *(__last-1)
                    loop {
                        if eq_wrap_iter(i, j) {
                            // [__first, __last) all equivalent elements
                            return;
                        } else if __comp.call_f64_f64(*__first.deref(), *i.deref()) {
                            IterOpsClassicAlgPolicy::iter_swap(i, j);
                            n_swaps = n_swaps.wrapping_add(1);
                            i.inc();
                            break;
                        }
                        i.inc();
                    }
                }
                // [__first, __i) == *__first and *__first < [__j, __last) and __j == __last - 1
                if eq_wrap_iter(i, j) {
                    return;
                }
                loop {
                    while !__comp.call_f64_f64(*__first.deref(), *i.deref()) {
                        i.inc();
                        rt::check!(!eq_wrap_iter(i, __last), __libcpp_verbose_abort(c"%s".as_ptr(), c"nth_element.h:122: libc++ Hardening assertion __i != __last failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                    }
                    loop {
                        rt::check!(!eq_wrap_iter(j, __first), __libcpp_verbose_abort(c"%s".as_ptr(), c"nth_element.h:127: libc++ Hardening assertion __j != __first failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                        j.dec();
                        if !__comp.call_f64_f64(*__first.deref(), *j.deref()) {
                            break;
                        }
                    }
                    if ge(cmp(i, j), CmpUnspecifiedParam { _empty: 0 }) {
                        break;
                    }
                    IterOpsClassicAlgPolicy::iter_swap(i, j);
                    n_swaps = n_swaps.wrapping_add(1);
                    i.inc();
                }
                // [__first, __i) == *__first and *__first < [__i, __last)
                // The first part is sorted,
                if lt_strong_ordering_2(cmp(__nth, i), CmpUnspecifiedParam { _empty: 0 }) {
                    return;
                }
                // __nth_element the second part
                // std::__nth_element<_Compare>(__i, __nth, __last, __comp);
                __first = i;
                continue;
            }
        }
        i.inc();
        // j points beyond range to be tested, *__lm1 is known to be <= *__m
        // if not yet partitioned...
        if lt_strong_ordering_2(cmp(i, j), CmpUnspecifiedParam { _empty: 0 }) {
            // known that *(__i - 1) < *__m
            loop {
                // __m still guards upward moving __i
                while __comp.call_f64_f64(*i.deref(), *m.deref()) {
                    i.inc();
                    rt::check!(!eq_wrap_iter(i, __last), __libcpp_verbose_abort(c"%s".as_ptr(), c"nth_element.h:158: libc++ Hardening assertion __i != __last failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                }
                // It is now known that a guard exists for downward moving __j
                loop {
                    rt::check!(!eq_wrap_iter(j, __first), __libcpp_verbose_abort(c"%s".as_ptr(), c"nth_element.h:164: libc++ Hardening assertion __j != __first failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                    j.dec();
                    if __comp.call_f64_f64(*j.deref(), *m.deref()) {
                        break;
                    }
                }
                if ge(cmp(i, j), CmpUnspecifiedParam { _empty: 0 }) {
                    break;
                }
                IterOpsClassicAlgPolicy::iter_swap(i, j);
                n_swaps = n_swaps.wrapping_add(1);
                // It is known that __m != __j
                // If __m just moved, follow it
                if eq_wrap_iter(m, i) {
                    m = j;
                }
                i.inc();
            }
        }
        // [__first, __i) < *__m and *__m <= [__i, __last)
        if !eq_wrap_iter(i, m) && __comp.call_f64_f64(*m.deref(), *i.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(i, m);
            n_swaps = n_swaps.wrapping_add(1);
        }
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        if eq_wrap_iter(__nth, i) {
            return;
        }
        if n_swaps == 0 {
            // We were given a perfectly partitioned sequence.  Coincidence?
            if lt_strong_ordering_2(cmp(__nth, i), CmpUnspecifiedParam { _empty: 0 }) {
                // Check for [__first, __i) already sorted
                m = __first;
                j = m;
                loop {
                    if eq_wrap_iter(*j.inc(), i) {
                        // [__first, __i) sorted
                        return;
                    }
                    if __comp.call_f64_f64(*j.deref(), *m.deref()) {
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
                    if eq_wrap_iter(*j.inc(), __last) {
                        // [__i, __last) sorted
                        return;
                    }
                    if __comp.call_f64_f64(*j.deref(), *m.deref()) {
                        // not yet sorted, so sort
                        break;
                    }
                    m = j;
                }
            }
        }
        // __nth_element on range containing __nth
        if lt_strong_ordering_2(cmp(__nth, i), CmpUnspecifiedParam { _empty: 0 }) {
            // std::__nth_element<_Compare>(__first, __nth, __i, __comp);
            __last = i;
        } else {
            // std::__nth_element<_Compare>(__i+1, __nth, __last, __comp);
            __first = *i.inc();
        }
    }
}

#[inline]
pub unsafe fn __nth_element_impl(
    __first: __wrap_iter<Ptr<f64>>,
    __nth: __wrap_iter<Ptr<f64>>,
    __last: __wrap_iter<Ptr<f64>>,
    __comp: Ptr<LessVoid>,
) {
    if eq_wrap_iter(__nth, __last) {
        return;
    }
    __nth_element(__first, __nth, __last, __comp);
    if !eq_wrap_iter(__nth, __last) {
        __debug_randomize_range(*__nth.inc(), __last);
    }
}

#[inline]
pub unsafe fn nth_element_with_comp(
    __first: __wrap_iter<Ptr<f64>>,
    __nth: __wrap_iter<Ptr<f64>>,
    __last: __wrap_iter<Ptr<f64>>,
    mut __comp: LessVoid,
) {
    __nth_element_impl(__first, __nth, __last, __comp.p());
}

#[inline]
pub unsafe fn nth_element(__first: __wrap_iter<Ptr<f64>>, __nth: __wrap_iter<Ptr<f64>>, __last: __wrap_iter<Ptr<f64>>) {
    nth_element_with_comp(__first, __nth, __last, rt::zeroed!(LessVoid));
}

/// Ensures that __c(*__x, *__y) is true by swapping *__x and *__y if necessary.
#[inline]
pub unsafe fn __cond_swap(__x: __wrap_iter<Ptr<f64>>, __y: __wrap_iter<Ptr<f64>>, __c: LessVoid) -> bool {
    // Note: this function behaves correctly even with proxy iterators (because it relies on `value_type`).
    let r = __c.call_f64_f64(*__x.deref(), *__y.deref());
    let tmp: f64 = if r { *__x.deref() } else { *__y.deref() };
    *__y.deref().m() = if r { *__y.deref() } else { *__x.deref() };
    *__x.deref().m() = tmp;
    !r
}

/// Ensures that *__x, *__y and *__z are ordered according to the comparator __c,
/// under the assumption that *__y and *__z are already ordered.
#[inline]
pub unsafe fn __partially_sorted_swap(
    __x: __wrap_iter<Ptr<f64>>,
    __y: __wrap_iter<Ptr<f64>>,
    __z: __wrap_iter<Ptr<f64>>,
    __c: Ptr<LessVoid>,
) -> bool {
    // Note: this function behaves correctly even with proxy iterators (because it relies on `value_type`).
    let r1 = __c.call_f64_f64(*__z.deref(), *__x.deref());
    let tmp: f64 = if r1 { *__z.deref() } else { *__x.deref() };
    *__z.deref().m() = if r1 { *__x.deref() } else { *__z.deref() };
    let r2 = __c.call_f64_f64(tmp, *__y.deref());
    *__x.deref().m() = if r2 { *__x.deref() } else { *__y.deref() };
    *__y.deref().m() = if r2 { *__y.deref() } else { tmp };
    !r1 || !r2
}

/// Assumes size > 0
#[inline]
pub unsafe fn __selection_sort(__first: __wrap_iter<Ptr<f64>>, __last: __wrap_iter<Ptr<f64>>, __comp: Ptr<LessVoid>) {
    let lm1 = __last;
    lm1.dec();
    while !eq_wrap_iter(__first, lm1) {
        let i = algorithm::__min_element(__first, __last, *__comp);
        if !eq_wrap_iter(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap(__first, i);
        }
        __first.inc();
    }
}

#[inline]
pub unsafe fn transform(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __result: __wrap_iter<Ptr<i8>>,
    __op: impl Fn(i8) -> i8 + Copy,
) -> __wrap_iter<Ptr<i8>> {
    while !eq_wrap_iter(__first, __last) {
        *__result.deref().m() = __op(*__first.deref());
        __first.inc();
        __result.inc();
    }
    __result
}
