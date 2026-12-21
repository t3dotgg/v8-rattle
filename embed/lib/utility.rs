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
use crate::lib::vector::VectorFn_4;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::isolate;

pub type ExceptionGuardNoexceptionsDestroyVector_4 = __exception_guard_noexceptions<
    vector_destroy_vector<
        Option<unsafe extern "C" fn(*mut Isolate)>,
        allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
        VectorFn_4,
    >,
>;

pub type PairStringMapSlotType = pair<Ptr<map_slot_type<string, pair_2<Option<unsafe extern "C" fn()>>>>, bool>;

pub type PairRawHashSetIteratorBool_13 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<Ptr<isolate::Isolate>>, Ptr<isolate::Isolate>>, bool>;

pub type PairFnPair = pair<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>,
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>,
>;

pub type PairIsolateHashConstIterator =
    pair<__hash_const_iterator<Ptr<__hash_node<Ptr<isolate::Isolate>, Ptr<isolate::Isolate>>>>, bool>;

pub type PairIsolateHashIteratorHashNode =
    pair<__hash_iterator<Ptr<__hash_node<Ptr<isolate::Isolate>, Ptr<isolate::Isolate>>>>, bool>;

pub type PairIsolateTreeIteratorWasmCompileControls =
    pair<__tree_iterator<__value_type<Ptr<Isolate>, WasmCompileControls>, Ptr<TreeNodeWasmCompileControls>>, bool>;

pub type PairIsolateTreeIteratorHeadAndTail =
    pair<__tree_iterator<__value_type<Ptr<isolate::Isolate>, HeadAndTail>, Ptr<TreeNodeHeadAndTailIsolate>>, bool>;

pub type PairFnPair_2_2 = pair<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>>,
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>>,
>;

pub type PairFnPair_2 = pair<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
>;

pub type PairFnPtr = pair<
    Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>,
    Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PairFn<_T1> {
    pub first: _T1,
    pub second: Ptr<rt::c_void>,
}

pub type PairFn_2 = PairFn<Option<unsafe extern "C" fn(*mut Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>>;

pub type PairIsolatePtrPooledVirtualMemory =
    pair<Ptr<isolate::Isolate>, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

pub type PairIsolatePtrPooledPage = pair<Ptr<isolate::Isolate>, vector<PooledPage, allocator<PooledPage>>>;

pub type PairIsolateConstIsolateInfo =
    pair<Ptr<isolate::Isolate>, unique_ptr<IsolateInfo, default_delete<IsolateInfo>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2<_T1> {
    pub first: _T1,
    pub second: _T1,
}

impl Destroy for pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(&self) { pair::<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>::destroy_2(self) }
}

impl<T: Copy> Destroy for pair<Ptr<isolate::Isolate>, vector<T, allocator<T>>>
where
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { pair::<Ptr<isolate::Isolate>, vector<T, allocator<T>>>::destroy_3(self) }
}

impl Destroy for pair<string, pair_2<Option<unsafe extern "C" fn()>>> {
    #[inline(always)]
    unsafe fn destroy(&self) { pair::<string, pair_2<Option<unsafe extern "C" fn()>>>::destroy(self) }
}

rt::forward!(pair<Ptr<isolate::Isolate>, PerIsolateDebugData> as Destroy: destroy(&self) = Self::destroy);

impl<_T1: Copy, _T2: Copy> pair<_T1, _T2> {
    #[inline]
    pub unsafe fn with_pc_2<T: Copy, U: Copy, V: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<_T1>>,
        mut __second_args: T,
    ) -> Self
    where
        Self: NewWithPiecewiseConstructTString<_T1, T, Ptr<_T1>, Ptr<U>, Ptr<V>>,
    {
        <Self as NewWithPiecewiseConstructTString<_T1, T, Ptr<_T1>, Ptr<U>, Ptr<V>>>::new(
            __pc,
            __first_args.p(),
            __second_args.p(),
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_2),
        )
    }
}

impl<T: Copy> PairFn<Option<T>> {
    #[inline]
    pub unsafe fn with_u1(__u1: Option<T>, __u2: Ptr<rt::c_void>) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn assign_move(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.m().first = __p.first;
        self.m().second = __p.second;
        self.p()
    }
}

impl<_T1: Copy> pair_2<_T1> {
    #[inline]
    pub unsafe fn with_u1(__u1: _T1, __u2: _T1) -> Self { Self { first: __u1, second: __u2 } }
}

impl PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>> {
    #[inline]
    pub unsafe fn assign(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.m().first = __p.first;
        self.m().second = __p.second;
        self.p()
    }
}

rt::forward!(pair<string, pair_2<Option<unsafe extern "C" fn()>>> as NewWithZone<Ptr<pair<string, pair_2<Option<unsafe extern "C" fn()>>>>, false, (), (), (), false>: new(other: Ptr<pair<string, pair_2<Option<unsafe extern "C" fn()>>>>) -> Self = Self::new_move);

