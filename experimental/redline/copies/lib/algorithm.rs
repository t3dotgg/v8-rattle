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
// From third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/max_element.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/set_difference.h, third_party/libc++/src/include/__algorithm/set_intersection.h, third_party/libc++/src/include/__algorithm/set_union.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/sort.h

use crate::experimental::redline::commands::mutate_command::PrintAuditClosure;
use crate::experimental::redline::core_::builder::Variable;
use crate::experimental::redline::corpus::corpus::RarityStateEntry;
use crate::experimental::redline::engine::fuzzer::{RecordTargetFlagsClosure, TargetFeaturesClosure, TargetFlagEntry};
use crate::experimental::redline::minimizer::minimizer::DataflowReducerReduceClosure;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm;
use crate::lib::algorithm::{
    FindGenericClosureStringI8_4, FindGenericClosureStringViewString, InOutResultStringViewPtrString,
    InOutResultStringViewPtrWrapIter, InOutResultU32PtrWrapIterU32VectorBackInsertIterator_2, IterOpsClassicAlgPolicy,
    LessVoid, SetIntersectionResultU32, __copy_impl, __copy_vector_back_insert_iterator, __lower_bound_bisecting,
    __make_heap, __partial_sort, __rewrap_iter, __rewrap_range, __sort_heap_ptr, __unwrap_iter, __unwrap_iter_impl,
    __unwrap_range_2,
};
use crate::lib::functional::{__identity, less};
use crate::lib::iterator::{
    WrapIterStringView, __wrap_iter, back_insert_iterator, eq_wrap_iter, eq_wrap_iter_wrap_iter, forward_iterator_tag,
    random_access_iterator_tag,
};
use crate::lib::map::{__map_const_iterator, ne_tree_const_iterator};
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::tree::{TreeConstIteratorStringValueTypeUsize, __tree_node};
use crate::lib::type_traits::{__invoke_identity, __invoke_ref_4, __invoke_ref_8, __invoke_u32};
use crate::lib::utility::{PairStringBasicStringConstUsize, make_pair, pair, swap_ref, swap_ref_3};
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorU32Allocator, swap};
use crate::opaque::ValueTypeUsize;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_string_view(
        self,
        mut __first: *const basic_string_view<i8, CharTraitsI8>,
        __last: *const basic_string_view<i8, CharTraitsI8>,
        mut __result: *mut basic_string<i8>,
    ) -> InOutResultStringViewPtrString {
        while __first != __last {
            <basic_string<i8>>::assign_2(__result, *__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        InOutResultStringViewPtrString { __in: __first, __out: __result }
    }
}

#[inline]
pub unsafe fn __copy(
    __first: WrapIterStringView,
    __last: WrapIterStringView,
    __result: *mut basic_string<i8>,
) -> InOutResultStringViewPtrWrapIter {
    __copy_move_unwrap_iters(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters(
    __first: WrapIterStringView,
    __last: WrapIterStringView,
    __out_first: *mut basic_string<i8>,
) -> InOutResultStringViewPtrWrapIter {
    let range = __unwrap_range_2::<
        WrapIterStringView,
        *const basic_string_view<i8, CharTraitsI8>,
        __unwrap_iter_impl<WrapIterStringView>,
    >(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_string_view(
        range.first,
        range.second,
        __unwrap_iter::<*mut basic_string<i8>>(__out_first),
    );
    InOutResultStringViewPtrWrapIter {
        __in: __rewrap_range::<
            WrapIterStringView,
            *const basic_string_view<i8, CharTraitsI8>,
            __unwrap_iter_impl<WrapIterStringView>,
        >(__first, result.__in),
        __out: __rewrap_iter::<*mut basic_string<i8>, *mut basic_string<i8>, __unwrap_iter_impl<*mut basic_string<i8>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_n(
    __first: WrapIterStringView,
    __n: isize,
    __result: *mut basic_string<i8>,
) -> InOutResultStringViewPtrWrapIter {
    if __n <= 0 {
        return InOutResultStringViewPtrWrapIter { __in: __first, __out: __result };
    }
    __copy(__first, __first.add(__n), __result)
}

/// generic implementation
#[inline]
pub unsafe fn __count_str(
    mut __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __value: *const i8,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
        if *__invoke_identity::<*const i8>(__proj, __first.deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __wrap_iter::<*const i8>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_string(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __value: *const [i8; 18],
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !eq_wrap_iter::<basic_string<i8>>(__first, __last) {
        if eq_str(__invoke_identity::<*mut basic_string<i8>>(__proj, __first.deref()), __value as *const i8) {
            r = r.wrapping_add(1);
        }
        __wrap_iter::<*mut basic_string<i8>>::inc_2(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_if(
    mut __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    __pred: *mut TargetFeaturesClosure,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !eq_wrap_iter_wrap_iter::<u32>(__first, __last) {
        if __invoke_ref_8::<TargetFeaturesClosure, u32, bool, 0, (), 0>(
            __pred,
            *__invoke_identity::<*const u32>(__proj, __first.deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter::<*const u32>::inc(&raw mut __first);
    }
    counter
}

impl FindGenericClosureStringI8_4 {
    #[inline]
    pub unsafe fn call_string(this: *const Self, __val: *const basic_string<i8>) -> bool {
        eq_str(__val, (*this).__value as *const i8)
    }
}

impl FindGenericClosureStringViewString {
    #[inline]
    pub unsafe fn call_string_view(this: *const Self, __val: basic_string_view<i8, CharTraitsI8>) -> bool {
        eq(__val, <basic_string<i8>>::to_string_view((*this).__value))
    }
}

#[inline]
pub unsafe fn iter_swap_variable(__a: __wrap_iter<*mut Variable>, __b: __wrap_iter<*mut Variable>) {
    swap_ref_3::<Variable>(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_usize(
    __a: *mut VectorElementOfImplCorpusTypeAllocator,
    __b: *mut VectorElementOfImplCorpusTypeAllocator,
) {
    swap::<usize>(__a, __b);
}

impl IterOpsClassicAlgPolicy {
    /// iter_swap
    #[inline]
    pub unsafe fn iter_swap_variable(__a: __wrap_iter<*mut Variable>, __b: __wrap_iter<*mut Variable>) {
        iter_swap_variable(__a, __b);
    }

    /// advance with sentinel, a la std::ranges::advance -- RandomIterator specialization
    #[inline]
    pub unsafe fn __advance_to_u32(
        __iter: *mut __wrap_iter<*mut u32>,
        __count: isize,
        __sentinel: __wrap_iter<*mut u32>,
        p4: random_access_iterator_tag,
    ) -> isize {
        let mut dist = Self::distance::<__wrap_iter<*mut u32>>(*__iter, __sentinel);
        rt::check!(__count == 0 || (dist < 0) == (__count < 0), __libcpp_verbose_abort(c"%s".as_ptr(), c"iterator_operations.h:209: libc++ Hardening assertion __count == 0 || (__dist < 0) == (__count < 0) failed: __sentinel must precede __iter when __count < 0\n".as_ptr()));
        if __count < 0 {
            dist = if dist > __count { dist } else { __count };
        } else {
            dist = if dist < __count { dist } else { __count };
        }
        __wrap_iter::<*mut u32>::add_assign(__iter, dist);
        __count.wrapping_sub(dist)
    }
}

/// One-sided binary search, aka meta binary search, has been in the public domain for decades, and has the general
/// advantage of being \Omega(1) rather than the classic algorithm's \Omega(log(n)), with the downside of executing at
/// most 2*log(n) comparisons vs the classic algorithm's exact log(n). There are two scenarios in which it really shines:
/// the first one is when operating over non-random-access iterators, because the classic algorithm requires knowing the
/// container's size upfront, which adds \Omega(n) iterator increments to the complexity. The second one is when you're
/// traversing the container in order, trying to fast-forward to the next value: in that case, the classic algorithm
/// would yield \Omega(n*log(n)) comparisons and, for non-random-access iterators, \Omega(n^2) iterator increments,
/// whereas the one-sided version will yield O(n) operations on both counts, with a \Omega(log(n)) bound on the number of
/// comparisons.
#[inline]
pub unsafe fn __lower_bound_onesided(
    mut __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __value: *const u32,
    __comp: *mut LessVoid,
) -> __wrap_iter<*mut u32> {
    // step = 0, ensuring we can always short-circuit when distance is 1 later on
    if eq_wrap_iter::<u32>(__first, __last) || !__invoke_u32(*__comp, *__first.deref(), *__value) {
        return __first;
    }
    let mut step: isize = 1;
    while !eq_wrap_iter::<u32>(__first, __last) {
        let mut it = __first;
        let dist = step.wrapping_sub(IterOpsClassicAlgPolicy::__advance_to_isize::<
            __wrap_iter<*mut u32>,
            __wrap_iter<*mut u32>,
            random_access_iterator_tag,
        >(&raw mut it, step, __last));
        // once we reach the last range where needle can be we must start
        // looking inwards, bisecting that range
        if eq_wrap_iter::<u32>(it, __last) || !__invoke_u32(*__comp, *it.deref(), *__value) {
            // we've already checked the previous value and it was less, we can save
            // one comparison by skipping bisection
            if dist == 1 {
                return it;
            }
            let mut proj = rt::room!(__identity);
            return __lower_bound_bisecting::<u32>(__first, __value, dist, __comp, &raw mut proj);
        }
        // range not found, move forward!
        __first = it;
        step <<= 1;
    }
    __first
}

#[inline]
pub unsafe fn __max_element(
    mut __first: __map_const_iterator<TreeConstIteratorStringValueTypeUsize>,
    __last: __map_const_iterator<TreeConstIteratorStringValueTypeUsize>,
    __comp: *mut PrintAuditClosure,
) -> __map_const_iterator<TreeConstIteratorStringValueTypeUsize> {
    if ne_tree_const_iterator::<basic_string<i8>, usize, __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize>>(
        __first, __last,
    ) {
        let mut i = __first;
        while ne_tree_const_iterator::<
            basic_string<i8>,
            usize,
            __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize>,
        >(*__map_const_iterator::<TreeConstIteratorStringValueTypeUsize>::inc(&raw mut i), __last)
        {
            if PrintAuditClosure::call(
                __comp,
                __map_const_iterator::<TreeConstIteratorStringValueTypeUsize>::deref(&raw const __first),
                __map_const_iterator::<TreeConstIteratorStringValueTypeUsize>::deref(&raw const i),
            ) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element(
    mut __first: __wrap_iter<*mut TargetFlagEntry>,
    __last: __wrap_iter<*mut TargetFlagEntry>,
    __comp: *mut RecordTargetFlagsClosure,
    __proj: __identity,
) -> __wrap_iter<*mut TargetFlagEntry> {
    if eq_wrap_iter::<TargetFlagEntry>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !eq_wrap_iter::<TargetFlagEntry>(*__wrap_iter::<*mut TargetFlagEntry>::inc_2(&raw mut i), __last) {
        if __invoke_ref_4::<RecordTargetFlagsClosure, TargetFlagEntry>(
            __comp,
            __invoke_identity::<*mut TargetFlagEntry>(__proj, i.deref()),
            __invoke_identity::<*mut TargetFlagEntry>(__proj, __first.deref()),
        ) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn min_element(
    __first: __wrap_iter<*mut TargetFlagEntry>,
    __last: __wrap_iter<*mut TargetFlagEntry>,
    mut __comp: RecordTargetFlagsClosure,
) -> __wrap_iter<*mut TargetFlagEntry> {
    algorithm::__min_element::<__wrap_iter<*mut TargetFlagEntry>, *mut RecordTargetFlagsClosure, RecordTargetFlagsClosure>(
        __first,
        __last,
        &raw mut __comp,
    )
}

#[inline]
pub unsafe fn __partial_sort_impl(
    __first: *mut VectorElementOfImplCorpusTypeAllocator,
    __middle: *mut VectorElementOfImplCorpusTypeAllocator,
    __last: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
) -> *mut VectorElementOfImplCorpusTypeAllocator {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut VectorElementOfImplCorpusTypeAllocator>(__middle, __last);
    }
    __make_heap::<VectorElementOfImplCorpusTypeAllocator, DataflowReducerReduceClosure>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if DataflowReducerReduceClosure::call(__comp, i, __first) {
            IterOpsClassicAlgPolicy::iter_swap_usize(i, __first);
            __sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr::<VectorElementOfImplCorpusTypeAllocator, DataflowReducerReduceClosure>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __sift_up_reduce_closure(
    __first: *mut VectorElementOfImplCorpusTypeAllocator,
    mut __last: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if DataflowReducerReduceClosure::call(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            rt::scoped!(
                VectorElementOfImplCorpusTypeAllocator,
                t = VectorElementOfImplCorpusTypeAllocator::new_move(IterOpsClassicAlgPolicy::__iter_move::<
                    VectorElementOfImplCorpusTypeAllocator,
                >(__last))
            );
            loop {
                VectorElementOfImplCorpusTypeAllocator::assign_move(
                    __last,
                    IterOpsClassicAlgPolicy::__iter_move::<VectorElementOfImplCorpusTypeAllocator>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !DataflowReducerReduceClosure::call(__comp, ptr, &raw const t) {
                    break;
                }
            }
            VectorElementOfImplCorpusTypeAllocator::assign_move(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_rarity_state_entry(
    __first: __wrap_iter<*mut RarityStateEntry>,
    mut __last: __wrap_iter<*mut RarityStateEntry>,
    __comp: *mut less<RarityStateEntry>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.add(__len);
        let p = ptr.deref() as *const RarityStateEntry;
        let p_2 = (*__wrap_iter::<*mut RarityStateEntry>::dec(&raw mut __last)).deref() as *const RarityStateEntry;
        if (*__comp).call_rarity_state_entry(*p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_3::<RarityStateEntry>(__last);
            loop {
                *__last.deref() = *IterOpsClassicAlgPolicy::__iter_move_3::<RarityStateEntry>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.add(__len);
                if !(*__comp).call_rarity_state_entry(*ptr.deref(), t) {
                    break;
                }
            }
            *__last.deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __set_difference(
    __first1: *mut __wrap_iter<*mut u32>,
    __last1: *mut __wrap_iter<*mut u32>,
    __first2: *mut __wrap_iter<*mut u32>,
    __last2: *mut __wrap_iter<*mut u32>,
    __result: *mut back_insert_iterator<VectorU32Allocator>,
    __comp: *mut LessVoid,
) -> InOutResultU32PtrWrapIterU32VectorBackInsertIterator_2 {
    while !eq_wrap_iter::<u32>(*__first1, *__last1) && !eq_wrap_iter::<u32>(*__first2, *__last2) {
        if (*__comp).call_u32_u32(*(*__first1).deref(), *(*__first2).deref()) {
            back_insert_iterator::<VectorU32Allocator>::assign_3(
                back_insert_iterator::<VectorU32Allocator>::deref(__result),
                *(*__first1).deref(),
            );
            __wrap_iter::<*mut u32>::inc_2(__first1);
        } else if (*__comp).call_u32_u32(*(*__first2).deref(), *(*__first1).deref()) {
            __wrap_iter::<*mut u32>::inc_2(__first2);
        } else {
            __wrap_iter::<*mut u32>::inc_2(__first1);
            __wrap_iter::<*mut u32>::inc_2(__first2);
        }
    }
    __copy_vector_back_insert_iterator::<__wrap_iter<*mut u32>, u32>(*__first1, *__last1, *__result)
}

#[inline]
pub unsafe fn set_difference(
    mut __first1: __wrap_iter<*mut u32>,
    mut __last1: __wrap_iter<*mut u32>,
    mut __first2: __wrap_iter<*mut u32>,
    mut __last2: __wrap_iter<*mut u32>,
    mut __result: back_insert_iterator<VectorU32Allocator>,
) -> back_insert_iterator<VectorU32Allocator> {
    __set_difference(
        &raw mut __first1,
        &raw mut __last1,
        &raw mut __first2,
        &raw mut __last2,
        &raw mut __result,
        &mut rt::zeroed!(LessVoid),
    )
    .__out
}

/// Helper for __set_intersection() with one-sided binary search: populate result and advance input iterators if they
/// are found to potentially contain the same value in two consecutive calls. This function is very intimately related to
/// the way it is used and doesn't attempt to abstract that, it's not appropriate for general usage outside of its
/// context.
#[inline]
pub unsafe fn __set_intersection_add_output_if_equal(
    __may_be_equal: bool,
    __first1: *mut __wrap_iter<*mut u32>,
    __first2: *mut __wrap_iter<*mut u32>,
    __result: *mut back_insert_iterator<VectorU32Allocator>,
    __prev_may_be_equal: *mut bool,
) {
    if __may_be_equal && *__prev_may_be_equal {
        back_insert_iterator::<VectorU32Allocator>::assign_3(
            back_insert_iterator::<VectorU32Allocator>::deref(__result),
            *(*__first1).deref(),
        );
        __wrap_iter::<*mut u32>::inc_2(__first1);
        __wrap_iter::<*mut u32>::inc_2(__first2);
        *__prev_may_be_equal = false;
    } else {
        *__prev_may_be_equal = __may_be_equal;
    }
}

/// With forward iterators we can make multiple passes over the data, allowing the use of one-sided binary search to
/// reduce best-case complexity to log(N). Understanding how we can use binary search and still respect complexity
/// guarantees is _not_ straightforward: the guarantee is "at most 2*(N+M)-1 comparisons", and one-sided binary search
/// will necessarily overshoot depending on the position of the needle in the haystack -- for instance, if we're
/// searching for 3 in (1, 2, 3, 4), we'll check if 3<1, then 3<2, then 3<4, and, finally, 3<3, for a total of 4
/// comparisons, when linear search would have yielded 3. However, because we won't need to perform the intervening
/// reciprocal comparisons (ie 1<3, 2<3, 4<3), that extra comparison doesn't run afoul of the guarantee. Additionally,
/// this type of scenario can only happen for match distances of up to 5 elements, because 2*log2(8) is 6, and we'll
/// still be worse-off at position 5 of an 8-element set. From then onwards these scenarios can't happen. TL;DR: we'll be
/// 1 comparison worse-off compared to the classic linear-searching algorithm if matching position 3 of a set with 4
/// elements, or position 5 if the set has 7 or 8 elements, but we'll never exceed the complexity guarantees from the
/// standard.
#[inline]
pub unsafe fn __set_intersection(
    mut __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    mut __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    mut __result: back_insert_iterator<VectorU32Allocator>,
    __comp: *mut LessVoid,
    p7: forward_iterator_tag,
    p8: forward_iterator_tag,
) -> SetIntersectionResultU32 {
    let mut prev_may_be_equal = false;
    while !eq_wrap_iter::<u32>(__first2, __last2) {
        let mut first1_next = __lower_bound_onesided(__first1, __last1, __first2.deref(), __comp);
        swap_ref::<__wrap_iter<*mut u32>>(&raw mut first1_next, &raw mut __first1);
        // keeping in mind that a==b iff !(a<b) && !(b<a):
        // if we can't advance __first1, that means !(*__first1 < *_first2), therefore __may_be_equal==true
        __set_intersection_add_output_if_equal(
            eq_wrap_iter::<u32>(__first1, first1_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
        if eq_wrap_iter::<u32>(__first1, __last1) {
            break;
        }
        let mut first2_next = __lower_bound_onesided(__first2, __last2, __first1.deref(), __comp);
        swap_ref::<__wrap_iter<*mut u32>>(&raw mut first2_next, &raw mut __first2);
        __set_intersection_add_output_if_equal(
            eq_wrap_iter::<u32>(__first2, first2_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
    }
    SetIntersectionResultU32::new(
        IterOpsClassicAlgPolicy::next::<__wrap_iter<*mut u32>>(__first1, __last1),
        IterOpsClassicAlgPolicy::next::<__wrap_iter<*mut u32>>(__first2, __last2),
        __result,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __set_union_result {
    pub __in1: __wrap_iter<*mut u32>,
    pub __in2: __wrap_iter<*mut u32>,
    pub __out: back_insert_iterator<VectorU32Allocator>,
}

impl __set_union_result {
    /// need a constructor as C++03 aggregate init is hard
    #[inline]
    pub unsafe fn new(
        __in_iter1: __wrap_iter<*mut u32>,
        __in_iter2: __wrap_iter<*mut u32>,
        __out_iter: back_insert_iterator<VectorU32Allocator>,
    ) -> Self {
        Self { __in1: __in_iter1, __in2: __in_iter2, __out: __out_iter }
    }
}

#[inline]
pub unsafe fn __set_union(
    mut __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    mut __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    mut __result: back_insert_iterator<VectorU32Allocator>,
    __comp: *mut LessVoid,
) -> __set_union_result {
    while !eq_wrap_iter::<u32>(__first1, __last1) {
        if eq_wrap_iter::<u32>(__first2, __last2) {
            let ret1 = __copy_vector_back_insert_iterator::<__wrap_iter<*mut u32>, u32>(__first1, __last1, __result);
            return __set_union_result::new(ret1.__in, __first2, ret1.__out);
        }
        if (*__comp).call_u32_u32(*__first2.deref(), *__first1.deref()) {
            back_insert_iterator::<VectorU32Allocator>::assign_3(
                back_insert_iterator::<VectorU32Allocator>::deref(&raw mut __result),
                *__first2.deref(),
            );
            __wrap_iter::<*mut u32>::inc_2(&raw mut __first2);
        } else {
            if !(*__comp).call_u32_u32(*__first1.deref(), *__first2.deref()) {
                __wrap_iter::<*mut u32>::inc_2(&raw mut __first2);
            }
            back_insert_iterator::<VectorU32Allocator>::assign_3(
                back_insert_iterator::<VectorU32Allocator>::deref(&raw mut __result),
                *__first1.deref(),
            );
            __wrap_iter::<*mut u32>::inc_2(&raw mut __first1);
        }
    }
    let ret2 = __copy_vector_back_insert_iterator::<__wrap_iter<*mut u32>, u32>(__first2, __last2, __result);
    __set_union_result::new(__first1, ret2.__in, ret2.__out)
}

#[inline]
pub unsafe fn set_union_with_comp(
    __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    __result: back_insert_iterator<VectorU32Allocator>,
    mut __comp: LessVoid,
) -> back_insert_iterator<VectorU32Allocator> {
    __set_union(__first1, __last1, __first2, __last2, __result, &raw mut __comp).__out
}

#[inline]
pub unsafe fn set_union(
    __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    __result: back_insert_iterator<VectorU32Allocator>,
) -> back_insert_iterator<VectorU32Allocator> {
    set_union_with_comp(__first1, __last1, __first2, __last2, __result, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn __sift_down(
    __first: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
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
        && DataflowReducerReduceClosure::call(__comp, __first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if DataflowReducerReduceClosure::call(__comp, __first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::scoped!(
        VectorElementOfImplCorpusTypeAllocator,
        top = VectorElementOfImplCorpusTypeAllocator::new_move(IterOpsClassicAlgPolicy::__iter_move::<
            VectorElementOfImplCorpusTypeAllocator,
        >(__first.offset(__start)))
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        VectorElementOfImplCorpusTypeAllocator::assign_move(
            __first.offset(__start),
            IterOpsClassicAlgPolicy::__iter_move::<VectorElementOfImplCorpusTypeAllocator>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && DataflowReducerReduceClosure::call(__comp, __first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if DataflowReducerReduceClosure::call(__comp, __first.offset(child), &raw const top) {
            break;
        }
    }
    VectorElementOfImplCorpusTypeAllocator::assign_move(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __floyd_sift_down_reduce_closure(
    __first: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
    __len: isize,
) -> *mut VectorElementOfImplCorpusTypeAllocator {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && DataflowReducerReduceClosure::call(__comp, child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        VectorElementOfImplCorpusTypeAllocator::assign_move(
            hole,
            IterOpsClassicAlgPolicy::__iter_move::<VectorElementOfImplCorpusTypeAllocator>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_rarity_state_entry(
    __first: __wrap_iter<*mut RarityStateEntry>,
    __comp: *mut less<RarityStateEntry>,
    __len: isize,
) -> __wrap_iter<*mut RarityStateEntry> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter::<*mut RarityStateEntry>::add_assign(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_rarity_state_entry(*child_i.deref(), *child_i.add(1).deref())
        {
            // right-child exists and is greater than left-child
            __wrap_iter::<*mut RarityStateEntry>::inc_2(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.deref() = *IterOpsClassicAlgPolicy::__iter_move_3::<RarityStateEntry>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3(
    __x: *mut VectorElementOfImplCorpusTypeAllocator,
    __y: *mut VectorElementOfImplCorpusTypeAllocator,
    __z: *mut VectorElementOfImplCorpusTypeAllocator,
    __c: *mut DataflowReducerReduceClosure,
) -> bool {
    // if x <= y
    if !DataflowReducerReduceClosure::call(__c, __y, __x) {
        // if y <= z
        if !DataflowReducerReduceClosure::call(__c, __z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap_usize(__y, __z); // x <= z && y < z
        // if x > y
        if DataflowReducerReduceClosure::call(__c, __y, __x) {
            IterOpsClassicAlgPolicy::iter_swap_usize(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if DataflowReducerReduceClosure::call(__c, __z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_usize(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap_usize(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if DataflowReducerReduceClosure::call(__c, __z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_usize(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4(
    __x1: *mut VectorElementOfImplCorpusTypeAllocator,
    __x2: *mut VectorElementOfImplCorpusTypeAllocator,
    __x3: *mut VectorElementOfImplCorpusTypeAllocator,
    __x4: *mut VectorElementOfImplCorpusTypeAllocator,
    __c: *mut DataflowReducerReduceClosure,
) {
    __sort3(__x1, __x2, __x3, __c);
    if DataflowReducerReduceClosure::call(__c, __x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap_usize(__x3, __x4);
        if DataflowReducerReduceClosure::call(__c, __x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap_usize(__x2, __x3);
            if DataflowReducerReduceClosure::call(__c, __x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap_usize(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5(
    __x1: *mut VectorElementOfImplCorpusTypeAllocator,
    __x2: *mut VectorElementOfImplCorpusTypeAllocator,
    __x3: *mut VectorElementOfImplCorpusTypeAllocator,
    __x4: *mut VectorElementOfImplCorpusTypeAllocator,
    __x5: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
) {
    __sort4(__x1, __x2, __x3, __x4, __comp);
    if DataflowReducerReduceClosure::call(__comp, __x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap_usize(__x4, __x5);
        if DataflowReducerReduceClosure::call(__comp, __x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap_usize(__x3, __x4);
            if DataflowReducerReduceClosure::call(__comp, __x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap_usize(__x2, __x3);
                if DataflowReducerReduceClosure::call(__comp, __x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap_usize(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort(
    __first: *mut VectorElementOfImplCorpusTypeAllocator,
    __last: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if DataflowReducerReduceClosure::call(__comp, i, j) {
            rt::scoped!(
                VectorElementOfImplCorpusTypeAllocator,
                t = VectorElementOfImplCorpusTypeAllocator::new_move(IterOpsClassicAlgPolicy::__iter_move::<
                    VectorElementOfImplCorpusTypeAllocator,
                >(i))
            );
            let mut k = j;
            j = i;
            loop {
                VectorElementOfImplCorpusTypeAllocator::assign_move(
                    j,
                    IterOpsClassicAlgPolicy::__iter_move::<VectorElementOfImplCorpusTypeAllocator>(k),
                );
                j = k;
                if !(j != __first
                    && DataflowReducerReduceClosure::call(__comp, &raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            VectorElementOfImplCorpusTypeAllocator::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded(
    __first: *mut VectorElementOfImplCorpusTypeAllocator,
    __last: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if DataflowReducerReduceClosure::call(__comp, i, j) {
            rt::scoped!(
                VectorElementOfImplCorpusTypeAllocator,
                t = VectorElementOfImplCorpusTypeAllocator::new_move(IterOpsClassicAlgPolicy::__iter_move::<
                    VectorElementOfImplCorpusTypeAllocator,
                >(i))
            );
            let mut k = j;
            j = i;
            loop {
                VectorElementOfImplCorpusTypeAllocator::assign_move(
                    j,
                    IterOpsClassicAlgPolicy::__iter_move::<VectorElementOfImplCorpusTypeAllocator>(k),
                );
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                if !DataflowReducerReduceClosure::call(__comp, &raw const t, k) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            VectorElementOfImplCorpusTypeAllocator::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete(
    __first: *mut VectorElementOfImplCorpusTypeAllocator,
    mut __last: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if DataflowReducerReduceClosure::call(__comp, __last, __first) {
                IterOpsClassicAlgPolicy::iter_swap_usize(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3(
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
            __sort4(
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
            __sort5(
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
    __sort3(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if DataflowReducerReduceClosure::call(__comp, i, j) {
            rt::scoped!(
                VectorElementOfImplCorpusTypeAllocator,
                t = VectorElementOfImplCorpusTypeAllocator::new_move(IterOpsClassicAlgPolicy::__iter_move::<
                    VectorElementOfImplCorpusTypeAllocator,
                >(i))
            );
            let mut k = j;
            j = i;
            loop {
                VectorElementOfImplCorpusTypeAllocator::assign_move(
                    j,
                    IterOpsClassicAlgPolicy::__iter_move::<VectorElementOfImplCorpusTypeAllocator>(k),
                );
                j = k;
                if !(j != __first
                    && DataflowReducerReduceClosure::call(__comp, &raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            VectorElementOfImplCorpusTypeAllocator::assign_move(j, &raw mut t);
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
pub unsafe fn __partition_with_equals_on_right(
    mut __first: *mut VectorElementOfImplCorpusTypeAllocator,
    mut __last: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
) -> pair<*mut VectorElementOfImplCorpusTypeAllocator, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(
        VectorElementOfImplCorpusTypeAllocator,
        pivot = VectorElementOfImplCorpusTypeAllocator::new_move(IterOpsClassicAlgPolicy::__iter_move::<
            VectorElementOfImplCorpusTypeAllocator,
        >(__first))
    );
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !DataflowReducerReduceClosure::call(__comp, __first, &raw const pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !DataflowReducerReduceClosure::call(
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
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if DataflowReducerReduceClosure::call(__comp, __last, &raw const pivot) {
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
        IterOpsClassicAlgPolicy::iter_swap_usize(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !DataflowReducerReduceClosure::call(__comp, __first, &raw const pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if DataflowReducerReduceClosure::call(__comp, __last, &raw const pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        VectorElementOfImplCorpusTypeAllocator::assign_move(
            begin,
            IterOpsClassicAlgPolicy::__iter_move::<VectorElementOfImplCorpusTypeAllocator>(pivot_pos),
        );
    }
    VectorElementOfImplCorpusTypeAllocator::assign_move(pivot_pos, &raw mut pivot);
    make_pair::<*mut VectorElementOfImplCorpusTypeAllocator, bool>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left(
    mut __first: *mut VectorElementOfImplCorpusTypeAllocator,
    mut __last: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
) -> *mut VectorElementOfImplCorpusTypeAllocator {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(
        VectorElementOfImplCorpusTypeAllocator,
        pivot = VectorElementOfImplCorpusTypeAllocator::new_move(IterOpsClassicAlgPolicy::__iter_move::<
            VectorElementOfImplCorpusTypeAllocator,
        >(__first))
    );
    if DataflowReducerReduceClosure::call(__comp, &raw const pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if DataflowReducerReduceClosure::call(__comp, &raw const pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !DataflowReducerReduceClosure::call(__comp, &raw const pivot, __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !DataflowReducerReduceClosure::call(__comp, &raw const pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_usize(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if DataflowReducerReduceClosure::call(__comp, &raw const pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !DataflowReducerReduceClosure::call(__comp, &raw const pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        VectorElementOfImplCorpusTypeAllocator::assign_move(
            begin,
            IterOpsClassicAlgPolicy::__iter_move::<VectorElementOfImplCorpusTypeAllocator>(pivot_pos),
        );
    }
    VectorElementOfImplCorpusTypeAllocator::assign_move(pivot_pos, &raw mut pivot);
    __first
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort(
    mut __first: *mut VectorElementOfImplCorpusTypeAllocator,
    mut __last: *mut VectorElementOfImplCorpusTypeAllocator,
    __comp: *mut DataflowReducerReduceClosure,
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
                if DataflowReducerReduceClosure::call(__comp, __last, __first) {
                    IterOpsClassicAlgPolicy::iter_swap_usize(__first, __last);
                }
                return;
            }
            3 => {
                __sort3(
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
                __sort4(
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
                __sort5(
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
                __insertion_sort(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort::<VectorElementOfImplCorpusTypeAllocator, DataflowReducerReduceClosure>(
                __first, __last, __last, __comp,
            );
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap_usize(__first, __first.offset(half_len));
        } else {
            __sort3(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !DataflowReducerReduceClosure::call(__comp, __first.sub(1), __first) {
            __first = __partition_with_equals_on_left(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete(__first, i, __comp);
            if __insertion_sort_incomplete(i.add(1), __last, __comp) {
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
        __introsort(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}
