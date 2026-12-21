// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From src/base/small-map.h

use crate::include::v8_maybe;
use crate::lib::memory;
use crate::lib::functional::{equal_to, less};
use crate::lib::hash_table::{
    HashNodeI32I32HashValueType, HashNodeI32String, __hash_const_iterator, __hash_iterator, __hash_node,
};
use crate::lib::map::{
    Deref, MapI32I32Allocator, MapIteratorI32I32, __map_const_iterator, __map_iterator, __map_value_compare, map,
};
use crate::lib::memory::{allocator, default_delete, unique_ptr, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{
    ConstructNode, FindEqual, __tree, __tree_const_iterator, __tree_iterator, __tree_node, __tree_node_2,
    __tree_node_destructor,
};
use crate::lib::unordered_map::{
    UnorderedMapI32I32, UnorderedMapI32String, __hash_map_const_iterator, __hash_map_iterator, unordered_map,
};
use crate::lib::utility::{make_pair, pair};
use crate::opaque::{__hash_value_type, __value_type};
use crate::src::base::logging::{EqUsize, check, check_le};
use crate::src::maglev::maglev_kna_map;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::lib::map::{
    MapBlock, MapCapturedOperation, MapConstIteratorCapturedOperation, MapI32MoveOnlyType, MapIteratorBlock,
    MapIteratorCapturedOperation, MapUsizeMoveOnlyType,
};
#[cfg(feature = "unittests")]
use crate::lib::tree::{TreeIteratorI32MoveOnlyType, TreeIteratorUsizeMoveOnlyType};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::{
    MoveOnlyType, unordered_map_add_item, unordered_map_add_item_initializer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
#[cfg(feature = "v8")]
use crate::lib::map::{
    MapCalendar, MapConstIteratorI32TopLevelLiveRange, MapConstIteratorOpIndex, MapDateTimePatternGenerator,
    MapHeadAndTailIsolate, MapHeadAndTailVoid, MapIteratorCalendar, MapIteratorChooseOneOfTwoPredecessorStatesDummy,
    MapIteratorComputeStateFromManyPredecessorsVote, MapIteratorDateTimePatternGenerator,
    MapIteratorHeadAndTailIsolate, MapIteratorHeadAndTailVoid, MapIteratorI32TopLevelLiveRange,
    MapIteratorMigrateMovesDummy, MapIteratorOpIndex, MapIteratorSimpleDateFormat, MapIteratorUsizeMoveKey, MapOpIndex,
    MapPairZoneAllocator, MapSimpleDateFormat,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, TopLevelLiveRange,
    TopLevelLiveRangeComparator,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::copies::base::small_map::USING_FULL_MAP_SENTINEL;
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::HeadAndTail;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{
    ZoneMap, ZoneMapInit, ZoneMapInitChooseOneOfTwoPredecessorStatesDummy, ZoneMapInitI32,
    ZoneMapInitMigrateMovesDummy, ZoneMapInitUsize,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph::Block;

// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.

// SmallMap is a container with a std::map-like interface. It starts out backed
// by an unsorted array but switches to some other container type if it grows
// beyond this fixed size.
//
// PROS
//
//  - Good memory locality and low overhead for smaller maps.
//  - Handles large maps without the degenerate performance of an array.
//
// CONS
//
//  - Larger code size than the alternatives.
//
// IMPORTANT NOTES
//
//  - Iterators are invalidated across mutations.
//
// DETAILS
//
// SmallMap will pick up the comparator from the underlying map type. In
// std::map only a "less" operator is defined, which requires us to do two
// comparisons per element when doing the brute-force search in the simple
// array. std::unordered_map has a key_equal function which will be used.
//
// We define default overrides for the common map types to avoid this
// double-compare, but you should be aware of this if you use your own operator<
// for your map and supply your own version of == to the SmallMap. You can use
// regular operator== by just doing:
//
//   SmallMap<std::map<MyKey, MyValue>, 4, std::equal_to<MyKey>>
//
//
// USAGE
// -----
//
// NormalMap:  The map type to fall back to. This also defines the key and value
//             types for the SmallMap.
// ARRAY_SIZE:  The size of the initial array of results. This will be allocated
//              with the SmallMap object rather than separately on the heap.
//              Once the map grows beyond this size, the map type will be used
//              instead.
// EqualKey:  A functor which tests two keys for equality. If the wrapped map
//            type has a "key_equal" member (unordered_map does), then that will
//            be used by default. If the wrapped map type has a strict weak
//            ordering "key_compare" (std::map does), that will be used to
//            implement equality by default.
// MapInit: A functor that takes a NormalMap* and uses it to initialize the map.
//          This functor will be called at most once per SmallMap, when the map
//          exceeds the threshold of ARRAY_SIZE and we are about to copy values
//          from the array to the map. The functor *must* initialize the
//          NormalMap* argument with placement new, since after it runs we
//          assume that the NormalMap has been initialized.
//
// Example:
//   SmallMap<std::map<string, int>> days;
//   days["sunday"   ] = 0;
//   days["monday"   ] = 1;
//   days["tuesday"  ] = 2;
//   days["wednesday"] = 3;
//   days["thursday" ] = 4;
//   days["friday"   ] = 5;
//   days["saturday" ] = 6;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit<NormalMap> {
    pub _empty: u8,
    pub _of: PhantomData<NormalMap>,
}

impl<T: Copy, U: Copy> SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>> {
    #[inline]
    pub unsafe fn call(self, map: Ptr<map<T, U, less<T>, allocator<pair<T, U>>>>) { map.construct(); }
}

impl<T: Copy, U: Copy> SmallMapDefaultInit<unordered_map<T, i32, U, equal_to<T>>> {
    #[inline]
    pub unsafe fn call(self, map: Ptr<unordered_map<T, i32, U, equal_to<T>>>) {
        rt::new_at(map, unordered_map::<T, i32, U, equal_to<T>>::new());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_equal_key<M> {
    pub _empty: u8,
    pub _of: PhantomData<M>,
}

impl<T: Copy, U: Copy> select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>> {
    #[inline]
    pub unsafe fn call<V: Copy>(&self, left: V, right: V) -> bool
    where
        less<T>: Call<V>,
    {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room::<less<T>>();
        !<less<T> as Call<V>>::call(&comp, left, right) && !<less<T> as Call<V>>::call(&comp, right, left)
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(&self, __x: T, __y: T) -> bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapMap<EqualKey, T = i32> {
    /// When `size == USING_FULL_MAP_SENTINEL`, we have switched storage strategies
    /// from `array[ARRAY_SIZE] to `NormalMap map`. See ConvertToRealMap and
    /// using_full_map.
    pub size: usize,
    pub functor: SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
    pub pad_9: [u8; 7],
    pub array: [pair<T, T>; 4],
    pub _of: PhantomData<EqualKey>,
}

impl<EqualKey: Copy, T: Copy> SmallMapMap<EqualKey, T> {
    #[inline(always)]
    pub unsafe fn map_value(&self) -> Ptr<map<T, T, less<T>, allocator<pair<T, T>>>> {
        Ptr::new(&raw const self.array as *mut map<T, T, less<T>, allocator<pair<T, T>>>)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap<
    NormalMap,
    const ARRAY_SIZE: usize = 4,
    EqualKey = equal_to<i32>,
    MapInit = SmallMapDefaultInit<NormalMap>,
    T = i32,
> {
    /// When `size == USING_FULL_MAP_SENTINEL`, we have switched storage strategies
    /// from `array[ARRAY_SIZE] to `NormalMap map`. See ConvertToRealMap and
    /// using_full_map.
    pub size: usize,
    pub functor: MapInit,
    pub map: NormalMap,
    pub _of: PhantomData<(EqualKey, T)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy>
    SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>
{
    #[inline(always)]
    pub unsafe fn array(&self) -> Ptr<[pair<i32, T>; ARRAY_SIZE]> {
        Ptr::new(&raw const self.map as *mut [pair<i32, T>; ARRAY_SIZE])
    }
}

#[cfg(feature = "unittests")]
pub type SmallMapI32MoveOnlyType = SmallMap<
    MapI32MoveOnlyType,
    2,
    select_equal_key_equal_key<MapI32MoveOnlyType>,
    SmallMapDefaultInit<MapI32MoveOnlyType>,
    MoveOnlyType<i32>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_2<NormalMap, const ARRAY_SIZE: usize, EqualKey, MapInit, const N: usize, T, U = i32> {
    /// When `size == USING_FULL_MAP_SENTINEL`, we have switched storage strategies
    /// from `array[ARRAY_SIZE] to `NormalMap map`. See ConvertToRealMap and
    /// using_full_map.
    pub size: usize,
    pub functor: MapInit,
    pub bytes: [u64; N],
    pub _of: PhantomData<(NormalMap, EqualKey, T, U)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, const N: usize, T: Copy, U: Copy>
    SmallMap_2<NormalMap, ARRAY_SIZE, EqualKey, MapInit, N, T, U>
{
    #[inline(always)]
    pub unsafe fn array(&self) -> Ptr<[pair<T, U>; ARRAY_SIZE]> {
        Ptr::new(&raw const self.bytes as *mut [pair<T, U>; ARRAY_SIZE])
    }

    #[inline(always)]
    pub unsafe fn map_value(&self) -> Ptr<NormalMap> { Ptr::new(&raw const self.bytes as *mut NormalMap) }
}

#[cfg(feature = "unittests")]
pub type SmallMapBlock =
    SmallMap_2<MapBlock, 8, select_equal_key_equal_key<MapBlock>, SmallMapDefaultInit<MapBlock>, 16, i32, Ptr<Block>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_3<NormalMap, const ARRAY_SIZE: usize, EqualKey, MapInit, T, U> {
    /// When `size == USING_FULL_MAP_SENTINEL`, we have switched storage strategies
    /// from `array[ARRAY_SIZE] to `NormalMap map`. See ConvertToRealMap and
    /// using_full_map.
    pub size: usize,
    pub functor: MapInit,
    pub array: [pair<T, U>; ARRAY_SIZE],
    pub _of: PhantomData<(NormalMap, EqualKey)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    SmallMap_3<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
{
    #[inline(always)]
    pub unsafe fn map_value(&self) -> Ptr<NormalMap> { Ptr::new(&raw const self.array as *mut NormalMap) }
}

#[cfg(feature = "v8")]
pub type SmallMapCalendar = SmallMap_3<
    MapCalendar,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapCalendar>,
    string,
    unique_ptr<Calendar, default_delete<Calendar>>,
>;

#[cfg(feature = "v8")]
pub type SmallMapDateTimePatternGenerator = SmallMap_3<
    MapDateTimePatternGenerator,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapDateTimePatternGenerator>,
    string,
    unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>,
>;

#[cfg(feature = "v8")]
pub type SmallMapSimpleDateFormat = SmallMap_3<
    MapSimpleDateFormat,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapSimpleDateFormat>,
    string,
    unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapCapturedOperation = SmallMap_3<
    MapCapturedOperation,
    4,
    select_equal_key_equal_key<MapCapturedOperation>,
    SmallMapDefaultInit<MapCapturedOperation>,
    string,
    CapturedOperation,
>;

#[cfg(feature = "unittests")]
pub type SmallMapUsizeMoveOnlyType = SmallMap_3<
    MapUsizeMoveOnlyType,
    4,
    select_equal_key_equal_key<MapUsizeMoveOnlyType>,
    SmallMapDefaultInit<MapUsizeMoveOnlyType>,
    usize,
    MoveOnlyType<usize>,
>;

#[cfg(feature = "v8")]
pub type SmallMapHeadAndTailIsolate = SmallMap_3<
    MapHeadAndTailIsolate,
    4,
    select_equal_key_equal_key<MapHeadAndTailIsolate>,
    SmallMapDefaultInit<MapHeadAndTailIsolate>,
    Ptr<Isolate>,
    HeadAndTail,
>;

#[cfg(feature = "v8")]
pub type SmallMapHeadAndTailVoid = SmallMap_3<
    MapHeadAndTailVoid,
    16,
    select_equal_key_equal_key<MapHeadAndTailVoid>,
    SmallMapDefaultInit<MapHeadAndTailVoid>,
    Ptr<rt::c_void>,
    HeadAndTail,
>;

pub type SmallMapI32String =
    SmallMap_2<UnorderedMapI32String, 4, equal_to<string>, SmallMapDefaultInit<UnorderedMapI32String>, 16, string>;

#[cfg(feature = "unittests")]
pub type SmallMapUnorderedMapAddItemInitializer =
    SmallMap<unordered_map_add_item, 4, equal_to<i32>, unordered_map_add_item_initializer>;

#[cfg(feature = "unittests")]
pub type SmallMapFn =
    SmallMap<unordered_map_add_item, 4, equal_to<i32>, Option<unsafe fn(*mut unordered_map_add_item)>>;

#[cfg(feature = "v8")]
pub type SmallMapMigrateMovesDummy = SmallMap_2<
    ZoneMap<MoveKey, MigrateMovesDummy, less<MoveKey>>,
    16,
    equal_to<MoveKey>,
    ZoneMapInitMigrateMovesDummy,
    48,
    MoveKey,
    MigrateMovesDummy,
>;

#[cfg(feature = "v8")]
pub type SmallMapUsize =
    SmallMap_3<ZoneMap<MoveKey, usize, less<MoveKey>>, 16, equal_to<MoveKey>, ZoneMapInitUsize, MoveKey, usize>;

#[cfg(feature = "v8")]
pub type SmallMapChooseOneOfTwoPredecessorStatesDummy = SmallMap_2<
    ZoneMap<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy, less<Ptr<TopLevelLiveRange>>>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInitChooseOneOfTwoPredecessorStatesDummy,
    32,
    Ptr<TopLevelLiveRange>,
    ChooseOneOfTwoPredecessorStatesDummy,
>;

#[cfg(feature = "v8")]
pub type SmallMapComputeStateFromManyPredecessorsVote = SmallMap_3<
    ZoneMap<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>>,
    Ptr<TopLevelLiveRange>,
    ComputeStateFromManyPredecessorsVote,
>;

#[cfg(feature = "v8")]
pub type SmallMapI32TopLevelLiveRange = SmallMap_2<
    ZoneMap<Ptr<TopLevelLiveRange>, i32, less<Ptr<TopLevelLiveRange>>>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInitI32,
    32,
    Ptr<TopLevelLiveRange>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapIterator<NormalMap, const ARRAY_SIZE: usize, EqualKey, MapInit, T, U, V> {
    pub array_iter: Ptr<pair<T, U>>,
    pub map_iter: V,
    pub _of: PhantomData<(NormalMap, EqualKey, MapInit)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMapIterator<
        NormalMap,
        ARRAY_SIZE,
        EqualKey,
        MapInit,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>,
    >
{
    #[inline(always)]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        if !self.array_iter.is_null() {
            self.m().array_iter = self.array_iter.add(1);
        } else {
            self.map_iter.inc();
        }
        self.p()
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn arrow(&self) -> Ptr<pair<T, U>>
    where
        __tree_iterator<__value_type<T, U>, Ptr<V>>: Deref<T, U>,
    {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.arrow() }
    }

    #[inline(always)]
    pub unsafe fn deref(&self) -> Ptr<pair<T, U>>
    where
        __tree_iterator<__value_type<T, U>, Ptr<V>>: Deref<T, U>,
    {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.deref() }
    }
}

impl<T: Copy, U: Copy>
    SmallMapIterator<
        unordered_map<T, i32, U, equal_to<T>>,
        4,
        equal_to<T>,
        SmallMapDefaultInit<unordered_map<T, i32, U, equal_to<T>>>,
        T,
        i32,
        __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, i32>, pair<T, i32>>>>>,
    >
{
    #[inline(always)]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        if !self.array_iter.is_null() {
            self.m().array_iter = self.array_iter.add(1);
        } else {
            self.map_iter.inc();
        }
        self.p()
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn arrow(self) -> Ptr<pair<T, i32>> {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.arrow() }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMapIterator<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U, V>
{
    #[inline(always)]
    pub unsafe fn eq<W: Copy>(&self, other: Self) -> bool
    where
        V: EqUsize<W>,
    {
        if !self.array_iter.is_null() {
            self.array_iter == other.array_iter
        } else {
            other.array_iter.is_null() && <V as EqUsize<W>>::eq(self.map_iter, other.map_iter)
        }
    }

    #[inline(always)]
    pub unsafe fn with_init(init: Ptr<pair<T, U>>) -> Self
    where
        V: New,
    {
        Self { array_iter: init, map_iter: <V as New>::new(), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_init_init(init: V) -> Self { Self { array_iter: Ptr::null(), map_iter: init, _of: PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapConstIterator<NormalMap, const ARRAY_SIZE: usize, EqualKey, MapInit, T, U, V> {
    pub array_iter: Ptr<pair<T, U>>,
    pub map_iter: V,
    pub _of: PhantomData<(NormalMap, EqualKey, MapInit)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMapConstIterator<
        NormalMap,
        ARRAY_SIZE,
        EqualKey,
        MapInit,
        T,
        U,
        __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>,
    >
{
    #[inline(always)]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        if !self.array_iter.is_null() {
            self.m().array_iter = self.array_iter.add(1);
        } else {
            self.map_iter.inc();
        }
        self.p()
    }

    #[inline(always)]
    pub unsafe fn deref(&self) -> Ptr<pair<T, U>>
    where
        __tree_const_iterator<__value_type<T, U>, Ptr<V>>: gtest_printers::Deref<pair<T, U>>,
    {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.deref() }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMapConstIterator<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U, V>
{
    #[inline(always)]
    pub unsafe fn eq<W: Copy>(&self, other: Ptr<Self>) -> bool
    where
        V: EqUsize<W>,
    {
        if !self.array_iter.is_null() {
            return self.array_iter == other.array_iter;
        }
        other.array_iter.is_null() && <V as EqUsize<W>>::eq(self.map_iter, other.map_iter)
    }

    #[inline(always)]
    pub unsafe fn from_pair(init: Ptr<pair<T, U>>) -> Self
    where
        V: v8_maybe::New,
    {
        Self { array_iter: init, map_iter: <V as v8_maybe::New>::new(), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_init(init: V) -> Self { Self { array_iter: Ptr::null(), map_iter: init, _of: PhantomData } }
}

impl<EqualKey: Copy, T: Copy> SmallMapMap<EqualKey, T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size: 0,
            functor: rt::zeroed::<SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>>(),
            pad_9: [0; 7],
            array: rt::room::<[pair<T, T>; 4]>(),
            _of: PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy(&self) { self.dispose(); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn begin_mut(
        &self,
    ) -> SmallMapIterator<
        map<T, T, less<T>, allocator<pair<T, T>>>,
        4,
        EqualKey,
        SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
        T,
        T,
        __map_iterator<__tree_iterator<__value_type<T, T>, Ptr<__tree_node_2<__value_type<T, T>, pair<T, T>>>>>,
    > {
        if self.using_full_map() {
            SmallMapIterator::<
                map<T, T, less<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<__tree_iterator<__value_type<T, T>, Ptr<__tree_node_2<__value_type<T, T>, pair<T, T>>>>>,
            >::with_init_init(self.map_value().begin_mut_2())
        } else {
            SmallMapIterator::<
                map<T, T, less<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<__tree_iterator<__value_type<T, T>, Ptr<__tree_node_2<__value_type<T, T>, pair<T, T>>>>>,
            >::with_init(self.array.p().cast())
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn end_mut(
        &self,
    ) -> SmallMapIterator<
        map<T, T, less<T>, allocator<pair<T, T>>>,
        4,
        EqualKey,
        SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
        T,
        T,
        __map_iterator<__tree_iterator<__value_type<T, T>, Ptr<__tree_node_2<__value_type<T, T>, pair<T, T>>>>>,
    > {
        if self.using_full_map() {
            SmallMapIterator::<
                map<T, T, less<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<__tree_iterator<__value_type<T, T>, Ptr<__tree_node_2<__value_type<T, T>, pair<T, T>>>>>,
            >::with_init_init(self.map_value().end_mut_3())
        } else {
            SmallMapIterator::<
                map<T, T, less<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<__tree_iterator<__value_type<T, T>, Ptr<__tree_node_2<__value_type<T, T>, pair<T, T>>>>>,
            >::with_init(self.array.p().cast::<pair<T, T>>().add(self.size))
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn size(&self) -> usize { if self.using_full_map() { self.map_value().size() } else { self.size } }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn empty(&self) -> bool { if self.using_full_map() { self.map_value().empty() } else { self.size == 0 } }

    /// Returns true if we have fallen back to using the underlying map
    /// representation.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn using_full_map(&self) -> bool { self.size == USING_FULL_MAP_SENTINEL }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self)
    where
        unique_ptr_2<
            __tree_node_2<__value_type<T, T>, pair<T, T>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, T>, pair<T, T>>>>,
        >: rt::Destroy,
        __tree<__value_type<T, T>, __map_value_compare<T, pair<T, T>, less<T>>, allocator<pair<T, T>>>: FindEqual<T>
            + ConstructNode<
                pair<T, T>,
                unique_ptr_2<
                    __tree_node_2<__value_type<T, T>, pair<T, T>>,
                    __tree_node_destructor<allocator<__tree_node_2<__value_type<T, T>, pair<T, T>>>>,
                >,
                pair<T, T>,
            > + FindEqual<pair<T, T>>,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = <ConvertToRealMapStorage<
            map<T, T, less<T>, allocator<pair<T, T>>>,
            4,
            EqualKey,
            SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
            T,
        >>::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(temp.array.p().cast::<pair<T, T>>().add(i), *self.array.p().cast::<pair<T, T>>().add(i));
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..4usize {
            self.map_value().insert_pair_move::<__tree_node_2<__value_type<T, T>, pair<T, T>>, ()>(
                temp.array.p().cast::<pair<T, T>>().add(i),
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map_value().destroy_5();
        }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy>
    SmallMap<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, T>
{
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size: 0,
            functor: rt::zeroed::<SmallMapDefaultInit<NormalMap>>(),
            map: rt::room::<NormalMap>(),
            _of: PhantomData,
        }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy, U: Copy>
    SmallMap_2<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, 16, T, U>
{
    #[inline]
    pub unsafe fn construct(&self) { self.m().size = 0; }
}

impl<T: Copy, U: Copy, const ARRAY_SIZE: usize, EqualKey: Copy>
    SmallMap_3<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        ARRAY_SIZE,
        EqualKey,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
    >
{
    #[inline]
    pub unsafe fn construct(&self) { self.m().size = 0; }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn end(
        &self,
    ) -> SmallMapIterator<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        ARRAY_SIZE,
        EqualKey,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
    > {
        if self.using_full_map() {
            SmallMapIterator::<
                map<T, U, less<T>, allocator<pair<T, U>>>,
                ARRAY_SIZE,
                EqualKey,
                SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init_init(self.map_value().end_mut())
        } else {
            SmallMapIterator::<
                map<T, U, less<T>, allocator<pair<T, U>>>,
                ARRAY_SIZE,
                EqualKey,
                SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init(self.array.p().cast::<pair<T, U>>().add(self.size))
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn size(&self) -> usize { if self.using_full_map() { self.map_value().size() } else { self.size } }
}

impl<T: Copy, U: Copy>
    SmallMap_3<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        4,
        select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
    >
{
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size: 0,
            functor: rt::zeroed::<SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>>(),
            array: rt::room::<[pair<T, U>; 4]>(),
            _of: PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl<MapInit: Copy> SmallMap<unordered_map_add_item, 4, equal_to<i32>, MapInit> {
    #[inline]
    pub unsafe fn with_functor(functor: MapInit) -> Self {
        Self { size: 0, functor, map: rt::room!(unordered_map_add_item), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn find(
        &self,
        key: Ptr<i32>,
    ) -> SmallMapConstIterator<
        unordered_map_add_item,
        4,
        equal_to<i32>,
        MapInit,
        i32,
        i32,
        __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>,
    > {
        let compare = rt::room!(equal_to<i32>);
        if self.using_full_map() {
            return SmallMapConstIterator::from_init(self.map().find(key));
        }
        for i in 0..self.size {
            if compare.call_2(self.array().cast::<pair<i32, i32>>().add(i).first, *key) {
                return SmallMapConstIterator::from_pair(self.array().cast::<pair<i32, i32>>().add(i));
            }
        }
        SmallMapConstIterator::from_pair(self.array().cast::<pair<i32, i32>>().add(self.size))
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn index(&self, key: Ptr<i32>) -> Ptr<i32>
    where
        Self: ConvertToRealMap,
    {
        let compare = rt::room!(equal_to<i32>);
        if self.using_full_map() {
            return self.map.index_copy_2(key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = self.size;
        while i > 0 {
            let index = i - 1;
            if compare.call_2(self.array().cast::<pair<i32, i32>>().add(index).first, *key) {
                return self.array().cast::<pair<i32, i32>>().add(index).second.p();
            }
            i -= 1;
        }
        if self.size == 4 {
            <Self as ConvertToRealMap>::convert_to_real_map(self);
            return self.map.index_copy_2(key);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(self.array().cast::<pair<i32, i32>>().add(self.size), pair::<i32, i32>::with_u1(*key, 0));
        self.array()
            .cast::<pair<i32, i32>>()
            .add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })
            .second
            .p()
    }

    #[inline]
    pub unsafe fn end(
        &self,
    ) -> SmallMapConstIterator<
        unordered_map_add_item,
        4,
        equal_to<i32>,
        MapInit,
        i32,
        i32,
        __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>,
    > {
        if self.using_full_map() {
            SmallMapConstIterator::<
                unordered_map_add_item,
                4,
                equal_to<i32>,
                MapInit,
                i32,
                i32,
                __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>,
            >::from_init(self.map.end())
        } else {
            SmallMapConstIterator::<
                unordered_map_add_item,
                4,
                equal_to<i32>,
                MapInit,
                i32,
                i32,
                __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>,
            >::from_pair(self.array().cast::<pair<i32, i32>>().add(self.size))
        }
    }

    #[inline]
    pub unsafe fn count(&self, key: Ptr<i32>) -> usize {
        (if self.find(key).eq::<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>(Ptr::to(&mut self.end())) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { if self.using_full_map() { self.map.size() } else { self.size } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { if self.using_full_map() { self.map.empty() } else { self.size == 0 } }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map.destroy();
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: usize>
    SmallMap_2<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>
{
    #[inline]
    pub unsafe fn construct_with_functor(&self, functor: ZoneMapInit<ZoneMap<T, U, less<T>>>) {
        self.m().size = 0;
        self.m().functor = functor;
    }

    #[inline]
    pub unsafe fn begin_mut(
        &self,
    ) -> SmallMapIterator<
        ZoneMap<T, U, less<T>>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, less<T>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
    > {
        if self.using_full_map() {
            SmallMapIterator::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init_init(self.map_value().begin_mut())
        } else {
            SmallMapIterator::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init(self.array().cast())
        }
    }

    #[inline]
    pub unsafe fn end_mut(
        &self,
    ) -> SmallMapIterator<
        ZoneMap<T, U, less<T>>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, less<T>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
    > {
        if self.using_full_map() {
            SmallMapIterator::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init_init(self.map_value().end_mut())
        } else {
            SmallMapIterator::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init(self.array().cast::<pair<T, U>>().add(self.size))
        }
    }

    /// Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase(
        &self,
        position: Ptr<
            SmallMapIterator<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >,
        >,
    ) -> SmallMapIterator<
        ZoneMap<T, U, less<T>>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, less<T>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
    > {
        if self.using_full_map() {
            return SmallMapIterator::with_init_init(self.map_value().erase(position.map_iter));
        }
        let i = rt::ptr_diff(position.array_iter, self.array().cast::<pair<T, U>>()) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, self.size, c"i <= size_");
        self.m().size = self.size.wrapping_sub(1);
        if i != self.size {
            rt::new_at(self.array().cast::<pair<T, U>>().add(i), *self.array().cast::<pair<T, U>>().add(self.size));
            return SmallMapIterator::with_init(self.array().cast::<pair<T, U>>().add(i));
        }
        self.end_mut()
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map_value().destroy();
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> SmallMap_3<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U> {
    #[inline]
    pub unsafe fn construct_with_functor(&self, functor: ZoneMapInit<ZoneMap<T, U, V>>) {
        self.m().size = 0;
        self.m().functor = functor;
    }

    #[inline]
    pub unsafe fn begin(
        &self,
    ) -> SmallMapIterator<
        ZoneMap<T, U, V>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, V>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
    > {
        if self.using_full_map() {
            SmallMapIterator::<
                ZoneMap<T, U, V>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, V>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init_init(self.map_value().begin_mut())
        } else {
            SmallMapIterator::<
                ZoneMap<T, U, V>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, V>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init(self.array.p().cast())
        }
    }

    #[inline]
    pub unsafe fn end(
        &self,
    ) -> SmallMapIterator<
        ZoneMap<T, U, V>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, V>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
    > {
        if self.using_full_map() {
            SmallMapIterator::<
                ZoneMap<T, U, V>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, V>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init_init(self.map_value().end_mut())
        } else {
            SmallMapIterator::<
                ZoneMap<T, U, V>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, V>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init(self.array.p().cast::<pair<T, U>>().add(self.size))
        }
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map_value().destroy();
        }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy>
    SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: Destroy,
    {
        <Self as Destroy>::destroy(self);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn using_full_map(&self) -> bool { self.size == USING_FULL_MAP_SENTINEL }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, const N: usize, T: Copy, U: Copy>
    SmallMap_2<NormalMap, ARRAY_SIZE, EqualKey, MapInit, N, T, U>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: Destroy_2,
    {
        <Self as Destroy_2>::destroy(self);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn using_full_map(&self) -> bool { self.size == USING_FULL_MAP_SENTINEL }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn map_mut(&self) -> Ptr<NormalMap> {
        check!(self.using_full_map(), c"UsingFullMap()");
        self.map_value()
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    SmallMap_3<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: Destroy_3,
    {
        <Self as Destroy_3>::destroy(self);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn using_full_map(&self) -> bool { self.size == USING_FULL_MAP_SENTINEL }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn map_mut(&self) -> Ptr<NormalMap> {
        check!(self.using_full_map(), c"UsingFullMap()");
        self.map_value()
    }
}

impl<T: Copy>
    SmallMap_3<
        map<
            string,
            unique_ptr<T, default_delete<T>>,
            less<string>,
            allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
        >,
        9,
        equal_to<string>,
        SmallMapDefaultInit<
            map<
                string,
                unique_ptr<T, default_delete<T>>,
                less<string>,
                allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
            >,
        >,
        string,
        unique_ptr<T, default_delete<T>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find(
        &self,
        key: Ptr<string>,
    ) -> SmallMapIterator<
        map<
            string,
            unique_ptr<T, default_delete<T>>,
            less<string>,
            allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
        >,
        9,
        equal_to<string>,
        SmallMapDefaultInit<
            map<
                string,
                unique_ptr<T, default_delete<T>>,
                less<string>,
                allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
            >,
        >,
        string,
        unique_ptr<T, default_delete<T>>,
        __map_iterator<
            __tree_iterator<
                __value_type<string, unique_ptr<T, default_delete<T>>>,
                Ptr<
                    __tree_node<
                        __value_type<string, unique_ptr<T, default_delete<T>>>,
                        pair<string, unique_ptr<T, default_delete<T>>>,
                    >,
                >,
            >,
        >,
    > {
        let compare = rt::room!(equal_to<string>);
        if self.using_full_map() {
            return SmallMapIterator::with_init_init(self.map_mut().find_mut(key));
        }
        for i in 0..self.size {
            if compare.call_string(
                self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(i).first.p(),
                key,
            ) {
                return SmallMapIterator::with_init(
                    self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(i),
                );
            }
        }
        SmallMapIterator::with_init(
            self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(self.size),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index(&self, key: Ptr<string>) -> Ptr<unique_ptr<T, default_delete<T>>>
    where
        unique_ptr_2<
            __tree_node<
                __value_type<string, unique_ptr<T, default_delete<T>>>,
                pair<string, unique_ptr<T, default_delete<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __tree_node<
                        __value_type<string, unique_ptr<T, default_delete<T>>>,
                        pair<string, unique_ptr<T, default_delete<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        pair<string, unique_ptr<T, default_delete<T>>>: maglev_kna_map::New<string, Ptr<string>>,
        default_delete<T>: memory::Call<T, (), (), ()>,
    {
        let compare = rt::room!(equal_to<string>);
        if self.using_full_map() {
            return self.map_value().index_copy(key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = self.size;
        while i > 0 {
            let index = i - 1;
            if compare.call_string(
                self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(index).first.p(),
                key,
            ) {
                return self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(index).second.p();
            }
            i -= 1;
        }
        if self.size == 9 {
            self.convert_to_real_map();
            return self.map_value().index_copy(key);
        }
        rt::new_at(
            self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(self.size),
            pair::with_u1_9(key, Ptr::to(&mut rt::scoped(unique_ptr::<T, default_delete<T>>::new()).0)),
        );
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(v).second.p()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn clear(&self)
    where
        default_delete<T>: memory::Call<T, (), (), ()>,
    {
        if self.using_full_map() {
            self.map_value().destroy();
        } else {
            let mut i: usize = 0;
            while i < self.size {
                self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(i).destroy_3();
                i += 1;
            }
        }
        self.m().size = 0;
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self)
    where
        unique_ptr_2<
            __tree_node<
                __value_type<string, unique_ptr<T, default_delete<T>>>,
                pair<string, unique_ptr<T, default_delete<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __tree_node<
                        __value_type<string, unique_ptr<T, default_delete<T>>>,
                        pair<string, unique_ptr<T, default_delete<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        default_delete<T>: memory::Call<T, (), (), ()>,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::object!(
            temp = ConvertToRealMapStorage::<
                map<
                    string,
                    unique_ptr<T, default_delete<T>>,
                    less<string>,
                    allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
                >,
                9,
                equal_to<string>,
                SmallMapDefaultInit<
                    map<
                        string,
                        unique_ptr<T, default_delete<T>>,
                        less<string>,
                        allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
                string,
                unique_ptr<T, default_delete<T>>,
            >::construct()
        );
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            rt::new_at(
                temp.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(i),
                pair::new_move_string_pair(
                    self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(i),
                ),
            );
            self.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(i).destroy_3();
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..9usize {
            self.map_value().insert(temp.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(i));
            temp.array.p().cast::<pair<string, unique_ptr<T, default_delete<T>>>>().add(i).destroy_3();
        }
    }
}

impl<T: Copy, U: Copy, const ARRAY_SIZE: usize>
    SmallMap_3<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find(
        &self,
        key: Ptr<T>,
    ) -> SmallMapIterator<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
    >
    where
        __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>>: FindEqual<T>,
        less<T>: Call<T>,
    {
        let compare = rt::room::<select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>>();
        if self.using_full_map() {
            return SmallMapIterator::with_init_init(self.map_mut().find_mut(key));
        }
        for i in 0..self.size {
            if compare.call::<T>(self.array.p().cast::<pair<T, U>>().add(i).first, *key) {
                return SmallMapIterator::with_init(self.array.p().cast::<pair<T, U>>().add(i));
            }
        }
        SmallMapIterator::with_init(self.array.p().cast::<pair<T, U>>().add(self.size))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn begin(
        &self,
    ) -> SmallMapIterator<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
    > {
        if self.using_full_map() {
            SmallMapIterator::<
                map<T, U, less<T>, allocator<pair<T, U>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
                SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init_init(self.map_value().begin_mut())
        } else {
            SmallMapIterator::<
                map<T, U, less<T>, allocator<pair<T, U>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
                SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
            >::with_init(self.array.p().cast())
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    SmallMap_2<
        ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
        16,
        equal_to<Ptr<TopLevelLiveRange>>,
        ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
        32,
        Ptr<TopLevelLiveRange>,
        T,
    >
{
    #[inline]
    pub unsafe fn find(
        &self,
        key: Ptr<Ptr<TopLevelLiveRange>>,
    ) -> SmallMapIterator<
        ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
        16,
        equal_to<Ptr<TopLevelLiveRange>>,
        ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
        Ptr<TopLevelLiveRange>,
        T,
        __map_iterator<
            __tree_iterator<
                __value_type<Ptr<TopLevelLiveRange>, T>,
                Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
            >,
        >,
    > {
        let compare = rt::room!(equal_to<Ptr<TopLevelLiveRange>>);
        if self.using_full_map() {
            return SmallMapIterator::with_init_init(self.map_mut().find_mut(key));
        }
        for i in 0..self.size {
            if compare.call_2(self.array().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add(i).first, *key) {
                return SmallMapIterator::with_init(self.array().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add(i));
            }
        }
        SmallMapIterator::with_init(self.array().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add(self.size))
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace<Args1: Copy, U: Copy>(
        &self,
        args: Ptr<Ptr<TopLevelLiveRange>>,
        args_2: Ptr<T>,
    ) -> pair<
        SmallMapIterator<
            ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
            16,
            equal_to<Ptr<TopLevelLiveRange>>,
            ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
            Ptr<TopLevelLiveRange>,
            T,
            __map_iterator<
                __tree_iterator<
                    __value_type<Ptr<TopLevelLiveRange>, T>,
                    Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
                >,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>,
            __tree_node_destructor<
                ZoneAllocator<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
            >,
        >: rt::Destroy,
        MapPairZoneAllocator<
            Ptr<TopLevelLiveRange>,
            T,
            less<Ptr<TopLevelLiveRange>>,
            __tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>,
        >: Emplace<
                Ptr<TopLevelLiveRange>,
                T,
                __tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>,
                Ptr<U>,
                Args1,
            >,
    {
        let compare = rt::room!(equal_to<Ptr<TopLevelLiveRange>>);
        if self.using_full_map() {
            let ret_ = <MapPairZoneAllocator<
                Ptr<TopLevelLiveRange>,
                T,
                less<Ptr<TopLevelLiveRange>>,
                __tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>,
            > as Emplace<
                Ptr<TopLevelLiveRange>,
                T,
                __tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>,
                Ptr<U>,
                Args1,
            >>::emplace(&self.map_value(), args, args_2);
            return make_pair::<
                SmallMapIterator<
                    ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                    16,
                    equal_to<Ptr<TopLevelLiveRange>>,
                    ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                    Ptr<TopLevelLiveRange>,
                    T,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<Ptr<TopLevelLiveRange>, T>,
                            Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
                        >,
                    >,
                >,
                Ptr<bool>,
                _,
                _,
                _,
                _,
            >(
                SmallMapIterator::<
                    ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                    16,
                    equal_to<Ptr<TopLevelLiveRange>>,
                    ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                    Ptr<TopLevelLiveRange>,
                    T,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<Ptr<TopLevelLiveRange>, T>,
                            Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
                        >,
                    >,
                >::with_init_init(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::with_u1(*args, *args_2);
        for i in 0..self.size {
            if compare.call_2(self.array().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add(i).first, x.first) {
                return make_pair::<
                    SmallMapIterator<
                        ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                        16,
                        equal_to<Ptr<TopLevelLiveRange>>,
                        ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                        Ptr<TopLevelLiveRange>,
                        T,
                        __map_iterator<
                            __tree_iterator<
                                __value_type<Ptr<TopLevelLiveRange>, T>,
                                Ptr<
                                    __tree_node<
                                        __value_type<Ptr<TopLevelLiveRange>, T>,
                                        pair<Ptr<TopLevelLiveRange>, T>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                    bool,
                    _,
                    _,
                    _,
                    _,
                >(
                    SmallMapIterator::<
                        ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                        16,
                        equal_to<Ptr<TopLevelLiveRange>>,
                        ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                        Ptr<TopLevelLiveRange>,
                        T,
                        __map_iterator<
                            __tree_iterator<
                                __value_type<Ptr<TopLevelLiveRange>, T>,
                                Ptr<
                                    __tree_node<
                                        __value_type<Ptr<TopLevelLiveRange>, T>,
                                        pair<Ptr<TopLevelLiveRange>, T>,
                                    >,
                                >,
                            >,
                        >,
                    >::with_init(self.array().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add(i)),
                    false,
                );
            }
        }
        if self.size == 16 {
            self.convert_to_real_map(); // Invalidates all iterators!
            let ret_ = self.map_value().emplace_top_level_live_range(x.p());
            return make_pair::<
                SmallMapIterator<
                    ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                    16,
                    equal_to<Ptr<TopLevelLiveRange>>,
                    ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                    Ptr<TopLevelLiveRange>,
                    T,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<Ptr<TopLevelLiveRange>, T>,
                            Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
                        >,
                    >,
                >,
                Ptr<bool>,
                _,
                _,
                _,
                _,
            >(
                SmallMapIterator::<
                    ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                    16,
                    equal_to<Ptr<TopLevelLiveRange>>,
                    ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                    Ptr<TopLevelLiveRange>,
                    T,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<Ptr<TopLevelLiveRange>, T>,
                            Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
                        >,
                    >,
                >::with_init_init(ret_.first),
                ret_.second,
            );
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(self.array().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add(self.size), x);
        make_pair::<
            SmallMapIterator<
                ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                16,
                equal_to<Ptr<TopLevelLiveRange>>,
                ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                Ptr<TopLevelLiveRange>,
                T,
                __map_iterator<
                    __tree_iterator<
                        __value_type<Ptr<TopLevelLiveRange>, T>,
                        Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
                    >,
                >,
            >,
            bool,
            _,
            _,
            SmallMapIterator<
                ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                16,
                equal_to<Ptr<TopLevelLiveRange>>,
                ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                Ptr<TopLevelLiveRange>,
                T,
                __map_iterator<
                    __tree_iterator<
                        __value_type<Ptr<TopLevelLiveRange>, T>,
                        Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
                    >,
                >,
            >,
            bool,
        >(
            SmallMapIterator::<
                ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                16,
                equal_to<Ptr<TopLevelLiveRange>>,
                ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                Ptr<TopLevelLiveRange>,
                T,
                __map_iterator<
                    __tree_iterator<
                        __value_type<Ptr<TopLevelLiveRange>, T>,
                        Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
                    >,
                >,
            >::with_init(self.array().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })),
            true,
        )
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self)
    where
        unique_ptr_2<
            __tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>,
            __tree_node_destructor<
                ZoneAllocator<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
            >,
        >: rt::Destroy,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(
            temp = ConvertToRealMapStorage::<
                ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>,
                16,
                equal_to<Ptr<TopLevelLiveRange>>,
                ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, T, less<Ptr<TopLevelLiveRange>>>>,
                Ptr<TopLevelLiveRange>,
                T,
            >::construct()
        );
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                temp.array.p().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add(i),
                *self.array().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add(i),
            );
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..16usize {
            self.map_value().insert_pair_2(temp.array.p().cast::<pair<Ptr<TopLevelLiveRange>, T>>().add(i));
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const ARRAY_SIZE: usize>
    SmallMap_3<
        map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
        SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
        Ptr<T>,
        HeadAndTail,
    >
{
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert(
        &self,
        x: Ptr<pair<Ptr<T>, HeadAndTail>>,
    ) -> pair<
        SmallMapIterator<
            map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
            ARRAY_SIZE,
            select_equal_key_equal_key<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
            SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
            Ptr<T>,
            HeadAndTail,
            __map_iterator<
                __tree_iterator<
                    __value_type<Ptr<T>, HeadAndTail>,
                    Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                >,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
            >,
        >: rt::Destroy,
        __tree<
            __value_type<Ptr<T>, HeadAndTail>,
            __map_value_compare<Ptr<T>, pair<Ptr<T>, HeadAndTail>, less<Ptr<T>>>,
            allocator<pair<Ptr<T>, HeadAndTail>>,
        >: FindEqual<Ptr<T>> + FindEqual<pair<Ptr<T>, HeadAndTail>>,
        Self: ConvertToRealMap_2,
    {
        let compare = rt::room::<
            select_equal_key_equal_key<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
        >();
        if self.using_full_map() {
            let ret_ = self.map_value().insert_copy(x);
            return make_pair::<
                SmallMapIterator<
                    map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                    ARRAY_SIZE,
                    select_equal_key_equal_key<
                        map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                    >,
                    SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
                    Ptr<T>,
                    HeadAndTail,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<Ptr<T>, HeadAndTail>,
                            Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                        >,
                    >,
                >,
                Ptr<bool>,
                _,
                _,
                _,
                _,
            >(
                SmallMapIterator::<
                    map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                    ARRAY_SIZE,
                    select_equal_key_equal_key<
                        map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                    >,
                    SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
                    Ptr<T>,
                    HeadAndTail,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<Ptr<T>, HeadAndTail>,
                            Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                        >,
                    >,
                >::with_init_init(ret_.first),
                ret_.second,
            );
        }
        for i in 0..self.size {
            if compare.call(self.array.p().cast::<pair<Ptr<T>, HeadAndTail>>().add(i).first, x.first) {
                return make_pair::<
                    SmallMapIterator<
                        map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                        ARRAY_SIZE,
                        select_equal_key_equal_key<
                            map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                        >,
                        SmallMapDefaultInit<
                            map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                        >,
                        Ptr<T>,
                        HeadAndTail,
                        __map_iterator<
                            __tree_iterator<
                                __value_type<Ptr<T>, HeadAndTail>,
                                Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                            >,
                        >,
                    >,
                    bool,
                    _,
                    _,
                    _,
                    _,
                >(
                    SmallMapIterator::<
                        map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                        ARRAY_SIZE,
                        select_equal_key_equal_key<
                            map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                        >,
                        SmallMapDefaultInit<
                            map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                        >,
                        Ptr<T>,
                        HeadAndTail,
                        __map_iterator<
                            __tree_iterator<
                                __value_type<Ptr<T>, HeadAndTail>,
                                Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                            >,
                        >,
                    >::with_init(self.array.p().cast::<pair<Ptr<T>, HeadAndTail>>().add(i)),
                    false,
                );
            }
        }
        if self.size == ARRAY_SIZE {
            <Self as ConvertToRealMap_2>::convert_to_real_map(self); // Invalidates all iterators!
            let ret_ = self.map_value().insert_copy(x);
            return make_pair::<
                SmallMapIterator<
                    map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                    ARRAY_SIZE,
                    select_equal_key_equal_key<
                        map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                    >,
                    SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
                    Ptr<T>,
                    HeadAndTail,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<Ptr<T>, HeadAndTail>,
                            Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                        >,
                    >,
                >,
                Ptr<bool>,
                _,
                _,
                _,
                _,
            >(
                SmallMapIterator::<
                    map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                    ARRAY_SIZE,
                    select_equal_key_equal_key<
                        map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                    >,
                    SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
                    Ptr<T>,
                    HeadAndTail,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<Ptr<T>, HeadAndTail>,
                            Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                        >,
                    >,
                >::with_init_init(ret_.first),
                ret_.second,
            );
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(self.array.p().cast::<pair<Ptr<T>, HeadAndTail>>().add(self.size), *x);
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        make_pair::<
            SmallMapIterator<
                map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<
                    map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                >,
                SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
                Ptr<T>,
                HeadAndTail,
                __map_iterator<
                    __tree_iterator<
                        __value_type<Ptr<T>, HeadAndTail>,
                        Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                    >,
                >,
            >,
            bool,
            _,
            _,
            _,
            _,
        >(
            SmallMapIterator::<
                map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<
                    map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                >,
                SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
                Ptr<T>,
                HeadAndTail,
                __map_iterator<
                    __tree_iterator<
                        __value_type<Ptr<T>, HeadAndTail>,
                        Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                    >,
                >,
            >::with_init(self.array.p().cast::<pair<Ptr<T>, HeadAndTail>>().add(v)),
            true,
        )
    }

    #[inline]
    pub unsafe fn erase(
        &self,
        position: Ptr<
            SmallMapIterator<
                map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<
                    map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
                >,
                SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
                Ptr<T>,
                HeadAndTail,
                __map_iterator<
                    __tree_iterator<
                        __value_type<Ptr<T>, HeadAndTail>,
                        Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                    >,
                >,
            >,
        >,
    ) -> SmallMapIterator<
        map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
        SmallMapDefaultInit<map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>>>,
        Ptr<T>,
        HeadAndTail,
        __map_iterator<
            __tree_iterator<
                __value_type<Ptr<T>, HeadAndTail>,
                Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
            >,
        >,
    > {
        if self.using_full_map() {
            return SmallMapIterator::with_init_init(self.map_value().erase_tree_iterator_2(position.map_iter));
        }
        let i = rt::ptr_diff(position.array_iter, self.array.p().cast::<pair<Ptr<T>, HeadAndTail>>()) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, self.size, c"i <= size_");
        self.m().size = self.size.wrapping_sub(1);
        if i != self.size {
            rt::new_at(
                self.array.p().cast::<pair<Ptr<T>, HeadAndTail>>().add(i),
                *self.array.p().cast::<pair<Ptr<T>, HeadAndTail>>().add(self.size),
            );
            return SmallMapIterator::with_init(self.array.p().cast::<pair<Ptr<T>, HeadAndTail>>().add(i));
        }
        self.end()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<NormalMap: Copy, MapInit: Copy> SmallMap<NormalMap, 4, equal_to<i32>, MapInit> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn map(&self) -> Ptr<NormalMap> {
        check!(self.using_full_map(), c"UsingFullMap()");
        self.map.p()
    }
}

/// Storage for the elements in the temporary array. This is intentionally
/// declared as a union to avoid having to default-construct |ARRAY_SIZE|
/// elements, only to move construct over them in the initial loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertToRealMapStorage<
    NormalMap,
    const ARRAY_SIZE: usize,
    EqualKey,
    MapInit = SmallMapDefaultInit<NormalMap>,
    T = i32,
    U = T,
> {
    pub array: [pair<T, U>; ARRAY_SIZE],
    pub _of: PhantomData<(NormalMap, EqualKey, MapInit)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    ConvertToRealMapStorage<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
{
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room::<[pair<T, U>; ARRAY_SIZE]>(), _of: PhantomData } }

    #[inline]
    pub unsafe fn construct(&self) {}
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy>
    ConvertToRealMapStorage<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>
{
    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy> rt::Destroy
    for ConvertToRealMapStorage<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut ConvertToRealMapStorage<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>,
    ) {
        ConvertToRealMapStorage::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>::destroy(
            &*this,
        )
    }
}

#[cfg(feature = "unittests")]
impl<EqualKey: Copy> rt::Destroy for SmallMapMap<EqualKey> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapMap<EqualKey>) { <SmallMapMap<EqualKey>>::destroy(&*this) }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy> rt::Destroy
    for SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>
where
    SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>) {
        SmallMap::<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>::destroy(&*this)
    }
}

impl<EqualKey: Copy, T: Copy> v8_maybe::New for SmallMapMap<EqualKey, T> {
    #[inline(always)]
    unsafe fn new() -> Self { SmallMapMap::<EqualKey, T>::new() }
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(&self);
}

pub type SmallMapIteratorI32 = SmallMapIterator<
    MapI32I32Allocator,
    4,
    equal_to<i32>,
    SmallMapDefaultInit<MapI32I32Allocator>,
    i32,
    i32,
    MapIteratorI32I32,
>;

#[cfg(feature = "unittests")]
pub type SmallMapIteratorI32MoveOnlyType = SmallMapIterator<
    MapI32MoveOnlyType,
    2,
    select_equal_key_equal_key<MapI32MoveOnlyType>,
    SmallMapDefaultInit<MapI32MoveOnlyType>,
    i32,
    MoveOnlyType<i32>,
    __map_iterator<TreeIteratorI32MoveOnlyType>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapIteratorI32Less = SmallMapIterator<
    MapBlock,
    8,
    select_equal_key_equal_key<MapBlock>,
    SmallMapDefaultInit<MapBlock>,
    i32,
    Ptr<Block>,
    MapIteratorBlock,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorCalendar = SmallMapIterator<
    MapCalendar,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapCalendar>,
    string,
    unique_ptr<Calendar, default_delete<Calendar>>,
    MapIteratorCalendar,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorDateTimePatternGenerator = SmallMapIterator<
    MapDateTimePatternGenerator,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapDateTimePatternGenerator>,
    string,
    unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>,
    MapIteratorDateTimePatternGenerator,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorSimpleDateFormat = SmallMapIterator<
    MapSimpleDateFormat,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapSimpleDateFormat>,
    string,
    unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>,
    MapIteratorSimpleDateFormat,
>;

#[cfg(feature = "unittests")]
pub type SmallMapIteratorString = SmallMapIterator<
    MapCapturedOperation,
    4,
    select_equal_key_equal_key<MapCapturedOperation>,
    SmallMapDefaultInit<MapCapturedOperation>,
    string,
    CapturedOperation,
    MapIteratorCapturedOperation,
>;

#[cfg(feature = "unittests")]
pub type SmallMapIteratorUsize = SmallMapIterator<
    MapUsizeMoveOnlyType,
    4,
    select_equal_key_equal_key<MapUsizeMoveOnlyType>,
    SmallMapDefaultInit<MapUsizeMoveOnlyType>,
    usize,
    MoveOnlyType<usize>,
    __map_iterator<TreeIteratorUsizeMoveOnlyType>,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorIsolate = SmallMapIterator<
    MapHeadAndTailIsolate,
    4,
    select_equal_key_equal_key<MapHeadAndTailIsolate>,
    SmallMapDefaultInit<MapHeadAndTailIsolate>,
    Ptr<Isolate>,
    HeadAndTail,
    MapIteratorHeadAndTailIsolate,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorOpIndex = SmallMapIterator<
    MapOpIndex,
    4,
    select_equal_key_equal_key<MapOpIndex>,
    SmallMapDefaultInit<MapOpIndex>,
    OpIndex,
    OpIndex,
    MapIteratorOpIndex,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorVoid = SmallMapIterator<
    MapHeadAndTailVoid,
    16,
    select_equal_key_equal_key<MapHeadAndTailVoid>,
    SmallMapDefaultInit<MapHeadAndTailVoid>,
    Ptr<rt::c_void>,
    HeadAndTail,
    MapIteratorHeadAndTailVoid,
>;

pub type SmallMapIteratorI32Pair = SmallMapIterator<
    UnorderedMapI32I32,
    4,
    equal_to<i32>,
    SmallMapDefaultInit<UnorderedMapI32I32>,
    i32,
    i32,
    __hash_map_iterator<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>,
>;

pub type SmallMapIteratorI8 = SmallMapIterator<
    UnorderedMapI32String,
    4,
    equal_to<string>,
    SmallMapDefaultInit<UnorderedMapI32String>,
    string,
    i32,
    __hash_map_iterator<__hash_iterator<Ptr<HashNodeI32String>>>,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorMoveKeyMigrateMovesDummy = SmallMapIterator<
    ZoneMap<MoveKey, MigrateMovesDummy, less<MoveKey>>,
    16,
    equal_to<MoveKey>,
    ZoneMapInitMigrateMovesDummy,
    MoveKey,
    MigrateMovesDummy,
    MapIteratorMigrateMovesDummy,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorMoveKeyUsize = SmallMapIterator<
    ZoneMap<MoveKey, usize, less<MoveKey>>,
    16,
    equal_to<MoveKey>,
    ZoneMapInitUsize,
    MoveKey,
    usize,
    MapIteratorUsizeMoveKey,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = SmallMapIterator<
    ZoneMap<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy, less<Ptr<TopLevelLiveRange>>>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInitChooseOneOfTwoPredecessorStatesDummy,
    Ptr<TopLevelLiveRange>,
    ChooseOneOfTwoPredecessorStatesDummy,
    MapIteratorChooseOneOfTwoPredecessorStatesDummy,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorTopLevelLiveRange = SmallMapIterator<
    ZoneMap<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>>,
    Ptr<TopLevelLiveRange>,
    ComputeStateFromManyPredecessorsVote,
    MapIteratorComputeStateFromManyPredecessorsVote,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorTopLevelLiveRangeI32 = SmallMapIterator<
    ZoneMap<Ptr<TopLevelLiveRange>, i32, less<Ptr<TopLevelLiveRange>>>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInitI32,
    Ptr<TopLevelLiveRange>,
    i32,
    MapIteratorI32TopLevelLiveRange,
>;

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type SmallMapConstIteratorStringMap = SmallMapConstIterator<
    MapCapturedOperation,
    4,
    select_equal_key_equal_key<MapCapturedOperation>,
    SmallMapDefaultInit<MapCapturedOperation>,
    string,
    CapturedOperation,
    MapConstIteratorCapturedOperation,
>;

#[cfg(feature = "v8")]
pub type SmallMapConstIteratorOpIndex = SmallMapConstIterator<
    MapOpIndex,
    4,
    select_equal_key_equal_key<MapOpIndex>,
    SmallMapDefaultInit<MapOpIndex>,
    OpIndex,
    OpIndex,
    MapConstIteratorOpIndex,
>;

pub type SmallMapConstIteratorI32 = SmallMapConstIterator<
    UnorderedMapI32I32,
    4,
    equal_to<i32>,
    SmallMapDefaultInit<UnorderedMapI32I32>,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>,
>;

pub type SmallMapConstIteratorStringUnorderedMap = SmallMapConstIterator<
    UnorderedMapI32String,
    4,
    equal_to<string>,
    SmallMapDefaultInit<UnorderedMapI32String>,
    string,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeI32String>>>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConstIteratorUnorderedMapAddItemInitializer = SmallMapConstIterator<
    unordered_map_add_item,
    4,
    equal_to<i32>,
    unordered_map_add_item_initializer,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConstIteratorFn = SmallMapConstIterator<
    unordered_map_add_item,
    4,
    equal_to<i32>,
    Option<unsafe fn(*mut unordered_map_add_item)>,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>,
>;

#[cfg(feature = "v8")]
pub type SmallMapConstIteratorTopLevelLiveRange = SmallMapConstIterator<
    ZoneMap<Ptr<TopLevelLiveRange>, i32, less<Ptr<TopLevelLiveRange>>>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInitI32,
    Ptr<TopLevelLiveRange>,
    i32,
    MapConstIteratorI32TopLevelLiveRange,
>;

pub trait ConvertToRealMap: Sized {
    unsafe fn convert_to_real_map(&self);
}

pub trait ConvertToRealMap_2: Sized {
    unsafe fn convert_to_real_map(&self);
}

pub trait Emplace<_Key, _Tp, T, _Args0, _Args1>: Sized {
    unsafe fn emplace(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>;
}

#[cfg(feature = "v8")]
rt::forward!(SmallMapHeadAndTailIsolate as ConvertToRealMap_2: convert_to_real_map(&self) = Self::convert_to_real_map);
#[cfg(feature = "v8")]
rt::forward!(SmallMapHeadAndTailVoid as ConvertToRealMap_2: convert_to_real_map(&self) = Self::convert_to_real_map);
#[cfg(feature = "unittests")]
rt::forward!(SmallMapUnorderedMapAddItemInitializer as ConvertToRealMap: convert_to_real_map(&self) = Self::convert_to_real_map);
#[cfg(feature = "unittests")]
rt::forward!(SmallMapFn as ConvertToRealMap: convert_to_real_map(&self) = Self::convert_to_real_map);

#[cfg(feature = "unittests")]
pub type ConvertToRealMapStorageString = ConvertToRealMapStorage<
    MapCapturedOperation,
    4,
    select_equal_key_equal_key<MapCapturedOperation>,
    SmallMapDefaultInit<MapCapturedOperation>,
    string,
    CapturedOperation,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageVoid = ConvertToRealMapStorage<
    MapHeadAndTailVoid,
    16,
    select_equal_key_equal_key<MapHeadAndTailVoid>,
    SmallMapDefaultInit<MapHeadAndTailVoid>,
    Ptr<rt::c_void>,
    HeadAndTail,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = ConvertToRealMapStorage<
    ZoneMap<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy, less<Ptr<TopLevelLiveRange>>>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInitChooseOneOfTwoPredecessorStatesDummy,
    Ptr<TopLevelLiveRange>,
    ChooseOneOfTwoPredecessorStatesDummy,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageIsolate = ConvertToRealMapStorage<
    MapHeadAndTailIsolate,
    4,
    select_equal_key_equal_key<MapHeadAndTailIsolate>,
    SmallMapDefaultInit<MapHeadAndTailIsolate>,
    Ptr<Isolate>,
    HeadAndTail,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageTopLevelLiveRangeI32 = ConvertToRealMapStorage<
    ZoneMap<Ptr<TopLevelLiveRange>, i32, less<Ptr<TopLevelLiveRange>>>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInitI32,
    Ptr<TopLevelLiveRange>,
    i32,
>;

pub type ConvertToRealMapStorageI8 = ConvertToRealMapStorage<
    UnorderedMapI32String,
    4,
    equal_to<string>,
    SmallMapDefaultInit<UnorderedMapI32String>,
    string,
    i32,
>;

#[cfg(feature = "unittests")]
pub type ConvertToRealMapStorageUnorderedMapAddItemInitializer =
    ConvertToRealMapStorage<unordered_map_add_item, 4, equal_to<i32>, unordered_map_add_item_initializer>;

#[cfg(feature = "unittests")]
pub type ConvertToRealMapStorageFn =
    ConvertToRealMapStorage<unordered_map_add_item, 4, equal_to<i32>, Option<unsafe fn(*mut unordered_map_add_item)>>;

pub type ConvertToRealMapStorageI32 =
    ConvertToRealMapStorage<MapI32I32Allocator, 4, equal_to<i32>, SmallMapDefaultInit<MapI32I32Allocator>>;

pub type ConvertToRealMapStorageI32Pair =
    ConvertToRealMapStorage<UnorderedMapI32I32, 4, equal_to<i32>, SmallMapDefaultInit<UnorderedMapI32I32>>;

#[cfg(feature = "unittests")]
pub type ConvertToRealMapStorageUsize = ConvertToRealMapStorage<
    MapUsizeMoveOnlyType,
    4,
    select_equal_key_equal_key<MapUsizeMoveOnlyType>,
    SmallMapDefaultInit<MapUsizeMoveOnlyType>,
    usize,
    MoveOnlyType<usize>,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageTopLevelLiveRange = ConvertToRealMapStorage<
    ZoneMap<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>,
    16,
    equal_to<Ptr<TopLevelLiveRange>>,
    ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>>,
    Ptr<TopLevelLiveRange>,
    ComputeStateFromManyPredecessorsVote,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageSimpleDateFormat = ConvertToRealMapStorage<
    MapSimpleDateFormat,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapSimpleDateFormat>,
    string,
    unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageCalendar = ConvertToRealMapStorage<
    MapCalendar,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapCalendar>,
    string,
    unique_ptr<Calendar, default_delete<Calendar>>,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageDateTimePatternGenerator = ConvertToRealMapStorage<
    MapDateTimePatternGenerator,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapDateTimePatternGenerator>,
    string,
    unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageMoveKeyMigrateMovesDummy = ConvertToRealMapStorage<
    ZoneMap<MoveKey, MigrateMovesDummy, less<MoveKey>>,
    16,
    equal_to<MoveKey>,
    ZoneMapInitMigrateMovesDummy,
    MoveKey,
    MigrateMovesDummy,
>;

#[cfg(feature = "unittests")]
pub type ConvertToRealMapStorageI32MoveOnlyType = ConvertToRealMapStorage<
    MapI32MoveOnlyType,
    2,
    select_equal_key_equal_key<MapI32MoveOnlyType>,
    SmallMapDefaultInit<MapI32MoveOnlyType>,
    i32,
    MoveOnlyType<i32>,
>;

#[cfg(feature = "unittests")]
pub type ConvertToRealMapStorageI32Less = ConvertToRealMapStorage<
    MapBlock,
    8,
    select_equal_key_equal_key<MapBlock>,
    SmallMapDefaultInit<MapBlock>,
    i32,
    Ptr<Block>,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageMoveKeyUsize = ConvertToRealMapStorage<
    ZoneMap<MoveKey, usize, less<MoveKey>>,
    16,
    equal_to<MoveKey>,
    ZoneMapInitUsize,
    MoveKey,
    usize,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageOpIndex = ConvertToRealMapStorage<
    MapOpIndex,
    4,
    select_equal_key_equal_key<MapOpIndex>,
    SmallMapDefaultInit<MapOpIndex>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
rt::forward!(SmallMapI32MoveOnlyType as Destroy: destroy(&self) = Self::dispose);
#[cfg(feature = "unittests")]
rt::forward!(SmallMapBlock as Destroy_2: destroy(&self) = Self::dispose);
#[cfg(feature = "unittests")]
rt::forward!(SmallMapCapturedOperation as Destroy_3: destroy(&self) = Self::dispose);
#[cfg(feature = "unittests")]
rt::forward!(SmallMapUsizeMoveOnlyType as Destroy_3: destroy(&self) = Self::dispose);
#[cfg(feature = "unittests")]
rt::forward!(SmallMap<UnorderedMapI32I32> as Destroy: destroy(&self) = Self::dispose);
#[cfg(feature = "unittests")]
rt::forward!(SmallMapI32String as Destroy_2: destroy(&self) = Self::dispose);

#[cfg(feature = "unittests")]
impl<MapInit: Copy> Destroy for SmallMap<unordered_map_add_item, 4, equal_to<i32>, MapInit> {
    #[inline(always)]
    unsafe fn destroy(&self) { <SmallMap<unordered_map_add_item, 4, equal_to<i32>, MapInit>>::dispose(self) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: usize> Destroy_2
    for SmallMap_2<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        SmallMap_2::<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>::dispose(
            self,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> Destroy_3
    for SmallMap_3<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        SmallMap_3::<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>::dispose(self)
    }
}
