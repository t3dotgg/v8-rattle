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
// From third_party/libc++/src/include/__algorithm/adjacent_find.h, third_party/libc++/src/include/__algorithm/all_of.h, third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/binary_search.h, third_party/libc++/src/include/__algorithm/clamp.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_backward.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_end.h, third_party/libc++/src/include/__algorithm/find_first_of.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/for_each.h, third_party/libc++/src/include/__algorithm/for_each_segment.h, third_party/libc++/src/include/__algorithm/generate.h, third_party/libc++/src/include/__algorithm/half_positive.h, third_party/libc++/src/include/__algorithm/in_out_result.h, third_party/libc++/src/include/__algorithm/includes.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lexicographical_compare.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/make_heap.h, third_party/libc++/src/include/__algorithm/max.h, third_party/libc++/src/include/__algorithm/max_element.h, third_party/libc++/src/include/__algorithm/min.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/mismatch.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/none_of.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/partition.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/ranges_any_of.h, third_party/libc++/src/include/__algorithm/ranges_equal.h, third_party/libc++/src/include/__algorithm/ranges_fill.h, third_party/libc++/src/include/__algorithm/ranges_lower_bound.h, third_party/libc++/src/include/__algorithm/ranges_max_element.h, third_party/libc++/src/include/__algorithm/ranges_min_element.h, third_party/libc++/src/include/__algorithm/ranges_sort.h, third_party/libc++/src/include/__algorithm/ranges_transform.h, third_party/libc++/src/include/__algorithm/ranges_upper_bound.h, third_party/libc++/src/include/__algorithm/remove.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/replace.h, third_party/libc++/src/include/__algorithm/reverse.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/set_intersection.h, third_party/libc++/src/include/__algorithm/shuffle.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/simd_utils.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/swap_ranges.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique.h, third_party/libc++/src/include/__algorithm/unique_copy.h, third_party/libc++/src/include/__algorithm/unwrap_iter.h, third_party/libc++/src/include/__algorithm/unwrap_range.h, third_party/libc++/src/include/__algorithm/upper_bound.h
// What libv8.so has in another form than lib/algorithm.rs, or alone.

use super::*;
use crate::lib::memory;
use crate::lib::iterator::WrapIterFnPtr;
use crate::lib::memory::{__assume_valid_range_fn, __to_address_fn};
use crate::lib::string::{__constexpr_memmove_fn, __constexpr_memmove_fn_const};
use crate::lib::type_traits::{__invoke_find_generic_closure_fn, __invoke_identity};
use crate::lib::utility::{PairFn_3, pair_2};

impl __copy_impl {
    #[inline]
    pub unsafe fn call_ptr_fn(
        self,
        __first: *const Option<unsafe extern "C" fn(*mut Isolate)>,
        __last: *const Option<unsafe extern "C" fn(*mut Isolate)>,
        __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    ) -> InOutResultFn_3<*const Option<unsafe extern "C" fn(*mut Isolate)>> {
        __copy_trivial_impl_fn_const(__first, __last, __result)
    }
}

rt::forward!(__copy_impl as CallWithFirstFn<*const Option<unsafe extern "C" fn(*mut Isolate)>>: call(this: Self, __first: *const Option<unsafe extern "C" fn(*mut Isolate)>, __last: *const Option<unsafe extern "C" fn(*mut Isolate)>, __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>) -> InOutResultFn_3<*const Option<unsafe extern "C" fn(*mut Isolate)>> = Self::call_ptr_fn);

