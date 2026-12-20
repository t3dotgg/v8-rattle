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
// From third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/for_each.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/lexicographical_compare_three_way.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/make_heap.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/partition.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/remove.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::lib::algorithm;
use crate::lib::algorithm::{
    FindGenericClosure, IterOpsClassicAlgPolicy, __any_of_str_wrap_iter_2, __buffered_inplace_merge, __equal_to,
    __half_positive, __in_out_result, __invert, __make_heap, __move_impl, __partial_sort, __rewrap_iter,
    __rewrap_range, __rotate, __sort_heap_ptr_2, __unwrap_iter, __unwrap_iter_2, __unwrap_iter_impl, __unwrap_range,
    find_wrap_iter_2, lower_bound_with_comp,
};
use crate::lib::bit::__bit_log2;
use crate::lib::compare::{Closure, CmpUnspecifiedParam, eq_strong_ordering_2, strong_ordering};
use crate::lib::functional::__identity;
use crate::lib::iterator::{
    __wrap_iter, bidirectional_iterator_tag, eq_wrap_iter, eq_wrap_iter_wrap_iter, ne_wrap_iter,
    random_access_iterator_tag, reverse_iterator, sub_wrap_iter,
};
use crate::lib::memory::{__construct_at, __destruct_n, unique_ptr_2};
use crate::lib::string::{eq, string};
use crate::lib::type_traits::{
    __invoke_equal_to, __invoke_fn_ref, __invoke_identity, __invoke_run_closure, __to_unsigned_like,
};
use crate::lib::utility::{make_pair, pair};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Environment, TestInfo};
use crate::third_party::googletest::src::googletest::src::gtest::TestSuiteRunClosure;
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;

#[inline]
pub unsafe fn any_of(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: impl Fn(i8) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_str_wrap_iter_2(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters(
    __first: *mut Global<Context>,
    __last: *mut Global<Context>,
    __out_first: *mut Global<Context>,
) -> __in_out_result<*mut Global<Context>, *mut Global<Context>> {
    let range = __unwrap_range::<*mut Global<Context>>(__first, __last);
    let result = rt::zeroed!(__move_impl).call_context(
        range.first,
        range.second,
        __unwrap_iter::<*mut Global<Context>>(__out_first),
    );
    __in_out_result::<*mut Global<Context>, *mut Global<Context>> {
        __in: __rewrap_range::<*mut Global<Context>, *mut Global<Context>, __unwrap_iter_impl<*mut Global<Context>>>(
            __first,
            result.__in,
        ),
        __out: __rewrap_iter::<*mut Global<Context>, *mut Global<Context>, __unwrap_iter_impl<*mut Global<Context>>>(
            __out_first,
            result.__out,
        ),
    }
}

impl FindGenericClosure<*const string, string> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const string) -> bool { eq(__val, (*this).__value) }
}

#[inline]
pub unsafe fn __for_each(
    mut __first: reverse_iterator<__wrap_iter<*mut *mut Environment>>,
    __last: reverse_iterator<__wrap_iter<*mut *mut Environment>>,
    __func: *mut Option<unsafe fn(*mut Environment)>,
    __proj: *mut __identity,
) -> reverse_iterator<__wrap_iter<*mut *mut Environment>> {
    while ne_wrap_iter::<*mut *mut Environment>(__first, __last) {
        __invoke_fn_ref::<Environment>(*__func, *__invoke_identity::<*mut *mut Environment>(*__proj, __first.deref()));
        reverse_iterator::<__wrap_iter<*mut *mut Environment>>::inc_2(&raw mut __first);
    }
    __first
}

impl __invert<*mut TestSuiteRunClosure> {
    #[inline]
    pub unsafe fn call_test_info(this: *mut Self, __x: *mut TestInfo, __y: *mut TestInfo) -> bool {
        TestSuiteRunClosure::call((*this).__p, __y, __x)
    }
}