impl<T: Copy>
    iterator::New<Ptr<PairFn<Option<T>>>, Ptr<PairFn<Option<T>>>, Ptr<PairFn<Option<T>>>, Ptr<PairFn<Option<T>>>>
    for pair<Ptr<PairFn<Option<T>>>, Ptr<PairFn<Option<T>>>>
{
    #[inline(always)]
    unsafe fn new(__u1: Ptr<PairFn<Option<T>>>, __u2: Ptr<PairFn<Option<T>>>) -> Self {
        pair::<Ptr<PairFn<Option<T>>>, Ptr<PairFn<Option<T>>>>::with_u1(__u1, __u2)
    }
}

rt::forward!(pair<Ptr<rt::c_void>, Ptr<rt::c_void>> as iterator::New<Ptr<rt::c_void>, Ptr<rt::c_void>, Ptr<rt::c_void>, Ptr<rt::c_void>>: new(__u1: Ptr<rt::c_void>, __u2: Ptr<rt::c_void>) -> Self = Self::with_u1);

rt::forward!(PairFnPtr as iterator::New<Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>, Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>, Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>, Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>>: new(__u1: Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>, __u2: Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>) -> Self = Self::with_u1);

rt::forward!(pair<Ptr<isolate::Isolate>, Ptr<CpuProfiler>> as iterator::New<Ptr<isolate::Isolate>, Ptr<CpuProfiler>, Ptr<Ptr<isolate::Isolate>>, Ptr<Ptr<CpuProfiler>>>: new(__u1: Ptr<isolate::Isolate>, __u2: Ptr<CpuProfiler>) -> Self = Self::with_u1);

impl<T: Copy>
    iterator::New<
        Ptr<isolate::Isolate>,
        Ptr<vector<T, allocator<T>>>,
        Ptr<Ptr<isolate::Isolate>>,
        vector<T, allocator<T>>,
    > for pair<Ptr<isolate::Isolate>, vector<T, allocator<T>>>
{
    #[inline(always)]
    unsafe fn new(__u1: Ptr<isolate::Isolate>, __u2: Ptr<vector<T, allocator<T>>>) -> Self {
        pair::<Ptr<isolate::Isolate>, vector<T, allocator<T>>>::with_u1_4::<
            Ptr<vector<T, allocator<T>>>,
            false,
            (),
            (),
            (),
        >(__u1, __u2)
    }
}

pub trait NewWithPiecewiseConstructTString<_T1, T, _Args10, _Args20, _Args21>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<_Args10>>,
        __second_args: Ptr<T>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self;
}

rt::forward!(pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>> as maglev_kna_map::New<Ptr<Isolate>, Ptr<Ptr<Isolate>>>: new(__pc: piecewise_construct_t, __first_args: tuple_1<Ptr<Ptr<Isolate>>>, __second_args: tuple_0) -> Self = Self::with_pc);

rt::forward!(pair<Ptr<Isolate>, WasmCompileControls> as maglev_kna_map::New<Ptr<Isolate>, Ptr<Ptr<Isolate>>>: new(__pc: piecewise_construct_t, __first_args: tuple_1<Ptr<Ptr<Isolate>>>, __second_args: tuple_0) -> Self = Self::with_pc);

impl maglev_kna_map::New<Ptr<isolate::Isolate>, Ptr<Ptr<isolate::Isolate>>>
    for pair<Ptr<isolate::Isolate>, PerIsolateDebugData>
{
    #[inline(always)]
    unsafe fn new(
        __pc: piecewise_construct_t,
        __first_args: tuple_1<Ptr<Ptr<isolate::Isolate>>>,
        __second_args: tuple_0,
    ) -> Self {
        pair::<Ptr<isolate::Isolate>, PerIsolateDebugData>::with_pc(__pc, __first_args, __second_args)
    }
}

rt::forward!(pair<Ptr<isolate::Isolate>, Ptr<WasmGCForegroundTask>> as maglev_kna_map::New<Ptr<isolate::Isolate>, Ptr<Ptr<isolate::Isolate>>>: new(__pc: piecewise_construct_t, __first_args: tuple_1<Ptr<Ptr<isolate::Isolate>>>, __second_args: tuple_0) -> Self = Self::with_pc_tuple);

rt::forward!(pair<usize, Global<Context>> as NewWith3Values<piecewise_construct_t, tuple_1<Ptr<usize>>, crate::lib::tuple::tuple_2<Ptr<Ptr<Isolate>>, Ptr<Local<Context>>>>: new(__pc: piecewise_construct_t, __first_args: tuple_1<Ptr<usize>>, __second_args: crate::lib::tuple::tuple_2<Ptr<Ptr<Isolate>>, Ptr<Local<Context>>>) -> Self = Self::with_pc_2::<crate::lib::tuple::tuple_2<Ptr<Ptr<Isolate>>, Ptr<Local<Context>>>, Ptr<Isolate>, Local<Context>>);

