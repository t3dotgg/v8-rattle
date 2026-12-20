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
// From third_party/libc++/src/include/__algorithm/adjacent_find.h, third_party/libc++/src/include/__algorithm/all_of.h, third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/binary_search.h, third_party/libc++/src/include/__algorithm/clamp.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_backward.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/for_each.h, third_party/libc++/src/include/__algorithm/for_each_segment.h, third_party/libc++/src/include/__algorithm/in_out_result.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lexicographical_compare.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/make_heap.h, third_party/libc++/src/include/__algorithm/make_projected.h, third_party/libc++/src/include/__algorithm/max.h, third_party/libc++/src/include/__algorithm/max_element.h, third_party/libc++/src/include/__algorithm/merge.h, third_party/libc++/src/include/__algorithm/min.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/mismatch.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/none_of.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/ranges_any_of.h, third_party/libc++/src/include/__algorithm/ranges_fill.h, third_party/libc++/src/include/__algorithm/ranges_lower_bound.h, third_party/libc++/src/include/__algorithm/ranges_max_element.h, third_party/libc++/src/include/__algorithm/ranges_min_element.h, third_party/libc++/src/include/__algorithm/ranges_sort.h, third_party/libc++/src/include/__algorithm/ranges_transform.h, third_party/libc++/src/include/__algorithm/ranges_upper_bound.h, third_party/libc++/src/include/__algorithm/remove.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/replace.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/simd_utils.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique.h, third_party/libc++/src/include/__algorithm/upper_bound.h
// What libv8.so has in another form than src/copies/lib/algorithm.rs, or alone.

use super::*;
use crate::lib::algorithm::{
    FindGenericClosureFnPtr, __move_backward_default_foreground_task_runner_nestability,
    __move_default_foreground_task_runner_nestability,
};

#[inline]
pub unsafe fn __copy_move_unwrap_iters_u8_span(
    __first: *mut PairU8SpanDomainDispatcher,
    __last: *mut PairU8SpanDomainDispatcher,
    __out_first: __wrap_iter<*mut PairU8SpanDomainDispatcher>,
) -> __in_out_result<*mut PairU8SpanDomainDispatcher, __wrap_iter<*mut PairU8SpanDomainDispatcher>> {
    let range = __unwrap_range::<*mut PairU8SpanDomainDispatcher>(__first, __last);
    let result = rt::zeroed!(__move_impl).call_pair(
        range.first,
        range.second,
        __unwrap_iter_2::<
            __wrap_iter<*mut PairU8SpanDomainDispatcher>,
            *mut PairU8SpanDomainDispatcher,
            __unwrap_iter_impl<__wrap_iter<*mut PairU8SpanDomainDispatcher>>,
        >(__out_first),
    );
    __in_out_result::<*mut PairU8SpanDomainDispatcher, __wrap_iter<*mut PairU8SpanDomainDispatcher>> {
        __in: __rewrap_range::<
            *mut PairU8SpanDomainDispatcher,
            *mut PairU8SpanDomainDispatcher,
            __unwrap_iter_impl<*mut PairU8SpanDomainDispatcher>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            __wrap_iter<*mut PairU8SpanDomainDispatcher>,
            *mut PairU8SpanDomainDispatcher,
            __unwrap_iter_impl<__wrap_iter<*mut PairU8SpanDomainDispatcher>>,
        >(__out_first, result.__out),
    }
}

impl FindGenericClosureFnPtr {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>) -> bool {
        rt::fn_address(__val) == rt::fn_address(*(*this).__value)
    }
}

