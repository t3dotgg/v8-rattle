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
// From third_party/libc++/src/include/__algorithm/adjacent_find.h, third_party/libc++/src/include/__algorithm/all_of.h, third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/binary_search.h, third_party/libc++/src/include/__algorithm/clamp.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_backward.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_end.h, third_party/libc++/src/include/__algorithm/find_first_of.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/for_each.h, third_party/libc++/src/include/__algorithm/for_each_segment.h, third_party/libc++/src/include/__algorithm/half_positive.h, third_party/libc++/src/include/__algorithm/in_out_result.h, third_party/libc++/src/include/__algorithm/includes.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lexicographical_compare.h, third_party/libc++/src/include/__algorithm/lexicographical_compare_three_way.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/make_heap.h, third_party/libc++/src/include/__algorithm/make_projected.h, third_party/libc++/src/include/__algorithm/max.h, third_party/libc++/src/include/__algorithm/max_element.h, third_party/libc++/src/include/__algorithm/min.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/mismatch.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/none_of.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/partition.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/ranges_all_of.h, third_party/libc++/src/include/__algorithm/ranges_any_of.h, third_party/libc++/src/include/__algorithm/ranges_equal.h, third_party/libc++/src/include/__algorithm/ranges_fill.h, third_party/libc++/src/include/__algorithm/ranges_lower_bound.h, third_party/libc++/src/include/__algorithm/ranges_max_element.h, third_party/libc++/src/include/__algorithm/ranges_min_element.h, third_party/libc++/src/include/__algorithm/ranges_sort.h, third_party/libc++/src/include/__algorithm/ranges_transform.h, third_party/libc++/src/include/__algorithm/ranges_upper_bound.h, third_party/libc++/src/include/__algorithm/remove.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/replace.h, third_party/libc++/src/include/__algorithm/reverse.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/set_intersection.h, third_party/libc++/src/include/__algorithm/shuffle.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/simd_utils.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/swap_ranges.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique.h, third_party/libc++/src/include/__algorithm/unique_copy.h, third_party/libc++/src/include/__algorithm/unwrap_iter.h, third_party/libc++/src/include/__algorithm/unwrap_range.h, third_party/libc++/src/include/__algorithm/upper_bound.h
// What libv8.so has in another form than lib/algorithm.rs, or alone.

