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
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/element_count.h, third_party/libc++/src/include/__utility/empty.h, third_party/libc++/src/include/__utility/exception_guard.h, third_party/libc++/src/include/__utility/exchange.h, third_party/libc++/src/include/__utility/in_place.h, third_party/libc++/src/include/__utility/integer_sequence.h, third_party/libc++/src/include/__utility/is_pointer_in_range.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/no_destroy.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/piecewise_construct.h, third_party/libc++/src/include/__utility/priority_tag.h, third_party/libc++/src/include/__utility/private_constructor_tag.h, third_party/libc++/src/include/__utility/scope_guard.h, third_party/libc++/src/include/__utility/swap.h, third_party/libc++/src/include/__utility/try_key_extraction.h, third_party/libc++/src/include/__utility/unreachable.h
// What libv8.so has in another form than lib/utility.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;
use crate::lib::tuple::{TupleIsolateMove, __tuple_leaf};
use crate::lib::vector::VectorFn_4;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::isolate;

impl<T: Copy> __exception_guard_exceptions<vector_destroy_vector<T, allocator<T>, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        if !(*this).__completed {
            vector_destroy_vector::<T, allocator<T>, vector<T, allocator<T>>>::call_2(&raw mut (*this).__rollback);
        }
    }
}

pub type ExceptionGuardNoexceptionsDestroyVector_4 = __exception_guard_noexceptions<
    vector_destroy_vector<
        Option<unsafe extern "C" fn(*mut Isolate)>,
        allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
        VectorFn_4,
    >,
>;

impl<_T1: Copy, _T2: Copy> pair<_T1, _T2> {
    #[inline]
    pub unsafe fn with_pc_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        mut __second_args: tuple_2<*mut T, *mut U, V, W>,
    ) -> Self
    where
        Self: NewPiecewiseConstructTString<_T1, T, U, V, W, *mut _T1, *mut T, *mut U>,
    {
        <Self as NewPiecewiseConstructTString<_T1, T, U, V, W, *mut _T1, *mut T, *mut U>>::new(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_2),
        )
    }
}

pub type PairStringMapSlotType = pair<*mut map_slot_type<string, pair_2<Option<unsafe extern "C" fn()>>>, bool>;

pub type PairRawHashSetIteratorBool_15 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut isolate::Isolate>, *mut isolate::Isolate>, bool>;

impl<_T1: Copy, T: Copy> pair<_T1, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        vector::<T, allocator<T>>::destroy_2(&raw mut (*this).second);
    }
}

pub type PairFnPair = pair<
    *const PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *const PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type PairIsolateHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut isolate::Isolate, *mut isolate::Isolate>>, bool>;

pub type PairIsolateHashIteratorHashNode =
    pair<__hash_iterator<*mut __hash_node<*mut isolate::Isolate, *mut isolate::Isolate>>, bool>;

pub type PairIsolateTreeIteratorWasmCompileControls =
    pair<__tree_iterator<__value_type<*mut Isolate, WasmCompileControls>, *mut TreeNodeWasmCompileControls>, bool>;

pub type PairIsolateTreeIteratorHeadAndTail =
    pair<__tree_iterator<__value_type<*mut isolate::Isolate, HeadAndTail>, *mut TreeNodeHeadAndTailIsolate>, bool>;

pub type PairFnPair_2 = pair<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type PairFnPtr = pair<
    *mut *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type PairFnPair_3 = pair<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PairFn_3<_T1, _T2> {
    pub first: _T1,
    pub second: _T2,
}

pub type PairFn = PairFn_3<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>, *mut rt::c_void>;

pub type PairFn_2 = PairFn_3<
    Option<unsafe extern "C" fn(*mut Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>,
    *mut rt::c_void,
>;

pub type PairIsolatePtrPooledVirtualMemory =
    pair<*mut isolate::Isolate, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

pub type PairIsolatePtrPooledPage = pair<*mut isolate::Isolate, vector<PooledPage, allocator<PooledPage>>>;

pub type PairIsolateConstIsolateInfo =
    pair<*mut isolate::Isolate, unique_ptr<IsolateInfo, default_delete<IsolateInfo>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2<_T1> {
    pub first: _T1,
    pub second: _T1,
}

impl<T: Copy, _T2: Copy> PairFn_3<Option<T>, _T2> {
    #[inline]
    pub unsafe fn with_u1(__u1: Option<T>, __u2: _T2) -> Self { Self { first: __u1, second: __u2 } }
}

impl<_T1: Copy> pair_2<_T1> {
    #[inline]
    pub unsafe fn with_u1(__u1: _T1, __u2: _T1) -> Self { Self { first: __u1, second: __u2 } }
}

impl PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __p: *const Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl<T: Copy> PairFn_3<Option<T>, *mut rt::c_void> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

pub trait NewPiecewiseConstructTString<_T1, T, U, V, W, _Args10, _Args20, _Args21>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<_Args10>,
        __second_args: *mut tuple_2<_Args20, _Args21, V, W>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self;
}