impl __move_impl {
    #[inline]
    pub unsafe fn call_ptr_default_foreground_task_runner_nestability(
        self,
        mut __first: *mut PairDefaultForegroundTaskRunnerNestability,
        __last: *mut PairDefaultForegroundTaskRunnerNestability,
        __result: __deque_iterator<
            PairDefaultForegroundTaskRunnerNestability,
            *mut PairDefaultForegroundTaskRunnerNestability,
            *mut *mut PairDefaultForegroundTaskRunnerNestability,
        >,
    ) -> InOutResultDefaultForegroundTaskRunnerNestabilityPtr {
        if __first == __last {
            return InOutResultDefaultForegroundTaskRunnerNestabilityPtr { __in: __first, __out: __result };
        }
        let mut local_first = __segmented_iterator_traits::<
            __deque_iterator<
                PairDefaultForegroundTaskRunnerNestability,
                *mut PairDefaultForegroundTaskRunnerNestability,
                *mut *mut PairDefaultForegroundTaskRunnerNestability,
            >,
        >::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::<
            __deque_iterator<
                PairDefaultForegroundTaskRunnerNestability,
                *mut PairDefaultForegroundTaskRunnerNestability,
                *mut *mut PairDefaultForegroundTaskRunnerNestability,
            >,
        >::__segment(__result);
        loop {
            let local_last = __segmented_iterator_traits::<
                __deque_iterator<
                    PairDefaultForegroundTaskRunnerNestability,
                    *mut PairDefaultForegroundTaskRunnerNestability,
                    *mut *mut PairDefaultForegroundTaskRunnerNestability,
                >,
            >::__end::<32>(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iters = __move_default_foreground_task_runner_nestability(__first, __first.offset(size), local_first);
            __first = iters.__in;
            if __first == __last {
                return InOutResultDefaultForegroundTaskRunnerNestabilityPtr {
                    __in: __first,
                    __out: __segmented_iterator_traits::<
                        __deque_iterator<
                            PairDefaultForegroundTaskRunnerNestability,
                            *mut PairDefaultForegroundTaskRunnerNestability,
                            *mut *mut PairDefaultForegroundTaskRunnerNestability,
                        >,
                    >::__compose::<32>(segment_iterator, iters.__out),
                };
            }
            segment_iterator = segment_iterator.add(1);
            local_first = __segmented_iterator_traits::<
                __deque_iterator<
                    PairDefaultForegroundTaskRunnerNestability,
                    *mut PairDefaultForegroundTaskRunnerNestability,
                    *mut *mut PairDefaultForegroundTaskRunnerNestability,
                >,
            >::__begin(segment_iterator);
        }
    }
}

#[inline]
pub unsafe fn move_u8(
    __first: *mut PairU8SpanDomainDispatcher,
    __last: *mut PairU8SpanDomainDispatcher,
    __result: *mut PairU8SpanDomainDispatcher,
) -> *mut PairU8SpanDomainDispatcher {
    __move_pair(__first, __last, __result).__out
}

impl __move_backward_impl {
    #[inline]
    pub unsafe fn call_deque_iterator_ptr_default_foreground_task_runner_nestability(
        self,
        __first: *mut PairDefaultForegroundTaskRunnerNestability,
        mut __last: *mut PairDefaultForegroundTaskRunnerNestability,
        __result: __deque_iterator<
            PairDefaultForegroundTaskRunnerNestability,
            *mut PairDefaultForegroundTaskRunnerNestability,
            *mut *mut PairDefaultForegroundTaskRunnerNestability,
        >,
    ) -> InOutResultDefaultForegroundTaskRunnerNestabilityPtr {
        // When the range contains no elements, __result might not be a valid iterator
        if __first == __last {
            return InOutResultDefaultForegroundTaskRunnerNestabilityPtr { __in: __first, __out: __result };
        }
        let orig_last = __last;
        let mut local_last = __segmented_iterator_traits::<
            __deque_iterator<
                PairDefaultForegroundTaskRunnerNestability,
                *mut PairDefaultForegroundTaskRunnerNestability,
                *mut *mut PairDefaultForegroundTaskRunnerNestability,
            >,
        >::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::<
            __deque_iterator<
                PairDefaultForegroundTaskRunnerNestability,
                *mut PairDefaultForegroundTaskRunnerNestability,
                *mut *mut PairDefaultForegroundTaskRunnerNestability,
            >,
        >::__segment(__result);
        loop {
            let local_first = __segmented_iterator_traits::<
                __deque_iterator<
                    PairDefaultForegroundTaskRunnerNestability,
                    *mut PairDefaultForegroundTaskRunnerNestability,
                    *mut *mut PairDefaultForegroundTaskRunnerNestability,
                >,
            >::__begin(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iter = __move_backward_default_foreground_task_runner_nestability(
                __last.offset(size.wrapping_neg()),
                __last,
                local_last,
            )
            .__out;
            __last = __last.offset(size.wrapping_neg());
            if __first == __last {
                return InOutResultDefaultForegroundTaskRunnerNestabilityPtr {
                    __in: orig_last,
                    __out: __segmented_iterator_traits::<
                        __deque_iterator<
                            PairDefaultForegroundTaskRunnerNestability,
                            *mut PairDefaultForegroundTaskRunnerNestability,
                            *mut *mut PairDefaultForegroundTaskRunnerNestability,
                        >,
                    >::__compose::<32>(segment_iterator, iter),
                };
            }
            segment_iterator = segment_iterator.sub(1);
            local_last = __segmented_iterator_traits::<
                __deque_iterator<
                    PairDefaultForegroundTaskRunnerNestability,
                    *mut PairDefaultForegroundTaskRunnerNestability,
                    *mut *mut PairDefaultForegroundTaskRunnerNestability,
                >,
            >::__end::<32>(segment_iterator);
        }
    }
}

#[inline]
pub unsafe fn move_backward(
    __first: *mut PairU8SpanDomainDispatcher,
    __last: *mut PairU8SpanDomainDispatcher,
    __result: *mut PairU8SpanDomainDispatcher,
) -> *mut PairU8SpanDomainDispatcher {
    __move_backward_pair(__first, __last, __result).__out
}