pub unsafe fn __half_inplace_merge(
    mut __first1: *mut *mut TestInfo,
    __last1: *mut *mut TestInfo,
    mut __first2: __wrap_iter<*mut *mut TestInfo>,
    __last2: __wrap_iter<*mut *mut TestInfo>,
    mut __result: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuiteRunClosure,
) {
    while __first1 != __last1 {
        if eq_wrap_iter::<*mut TestInfo>(__first2, __last2) {
            algorithm::__move::<*mut *mut TestInfo, __wrap_iter<*mut *mut TestInfo>>(__first1, __last1, __result);
            return;
        }
        if TestSuiteRunClosure::call(__comp, *__first2.deref(), *__first1) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first2);
            __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __first2);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<*mut TestInfo>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __inplace_merge(
    mut __first: __wrap_iter<*mut *mut TestInfo>,
    mut __middle: __wrap_iter<*mut *mut TestInfo>,
    mut __last: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuiteRunClosure,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut *mut TestInfo,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge::<*mut TestInfo, TestSuiteRunClosure>(
                __first, __middle, __last, __comp, __len1, __len2, __buff,
            );
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if TestSuiteRunClosure::call(__comp, *__middle.deref(), *__first.deref()) {
                break;
            }
            __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __first);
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
        let mut m1: __wrap_iter<*mut *mut TestInfo>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut *mut TestInfo>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut *mut TestInfo>>(&raw mut m2, len21);
            m1 = __upper_bound(__first, __middle, m2.deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut *mut TestInfo>>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut *mut TestInfo>>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut *mut TestInfo>>(&raw mut m1, len11);
            m2 = lower_bound_with_comp::<__wrap_iter<*mut *mut TestInfo>, *mut TestInfo, TestSuiteRunClosure>(
                __middle,
                __last,
                m1.deref(),
                *__comp,
            );
            len21 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut *mut TestInfo>>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate::<*mut TestInfo>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

/// Fast path for random access iterators which computes the number of loop iterations up-front and
/// then skips the iterator comparisons inside the loop.
#[inline]
pub unsafe fn __lexicographical_compare_three_way_fast_path(
    mut __first1: __wrap_iter<*const u16>,
    __last1: __wrap_iter<*const u16>,
    mut __first2: __wrap_iter<*const u16>,
    __last2: __wrap_iter<*const u16>,
    __comp: *mut Closure,
) -> strong_ordering {
    let len1 = sub_wrap_iter::<u16>(__last1, __first1);
    let len2 = sub_wrap_iter::<u16>(__last2, __first2);
    let min_len = len1.min(len2);
    for _ in 0..min_len {
        let c = Closure::call_u16(__comp, *__first1.deref(), *__first2.deref());
        if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
            return c;
        }
        __wrap_iter::<*const u16>::inc(&raw mut __first1);
        __wrap_iter::<*const u16>::inc(&raw mut __first2);
    }
    if len1 < len2 {
        strong_ordering::LESS
    } else if len1 > len2 {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline]
pub unsafe fn lexicographical_compare_three_way(
    __first1: __wrap_iter<*const u16>,
    __last1: __wrap_iter<*const u16>,
    __first2: __wrap_iter<*const u16>,
    __last2: __wrap_iter<*const u16>,
    mut __comp: Closure,
) -> strong_ordering {
    let wrapped_comp_ref = &raw mut __comp;
    __lexicographical_compare_three_way_fast_path(__first1, __last1, __first2, __last2, wrapped_comp_ref)
}

#[inline]
pub unsafe fn __lower_bound_bisecting(
    mut __first: __wrap_iter<*mut *mut TestInfo>,
    __value: *const *mut TestInfo,
    mut __len: isize,
    __comp: *mut TestSuiteRunClosure,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *mut TestInfo> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut *mut TestInfo>>(&raw mut m, l2);
        if __invoke_run_closure(__comp, *__invoke_identity::<*mut *mut TestInfo>(*__proj, m.deref()), *__value) {
            __first = *__wrap_iter::<*mut *mut TestInfo>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound(
    __first: __wrap_iter<*mut *mut TestInfo>,
    __last: __wrap_iter<*mut *mut TestInfo>,
    __value: *const *mut TestInfo,
    __comp: *mut TestSuiteRunClosure,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *mut TestInfo> {
    let dist = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut *mut TestInfo>>(__first, __last);
    __lower_bound_bisecting(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __make_heap_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_instruction_statistics_entry(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn __make_heap_i32(
    __first: *mut pair<i32, i32>,
    __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_i32(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

impl __move_impl {
    #[inline]
    pub unsafe fn call_context(
        self,
        mut __first: *mut Global<Context>,
        __last: *mut Global<Context>,
        mut __result: *mut Global<Context>,
    ) -> __in_out_result<*mut Global<Context>, *mut Global<Context>> {
        while __first != __last {
            Global::<Context>::assign(__result, IterOpsClassicAlgPolicy::__iter_move::<Global<Context>>(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut Global<Context>, *mut Global<Context>> { __in: __first, __out: __result }
    }
}

#[inline]
pub unsafe fn __move(
    __first: *mut Global<Context>,
    __last: *mut Global<Context>,
    __result: *mut Global<Context>,
) -> __in_out_result<*mut Global<Context>, *mut Global<Context>> {
    __copy_move_unwrap_iters(__first, __last, __result)
}

#[inline]
pub unsafe fn move_(
    __first: *mut Global<Context>,
    __last: *mut Global<Context>,
    __result: *mut Global<Context>,
) -> *mut Global<Context> {
    __move(__first, __last, __result).__out
}

#[inline]
pub unsafe fn __partial_sort_impl_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    __middle: *mut InstructionStatisticsEntry,
    __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) -> *mut InstructionStatisticsEntry {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut InstructionStatisticsEntry>(__middle, __last);
    }
    __make_heap_instruction_statistics_entry(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(i, __first);
            __sift_down_instruction_statistics_entry(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_instruction_statistics_entry(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_i32(
    __first: *mut pair<i32, i32>,
    __middle: *mut pair<i32, i32>,
    __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) -> *mut pair<i32, i32> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut pair<i32, i32>>(__middle, __last);
    }
    __make_heap_i32(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(pair::<i32, u32>::from_pair_copy(*i), pair::<i32, u32>::from_pair_copy(*__first)) {
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(i, __first);
            __sift_down_i32(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_i32(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_fn(
    __first: *mut pair<u32, u32>,
    __middle: *mut pair<u32, u32>,
    __last: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> *mut pair<u32, u32> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut pair<u32, u32>>(__middle, __last);
    }
    __make_heap::<pair<u32, u32>, Option<unsafe fn(usize, usize) -> bool>>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(rt::same_bytes(*i), rt::same_bytes(*__first)) {
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(i, __first);
            __sift_down_fn(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr_2::<pair<u32, u32>, Option<unsafe fn(usize, usize) -> bool>>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    __middle: *mut InstructionStatisticsEntry,
    __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) -> *mut InstructionStatisticsEntry {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut InstructionStatisticsEntry>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_instruction_statistics_entry(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_i32(
    __first: *mut pair<i32, i32>,
    __middle: *mut pair<i32, i32>,
    __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) -> *mut pair<i32, i32> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut pair<i32, i32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_i32(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partition_impl(
    mut __first: __wrap_iter<*mut string>,
    __sentinel: __wrap_iter<*mut string>,
    __pred: *mut Option<unsafe fn(*const string) -> bool>,
    p4: bidirectional_iterator_tag,
) -> pair<__wrap_iter<*mut string>, __wrap_iter<*mut string>> {
    let original_last = IterOpsClassicAlgPolicy::next::<__wrap_iter<*mut string>>(__first, __sentinel);
    let mut last = original_last;
    loop {
        loop {
            if eq_wrap_iter::<string>(__first, last) {
                return make_pair::<__wrap_iter<*mut string>, __wrap_iter<*mut string>>(__first, original_last);
            }
            if !rt::known(*__pred)(__first.deref()) {
                break;
            }
            __wrap_iter::<*mut string>::inc(&raw mut __first);
        }
        loop {
            let p = __wrap_iter::<*mut string>::dec(&raw mut last) as *const __wrap_iter<*mut string>;
            if eq_wrap_iter::<string>(__first, *p) {
                return make_pair::<__wrap_iter<*mut string>, __wrap_iter<*mut string>>(__first, original_last);
            }
            if rt::known(*__pred)(last.deref()) {
                break;
            }
        }
        IterOpsClassicAlgPolicy::iter_swap_string_wrap_iter(__first, last);
        __wrap_iter::<*mut string>::inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __partition(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __pred: *mut Option<unsafe fn(*const string) -> bool>,
    __iter_category: random_access_iterator_tag,
) -> pair<__wrap_iter<*mut string>, __wrap_iter<*mut string>> {
    __partition_impl(__first, __last, __pred, bidirectional_iterator_tag { _empty: 0 })
}

#[inline]
pub unsafe fn partition(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    mut __pred: Option<unsafe fn(*const string) -> bool>,
) -> __wrap_iter<*mut string> {
    let result = __partition(__first, __last, &raw mut __pred, rt::zeroed!(random_access_iterator_tag));
    result.first
}

#[inline]
pub unsafe fn __pop_heap_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    mut __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let __comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_instruction_statistics_entry(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_instruction_statistics_entry(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_i32(
    __first: *mut pair<i32, i32>,
    mut __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let __comp_ref = __comp;
    if __len > 1 {
        let mut top = *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_i32(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<i32, i32>::assign_move(hole, &raw mut top);
        } else {
            pair::<i32, i32>::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(__last));
            hole = hole.add(1);
            pair::<i32, i32>::assign_move(__last, &raw mut top);
            __sift_up_i32(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __sift_up_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    mut __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr as *const InstructionStatisticsEntry;
        __last = __last.sub(1);
        let p_2 = __last as *const InstructionStatisticsEntry;
        if __comp(*p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_i32(
    __first: *mut pair<i32, i32>,
    mut __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(
            pair::<i32, u32>::from_pair_copy(*ptr),
            pair::<i32, u32>::from_pair_copy(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(__last);
            loop {
                pair::<i32, i32>::assign_move(__last, IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(pair::<i32, u32>::from_pair_copy(*ptr), pair::<i32, u32>::from_pair_copy(t)) {
                    break;
                }
            }
            pair::<i32, i32>::assign_move(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_fn(
    __first: *mut pair<u32, u32>,
    mut __last: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(
            rt::same_bytes(*ptr),
            rt::same_bytes(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(__last);
            loop {
                pair::<u32, u32>::assign_move(__last, IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(rt::same_bytes(*ptr), rt::same_bytes(t)) {
                    break;
                }
            }
            pair::<u32, u32>::assign_move(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn remove(
    mut __first: __wrap_iter<*mut Global<Context>>,
    __last: __wrap_iter<*mut Global<Context>>,
    __value: *const Local<Context>,
) -> __wrap_iter<*mut Global<Context>> {
    __first = find_wrap_iter_2::<Global<Context>, Local<Context>>(__first, __last, __value);
    if !eq_wrap_iter::<Global<Context>>(__first, __last) {
        let mut i = __first;
        while !eq_wrap_iter::<Global<Context>>(*__wrap_iter::<*mut Global<Context>>::inc(&raw mut i), __last) {
            if !PersistentBase::<Context>::eq_local(i.deref() as *const PersistentBase<Context>, __value) {
                Global::<Context>::assign(__first.deref(), i.deref());
                __wrap_iter::<*mut Global<Context>>::inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __search_random_access_impl(
    mut __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair<__wrap_iter<*const i8>, __wrap_iter<*const i8>> {
    let s = __first1.add(__size1).sub(__size2.wrapping_sub(1)); // Start of pattern match can't go beyond here
    loop {
        loop {
            if eq_wrap_iter_wrap_iter::<i8>(__first1, s) {
                IterOpsClassicAlgPolicy::__advance_to::<__wrap_iter<*const i8>>(&raw mut __first1, __last1);
                return make_pair::<__wrap_iter<*const i8>, __wrap_iter<*const i8>>(__first1, __first1);
            }
            if __invoke_equal_to(
                *__pred,
                *__invoke_identity::<*const i8>(*__proj1, __first1.deref()),
                *__invoke_identity::<*mut i8>(*__proj2, __first2),
            ) {
                break;
            }
            __wrap_iter::<*const i8>::inc(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return make_pair::<__wrap_iter<*const i8>, __wrap_iter<*const i8>>(__first1, __first1.add(__size2));
            }
            __wrap_iter::<*const i8>::inc(&raw mut m1); // no need to check range on __m1 because __s guarantees we have enough source
            if !__invoke_equal_to(
                *__pred,
                *__invoke_identity::<*const i8>(*__proj1, m1.deref()),
                *__invoke_identity::<*mut i8>(*__proj2, m2),
            ) {
                __wrap_iter::<*const i8>::inc(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair<__wrap_iter<*const i8>, __wrap_iter<*const i8>> {
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair::<__wrap_iter<*const i8>, __wrap_iter<*const i8>>(__first1, __first1);
    }
    let size1 = sub_wrap_iter::<i8>(__last1, __first1);
    if size1 < size2 {
        return make_pair::<__wrap_iter<*const i8>, __wrap_iter<*const i8>>(__last1, __last1);
    }
    __search_random_access_impl(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn __sift_down_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_i32(
    __first: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && __comp(
            pair::<i32, u32>::from_pair_copy(*__first.offset(child)),
            pair::<i32, u32>::from_pair_copy(*__first.offset(child.wrapping_add(1))),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(
        pair::<i32, u32>::from_pair_copy(*__first.offset(child)),
        pair::<i32, u32>::from_pair_copy(*__first.offset(__start)),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair::<i32, i32>::assign_move(
            __first.offset(__start),
            IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp(
                pair::<i32, u32>::from_pair_copy(*__first.offset(child)),
                pair::<i32, u32>::from_pair_copy(*__first.offset(child.wrapping_add(1))),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(pair::<i32, u32>::from_pair_copy(*__first.offset(child)), pair::<i32, u32>::from_pair_copy(top)) {
            break;
        }
    }
    pair::<i32, i32>::assign_move(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_fn(
    __first: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            rt::same_bytes(*__first.offset(child)),
            rt::same_bytes(*__first.offset(child.wrapping_add(1))),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(rt::same_bytes(*__first.offset(child)), rt::same_bytes(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair::<u32, u32>::assign_move(
            __first.offset(__start),
            IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                rt::same_bytes(*__first.offset(child)),
                rt::same_bytes(*__first.offset(child.wrapping_add(1))),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(rt::same_bytes(*__first.offset(child)), rt::same_bytes(top)) {
            break;
        }
    }
    pair::<u32, u32>::assign_move(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __floyd_sift_down_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
    __len: isize,
) -> *mut InstructionStatisticsEntry {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_i32(
    __first: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
    __len: isize,
) -> *mut pair<i32, i32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp(pair::<i32, u32>::from_pair_copy(*child_i), pair::<i32, u32>::from_pair_copy(*child_i.add(1)))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair::<i32, i32>::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_fn(
    __first: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: isize,
) -> *mut pair<u32, u32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(rt::same_bytes(*child_i), rt::same_bytes(*child_i.add(1)))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair::<u32, u32>::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3_instruction_statistics_entry(
    __x: *mut InstructionStatisticsEntry,
    __y: *mut InstructionStatisticsEntry,
    __z: *mut InstructionStatisticsEntry,
    __c: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y, *__x) {
        // if y <= z
        if !__c(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_i32(
    __x: *mut pair<i32, i32>,
    __y: *mut pair<i32, i32>,
    __z: *mut pair<i32, i32>,
    __c: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(pair::<i32, u32>::from_pair_copy(*__y), pair::<i32, u32>::from_pair_copy(*__x)) {
        // if y <= z
        if !__c(pair::<i32, u32>::from_pair_copy(*__z), pair::<i32, u32>::from_pair_copy(*__y)) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__y, __z); // x <= z && y < z
        // if x > y
        if __c(pair::<i32, u32>::from_pair_copy(*__y), pair::<i32, u32>::from_pair_copy(*__x)) {
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(pair::<i32, u32>::from_pair_copy(*__z), pair::<i32, u32>::from_pair_copy(*__y)) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(pair::<i32, u32>::from_pair_copy(*__z), pair::<i32, u32>::from_pair_copy(*__y)) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_fn(
    __x: *mut pair<u32, u32>,
    __y: *mut pair<u32, u32>,
    __z: *mut pair<u32, u32>,
    __c: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(rt::same_bytes(*__y), rt::same_bytes(*__x)) {
        // if y <= z
        if !rt::known(*__c)(rt::same_bytes(*__z), rt::same_bytes(*__y)) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(rt::same_bytes(*__y), rt::same_bytes(*__x)) {
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(rt::same_bytes(*__z), rt::same_bytes(*__y)) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(rt::same_bytes(*__z), rt::same_bytes(*__y)) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4_instruction_statistics_entry(
    __x1: *mut InstructionStatisticsEntry,
    __x2: *mut InstructionStatisticsEntry,
    __x3: *mut InstructionStatisticsEntry,
    __x4: *mut InstructionStatisticsEntry,
    __c: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) {
    __sort3_instruction_statistics_entry(__x1, __x2, __x3, __c);
    if __c(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x3, __x4);
        if __c(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x2, __x3);
            if __c(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_i32(
    __x1: *mut pair<i32, i32>,
    __x2: *mut pair<i32, i32>,
    __x3: *mut pair<i32, i32>,
    __x4: *mut pair<i32, i32>,
    __c: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) {
    __sort3_i32(__x1, __x2, __x3, __c);
    if __c(pair::<i32, u32>::from_pair_copy(*__x4), pair::<i32, u32>::from_pair_copy(*__x3)) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x3, __x4);
        if __c(pair::<i32, u32>::from_pair_copy(*__x3), pair::<i32, u32>::from_pair_copy(*__x2)) {
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x2, __x3);
            if __c(pair::<i32, u32>::from_pair_copy(*__x2), pair::<i32, u32>::from_pair_copy(*__x1)) {
                IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_fn(
    __x1: *mut pair<u32, u32>,
    __x2: *mut pair<u32, u32>,
    __x3: *mut pair<u32, u32>,
    __x4: *mut pair<u32, u32>,
    __c: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    __sort3_fn(__x1, __x2, __x3, __c);
    if rt::known(*__c)(rt::same_bytes(*__x4), rt::same_bytes(*__x3)) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x3, __x4);
        if rt::known(*__c)(rt::same_bytes(*__x3), rt::same_bytes(*__x2)) {
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x2, __x3);
            if rt::known(*__c)(rt::same_bytes(*__x2), rt::same_bytes(*__x1)) {
                IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_instruction_statistics_entry(
    __x1: *mut InstructionStatisticsEntry,
    __x2: *mut InstructionStatisticsEntry,
    __x3: *mut InstructionStatisticsEntry,
    __x4: *mut InstructionStatisticsEntry,
    __x5: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) {
    __sort4_instruction_statistics_entry(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x4, __x5);
        if __comp(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x3, __x4);
            if __comp(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x2, __x3);
                if __comp(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_i32(
    __x1: *mut pair<i32, i32>,
    __x2: *mut pair<i32, i32>,
    __x3: *mut pair<i32, i32>,
    __x4: *mut pair<i32, i32>,
    __x5: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) {
    __sort4_i32(__x1, __x2, __x3, __x4, __comp);
    if __comp(pair::<i32, u32>::from_pair_copy(*__x5), pair::<i32, u32>::from_pair_copy(*__x4)) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x4, __x5);
        if __comp(pair::<i32, u32>::from_pair_copy(*__x4), pair::<i32, u32>::from_pair_copy(*__x3)) {
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x3, __x4);
            if __comp(pair::<i32, u32>::from_pair_copy(*__x3), pair::<i32, u32>::from_pair_copy(*__x2)) {
                IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x2, __x3);
                if __comp(pair::<i32, u32>::from_pair_copy(*__x2), pair::<i32, u32>::from_pair_copy(*__x1)) {
                    IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_fn(
    __x1: *mut pair<u32, u32>,
    __x2: *mut pair<u32, u32>,
    __x3: *mut pair<u32, u32>,
    __x4: *mut pair<u32, u32>,
    __x5: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    __sort4_fn(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(rt::same_bytes(*__x5), rt::same_bytes(*__x4)) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x4, __x5);
        if rt::known(*__comp)(rt::same_bytes(*__x4), rt::same_bytes(*__x3)) {
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x3, __x4);
            if rt::known(*__comp)(rt::same_bytes(*__x3), rt::same_bytes(*__x2)) {
                IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x2, __x3);
                if rt::known(*__comp)(rt::same_bytes(*__x2), rt::same_bytes(*__x1)) {
                    IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_run_closure(
    __first: __wrap_iter<*mut *mut TestInfo>,
    __last: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuiteRunClosure,
) {
    if eq_wrap_iter::<*mut TestInfo>(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut i);
    while !eq_wrap_iter::<*mut TestInfo>(i, __last) {
        let mut j = i;
        __wrap_iter::<*mut *mut TestInfo>::dec(&raw mut j);
        if TestSuiteRunClosure::call(__comp, *i.deref(), *j.deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(i);
            let mut k = j;
            j = i;
            loop {
                *j.deref() = *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(k);
                j = k;
                if !(!eq_wrap_iter::<*mut TestInfo>(j, __first)
                    && TestSuiteRunClosure::call(
                        __comp,
                        t,
                        *(*__wrap_iter::<*mut *mut TestInfo>::dec(&raw mut k)).deref(),
                    ))
                {
                    break;
                }
            }
            *j.deref() = t;
        }
        __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut i);
    }
}

pub unsafe fn __insertion_sort_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const InstructionStatisticsEntry;
                    __comp(t, *p)
                }) {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_i32(
    __first: *mut pair<i32, i32>,
    __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(pair::<i32, u32>::from_pair_copy(*i), pair::<i32, u32>::from_pair_copy(*j)) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<i32, i32>::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(k));
                j = k;
                if !(j != __first
                    && __comp(
                        pair::<i32, u32>::from_pair_copy(t),
                        pair::<i32, u32>::from_pair_copy(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            pair::<i32, i32>::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_fn(
    __first: *mut pair<u32, u32>,
    __last: *mut pair<u32, u32>,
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
            let mut t = *IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<u32, u32>::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(k));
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
            pair::<u32, u32>::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let p = k as *const InstructionStatisticsEntry;
                if !__comp(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_i32(
    __first: *mut pair<i32, i32>,
    __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(pair::<i32, u32>::from_pair_copy(*i), pair::<i32, u32>::from_pair_copy(*j)) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<i32, i32>::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !__comp(
                    pair::<i32, u32>::from_pair_copy(t),
                    pair::<i32, u32>::from_pair_copy(*{
                        k = k.sub(1);
                        k
                    }),
                ) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            pair::<i32, i32>::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_fn(
    __first: *mut pair<u32, u32>,
    __last: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(rt::same_bytes(*i), rt::same_bytes(*j)) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<u32, u32>::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !rt::known(*__comp)(
                    rt::same_bytes(t),
                    rt::same_bytes(*{
                        k = k.sub(1);
                        k
                    }),
                ) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            pair::<u32, u32>::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    mut __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p = __last as *const InstructionStatisticsEntry;
            let p_2 = __first as *const InstructionStatisticsEntry;
            if __comp(*p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_instruction_statistics_entry(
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
            __sort4_instruction_statistics_entry(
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
            __sort5_instruction_statistics_entry(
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
    __sort3_instruction_statistics_entry(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const InstructionStatisticsEntry;
                    __comp(t, *p)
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

pub unsafe fn __insertion_sort_incomplete_i32(
    __first: *mut pair<i32, i32>,
    mut __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(pair::<i32, u32>::from_pair_copy(*__last), pair::<i32, u32>::from_pair_copy(*__first)) {
                IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_i32(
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
            __sort4_i32(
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
            __sort5_i32(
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
    __sort3_i32(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(pair::<i32, u32>::from_pair_copy(*i), pair::<i32, u32>::from_pair_copy(*j)) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<i32, i32>::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(k));
                j = k;
                if !(j != __first
                    && __comp(
                        pair::<i32, u32>::from_pair_copy(t),
                        pair::<i32, u32>::from_pair_copy(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            pair::<i32, i32>::assign_move(j, &raw mut t);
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

pub unsafe fn __insertion_sort_incomplete_fn(
    __first: *mut pair<u32, u32>,
    mut __last: *mut pair<u32, u32>,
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
                IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_fn(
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
            __sort4_fn(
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
            __sort5_fn(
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
    __sort3_fn(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(rt::same_bytes(*i), rt::same_bytes(*j)) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<u32, u32>::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(k));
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
            pair::<u32, u32>::assign_move(j, &raw mut t);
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
pub unsafe fn __partition_with_equals_on_right_i32(
    mut __first: *mut pair<i32, i32>,
    mut __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) -> pair<*mut pair<i32, i32>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !__comp(pair::<i32, u32>::from_pair_copy(*__first), pair::<i32, u32>::from_pair_copy(pivot)) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp(
                pair::<i32, u32>::from_pair_copy(*{
                    __last = __last.sub(1);
                    __last
                }),
                pair::<i32, u32>::from_pair_copy(pivot),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if __comp(pair::<i32, u32>::from_pair_copy(*__last), pair::<i32, u32>::from_pair_copy(pivot)) {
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
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !__comp(pair::<i32, u32>::from_pair_copy(*__first), pair::<i32, u32>::from_pair_copy(pivot)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if __comp(pair::<i32, u32>::from_pair_copy(*__last), pair::<i32, u32>::from_pair_copy(pivot)) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<i32, i32>::assign_move(begin, IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(pivot_pos));
    }
    pair::<i32, i32>::assign_move(pivot_pos, &raw mut pivot);
    make_pair::<*mut pair<i32, i32>, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_u32(
    mut __first: *mut pair<u32, u32>,
    mut __last: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> pair<*mut pair<u32, u32>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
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
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(rt::same_bytes(*__last), rt::same_bytes(pivot)) {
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
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !rt::known(*__comp)(rt::same_bytes(*__first), rt::same_bytes(pivot)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(rt::same_bytes(*__last), rt::same_bytes(pivot)) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<u32, u32>::assign_move(begin, IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(pivot_pos));
    }
    pair::<u32, u32>::assign_move(pivot_pos, &raw mut pivot);
    make_pair::<*mut pair<u32, u32>, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_instruction_statistics_entry(
    mut __first: *mut InstructionStatisticsEntry,
    mut __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) -> pair<*mut InstructionStatisticsEntry, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !__comp(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                __comp(*__last, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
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
        IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !__comp(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair::<*mut InstructionStatisticsEntry, bool>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_i32(
    mut __first: *mut pair<i32, i32>,
    mut __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) -> *mut pair<i32, i32> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(__first);
    if __comp(pair::<i32, u32>::from_pair_copy(pivot), pair::<i32, u32>::from_pair_copy(*__last.sub(1))) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if __comp(pair::<i32, u32>::from_pair_copy(pivot), pair::<i32, u32>::from_pair_copy(*__first)) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pair::<i32, u32>::from_pair_copy(pivot), pair::<i32, u32>::from_pair_copy(*__first))
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(pair::<i32, u32>::from_pair_copy(pivot), pair::<i32, u32>::from_pair_copy(*__last)) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if __comp(pair::<i32, u32>::from_pair_copy(pivot), pair::<i32, u32>::from_pair_copy(*__first)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(pair::<i32, u32>::from_pair_copy(pivot), pair::<i32, u32>::from_pair_copy(*__last)) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<i32, i32>::assign_move(begin, IterOpsClassicAlgPolicy::__iter_move::<pair<i32, i32>>(pivot_pos));
    }
    pair::<i32, i32>::assign_move(pivot_pos, &raw mut pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_u32(
    mut __first: *mut pair<u32, u32>,
    mut __last: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> *mut pair<u32, u32> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(__first);
    if rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__last.sub(1))) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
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
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__last)) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__first)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(rt::same_bytes(pivot), rt::same_bytes(*__last)) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<u32, u32>::assign_move(begin, IterOpsClassicAlgPolicy::__iter_move::<pair<u32, u32>>(pivot_pos));
    }
    pair::<u32, u32>::assign_move(pivot_pos, &raw mut pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_instruction_statistics_entry(
    mut __first: *mut InstructionStatisticsEntry,
    mut __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) -> *mut InstructionStatisticsEntry {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(__first);
    if __comp(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if __comp(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if __comp(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<InstructionStatisticsEntry>(pivot_pos);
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
pub unsafe fn __introsort_instruction_statistics_entry(
    mut __first: *mut InstructionStatisticsEntry,
    mut __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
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
                let p = __last as *const InstructionStatisticsEntry;
                let p_2 = __first as *const InstructionStatisticsEntry;
                if __comp(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_instruction_statistics_entry(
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
                __sort4_instruction_statistics_entry(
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
                __sort5_instruction_statistics_entry(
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
                __insertion_sort_instruction_statistics_entry(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_instruction_statistics_entry(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_instruction_statistics_entry(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_instruction_statistics_entry(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_instruction_statistics_entry(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_instruction_statistics_entry(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_instruction_statistics_entry(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__first, __first.offset(half_len));
        } else {
            __sort3_instruction_statistics_entry(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_instruction_statistics_entry(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_instruction_statistics_entry(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_instruction_statistics_entry(__first, i, __comp);
            if __insertion_sort_incomplete_instruction_statistics_entry(i.add(1), __last, __comp) {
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
        __introsort_instruction_statistics_entry(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_i32(
    mut __first: *mut pair<i32, i32>,
    mut __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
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
                if __comp(pair::<i32, u32>::from_pair_copy(*__last), pair::<i32, u32>::from_pair_copy(*__first)) {
                    IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_i32(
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
                __sort4_i32(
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
                __sort5_i32(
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
                __insertion_sort_i32(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_i32(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_i32(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_i32(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_i32(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_i32(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_i32(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, i32>, i32, i32>(__first, __first.offset(half_len));
        } else {
            __sort3_i32(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            && !__comp(pair::<i32, u32>::from_pair_copy(*__first.sub(1)), pair::<i32, u32>::from_pair_copy(*__first))
        {
            __first = __partition_with_equals_on_left_i32(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_i32(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_i32(__first, i, __comp);
            if __insertion_sort_incomplete_i32(i.add(1), __last, __comp) {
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
        __introsort_i32(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_fn(
    mut __first: *mut pair<u32, u32>,
    mut __last: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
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
                if rt::known(*__comp)(
                    rt::same_bytes(*{
                        __last = __last.sub(1);
                        __last
                    }),
                    rt::same_bytes(*__first),
                ) {
                    IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_fn(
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
                __sort4_fn(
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
                __sort5_fn(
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
                __insertion_sort_fn(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_fn(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort::<pair<u32, u32>, Option<unsafe fn(usize, usize) -> bool>>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_fn(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_fn(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_fn(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_fn(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__first, __first.offset(half_len));
        } else {
            __sort3_fn(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            __first = __partition_with_equals_on_left_u32(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_u32(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_fn(__first, i, __comp);
            if __insertion_sort_incomplete_fn(i.add(1), __last, __comp) {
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
        __introsort_fn(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[inline]
pub unsafe fn __sort_dispatch_i32(
    __first: *mut pair<i32, i32>,
    __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_i32(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_instruction_statistics_entry(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_impl_i32(
    __first: __wrap_iter<*mut pair<i32, i32>>,
    __last: __wrap_iter<*mut pair<i32, i32>>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) {
    __sort_dispatch_i32(
        __unwrap_iter_2::<
            __wrap_iter<*mut pair<i32, i32>>,
            *mut pair<i32, i32>,
            __unwrap_iter_impl<__wrap_iter<*mut pair<i32, i32>>>,
        >(__first),
        __unwrap_iter_2::<
            __wrap_iter<*mut pair<i32, i32>>,
            *mut pair<i32, i32>,
            __unwrap_iter_impl<__wrap_iter<*mut pair<i32, i32>>>,
        >(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_instruction_statistics_entry(
    __first: __wrap_iter<*mut InstructionStatisticsEntry>,
    __last: __wrap_iter<*mut InstructionStatisticsEntry>,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) {
    __sort_dispatch_instruction_statistics_entry(
        __unwrap_iter_2::<
            __wrap_iter<*mut InstructionStatisticsEntry>,
            *mut InstructionStatisticsEntry,
            __unwrap_iter_impl<__wrap_iter<*mut InstructionStatisticsEntry>>,
        >(__first),
        __unwrap_iter_2::<
            __wrap_iter<*mut InstructionStatisticsEntry>,
            *mut InstructionStatisticsEntry,
            __unwrap_iter_impl<__wrap_iter<*mut InstructionStatisticsEntry>>,
        >(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn sort_i32(
    __first: __wrap_iter<*mut pair<i32, i32>>,
    __last: __wrap_iter<*mut pair<i32, i32>>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) {
    __sort_impl_i32(__first, __last, __comp);
}

#[inline]
pub unsafe fn sort_instruction_statistics_entry(
    __first: __wrap_iter<*mut InstructionStatisticsEntry>,
    __last: __wrap_iter<*mut InstructionStatisticsEntry>,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) {
    __sort_impl_instruction_statistics_entry(__first, __last, __comp);
}

#[inline]
pub unsafe fn __sort_heap_instruction_statistics_entry(
    __first: *mut InstructionStatisticsEntry,
    mut __last: *mut InstructionStatisticsEntry,
    __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_instruction_statistics_entry(__first, __last, __comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_i32(
    __first: *mut pair<i32, i32>,
    mut __last: *mut pair<i32, i32>,
    __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_i32(__first, __last, __comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

pub unsafe fn __insertion_sort_move(
    mut __first1: __wrap_iter<*mut *mut TestInfo>,
    __last1: __wrap_iter<*mut *mut TestInfo>,
    __first2: *mut *mut TestInfo,
    __comp: *mut TestSuiteRunClosure,
) {
    if !eq_wrap_iter::<*mut TestInfo>(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<*mut TestInfo, *mut __destruct_n>,
            h = <unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::with_p(__first2, &raw mut d)
        );
        let mut last2 = __first2;
        __construct_at::<*mut TestInfo>(last2, *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter::<*mut TestInfo>(*__wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __first1), __last1) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if TestSuiteRunClosure::call(__comp, *__first1.deref(), *i2) {
                __construct_at::<*mut TestInfo>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && TestSuiteRunClosure::call(__comp, *__first1.deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first1);
            } else {
                __construct_at::<*mut TestInfo>(j2, *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first1));
            }
            last2 = last2.add(1);
        }
        <unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct(
    mut __first1: __wrap_iter<*mut *mut TestInfo>,
    __last1: __wrap_iter<*mut *mut TestInfo>,
    mut __first2: __wrap_iter<*mut *mut TestInfo>,
    __last2: __wrap_iter<*mut *mut TestInfo>,
    mut __result: *mut *mut TestInfo,
    __comp: *mut TestSuiteRunClosure,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(
        unique_ptr_2<*mut TestInfo, *mut __destruct_n>,
        h = <unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::with_p(__result, &raw mut d)
    );
    loop {
        if eq_wrap_iter::<*mut TestInfo>(__first1, __last1) {
            while !eq_wrap_iter::<*mut TestInfo>(__first2, __last2) {
                __construct_at::<*mut TestInfo>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first2),
                );
                __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __first2);
                __result = __result.add(1);
            }
            <unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if eq_wrap_iter::<*mut TestInfo>(__first2, __last2) {
            while !eq_wrap_iter::<*mut TestInfo>(__first1, __last1) {
                __construct_at::<*mut TestInfo>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first1),
                );
                __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __first1);
                __result = __result.add(1);
            }
            <unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if TestSuiteRunClosure::call(__comp, *__first2.deref(), *__first1.deref()) {
            __construct_at::<*mut TestInfo>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first2),
            );
            __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __first2);
        } else {
            __construct_at::<*mut TestInfo>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first1),
            );
            __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign(
    mut __first1: *mut *mut TestInfo,
    __last1: *mut *mut TestInfo,
    mut __first2: *mut *mut TestInfo,
    __last2: *mut *mut TestInfo,
    mut __result: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuiteRunClosure,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<*mut TestInfo>(__first1);
                __first1 = __first1.add(1);
                __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __result);
            }
            return;
        }
        if TestSuiteRunClosure::call(__comp, *__first2, *__first1) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<*mut TestInfo>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<*mut TestInfo>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<*mut TestInfo>(__first2);
        __first2 = __first2.add(1);
        __wrap_iter::<*mut *mut TestInfo>::inc(&raw mut __result);
    }
}

pub unsafe fn __stable_sort_move(
    __first1: __wrap_iter<*mut *mut TestInfo>,
    mut __last1: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuiteRunClosure,
    __len: isize,
    mut __first2: *mut *mut TestInfo,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at::<*mut TestInfo>(
                __first2,
                *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<*mut TestInfo, *mut __destruct_n>,
                h2 = <unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::with_p(__first2, &raw mut d)
            );
            if TestSuiteRunClosure::call(
                __comp,
                *(*__wrap_iter::<*mut *mut TestInfo>::dec(&raw mut __last1)).deref(),
                *__first1.deref(),
            ) {
                __construct_at::<*mut TestInfo>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at::<*mut TestInfo>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first1),
                );
            } else {
                __construct_at::<*mut TestInfo>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at::<*mut TestInfo>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*mut TestInfo>(__last1),
                );
            }
            <unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort(__first1, m, __comp, l2, __first2, l2);
    __stable_sort(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort(
    __first: __wrap_iter<*mut *mut TestInfo>,
    mut __last: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuiteRunClosure,
    __len: isize,
    __buff: *mut *mut TestInfo,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if TestSuiteRunClosure::call(
                __comp,
                *(*__wrap_iter::<*mut *mut TestInfo>::dec(&raw mut __last)).deref(),
                *__first.deref(),
            ) {
                IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut *mut TestInfo>>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_run_closure(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(<unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::with_p(__buff, &raw mut d));
        __stable_sort_move(__first, m, __comp, l2, __buff);
        __stable_sort_move(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

#[inline]
pub unsafe fn __upper_bound(
    mut __first: __wrap_iter<*mut *mut TestInfo>,
    __last: __wrap_iter<*mut *mut TestInfo>,
    __value: *const *mut TestInfo,
    __comp: *mut TestSuiteRunClosure,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *mut TestInfo> {
    let mut len = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut *mut TestInfo>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut *mut TestInfo>>(__first, half_len);
        if __invoke_run_closure(__comp, *__value, *__invoke_identity::<*mut *mut TestInfo>(*__proj, mid.deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut *mut TestInfo>::inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