#[inline]
pub unsafe fn __copy_fn(
    __first: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> InOutResultFn_3<*const Option<unsafe extern "C" fn(*mut Isolate)>> {
    __copy_move_unwrap_iters_fn::<__copy_impl, _>(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_fn(
    __first: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    __copy_fn(__first, __last, __result).__out
}

#[inline]
pub unsafe fn __copy_trivial_impl_fn(
    __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> InOutResultFn_3<*mut Option<unsafe extern "C" fn(*mut Isolate)>> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_fn(__result, __first, n);
    InOutResultFn_3::<*mut Option<unsafe extern "C" fn(*mut Isolate)>> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_fn_const(
    __first: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> InOutResultFn_3<*const Option<unsafe extern "C" fn(*mut Isolate)>> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_fn_const(__result, __first, n);
    InOutResultFn_3::<*const Option<unsafe extern "C" fn(*mut Isolate)>> { __in: __last, __out: __result.add(n) }
}

pub trait CallWithFirstFn<T>: Sized {
    unsafe fn call(
        this: Self,
        __first: T,
        __last: T,
        __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    ) -> InOutResultFn_3<T>;
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fn<_Algorithm: Copy, _InIter: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> InOutResultFn_3<_InIter>
where
    _Algorithm: CallWithFirstFn<_InIter>,
    __unwrap_iter_impl<_InIter>: RewrapFn<_InIter>,
{
    let range = __unwrap_range_fn(__first, __last);
    let result = <_Algorithm as CallWithFirstFn<_InIter>>::call(
        rt::zeroed::<_Algorithm>(),
        range.first,
        range.second,
        __unwrap_iter_fn(__out_first),
    );
    InOutResultFn_3::<_InIter> {
        __in: __rewrap_range_fn::<_InIter>(__first, result.__in),
        __out: __rewrap_iter_2::<*mut Option<unsafe extern "C" fn(*mut Isolate)>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_pair_move_backward_impl<T: Copy, U: Copy>(
    __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __out_first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
where
    default_delete<U>: memory::Call_2<*mut U, (), (), ()>,
{
    let range = __unwrap_range(__first, __last);
    let result = rt::zeroed!(__move_backward_impl).call_pair(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>> {
        __in: __rewrap_range::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            _,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            _,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_pair_move_impl<T: Copy, U: Copy>(
    __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __out_first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
where
    default_delete<U>: memory::Call_2<*mut U, (), (), ()>,
{
    let range = __unwrap_range(__first, __last);
    let result = rt::zeroed!(__move_impl).call_pair(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>> {
        __in: __rewrap_range::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            _,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            _,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __find_generic_fn(
    __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __value: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __proj: __identity,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    __find_if_fn(__first, __last, &mut FindGenericClosureFnPtr { __value }, __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindGenericClosureFnPtr {
    pub __value: *const Option<unsafe extern "C" fn(*mut Isolate)>,
}

impl<T: Copy> FindGenericClosure<*mut PairFn_3<Option<T>, *mut rt::c_void>, PairFn_3<Option<T>, *mut rt::c_void>> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: PairFn_3<Option<T>, *mut rt::c_void>) -> bool {
        eq_fn(__val, *(*this).__value)
    }
}

pub type FindGenericClosureFn = FindGenericClosure<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type FindGenericClosureFn_2 = FindGenericClosure<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

impl<T: Copy>
    CallWithArgsAndArgs<
        PairFn_3<Option<T>, *mut rt::c_void>,
        bool,
        *mut PairFn_3<Option<T>, *mut rt::c_void>,
        (),
        0,
        0,
        0,
    > for FindGenericClosure<*mut PairFn_3<Option<T>, *mut rt::c_void>, PairFn_3<Option<T>, *mut rt::c_void>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: PairFn_3<Option<T>, *mut rt::c_void>) -> bool {
        FindGenericClosure::<*mut PairFn_3<Option<T>, *mut rt::c_void>, PairFn_3<Option<T>, *mut rt::c_void>>::call(
            this, __val,
        )
    }
}

#[inline]
pub unsafe fn __find_ptr_fn(
    __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __value: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    p4: __identity,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_fn(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn find_fn(
    __first: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
    __last: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
    __value: *const Option<unsafe extern "C" fn(*mut Isolate)>,
) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>> {
    let proj = rt::room!(__identity);
    __rewrap_iter_wrap_iter(
        __first,
        __find_ptr_fn(__unwrap_iter_fn_wrap_iter(__first), __unwrap_iter_fn_wrap_iter(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn __find_if_fn(
    mut __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    mut __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __pred: *mut FindGenericClosureFnPtr,
    __proj: __identity,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    __assume_valid_range_fn(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_find_generic_closure_fn(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

pub type InOutResultFn = __in_out_result<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type InOutResultFnPtr = __in_out_result<
    *mut *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type InOutResultFn_2 = __in_out_result<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InOutResultFn_3<_InIter> {
    pub __in: _InIter,
    pub __out: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
}

impl __move_impl {
    #[inline]
    pub unsafe fn call_pair<T: Copy, U: Copy>(
        self,
        mut __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
        __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
        mut __result: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    ) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
    where
        default_delete<U>: memory::Call_2<*mut U, (), (), ()>,
    {
        while __first != __last {
            pair::assign_move_pair_move_2(__result, IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
        > {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_ptr_ptr_fn(
        self,
        __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
        __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
        __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    ) -> InOutResultFn_3<*mut Option<unsafe extern "C" fn(*mut Isolate)>> {
        __copy_trivial_impl_fn(__first, __last, __result)
    }
}

rt::forward!(__move_impl as CallWithFirstFn<*mut Option<unsafe extern "C" fn(*mut Isolate)>>: call(this: Self, __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>, __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>, __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>) -> InOutResultFn_3<*mut Option<unsafe extern "C" fn(*mut Isolate)>> = Self::call_ptr_ptr_fn);

#[inline]
pub unsafe fn __move_pair<T: Copy, U: Copy>(
    __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __result: *mut pair<T, unique_ptr<U, default_delete<U>>>,
) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
where
    default_delete<U>: memory::Call_2<*mut U, (), (), ()>,
{
    __copy_move_unwrap_iters_pair_move_impl(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_fn(
    __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> InOutResultFn_3<*mut Option<unsafe extern "C" fn(*mut Isolate)>> {
    __copy_move_unwrap_iters_fn::<__move_impl, _>(__first, __last, __result)
}

#[inline]
pub unsafe fn move_fn(
    __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    __move_fn(__first, __last, __result).__out
}

impl __move_backward_impl {
    #[inline]
    pub unsafe fn call_pair<T: Copy, U: Copy>(
        self,
        __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
        __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
        mut __result: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    ) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
    where
        default_delete<U>: memory::Call_2<*mut U, (), (), ()>,
    {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            pair::assign_move_pair_move_2(__result, a);
        }
        __in_out_result::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
        > {
            __in: original_last_iter,
            __out: __result,
        }
    }
}

#[inline]
pub unsafe fn __move_backward_pair<T: Copy, U: Copy>(
    __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __result: *mut pair<T, unique_ptr<U, default_delete<U>>>,
) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
where
    default_delete<U>: memory::Call_2<*mut U, (), (), ()>,
{
    __copy_move_unwrap_iters_pair_move_backward_impl(__first, __last, __result)
}

pub type UnwrapIterImplFnWrapIter = __unwrap_iter_impl<
    __wrap_iter<*mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

pub type UnwrapIterImplFn = __unwrap_iter_impl<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

impl __unwrap_iter_impl<WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>> {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
        __unwrapped_iter: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    ) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>> {
        __orig_iter.add(rt::ptr_diff(__unwrapped_iter, __to_address_fn(__orig_iter)))
    }

    #[inline]
    pub unsafe fn __unwrap(
        __i: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
    ) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
        __to_address_fn(__i)
    }
}

impl __unwrap_iter_impl<*mut Option<unsafe extern "C" fn(*mut Isolate)>> {
    #[inline]
    pub unsafe fn __rewrap_fn(
        __orig_iter: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
        __unwrapped_iter: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    ) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __orig_iter))
    }
}

impl __unwrap_iter_impl<*const Option<unsafe extern "C" fn(*mut Isolate)>> {
    #[inline]
    pub unsafe fn __rewrap_fn(
        __orig_iter: *const Option<unsafe extern "C" fn(*mut Isolate)>,
        __unwrapped_iter: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    ) -> *const Option<unsafe extern "C" fn(*mut Isolate)> {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __orig_iter))
    }
}

rt::forward!(__unwrap_iter_impl<*mut Option<unsafe extern "C" fn(*mut Isolate)>> as RewrapFn<*mut Option<unsafe extern "C" fn(*mut Isolate)>>: __rewrap(__orig_iter: *mut Option<unsafe extern "C" fn(*mut Isolate)>, __unwrapped_iter: *mut Option<unsafe extern "C" fn(*mut Isolate)>) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> = Self::__rewrap_fn);

rt::forward!(__unwrap_iter_impl<*const Option<unsafe extern "C" fn(*mut Isolate)>> as RewrapFn<*const Option<unsafe extern "C" fn(*mut Isolate)>>: __rewrap(__orig_iter: *const Option<unsafe extern "C" fn(*mut Isolate)>, __unwrapped_iter: *const Option<unsafe extern "C" fn(*mut Isolate)>) -> *const Option<unsafe extern "C" fn(*mut Isolate)> = Self::__rewrap_fn);

#[inline]
pub unsafe fn __unwrap_iter_fn_wrap_iter(
    __i: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    // Allow input_iterators to be passed to __unwrap_iter (but not __rewrap_iter)

    __unwrap_iter_impl::<WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>>::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fn<_Iter: Copy>(__i: _Iter) -> _Iter {
    // Allow input_iterators to be passed to __unwrap_iter (but not __rewrap_iter)

    __i
}

pub trait RewrapFn<_Iter>: Sized {
    unsafe fn __rewrap(__orig_iter: _Iter, __unwrapped_iter: _Iter) -> _Iter;
}

#[inline]
pub unsafe fn __rewrap_iter_wrap_iter(
    __orig_iter: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
    __iter: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>> {
    __unwrap_iter_impl::<WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>>::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2<_OrigIter: Copy>(__orig_iter: _OrigIter, __iter: _OrigIter) -> _OrigIter
where
    __unwrap_iter_impl<_OrigIter>: RewrapFn<_OrigIter>,
{
    <__unwrap_iter_impl<_OrigIter> as RewrapFn<_OrigIter>>::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __unwrap_range_fn<_Iter: Copy>(__first: _Iter, __last: _Iter) -> pair_2<_Iter> {
    pair_2::with_u1(__unwrap_iter_fn(__first), __unwrap_iter_fn(__last))
}

#[inline]
pub unsafe fn __rewrap_range_fn<_Sent: Copy>(__orig_iter: _Sent, __iter: _Sent) -> _Sent
where
    __unwrap_iter_impl<_Sent>: RewrapFn<_Sent>,
{
    __rewrap_iter_2::<_Sent>(__orig_iter, __iter)
}
