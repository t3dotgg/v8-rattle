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
use crate::lib::hash_table::ConstructNodeHashPiecewiseConstructT;
use crate::lib::vector::VectorFn_4;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::PropertyAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::jump_threading::GapJumpRecordRecord;
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
#[cfg(feature = "v8")]
use crate::src::execution::isolate;

pub type ExceptionGuardNoexceptionsDestroyVector_4 = __exception_guard_noexceptions<
    vector_destroy_vector<
        Option<unsafe extern "C" fn(*mut Isolate)>,
        allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
        VectorFn_4,
    >,
>;

impl<_T1: Copy, _T2: Copy> pair<_T1, _T2> {
    #[inline]
    pub unsafe fn construct_with_u1_2<T: Copy>(this: *mut Self, __u1: T, __u2: *mut _T2)
    where
        _T1: NewWithZone<T, (), false, (), (), false>,
        _T2: ConstructMove<*mut _T2, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = <_T1 as NewWithZone<T, (), false, (), (), false>>::new(__u1);
        <_T2 as ConstructMove<*mut _T2, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).second,
            __u2,
        );
    }

    #[inline]
    pub unsafe fn with_pc_2<T: Copy, U: Copy, V: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        mut __second_args: T,
    ) -> Self
    where
        Self: NewPiecewiseConstructTString<_T1, T, *mut _T1, *mut U, *mut V>,
    {
        <Self as NewPiecewiseConstructTString<_T1, T, *mut _T1, *mut U, *mut V>>::new(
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

impl<_T1: Copy> pair<_T1, unique_ptr<Task, default_delete<Task>>> {
    #[inline]
    pub unsafe fn destroy_6_2(this: *mut Self) {
        unique_ptr::<Task, default_delete<Task>>::destroy_task(&raw mut (*this).second);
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

impl PairDefaultForegroundTaskRunnerNestability {
    #[inline]
    pub unsafe fn assign_move_default_foreground_task_runner_nestability(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        unique_ptr::<Task, default_delete<Task>>::assign_move_task(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl<T: Copy> ConstructMove<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), ()> for pair<i32, T>
where
    T: ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { pair::<i32, T>::construct_move::<0>(this, other) }
}

impl<T: Copy, const N: usize> ConstructMove<*mut pair<u32, T>, N, (), (), (), (), (), (), (), (), (), ()>
    for pair<u32, T>
where
    T: ConstructMove<*mut T, N, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { pair::<u32, T>::construct_move::<N>(this, other) }
}

impl
    ConstructMove<
        *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        pair::<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>::construct_move::<8>(this, other)
    }
}

rt::forward!(pair<MapRef, ZoneVector<MapRef>> as ConstructMove<*mut pair<MapRef, ZoneVector<MapRef>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move::<0>);

rt::forward!(pair<PropertyAccessTarget, PropertyAccessInfo> as ConstructMove<*mut pair<PropertyAccessTarget, PropertyAccessInfo>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move::<0>);

rt::forward!(pair<RpoNumber, ZoneVector<GapJumpRecordRecord>> as ConstructMove<*mut pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move::<0>);

impl ConstructMove<*mut pair<BlockIndex, OptionalVariable>, 0, (), (), (), (), (), (), (), (), (), ()>
    for pair<BlockIndex, OptionalVariable>
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        pair::<BlockIndex, OptionalVariable>::construct_move::<0>(this, other)
    }
}

impl<T: Copy> ConstructMove<*mut pair<OpIndex, T>, 0, (), (), (), (), (), (), (), (), (), ()> for pair<OpIndex, T>
where
    T: ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { pair::<OpIndex, T>::construct_move::<0>(this, other) }
}

impl<T: Copy, U: Copy> ConstructMove<*mut pair<*mut T, U>, 0, (), (), (), (), (), (), (), (), (), ()>
    for pair<*mut T, U>
where
    U: ConstructMove<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { pair::<*mut T, U>::construct_move::<0>(this, other) }
}

rt::forward!(pair<Global<Context>, *const i8> as ConstructMove<*mut pair<Global<Context>, *const i8>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = pair::<Global<Context>, *const i8>::construct_move_context);

pub trait NewPiecewiseConstructTString<_T1, T, _Args10, _Args20, _Args21>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<_Args10>,
        __second_args: *mut T,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self;
}

impl<T: Copy> v8_maybe::AssignMove<*mut PairFn_3<Option<T>, *mut rt::c_void>, (), (), ()>
    for PairFn_3<Option<T>, *mut rt::c_void>
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __p: *mut Self) -> *mut Self {
        PairFn_3::<Option<T>, *mut rt::c_void>::assign_move(this, __p)
    }
}

rt::forward!(pair<usize, Global<Context>> as NewPiecewiseConstructTString<usize, crate::lib::tuple::tuple_2<*mut *mut Isolate, *mut Local<Context>>, *mut usize, *mut *mut Isolate, *mut Local<Context>>: new(p1: piecewise_construct_t, __first_args: *mut tuple_1_2<*mut usize>, __second_args: *mut crate::lib::tuple::tuple_2<*mut *mut Isolate, *mut Local<Context>>, p4: __integer_sequence_0, p5: __integer_sequence_2) -> Self = pair::<usize, Global<Context>>::with_piecewise_construct_t_0_isolate);

#[inline]
pub unsafe fn eq_fn<T: Copy>(
    __x: PairFn_3<Option<T>, *mut rt::c_void>,
    __y: PairFn_3<Option<T>, *mut rt::c_void>,
) -> bool {
    rt::fn_address(__x.first) == rt::fn_address(__y.first) && __x.second == __y.second
}

#[inline]
pub unsafe fn make_pair_fn<T: Copy>(__t1: Option<T>, __t2: *mut rt::c_void) -> PairFn_3<Option<T>, *mut rt::c_void> {
    PairFn_3::<Option<T>, *mut rt::c_void>::with_u1(__t1, __t2)
}

#[inline]
pub unsafe fn swap_mut_7<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_usize<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple_1<*const usize>,
        tuple_0,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const usize>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const usize>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
    >: rt::Destroy,
    __hash_table<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        pair<usize, T>,
    >: ConstructNodeHashPiecewiseConstructT<tuple_1<*const usize>, tuple_0, usize, T, U>,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple_1<*const usize>,
        tuple_0,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >::call::<U>(&raw const __with_key, get_mut_tuple_ref_2::<usize>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_tuple_usize<T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple_1<*const usize>,
        tuple_0,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const usize>,
        *mut tuple_0,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const usize>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
    >: rt::Destroy,
    __hash_table<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        pair<usize, T>,
    >: ConstructNodeHashPiecewiseConstructT<tuple_1<*const usize>, tuple_0, usize, T, U>,
{
    __try_key_extraction_impl_piecewise_construct_t_usize::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}
