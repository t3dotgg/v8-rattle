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
// From third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/max_element.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/none_of.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/set_difference.h, third_party/libc++/src/include/__algorithm/set_intersection.h, third_party/libc++/src/include/__algorithm/set_union.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/stable_sort.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::mutate_command::PrintAuditClosure;
use crate::experimental::redline::copies::lib::utility::swap;
use crate::experimental::redline::core_::builder::{BuilderSlot, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType};
use crate::experimental::redline::corpus::corpus::OnAddedClosure;
use crate::experimental::redline::engine::fuzzer::TargetFlagEntry;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::minimizer::minimizer::DataflowReducerReduceClosure;
use crate::experimental::redline::mutators::explore::ExploreMutatorMutateClosure;
use crate::experimental::redline::mutators::probing::ProbingMutatorMutateClosure;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::{
    FindGenericClosure, InOutResultU32WrapIter, IterOpsClassicAlgPolicy, LessVoid, SetIntersectionResultU32,
    __any_of_ptr_wrap_iter_identity_2, __buffered_inplace_merge, __buffered_inplace_merge_pair, __copy, __copy_impl,
    __find_if_ptr_3, __in_out_result, __invert, __lower_bound_bisecting_void, __make_heap, __move_2, __move_3,
    __partial_sort, __rotate, __sort_heap, __unwrap_iter_impl, __upper_bound, __upper_bound_ref_pair, find_if,
    find_if_3, find_if_wrap_iter_wrap_iter, lower_bound_with_comp,
};
use crate::lib::functional::__identity;
use crate::lib::iterator::{
    __wrap_iter, back_insert_iterator, eq_wrap_iter, forward_iterator_tag, random_access_iterator_tag,
};
use crate::lib::map::{MapConstIteratorUsizeString, ne_tree_const_iterator};
use crate::lib::memory::{__construct_at_with_arg, __construct_at_with_arg_3, __destruct_n, allocator, unique_ptr_2};
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::type_traits::{__invoke_closure, __invoke_closure_3, __invoke_identity, __invoke_void};
use crate::lib::utility::{PairUsizeVector, make_pair, pair, swap_mut};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __any_of(
    __first: Ptr<Ptr<i8>>,
    __last: Ptr<Ptr<i8>>,
    __pred: impl Fn(Ptr<i8>) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_ptr_3::<_, *const i8>(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn any_of(
    __first: __wrap_iter<Ptr<PrivateName>>,
    __last: __wrap_iter<Ptr<PrivateName>>,
    __pred: impl Fn(Ptr<PrivateName>) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_ptr_wrap_iter_identity_2(__first, __last, __pred, proj)
}

impl __copy_impl {
    #[inline]
    pub unsafe fn call_builtin_global(
        self,
        mut __first: Ptr<BuiltinGlobal>,
        __last: Ptr<BuiltinGlobal>,
        mut __result: Ptr<BuiltinGlobal>,
    ) -> __in_out_result<Ptr<BuiltinGlobal>, Ptr<BuiltinGlobal>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<BuiltinGlobal>, Ptr<BuiltinGlobal>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_builtin_type(
        self,
        mut __first: Ptr<BuiltinType>,
        __last: Ptr<BuiltinType>,
        mut __result: Ptr<BuiltinType>,
    ) -> __in_out_result<Ptr<BuiltinType>, Ptr<BuiltinType>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<BuiltinType>, Ptr<BuiltinType>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_json_value(
        self,
        mut __first: Ptr<JsonValue>,
        __last: Ptr<JsonValue>,
        mut __result: Ptr<JsonValue>,
    ) -> __in_out_result<Ptr<JsonValue>, Ptr<JsonValue>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<JsonValue>, Ptr<JsonValue>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string_view(
        self,
        mut __first: Ptr<string_view>,
        __last: Ptr<string_view>,
        mut __result: Ptr<string>,
    ) -> __in_out_result<Ptr<string_view>, Ptr<string>> {
        while __first != __last {
            __result.assign_2(*__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<string_view>, Ptr<string>> { __in: __first, __out: __result }
    }
}

/// generic implementation
#[inline]
pub unsafe fn __count(
    __first: __wrap_iter<Ptr<string>>,
    __last: __wrap_iter<Ptr<string>>,
    __value: Ptr<[i8; 18]>,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !eq_wrap_iter(__first, __last) {
        if eq_str(__invoke_identity(__proj, __first.deref()), __value.cast()) {
            r = r.wrapping_add(1);
        }
        __first.inc();
    }
    r
}

#[inline]
pub unsafe fn __count_if(
    __first: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __pred: impl Fn(u32) -> bool + Copy,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !eq_wrap_iter(__first, __last) {
        if __invoke_closure_3(__pred, *__invoke_identity(__proj, __first.deref())) {
            counter = counter.wrapping_add(1);
        }
        __first.inc();
    }
    counter
}

impl FindGenericClosure<Ptr<string_view>, string> {
    #[inline]
    pub unsafe fn call(&self, __val: string_view) -> bool { eq(__val, self.__value.to_basic_string_view()) }
}

impl __invert<Ptr<OnAddedClosure>> {
    #[inline]
    pub unsafe fn call(&self, __x: u32, __y: u32) -> bool { self.__p.call(__y, __x) }
}

impl __invert<Ptr<ExploreMutatorMutateClosure>> {
    #[inline]
    pub unsafe fn call(
        &self,
        __x: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
        __y: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    ) -> bool {
        self.__p.call(__y, __x)
    }
}

impl __invert<Ptr<ProbingMutatorMutateClosure>> {
    #[inline]
    pub unsafe fn call(
        &self,
        __x: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
        __y: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    ) -> bool {
        self.__p.call(__y, __x)
    }
}

pub unsafe fn __half_inplace_merge_on_added_closure(
    mut __first1: Ptr<u32>,
    __last1: Ptr<u32>,
    __first2: __wrap_iter<Ptr<u32>>,
    __last2: __wrap_iter<Ptr<u32>>,
    __result: __wrap_iter<Ptr<u32>>,
    __comp: Ptr<OnAddedClosure>,
) {
    while __first1 != __last1 {
        if eq_wrap_iter(__first2, __last2) {
            __move_2::<_, _, _, _, _, _, __unwrap_iter_impl<__wrap_iter<Ptr<u32>>>, __unwrap_iter_impl<Ptr<u32>>, _>(
                __first1, __last1, __result,
            );
            return;
        }
        if __comp.call(*__first2.deref(), *__first1) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first2);
            __first2.inc();
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_mutate_closure(
    mut __first1: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __last1: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __first2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __result: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ExploreMutatorMutateClosure>,
) {
    while __first1 != __last1 {
        if eq_wrap_iter(__first2, __last2) {
            __move_3::<
                Ptr<pair<BuilderSlot, Ptr<Statement>>>,
                __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
                Ptr<pair<BuilderSlot, Ptr<Statement>>>,
                Ptr<pair<BuilderSlot, Ptr<Statement>>>,
                __unwrap_iter_impl<__wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>>,
                __unwrap_iter_impl<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
            >(__first1, __last1, __result);
            return;
        }
        if __comp.call(__first2.deref(), __first1) {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __first2.inc();
        } else {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_mutate_closure_2(
    mut __first1: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __last1: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __first2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __result: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ProbingMutatorMutateClosure>,
) {
    while __first1 != __last1 {
        if eq_wrap_iter(__first2, __last2) {
            __move_3::<
                Ptr<pair<BuilderSlot, Ptr<Statement>>>,
                __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
                Ptr<pair<BuilderSlot, Ptr<Statement>>>,
                Ptr<pair<BuilderSlot, Ptr<Statement>>>,
                __unwrap_iter_impl<__wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>>,
                __unwrap_iter_impl<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
            >(__first1, __last1, __result);
            return;
        }
        if __comp.call(__first2.deref(), __first1) {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __first2.inc();
        } else {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __inplace_merge_on_added_closure(
    mut __first: __wrap_iter<Ptr<u32>>,
    mut __middle: __wrap_iter<Ptr<u32>>,
    mut __last: __wrap_iter<Ptr<u32>>,
    __comp: Ptr<OnAddedClosure>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<u32>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if __comp.call(*__middle.deref(), *__first.deref()) {
                break;
            }
            __first.inc();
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
        let mut m1: __wrap_iter<Ptr<u32>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<Ptr<u32>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 = __upper_bound(__first, __middle, m2.deref(), __comp, Ptr::to(&mut rt::zeroed!(__identity)));
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(m1.p(), len11);
            m2 = lower_bound_with_comp(__middle, __last, m1.deref(), *__comp);
            len21 = IterOpsClassicAlgPolicy::distance(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_on_added_closure(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_on_added_closure(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_mutate_closure(
    mut __first: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    mut __middle: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    mut __last: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ExploreMutatorMutateClosure>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_pair(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if __comp.call(__middle.deref(), __first.deref()) {
                break;
            }
            __first.inc();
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
        let mut m1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 = __upper_bound_ref_pair(__first, __middle, m2.deref(), __comp, Ptr::to(&mut rt::zeroed!(__identity)));
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(m1.p(), len11);
            m2 = lower_bound_with_comp(__middle, __last, m1.deref(), *__comp);
            len21 = IterOpsClassicAlgPolicy::distance(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_mutate_closure(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_mutate_closure(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_mutate_closure_2(
    mut __first: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    mut __middle: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    mut __last: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ProbingMutatorMutateClosure>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_pair(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if __comp.call(__middle.deref(), __first.deref()) {
                break;
            }
            __first.inc();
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
        let mut m1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 = __upper_bound_ref_pair(__first, __middle, m2.deref(), __comp, Ptr::to(&mut rt::zeroed!(__identity)));
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(m1.p(), len11);
            m2 = lower_bound_with_comp(__middle, __last, m1.deref(), *__comp);
            len21 = IterOpsClassicAlgPolicy::distance(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_mutate_closure_2(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_mutate_closure_2(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

#[inline]
pub unsafe fn iter_swap_variable(__a: __wrap_iter<Ptr<Variable>>, __b: __wrap_iter<Ptr<Variable>>) {
    swap(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_usize(__a: Ptr<vector<usize, allocator<usize>>>, __b: Ptr<vector<usize, allocator<usize>>>) {
    crate::lib::vector::swap(__a, __b);
}

impl IterOpsClassicAlgPolicy {
    /// advance with sentinel, a la std::ranges::advance -- RandomIterator specialization
    #[inline]
    pub unsafe fn __advance_to_u32(
        __iter: Ptr<__wrap_iter<Ptr<u32>>>,
        __count: isize,
        __sentinel: __wrap_iter<Ptr<u32>>,
        p4: random_access_iterator_tag,
    ) -> isize {
        let mut dist = Self::distance(*__iter, __sentinel);
        rt::check!(__count == 0 || (dist < 0) == (__count < 0), __libcpp_verbose_abort(c"%s".as_ptr(), c"iterator_operations.h:209: libc++ Hardening assertion __count == 0 || (__dist < 0) == (__count < 0) failed: __sentinel must precede __iter when __count < 0\n".as_ptr() as *mut i8));
        if __count < 0 {
            dist = if dist > __count { dist } else { __count };
        } else {
            dist = if dist < __count { dist } else { __count };
        }
        __iter.add_assign(dist);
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
    mut __first: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __value: Ptr<u32>,
    __comp: Ptr<LessVoid>,
) -> __wrap_iter<Ptr<u32>> {
    // step = 0, ensuring we can always short-circuit when distance is 1 later on
    if eq_wrap_iter(__first, __last) || !__invoke_void(*__comp, *__first.deref(), *__value) {
        return __first;
    }
    let mut step: isize = 1;
    while !eq_wrap_iter(__first, __last) {
        let mut it = __first;
        let dist = step.wrapping_sub(IterOpsClassicAlgPolicy::__advance_to_isize::<_, _, random_access_iterator_tag>(
            it.p(),
            step,
            __last,
        ));
        // once we reach the last range where needle can be we must start
        // looking inwards, bisecting that range
        if eq_wrap_iter(it, __last) || !__invoke_void(*__comp, *it.deref(), *__value) {
            // we've already checked the previous value and it was less, we can save
            // one comparison by skipping bisection
            if dist == 1 {
                return it;
            }
            let mut proj = rt::room!(__identity);
            return __lower_bound_bisecting_void(__first, __value, dist, __comp, proj.p());
        }
        // range not found, move forward!
        __first = it;
        step <<= 1;
    }
    __first
}

#[inline]
pub unsafe fn __max_element(
    mut __first: MapConstIteratorUsizeString,
    __last: MapConstIteratorUsizeString,
    __comp: Ptr<PrintAuditClosure>,
) -> MapConstIteratorUsizeString {
    if ne_tree_const_iterator(__first, __last) {
        let i = __first;
        while ne_tree_const_iterator(*i.inc(), __last) {
            if __comp.call(__first.deref(), i.deref()) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_with_proj(
    mut __first: __wrap_iter<Ptr<TargetFlagEntry>>,
    __last: __wrap_iter<Ptr<TargetFlagEntry>>,
    __comp: impl Fn(Ptr<TargetFlagEntry>, Ptr<TargetFlagEntry>) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<Ptr<TargetFlagEntry>> {
    if eq_wrap_iter(__first, __last) {
        return __first;
    }
    let i = __first;
    while !eq_wrap_iter(*i.inc(), __last) {
        if __invoke_closure(__comp, __invoke_identity(__proj, i.deref()), __invoke_identity(__proj, __first.deref())) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element(
    __first: __wrap_iter<Ptr<TargetFlagEntry>>,
    __last: __wrap_iter<Ptr<TargetFlagEntry>>,
    __comp: impl Fn(Ptr<TargetFlagEntry>, Ptr<TargetFlagEntry>) -> bool + Copy,
) -> __wrap_iter<Ptr<TargetFlagEntry>> {
    let proj: __identity = rt::zeroed!(__identity);
    __min_element_with_proj(__first, __last, __comp, proj)
}

#[inline]
pub unsafe fn min_element(
    __first: __wrap_iter<Ptr<TargetFlagEntry>>,
    __last: __wrap_iter<Ptr<TargetFlagEntry>>,
    __comp: impl Fn(Ptr<TargetFlagEntry>, Ptr<TargetFlagEntry>) -> bool + Copy,
) -> __wrap_iter<Ptr<TargetFlagEntry>> {
    __min_element(__first, __last, __comp)
}

#[inline]
pub unsafe fn none_of(
    __first: __wrap_iter<Ptr<KnownKey>>,
    __last: __wrap_iter<Ptr<KnownKey>>,
    __pred: impl Fn(Ptr<KnownKey>) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    !__any_of_ptr_wrap_iter_identity_2(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn __partial_sort_impl(
    __first: Ptr<vector<usize, allocator<usize>>>,
    __middle: Ptr<vector<usize, allocator<usize>>>,
    __last: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
) -> Ptr<vector<usize, allocator<usize>>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp.call(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __pop_heap(
    __first: Ptr<vector<usize, allocator<usize>>>,
    mut __last: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(vector<usize, allocator<usize>>, top = vector::new_move(IterOpsClassicAlgPolicy::__iter_move(__first))); // create a hole at __first
        let mut hole = __floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move(top.p());
        } else {
            hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move(top.p());
            __sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __sift_up(
    __first: Ptr<vector<usize, allocator<usize>>>,
    mut __last: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp.call(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            rt::scoped!(vector<usize, allocator<usize>>, t = vector::new_move(IterOpsClassicAlgPolicy::__iter_move(__last)));
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call(ptr, t.p()) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn remove_if_private_name(
    mut __first: __wrap_iter<Ptr<PrivateName>>,
    __last: __wrap_iter<Ptr<PrivateName>>,
    __pred: impl Fn(Ptr<PrivateName>) -> bool + Copy,
) -> __wrap_iter<Ptr<PrivateName>> {
    __first = find_if_wrap_iter_wrap_iter(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(i.deref()) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_variable(
    mut __first: __wrap_iter<Ptr<Variable>>,
    __last: __wrap_iter<Ptr<Variable>>,
    __pred: impl Fn(Ptr<Variable>) -> bool + Copy,
) -> __wrap_iter<Ptr<Variable>> {
    __first = find_if_wrap_iter_wrap_iter(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(i.deref()) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_string(
    mut __first: __wrap_iter<Ptr<string>>,
    __last: __wrap_iter<Ptr<string>>,
    __pred: impl Fn(Ptr<string>) -> bool + Copy,
) -> __wrap_iter<Ptr<string>> {
    __first = find_if_wrap_iter_wrap_iter(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(i.deref()) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_string_2(
    mut __first: __wrap_iter<Ptr<string>>,
    __last: __wrap_iter<Ptr<string>>,
    __pred: impl Fn(Ptr<string>) -> bool + Copy,
) -> __wrap_iter<Ptr<string>> {
    __first = find_if_3(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(i.deref()) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_u32(
    mut __first: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __pred: impl Fn(u32) -> bool + Copy,
) -> __wrap_iter<Ptr<u32>> {
    __first = find_if(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(*i.deref()) {
                *__first.deref().m() = *i.deref();
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __set_difference(
    __first1: Ptr<__wrap_iter<Ptr<u32>>>,
    __last1: Ptr<__wrap_iter<Ptr<u32>>>,
    __first2: Ptr<__wrap_iter<Ptr<u32>>>,
    __last2: Ptr<__wrap_iter<Ptr<u32>>>,
    __result: Ptr<back_insert_iterator<vector<u32, allocator<u32>>>>,
    __comp: Ptr<LessVoid>,
) -> InOutResultU32WrapIter {
    while !eq_wrap_iter(*__first1, *__last1) && !eq_wrap_iter(*__first2, *__last2) {
        if __comp.call_u32_u32(*(*__first1).deref(), *(*__first2).deref()) {
            (*__result).deref().assign_copy(*(*__first1).deref());
            __first1.inc();
        } else if __comp.call_u32_u32(*(*__first2).deref(), *(*__first1).deref()) {
            __first2.inc();
        } else {
            __first1.inc();
            __first2.inc();
        }
    }
    __copy(*__first1, *__last1, *__result)
}

#[inline]
pub unsafe fn set_difference(
    mut __first1: __wrap_iter<Ptr<u32>>,
    mut __last1: __wrap_iter<Ptr<u32>>,
    mut __first2: __wrap_iter<Ptr<u32>>,
    mut __last2: __wrap_iter<Ptr<u32>>,
    mut __result: back_insert_iterator<vector<u32, allocator<u32>>>,
) -> back_insert_iterator<vector<u32, allocator<u32>>> {
    __set_difference(
        __first1.p(),
        __last1.p(),
        __first2.p(),
        __last2.p(),
        __result.p(),
        Ptr::to(&mut rt::zeroed!(LessVoid)),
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
    __first1: Ptr<__wrap_iter<Ptr<u32>>>,
    __first2: Ptr<__wrap_iter<Ptr<u32>>>,
    __result: Ptr<back_insert_iterator<vector<u32, allocator<u32>>>>,
    __prev_may_be_equal: Ptr<bool>,
) {
    if __may_be_equal && *__prev_may_be_equal {
        (*__result).deref().assign_copy(*(*__first1).deref());
        __first1.inc();
        __first2.inc();
        *__prev_may_be_equal.m() = false;
    } else {
        *__prev_may_be_equal.m() = __may_be_equal;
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
    mut __first1: __wrap_iter<Ptr<u32>>,
    __last1: __wrap_iter<Ptr<u32>>,
    mut __first2: __wrap_iter<Ptr<u32>>,
    __last2: __wrap_iter<Ptr<u32>>,
    mut __result: back_insert_iterator<vector<u32, allocator<u32>>>,
    __comp: Ptr<LessVoid>,
    p7: forward_iterator_tag,
    p8: forward_iterator_tag,
) -> SetIntersectionResultU32 {
    let mut prev_may_be_equal = false;
    while !eq_wrap_iter(__first2, __last2) {
        let mut first1_next = __lower_bound_onesided(__first1, __last1, __first2.deref(), __comp);
        swap_mut(first1_next.p(), __first1.p());
        // keeping in mind that a==b iff !(a<b) && !(b<a):
        // if we can't advance __first1, that means !(*__first1 < *_first2), therefore __may_be_equal==true
        __set_intersection_add_output_if_equal(
            eq_wrap_iter(__first1, first1_next),
            __first1.p(),
            __first2.p(),
            __result.p(),
            prev_may_be_equal.p(),
        );
        if eq_wrap_iter(__first1, __last1) {
            break;
        }
        let mut first2_next = __lower_bound_onesided(__first2, __last2, __first1.deref(), __comp);
        swap_mut(first2_next.p(), __first2.p());
        __set_intersection_add_output_if_equal(
            eq_wrap_iter(__first2, first2_next),
            __first1.p(),
            __first2.p(),
            __result.p(),
            prev_may_be_equal.p(),
        );
    }
    SetIntersectionResultU32::new(
        IterOpsClassicAlgPolicy::next(__first1, __last1),
        IterOpsClassicAlgPolicy::next(__first2, __last2),
        __result,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __set_union_result {
    pub __in1: __wrap_iter<Ptr<u32>>,
    pub __in2: __wrap_iter<Ptr<u32>>,
    pub __out: back_insert_iterator<vector<u32, allocator<u32>>>,
}

impl __set_union_result {
    /// need a constructor as C++03 aggregate init is hard
    #[inline]
    pub unsafe fn new(
        __in_iter1: __wrap_iter<Ptr<u32>>,
        __in_iter2: __wrap_iter<Ptr<u32>>,
        __out_iter: back_insert_iterator<vector<u32, allocator<u32>>>,
    ) -> Self {
        Self { __in1: __in_iter1, __in2: __in_iter2, __out: __out_iter }
    }
}

#[inline]
pub unsafe fn __set_union(
    __first1: __wrap_iter<Ptr<u32>>,
    __last1: __wrap_iter<Ptr<u32>>,
    __first2: __wrap_iter<Ptr<u32>>,
    __last2: __wrap_iter<Ptr<u32>>,
    __result: back_insert_iterator<vector<u32, allocator<u32>>>,
    __comp: Ptr<LessVoid>,
) -> __set_union_result {
    while !eq_wrap_iter(__first1, __last1) {
        if eq_wrap_iter(__first2, __last2) {
            let ret1 = __copy(__first1, __last1, __result);
            return __set_union_result::new(ret1.__in, __first2, ret1.__out);
        }
        if __comp.call_u32_u32(*__first2.deref(), *__first1.deref()) {
            __result.deref().assign_copy(*__first2.deref());
            __first2.inc();
        } else {
            if !__comp.call_u32_u32(*__first1.deref(), *__first2.deref()) {
                __first2.inc();
            }
            __result.deref().assign_copy(*__first1.deref());
            __first1.inc();
        }
    }
    let ret2 = __copy(__first2, __last2, __result);
    __set_union_result::new(__first1, ret2.__in, ret2.__out)
}

#[inline]
pub unsafe fn set_union_with_comp(
    __first1: __wrap_iter<Ptr<u32>>,
    __last1: __wrap_iter<Ptr<u32>>,
    __first2: __wrap_iter<Ptr<u32>>,
    __last2: __wrap_iter<Ptr<u32>>,
    __result: back_insert_iterator<vector<u32, allocator<u32>>>,
    mut __comp: LessVoid,
) -> back_insert_iterator<vector<u32, allocator<u32>>> {
    __set_union(__first1, __last1, __first2, __last2, __result, __comp.p()).__out
}

#[inline]
pub unsafe fn set_union(
    __first1: __wrap_iter<Ptr<u32>>,
    __last1: __wrap_iter<Ptr<u32>>,
    __first2: __wrap_iter<Ptr<u32>>,
    __last2: __wrap_iter<Ptr<u32>>,
    __result: back_insert_iterator<vector<u32, allocator<u32>>>,
) -> back_insert_iterator<vector<u32, allocator<u32>>> {
    set_union_with_comp(__first1, __last1, __first2, __last2, __result, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn __sift_down(
    __first: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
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
    if child.wrapping_add(1) < __len && __comp.call(__first.offset(child), __first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::scoped!(vector<usize, allocator<usize>>, top = vector::new_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start))));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(__first.offset(child), __first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call(__first.offset(child), top.p()) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __floyd_sift_down(
    __first: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
    __len: isize,
) -> Ptr<vector<usize, allocator<usize>>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(child_i));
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
    __x: Ptr<vector<usize, allocator<usize>>>,
    __y: Ptr<vector<usize, allocator<usize>>>,
    __z: Ptr<vector<usize, allocator<usize>>>,
    __c: Ptr<DataflowReducerReduceClosure>,
) -> bool {
    // if x <= y
    if !__c.call(__y, __x) {
        // if y <= z
        if !__c.call(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c.call(__y, __x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c.call(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c.call(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4(
    __x1: Ptr<vector<usize, allocator<usize>>>,
    __x2: Ptr<vector<usize, allocator<usize>>>,
    __x3: Ptr<vector<usize, allocator<usize>>>,
    __x4: Ptr<vector<usize, allocator<usize>>>,
    __c: Ptr<DataflowReducerReduceClosure>,
) {
    __sort3(__x1, __x2, __x3, __c);
    if __c.call(__x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c.call(__x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c.call(__x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5(
    __x1: Ptr<vector<usize, allocator<usize>>>,
    __x2: Ptr<vector<usize, allocator<usize>>>,
    __x3: Ptr<vector<usize, allocator<usize>>>,
    __x4: Ptr<vector<usize, allocator<usize>>>,
    __x5: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
) {
    __sort4(__x1, __x2, __x3, __x4, __comp);
    if __comp.call(__x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp.call(__x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp.call(__x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp.call(__x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_on_added_closure(
    __first: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __comp: Ptr<OnAddedClosure>,
) {
    if eq_wrap_iter(__first, __last) {
        return;
    }
    let i = __first;
    i.inc();
    while !eq_wrap_iter(i, __last) {
        let mut j = i;
        j.dec();
        if __comp.call(*i.deref(), *j.deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            let k = j;
            j = i;
            loop {
                *j.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(k);
                j = k;
                if !(!eq_wrap_iter(j, __first) && __comp.call(t, *(*k.dec()).deref())) {
                    break;
                }
            }
            *j.deref().m() = t;
        }
        i.inc();
    }
}

pub unsafe fn __insertion_sort_reduce_closure(
    __first: Ptr<vector<usize, allocator<usize>>>,
    __last: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call(i, j) {
            rt::scoped!(vector<usize, allocator<usize>>, t = vector::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && __comp.call(t.p(), {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_mutate_closure(
    __first: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ExploreMutatorMutateClosure>,
) {
    if eq_wrap_iter(__first, __last) {
        return;
    }
    let i = __first;
    i.inc();
    while !eq_wrap_iter(i, __last) {
        let mut j = i;
        j.dec();
        if __comp.call(i.deref(), j.deref()) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            let k = j;
            j = i;
            loop {
                j.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move_2(k));
                j = k;
                if !(!eq_wrap_iter(j, __first) && __comp.call(t.p(), (*k.dec()).deref())) {
                    break;
                }
            }
            j.deref().assign_move(t.p());
        }
        i.inc();
    }
}

pub unsafe fn __insertion_sort_mutate_closure_2(
    __first: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ProbingMutatorMutateClosure>,
) {
    if eq_wrap_iter(__first, __last) {
        return;
    }
    let i = __first;
    i.inc();
    while !eq_wrap_iter(i, __last) {
        let mut j = i;
        j.dec();
        if __comp.call(i.deref(), j.deref()) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            let k = j;
            j = i;
            loop {
                j.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move_2(k));
                j = k;
                if !(!eq_wrap_iter(j, __first) && __comp.call(t.p(), (*k.dec()).deref())) {
                    break;
                }
            }
            j.deref().assign_move(t.p());
        }
        i.inc();
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded(
    __first: Ptr<vector<usize, allocator<usize>>>,
    __last: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call(i, j) {
            rt::scoped!(vector<usize, allocator<usize>>, t = vector::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp.call(t.p(), {
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete(
    __first: Ptr<vector<usize, allocator<usize>>>,
    mut __last: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if __comp.call(
                {
                    __last = __last.sub(1);
                    __last
                },
                __first,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
        if __comp.call(i, j) {
            rt::scoped!(vector<usize, allocator<usize>>, t = vector::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && __comp.call(t.p(), {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move(t.p());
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
    mut __first: Ptr<vector<usize, allocator<usize>>>,
    mut __last: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
) -> PairUsizeVector {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(vector<usize, allocator<usize>>, pivot = vector::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call(__first, pivot.p()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp.call(
                {
                    __last = __last.sub(1);
                    __last
                },
                pivot.p(),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(__last, pivot.p()) {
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call(__first, pivot.p()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(__last, pivot.p()) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    make_pair::<Ptr<Ptr<vector<usize, allocator<usize>>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left(
    mut __first: Ptr<vector<usize, allocator<usize>>>,
    mut __last: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
) -> Ptr<vector<usize, allocator<usize>>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(vector<usize, allocator<usize>>, pivot = vector::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    if __comp.call(pivot.p(), __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot.p(), __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot.p(), __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot.p(), __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot.p(), __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot.p(), __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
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
    mut __first: Ptr<vector<usize, allocator<usize>>>,
    mut __last: Ptr<vector<usize, allocator<usize>>>,
    __comp: Ptr<DataflowReducerReduceClosure>,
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
                if __comp.call(
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __first,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
                __insertion_sort_reduce_closure(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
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
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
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
        if !__leftmost && !__comp.call(__first.sub(1), __first) {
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

pub unsafe fn __insertion_sort_move_on_added_closure(
    __first1: __wrap_iter<Ptr<u32>>,
    __last1: __wrap_iter<Ptr<u32>>,
    __first2: Ptr<u32>,
    __comp: Ptr<OnAddedClosure>,
) {
    if !eq_wrap_iter(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(unique_ptr_2<u32, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__first2, d.p()));
        let mut last2 = __first2;
        __construct_at_with_arg(last2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter(*__first1.inc(), __last1) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if __comp.call(*__first1.deref(), *i2) {
                __construct_at_with_arg(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && __comp.call(*__first1.deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2.m() = *i2;
                    j2 = j2.sub(1);
                }
                *j2.m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first1);
            } else {
                __construct_at_with_arg(j2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            }
            last2 = last2.add(1);
        }
        h.release();
    }
}

pub unsafe fn __insertion_sort_move_mutate_closure(
    __first1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __first2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __comp: Ptr<ExploreMutatorMutateClosure>,
) {
    if !eq_wrap_iter(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<pair<BuilderSlot, Ptr<Statement>>, Ptr<__destruct_n>>,
            h = unique_ptr_2::with_ptr(__first2, d.p())
        );
        let mut last2 = __first2;
        __construct_at_with_arg_3(last2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter(*__first1.inc(), __last1) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if __comp.call(__first1.deref(), i2) {
                __construct_at_with_arg_3(j2, i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && __comp.call(__first1.deref(), {
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    j2.assign_move(i2);
                    j2 = j2.sub(1);
                }
                j2.assign_move(IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg_3(j2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            }
            last2 = last2.add(1);
        }
        h.release();
    }
}

pub unsafe fn __insertion_sort_move_mutate_closure_2(
    __first1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __first2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __comp: Ptr<ProbingMutatorMutateClosure>,
) {
    if !eq_wrap_iter(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<pair<BuilderSlot, Ptr<Statement>>, Ptr<__destruct_n>>,
            h = unique_ptr_2::with_ptr(__first2, d.p())
        );
        let mut last2 = __first2;
        __construct_at_with_arg_3(last2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter(*__first1.inc(), __last1) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if __comp.call(__first1.deref(), i2) {
                __construct_at_with_arg_3(j2, i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && __comp.call(__first1.deref(), {
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    j2.assign_move(i2);
                    j2 = j2.sub(1);
                }
                j2.assign_move(IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg_3(j2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            }
            last2 = last2.add(1);
        }
        h.release();
    }
}

pub unsafe fn __merge_move_construct_on_added_closure(
    __first1: __wrap_iter<Ptr<u32>>,
    __last1: __wrap_iter<Ptr<u32>>,
    __first2: __wrap_iter<Ptr<u32>>,
    __last2: __wrap_iter<Ptr<u32>>,
    mut __result: Ptr<u32>,
    __comp: Ptr<OnAddedClosure>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(unique_ptr_2<u32, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__result, d.p()));
    loop {
        if eq_wrap_iter(__first1, __last1) {
            while !eq_wrap_iter(__first2, __last2) {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
                __first2.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if eq_wrap_iter(__first2, __last2) {
            while !eq_wrap_iter(__first1, __last1) {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first1.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if __comp.call(*__first2.deref(), *__first1.deref()) {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __first2.inc();
        } else {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            __first1.inc();
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_mutate_closure(
    __first1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __first2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    mut __result: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __comp: Ptr<ExploreMutatorMutateClosure>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(
        unique_ptr_2<pair<BuilderSlot, Ptr<Statement>>, Ptr<__destruct_n>>,
        h = unique_ptr_2::with_ptr(__result, d.p())
    );
    loop {
        if eq_wrap_iter(__first1, __last1) {
            while !eq_wrap_iter(__first2, __last2) {
                __construct_at_with_arg_3(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first2));
                __first2.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if eq_wrap_iter(__first2, __last2) {
            while !eq_wrap_iter(__first1, __last1) {
                __construct_at_with_arg_3(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first1.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if __comp.call(__first2.deref(), __first1.deref()) {
            __construct_at_with_arg_3(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __first2.inc();
        } else {
            __construct_at_with_arg_3(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            __first1.inc();
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_mutate_closure_2(
    __first1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __first2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    mut __result: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __comp: Ptr<ProbingMutatorMutateClosure>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(
        unique_ptr_2<pair<BuilderSlot, Ptr<Statement>>, Ptr<__destruct_n>>,
        h = unique_ptr_2::with_ptr(__result, d.p())
    );
    loop {
        if eq_wrap_iter(__first1, __last1) {
            while !eq_wrap_iter(__first2, __last2) {
                __construct_at_with_arg_3(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first2));
                __first2.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if eq_wrap_iter(__first2, __last2) {
            while !eq_wrap_iter(__first1, __last1) {
                __construct_at_with_arg_3(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first1.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if __comp.call(__first2.deref(), __first1.deref()) {
            __construct_at_with_arg_3(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __first2.inc();
        } else {
            __construct_at_with_arg_3(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            __first1.inc();
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_on_added_closure(
    mut __first1: Ptr<u32>,
    __last1: Ptr<u32>,
    mut __first2: Ptr<u32>,
    __last2: Ptr<u32>,
    __result: __wrap_iter<Ptr<u32>>,
    __comp: Ptr<OnAddedClosure>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
                __first1 = __first1.add(1);
                __result.inc();
            }
            return;
        }
        if __comp.call(*__first2, *__first1) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    while __first2 != __last2 {
        *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
        __first2 = __first2.add(1);
        __result.inc();
    }
}

pub unsafe fn __merge_move_assign_mutate_closure(
    mut __first1: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __last1: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    mut __first2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __last2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __result: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ExploreMutatorMutateClosure>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first1 = __first1.add(1);
                __result.inc();
            }
            return;
        }
        if __comp.call(__first2, __first1) {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    while __first2 != __last2 {
        __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first2));
        __first2 = __first2.add(1);
        __result.inc();
    }
}

pub unsafe fn __merge_move_assign_mutate_closure_2(
    mut __first1: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __last1: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    mut __first2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __last2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __result: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ProbingMutatorMutateClosure>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first1 = __first1.add(1);
                __result.inc();
            }
            return;
        }
        if __comp.call(__first2, __first1) {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    while __first2 != __last2 {
        __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first2));
        __first2 = __first2.add(1);
        __result.inc();
    }
}

pub unsafe fn __stable_sort_move_on_added_closure(
    __first1: __wrap_iter<Ptr<u32>>,
    __last1: __wrap_iter<Ptr<u32>>,
    __comp: Ptr<OnAddedClosure>,
    __len: isize,
    mut __first2: Ptr<u32>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(unique_ptr_2<u32, Ptr<__destruct_n>>, h2 = unique_ptr_2::with_ptr(__first2, d.p()));
            if __comp.call(*(*__last1.dec()).deref(), *__first1.deref()) {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
            }
            h2.release();
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_on_added_closure(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort_on_added_closure(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_on_added_closure(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_on_added_closure(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_mutate_closure(
    __first1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ExploreMutatorMutateClosure>,
    __len: isize,
    mut __first2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<pair<BuilderSlot, Ptr<Statement>>, Ptr<__destruct_n>>,
                h2 = unique_ptr_2::with_ptr(__first2, d.p())
            );
            if __comp.call((*__last1.dec()).deref(), __first1.deref()) {
                __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__last1));
            }
            h2.release();
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_mutate_closure(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort_mutate_closure(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_mutate_closure(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_mutate_closure(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_mutate_closure_2(
    __first1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last1: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ProbingMutatorMutateClosure>,
    __len: isize,
    mut __first2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<pair<BuilderSlot, Ptr<Statement>>, Ptr<__destruct_n>>,
                h2 = unique_ptr_2::with_ptr(__first2, d.p())
            );
            if __comp.call((*__last1.dec()).deref(), __first1.deref()) {
                __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg_3(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__last1));
            }
            h2.release();
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_mutate_closure_2(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort_mutate_closure_2(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_mutate_closure_2(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_mutate_closure_2(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_on_added_closure(
    __first: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __comp: Ptr<OnAddedClosure>,
    __len: isize,
    __buff: Ptr<u32>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if __comp.call(*(*__last.dec()).deref(), *__first.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_on_added_closure(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
        __stable_sort_move_on_added_closure(__first, m, __comp, l2, __buff);
        __stable_sort_move_on_added_closure(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_on_added_closure(
            __buff,
            __buff.offset(l2),
            __buff.offset(l2),
            __buff.offset(__len),
            __first,
            __comp,
        );
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_on_added_closure(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_on_added_closure(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_on_added_closure(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

pub unsafe fn __stable_sort_mutate_closure(
    __first: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ExploreMutatorMutateClosure>,
    __len: isize,
    __buff: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if __comp.call((*__last.dec()).deref(), __first.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_mutate_closure(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
        __stable_sort_move_mutate_closure(__first, m, __comp, l2, __buff);
        __stable_sort_move_mutate_closure(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_mutate_closure(
            __buff,
            __buff.offset(l2),
            __buff.offset(l2),
            __buff.offset(__len),
            __first,
            __comp,
        );
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_mutate_closure(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_mutate_closure(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_mutate_closure(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

pub unsafe fn __stable_sort_mutate_closure_2(
    __first: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __last: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    __comp: Ptr<ProbingMutatorMutateClosure>,
    __len: isize,
    __buff: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if __comp.call((*__last.dec()).deref(), __first.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_mutate_closure_2(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
        __stable_sort_move_mutate_closure_2(__first, m, __comp, l2, __buff);
        __stable_sort_move_mutate_closure_2(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_mutate_closure_2(
            __buff,
            __buff.offset(l2),
            __buff.offset(l2),
            __buff.offset(__len),
            __first,
            __comp,
        );
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_mutate_closure_2(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_mutate_closure_2(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_mutate_closure_2(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}