impl<T: Copy, U: Copy> Assign for pair<Ptr<T>, U> {
    #[inline(always)]
    unsafe fn assign(&self, __p: Ptr<pair<Ptr<T>, U>>) -> Ptr<pair<Ptr<T>, U>> { pair::<Ptr<T>, U>::assign(self, __p) }
}

impl Assign for pair<i32, i32> {
    #[inline(always)]
    unsafe fn assign(&self, __p: Ptr<pair<i32, i32>>) -> Ptr<pair<i32, i32>> { pair::<i32, i32>::assign(self, __p) }
}

impl<T: Copy> Assign for pair<usize, T> {
    #[inline(always)]
    unsafe fn assign(&self, __p: Ptr<pair<usize, T>>) -> Ptr<pair<usize, T>> { pair::<usize, T>::assign(self, __p) }
}

impl<T: Copy> Assign for pair<string_view, T> {
    #[inline(always)]
    unsafe fn assign(&self, __p: Ptr<pair<string_view, T>>) -> Ptr<pair<string_view, T>> {
        pair::<string_view, T>::assign(self, __p)
    }
}

rt::forward!(pair<usize, Global<Context>> as NewWithPiecewiseConstructTString<usize, crate::lib::tuple::tuple_2<Ptr<Ptr<Isolate>>, Ptr<Local<Context>>>, Ptr<usize>, Ptr<Ptr<Isolate>>, Ptr<Local<Context>>>: new(p1: piecewise_construct_t, __first_args: Ptr<tuple_1<Ptr<usize>>>, __second_args: Ptr<crate::lib::tuple::tuple_2<Ptr<Ptr<Isolate>>, Ptr<Local<Context>>>>, p4: __integer_sequence_0, p5: __integer_sequence_2) -> Self = Self::with_piecewise_construct_t_0_usize);

#[inline]
pub unsafe fn eq_fn<T: Copy>(__x: PairFn<Option<T>>, __y: PairFn<Option<T>>) -> bool {
    rt::fn_address(__x.first) == rt::fn_address(__y.first) && __x.second == __y.second
}

#[inline]
pub unsafe fn make_pair_fn<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t1: Option<unsafe extern "C" fn(*mut T, U, V) -> W>,
    __t2: Ptr<rt::c_void>,
) -> PairFn<Option<unsafe extern "C" fn(*mut T, U, V) -> W>> {
    PairFn::with_u1(__t1, __t2)
}

#[inline]
pub unsafe fn swap_mut_isolate<T: Copy>(
    __x: Ptr<
        flat_hash_map<
            Ptr<isolate::Isolate>,
            vector<T, allocator<T>>,
            HashEqHash<Ptr<isolate::Isolate>>,
            HashEqEq<Ptr<isolate::Isolate>>,
            allocator<pair<Ptr<isolate::Isolate>, vector<T, allocator<T>>>>,
            raw_hash_set_2<FlatHashMapPolicy<Ptr<isolate::Isolate>, vector<T, allocator<T>>>>,
        >,
    >,
    __y: Ptr<
        flat_hash_map<
            Ptr<isolate::Isolate>,
            vector<T, allocator<T>>,
            HashEqHash<Ptr<isolate::Isolate>>,
            HashEqEq<Ptr<isolate::Isolate>>,
            allocator<pair<Ptr<isolate::Isolate>, vector<T, allocator<T>>>>,
            raw_hash_set_2<FlatHashMapPolicy<Ptr<isolate::Isolate>, vector<T, allocator<T>>>>,
        >,
    >,
) where
    flat_hash_map<
        Ptr<isolate::Isolate>,
        vector<T, allocator<T>>,
        HashEqHash<Ptr<isolate::Isolate>>,
        HashEqEq<Ptr<isolate::Isolate>>,
        allocator<pair<Ptr<isolate::Isolate>, vector<T, allocator<T>>>>,
        raw_hash_set_2<FlatHashMapPolicy<Ptr<isolate::Isolate>, vector<T, allocator<T>>>>,
    >: rt::Destroy,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<isolate::Isolate>, vector<T, allocator<T>>>>: POf,
    Ptr<T>: DestroyAt<()>,
{
    rt::scoped!(
        flat_hash_map<
            Ptr<isolate::Isolate>,
            vector<T, allocator<T>>,
            HashEqHash<Ptr<isolate::Isolate>>,
            HashEqEq<Ptr<isolate::Isolate>>,
            allocator<pair<Ptr<isolate::Isolate>, vector<T, allocator<T>>>>,
            raw_hash_set_2<FlatHashMapPolicy<Ptr<isolate::Isolate>, vector<T, allocator<T>>>>,
        >,
        t = flat_hash_map::new_move::<
            false,
            map_slot_type<Ptr<isolate::Isolate>, vector<T, allocator<T>>>,
            HashEqHash<Ptr<isolate::Isolate>>,
            HashEqEq<Ptr<isolate::Isolate>>,
        >(__x)
    );
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_3<_Tp: Copy>(__x: Ptr<_Tp>, __y: Ptr<_Tp>) {
    let t = *__x;
    *__x.m() = *__y;
    *__y.m() = t;
}