use super::*;
use crate::lib::iterator::WrapIterFnPtr;
use crate::lib::memory::__to_address_fn;
use crate::lib::string::__constexpr_memmove_fn;
use crate::lib::type_traits::{__invoke_find_generic_closure_fn, __invoke_identity_fn};
use crate::lib::utility::{PairFn, pair_2};
#[cfg(feature = "v8")]
use crate::lib::memory::__assume_valid_range_fn;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_ptr_fn(
        self,
        __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __result: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> InOutResultFn_3 {
        __copy_trivial_impl_fn(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_fn(
    __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __result: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> InOutResultFn_3 {
    __copy_move_unwrap_iters_fn_copy_impl(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_fn(
    __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __result: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
    __copy_fn(__first, __last, __result).__out
}

#[inline]
pub unsafe fn __copy_trivial_impl_fn(
    __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __result: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> InOutResultFn_3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_fn(__result, __first, n);
    InOutResultFn_3 { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fn_copy_impl(
    __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __out_first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> InOutResultFn_3 {
    let range = __unwrap_range_fn(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr_fn(range.first, range.second, __unwrap_iter_fn(__out_first));
    InOutResultFn_3 { __in: __rewrap_range_fn(__first, result.__in), __out: __rewrap_iter_2(__out_first, result.__out) }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fn_classic_alg_policy(
    __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __out_first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> InOutResultFn_3 {
    let range = __unwrap_range_fn(__first, __last);
    let result = rt::zeroed!(__move_impl).call_ptr_ptr_fn(range.first, range.second, __unwrap_iter_fn(__out_first));
    InOutResultFn_3 { __in: __rewrap_range_fn(__first, result.__in), __out: __rewrap_iter_2(__out_first, result.__out) }
}

#[inline]
pub unsafe fn __find_generic_fn(
    __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __value: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __proj: __identity,
) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
    __find_if_identity_ref_fn(__first, __last, Ptr::to(&mut FindGenericClosureFnPtr { __value }), __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindGenericClosureFnPtr {
    pub __value: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
}

impl<T: Copy> FindGenericClosure<Ptr<PairFn<Option<T>>>, PairFn<Option<T>>> {
    #[inline]
    pub unsafe fn call(&self, __val: PairFn<Option<T>>) -> bool { eq_fn(__val, *self.__value) }
}

pub type FindGenericClosureFn = FindGenericClosure<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>,
>;

pub type FindGenericClosureFn_2 = FindGenericClosure<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>,
>;

impl<T: Copy> CallWithVal<PairFn<Option<T>>, Ptr<PairFn<Option<T>>>>
    for FindGenericClosure<Ptr<PairFn<Option<T>>>, PairFn<Option<T>>>
{
    #[inline(always)]
    unsafe fn call(&self, __val: PairFn<Option<T>>) -> bool {
        FindGenericClosure::<Ptr<PairFn<Option<T>>>, PairFn<Option<T>>>::call(self, __val)
    }
}

#[inline]
pub unsafe fn find_fn(
    __first: WrapIterFnPtr,
    __last: WrapIterFnPtr,
    __value: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> WrapIterFnPtr {
    let proj = rt::room!(__identity);
    __rewrap_iter_wrap_iter(
        __first,
        __find_first_fn(__unwrap_iter_fn_wrap_iter(__first), __unwrap_iter_fn_wrap_iter(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn __find_if_identity_ref_3<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __pred: Ptr<FindGenericClosure<Ptr<T>, T>>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, T>: CallWithVal<T, Ptr<T>>,
{
    __assume_valid_range_ptr(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure::<Ptr<T>, _, _, _>(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_identity_ref_fn(
    mut __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    mut __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __pred: Ptr<FindGenericClosureFnPtr>,
    __proj: __identity,
) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
    __assume_valid_range_fn(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure_fn(__pred, *__invoke_identity_fn(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

pub type InOutResultFnPair = __in_out_result<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>>,
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>>,
>;

pub type InOutResultFn = __in_out_result<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
>;

pub type InOutResultFnPtr = __in_out_result<
    Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>>,
    Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>>,
>;

pub type InOutResultFn_2 = __in_out_result<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InOutResultFn_3 {
    pub __in: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    pub __out: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
}

impl __move_impl {
    #[inline]
    pub unsafe fn call_fn<T: Copy>(
        self,
        mut __first: Ptr<PairFn<Option<T>>>,
        __last: Ptr<PairFn<Option<T>>>,
        mut __result: Ptr<PairFn<Option<T>>>,
    ) -> __in_out_result<Ptr<PairFn<Option<T>>>, Ptr<PairFn<Option<T>>>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<PairFn<Option<T>>>, Ptr<PairFn<Option<T>>>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_ptr_ptr_fn(
        self,
        __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __result: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> InOutResultFn_3 {
        __copy_trivial_impl_fn(__first, __last, __result)
    }
}

impl<T: Copy> CallWithFirstMut<Ptr<PairFn<Option<T>>>, Ptr<PairFn<Option<T>>>> for __move_impl {
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<PairFn<Option<T>>>,
        __last: Ptr<PairFn<Option<T>>>,
        __result: Ptr<PairFn<Option<T>>>,
    ) -> __in_out_result<Ptr<PairFn<Option<T>>>, Ptr<PairFn<Option<T>>>> {
        __move_impl::call_fn::<T>(*self, __first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_fn(
    __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __result: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> InOutResultFn_3 {
    __copy_move_unwrap_iters_fn_classic_alg_policy(__first, __last, __result)
}

#[inline]
pub unsafe fn move_fn(
    __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __result: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
    __move_fn(__first, __last, __result).__out
}

pub type UnwrapIterImplFnWrapIter = __unwrap_iter_impl<
    __wrap_iter<
        Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
    >,
>;

pub type UnwrapIterImplFn =
    __unwrap_iter_impl<Ptr<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>>>;

impl __unwrap_iter_impl<WrapIterFnPtr> {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: WrapIterFnPtr,
        __unwrapped_iter: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> WrapIterFnPtr {
        __orig_iter.add(rt::ptr_diff(__unwrapped_iter, __to_address_fn(__orig_iter)))
    }

    #[inline]
    pub unsafe fn __unwrap(__i: WrapIterFnPtr) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        __to_address_fn(__i)
    }
}

impl __unwrap_iter_impl<Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>> {
    #[inline]
    pub unsafe fn __rewrap_fn(
        __orig_iter: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __unwrapped_iter: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __orig_iter))
    }
}

#[inline]
pub unsafe fn __unwrap_iter_fn_wrap_iter(
    __i: WrapIterFnPtr,
) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
    // Allow input_iterators to be passed to __unwrap_iter (but not __rewrap_iter)

    __unwrap_iter_impl::<WrapIterFnPtr>::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fn(
    __i: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
    // Allow input_iterators to be passed to __unwrap_iter (but not __rewrap_iter)

    __i
}

#[inline]
pub unsafe fn __rewrap_iter_wrap_iter(
    __orig_iter: WrapIterFnPtr,
    __iter: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> WrapIterFnPtr {
    __unwrap_iter_impl::<WrapIterFnPtr>::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2(
    __orig_iter: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __iter: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
    __unwrap_iter_impl::__rewrap_fn(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __unwrap_range_fn(
    __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> pair_2<Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>> {
    pair_2::with_u1(__unwrap_iter_fn(__first), __unwrap_iter_fn(__last))
}

#[inline]
pub unsafe fn __rewrap_range_fn(
    __orig_iter: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    __iter: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
    __rewrap_iter_2(__orig_iter, __iter)
}