impl<T: Copy> OpAssign<*mut PairFn_3<Option<T>, *mut rt::c_void>, (), (), ()> for PairFn_3<Option<T>, *mut rt::c_void> {
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        PairFn_3::<Option<T>, *mut rt::c_void>::assign_move(this, __p)
    }
}

rt::forward!(pair<usize, Global<Context>> as NewPiecewiseConstructTString<usize, *mut Isolate, Local<Context>, __tuple_leaf<0, *mut *mut Isolate>, __tuple_leaf<1, *mut Local<Context>>, *mut usize, *mut *mut Isolate, *mut Local<Context>>: new(p1: piecewise_construct_t, __first_args: *mut tuple_1_2<*mut usize>, __second_args: *mut TupleIsolateMove, p4: __integer_sequence_0, p5: __integer_sequence_2) -> Self = Self::with_piecewise_construct_t_0_isolate);

#[inline]
pub unsafe fn eq_fn<T: Copy>(
    __x: PairFn_3<Option<T>, *mut rt::c_void>,
    __y: PairFn_3<Option<T>, *mut rt::c_void>,
) -> bool {
    rt::fn_address(__x.first) == rt::fn_address(__y.first) && __x.second == __y.second
}

#[inline]
pub unsafe fn make_pair<T: Copy, U: Copy>(__t1: T, __t2: U) -> pair<T, U> { pair::with_u1(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_fn<T: Copy>(__t1: Option<T>, __t2: *mut rt::c_void) -> PairFn_3<Option<T>, *mut rt::c_void> {
    PairFn_3::with_u1(__t1, __t2)
}

#[inline]
pub unsafe fn swap_mut_7<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Isolate, *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>, __value_type<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>, TreeNodeDefaultForegroundTaskRunner, *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>, pair<TreeIteratorDefaultForegroundTaskRunner, bool>, pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Isolate, *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> + Copy, p3: impl Fn(*mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> + Copy, __arg: *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> = __try_key_extraction_impl_isolate_move);

rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut isolate::Isolate, *const pair<*mut isolate::Isolate, HeadAndTail>, __value_type<*mut isolate::Isolate, HeadAndTail>, TreeNodeHeadAndTailIsolate, *const pair<*mut isolate::Isolate, HeadAndTail>, PairIsolateTreeIteratorHeadAndTail, *const pair<*mut isolate::Isolate, HeadAndTail>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut isolate::Isolate, *const pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy, p3: impl Fn(*const pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy, __arg: *const pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail = __try_key_extraction_impl_isolate);

rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut isolate::Isolate, *mut pair<*mut isolate::Isolate, HeadAndTail>, __value_type<*mut isolate::Isolate, HeadAndTail>, TreeNodeHeadAndTailIsolate, *mut pair<*mut isolate::Isolate, HeadAndTail>, PairIsolateTreeIteratorHeadAndTail, pair<*mut isolate::Isolate, HeadAndTail>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut isolate::Isolate, *mut pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy, p3: impl Fn(*mut pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy, __arg: *mut pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail = __try_key_extraction_impl_isolate_move_2);

rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut Isolate, *const piecewise_construct_t, tuple_1<*const *mut Isolate>, *mut tuple_0, shared_ptr<DefaultForegroundTaskRunner>, TreeNodeDefaultForegroundTaskRunner, *const piecewise_construct_t, *mut tuple_1<*const *mut Isolate>, *mut tuple_0, pair<TreeIteratorDefaultForegroundTaskRunner, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Isolate, *const piecewise_construct_t, *mut tuple_1<*const *mut Isolate>, *mut tuple_0) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut Isolate>, *mut tuple_0) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut Isolate>, __tuple2: *mut tuple_0) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> = crate::src::copies::lib::utility::__try_key_extraction_impl_piecewise_construct_t_isolate);

rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut Isolate, piecewise_construct_t, tuple_1<*const *mut Isolate>, tuple_0, WasmCompileControls, TreeNodeWasmCompileControls, piecewise_construct_t, tuple_1<*const *mut Isolate>, tuple_0, PairIsolateTreeIteratorWasmCompileControls, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Isolate, piecewise_construct_t, *mut tuple_1<*const *mut Isolate>, tuple_0) -> PairIsolateTreeIteratorWasmCompileControls + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const *mut Isolate>, tuple_0) -> PairIsolateTreeIteratorWasmCompileControls + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut Isolate>, __tuple2: tuple_0) -> PairIsolateTreeIteratorWasmCompileControls = __try_key_extraction_impl_piecewise_construct_t_isolate_2);
