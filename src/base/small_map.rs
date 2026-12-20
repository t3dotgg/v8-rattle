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
use crate::lib::functional::{equal_to, less};
use crate::lib::hash_table::{
    HashNodeI32I32HashValueType, HashNodeI32String, __hash_const_iterator, __hash_iterator, __hash_node,
};
use crate::lib::map::{
    EmplaceUnique, EmplaceUniqueIsolate, EmplaceUniqueMut, MapI32I32Allocator, MapIteratorI32I32, __map_const_iterator,
    __map_iterator, __map_value_compare, map,
};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::tree::{GetValue, __tree, __tree_2, __tree_const_iterator, __tree_iterator, __tree_node, __tree_node_2};
use crate::lib::unordered_map::{
    UnorderedMapI32I32, UnorderedMapI32String, __hash_map_const_iterator, __hash_map_iterator, unordered_map,
};
use crate::lib::utility::{make_pair, pair};
use crate::opaque::{__hash_value_type, __value_type};
use crate::src::base::logging::{EqString, check, check_le};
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
use crate::src::objects::js_date_time_format::Clear;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{
    Construct, ZoneMap, ZoneMapInit, ZoneMapInitChooseOneOfTwoPredecessorStatesDummy, ZoneMapInitI32,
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
    pub _of: std::marker::PhantomData<NormalMap>,
}

impl<T: Copy, U: Copy> SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>> {
    #[inline]
    pub unsafe fn call(self, map: *mut map<T, U, less<T>, allocator<pair<T, U>>>) {
        map::<T, U, less<T>, allocator<pair<T, U>>>::construct(map);
    }
}

impl<T: Copy, U: Copy> SmallMapDefaultInit<unordered_map<T, i32, U, equal_to<T>>> {
    #[inline]
    pub unsafe fn call(self, map: *mut unordered_map<T, i32, U, equal_to<T>>) {
        rt::new_at(map, unordered_map::<T, i32, U, equal_to<T>>::new());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_equal_key<M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<M>,
}

impl<T: Copy> select_equal_key_equal_key<map<i32, T, less<i32>, allocator<pair<i32, T>>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: i32, right: i32) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less<i32>);
        !comp.call(left, right) && !comp.call(right, left)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: *mut T, right: *mut T) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room::<less<*mut T>>();
        !comp.call(left, right) && !comp.call(right, left)
    }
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
    pub _of: std::marker::PhantomData<EqualKey>,
}

impl<EqualKey: Copy, T: Copy> SmallMapMap<EqualKey, T> {
    #[inline(always)]
    pub unsafe fn map_value(&self) -> *mut map<T, T, less<T>, allocator<pair<T, T>>> {
        &raw const self.array as *mut map<T, T, less<T>, allocator<pair<T, T>>>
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
    pub _of: std::marker::PhantomData<(EqualKey, T)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy>
    SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>
{
    #[inline(always)]
    pub unsafe fn array(&self) -> *mut [pair<i32, T>; ARRAY_SIZE] {
        &raw const self.map as *mut [pair<i32, T>; ARRAY_SIZE]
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
pub struct SmallMap_3<NormalMap, const ARRAY_SIZE: usize, EqualKey, MapInit, const N: usize, T, U = i32> {
    /// When `size == USING_FULL_MAP_SENTINEL`, we have switched storage strategies
    /// from `array[ARRAY_SIZE] to `NormalMap map`. See ConvertToRealMap and
    /// using_full_map.
    pub size: usize,
    pub functor: MapInit,
    pub bytes: [u64; N],
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey, T, U)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, const N: usize, T: Copy, U: Copy>
    SmallMap_3<NormalMap, ARRAY_SIZE, EqualKey, MapInit, N, T, U>
{
    #[inline(always)]
    pub unsafe fn array(&self) -> *mut [pair<T, U>; ARRAY_SIZE] {
        &raw const self.bytes as *mut [pair<T, U>; ARRAY_SIZE]
    }

    #[inline(always)]
    pub unsafe fn map_value(&self) -> *mut NormalMap { &raw const self.bytes as *mut NormalMap }
}

#[cfg(feature = "unittests")]
pub type SmallMapBlock =
    SmallMap_3<MapBlock, 8, select_equal_key_equal_key<MapBlock>, SmallMapDefaultInit<MapBlock>, 16, i32, *mut Block>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_2<NormalMap, const ARRAY_SIZE: usize, EqualKey, MapInit, T, U> {
    /// When `size == USING_FULL_MAP_SENTINEL`, we have switched storage strategies
    /// from `array[ARRAY_SIZE] to `NormalMap map`. See ConvertToRealMap and
    /// using_full_map.
    pub size: usize,
    pub functor: MapInit,
    pub array: [pair<T, U>; ARRAY_SIZE],
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    SmallMap_2<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
{
    #[inline(always)]
    pub unsafe fn map_value(&self) -> *mut NormalMap { &raw const self.array as *mut NormalMap }
}

#[cfg(feature = "v8")]
pub type SmallMapCalendar = SmallMap_2<
    MapCalendar,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapCalendar>,
    string,
    unique_ptr<Calendar, default_delete<Calendar>>,
>;

#[cfg(feature = "v8")]
pub type SmallMapDateTimePatternGenerator = SmallMap_2<
    MapDateTimePatternGenerator,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapDateTimePatternGenerator>,
    string,
    unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>,
>;

#[cfg(feature = "v8")]
pub type SmallMapSimpleDateFormat = SmallMap_2<
    MapSimpleDateFormat,
    9,
    equal_to<string>,
    SmallMapDefaultInit<MapSimpleDateFormat>,
    string,
    unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapCapturedOperation = SmallMap_2<
    MapCapturedOperation,
    4,
    select_equal_key_equal_key<MapCapturedOperation>,
    SmallMapDefaultInit<MapCapturedOperation>,
    string,
    CapturedOperation,
>;

#[cfg(feature = "unittests")]
pub type SmallMapUsizeMoveOnlyType = SmallMap_2<
    MapUsizeMoveOnlyType,
    4,
    select_equal_key_equal_key<MapUsizeMoveOnlyType>,
    SmallMapDefaultInit<MapUsizeMoveOnlyType>,
    usize,
    MoveOnlyType<usize>,
>;

#[cfg(feature = "v8")]
pub type SmallMapHeadAndTailIsolate = SmallMap_2<
    MapHeadAndTailIsolate,
    4,
    select_equal_key_equal_key<MapHeadAndTailIsolate>,
    SmallMapDefaultInit<MapHeadAndTailIsolate>,
    *mut Isolate,
    HeadAndTail,
>;

#[cfg(feature = "v8")]
pub type SmallMapHeadAndTailVoid = SmallMap_2<
    MapHeadAndTailVoid,
    16,
    select_equal_key_equal_key<MapHeadAndTailVoid>,
    SmallMapDefaultInit<MapHeadAndTailVoid>,
    *mut rt::c_void,
    HeadAndTail,
>;

pub type SmallMapI32String =
    SmallMap_3<UnorderedMapI32String, 4, equal_to<string>, SmallMapDefaultInit<UnorderedMapI32String>, 16, string>;

#[cfg(feature = "unittests")]
pub type SmallMapUnorderedMapAddItemInitializer =
    SmallMap<unordered_map_add_item, 4, equal_to<i32>, unordered_map_add_item_initializer>;

#[cfg(feature = "unittests")]
pub type SmallMapFn =
    SmallMap<unordered_map_add_item, 4, equal_to<i32>, Option<unsafe fn(*mut unordered_map_add_item)>>;

#[cfg(feature = "v8")]
pub type SmallMapMigrateMovesDummy = SmallMap_3<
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
    SmallMap_2<ZoneMap<MoveKey, usize, less<MoveKey>>, 16, equal_to<MoveKey>, ZoneMapInitUsize, MoveKey, usize>;

#[cfg(feature = "v8")]
pub type SmallMapChooseOneOfTwoPredecessorStatesDummy = SmallMap_3<
    ZoneMap<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy, less<*mut TopLevelLiveRange>>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInitChooseOneOfTwoPredecessorStatesDummy,
    32,
    *mut TopLevelLiveRange,
    ChooseOneOfTwoPredecessorStatesDummy,
>;

#[cfg(feature = "v8")]
pub type SmallMapComputeStateFromManyPredecessorsVote = SmallMap_2<
    ZoneMap<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>>,
    *mut TopLevelLiveRange,
    ComputeStateFromManyPredecessorsVote,
>;

#[cfg(feature = "v8")]
pub type SmallMapI32TopLevelLiveRange = SmallMap_3<
    ZoneMap<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInitI32,
    32,
    *mut TopLevelLiveRange,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapIterator<NormalMap, const ARRAY_SIZE: usize, EqualKey, MapInit, T, U, V> {
    pub array_iter: *mut pair<T, U>,
    pub map_iter: V,
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey, MapInit)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMapIterator<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U, V>
{
    #[inline(always)]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        V: Inc_2,
    {
        if !(*this).array_iter.is_null() {
            (*this).array_iter = (*this).array_iter.add(1);
        } else {
            <V as Inc_2>::inc(&raw mut (*this).map_iter);
        }
        this
    }

    #[inline(always)]
    pub unsafe fn eq<W: Copy>(this: *const Self, other: Self) -> bool
    where
        V: EqString<W>,
    {
        if !(*this).array_iter.is_null() {
            (*this).array_iter == other.array_iter
        } else {
            other.array_iter.is_null() && <V as EqString<W>>::eq((*this).map_iter, other.map_iter)
        }
    }

    #[inline(always)]
    pub unsafe fn with_init(init: *mut pair<T, U>) -> Self
    where
        V: New,
    {
        Self { array_iter: init, map_iter: <V as New>::new(), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_init_init(init: V) -> Self {
        Self { array_iter: std::ptr::null_mut::<pair<T, U>>(), map_iter: init, _of: std::marker::PhantomData }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMapIterator<
        NormalMap,
        ARRAY_SIZE,
        EqualKey,
        MapInit,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    >
{
    #[inline(always)]
    pub unsafe fn arrow(this: *const Self) -> *mut pair<T, U>
    where
        V: GetValue<pair<T, U>>,
    {
        if !(*this).array_iter.is_null() {
            (*this).array_iter
        } else {
            __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::arrow(&raw const (*this).map_iter)
        }
    }

    #[inline(always)]
    pub unsafe fn deref(this: *const Self) -> *mut pair<T, U>
    where
        V: GetValue<pair<T, U>>,
    {
        if !(*this).array_iter.is_null() {
            (*this).array_iter
        } else {
            __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::deref(&raw const (*this).map_iter)
        }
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
        __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>>>,
    >
{
    #[inline(always)]
    pub unsafe fn arrow(self) -> *mut pair<T, i32> {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.arrow() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapConstIterator<NormalMap, const ARRAY_SIZE: usize, EqualKey, MapInit, T, U, V> {
    pub array_iter: *const pair<T, U>,
    pub map_iter: V,
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey, MapInit)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMapConstIterator<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U, V>
{
    #[inline(always)]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        V: Inc,
    {
        if !(*this).array_iter.is_null() {
            (*this).array_iter = (*this).array_iter.add(1);
        } else {
            <V as Inc>::inc(&raw mut (*this).map_iter);
        }
        this
    }

    #[inline(always)]
    pub unsafe fn eq<W: Copy>(this: *const Self, other: *const Self) -> bool
    where
        V: EqString<W>,
    {
        if !(*this).array_iter.is_null() {
            return (*this).array_iter == (*other).array_iter;
        }
        (*other).array_iter.is_null() && <V as EqString<W>>::eq((*this).map_iter, (*other).map_iter)
    }

    #[inline(always)]
    pub unsafe fn from_pair(init: *const pair<T, U>) -> Self
    where
        V: v8_maybe::New,
    {
        Self { array_iter: init, map_iter: <V as v8_maybe::New>::new(), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_init(init: V) -> Self {
        Self { array_iter: std::ptr::null::<pair<T, U>>(), map_iter: init, _of: std::marker::PhantomData }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMapConstIterator<
        NormalMap,
        ARRAY_SIZE,
        EqualKey,
        MapInit,
        T,
        U,
        __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    >
{
    #[inline(always)]
    pub unsafe fn deref(this: *const Self) -> *const pair<T, U>
    where
        V: GetValue<pair<T, U>>,
    {
        if !(*this).array_iter.is_null() {
            (*this).array_iter
        } else {
            __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::deref(
                &raw const (*this).map_iter,
            )
        }
    }
}

impl<EqualKey: Copy, T: Copy> SmallMapMap<EqualKey, T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size: 0,
            functor: rt::zeroed::<SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>>(),
            pad_9: [0; 7],
            array: rt::room::<[pair<T, T>; 4]>(),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::dispose(this); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> SmallMapIterator<
        map<T, T, less<T>, allocator<pair<T, T>>>,
        4,
        EqualKey,
        SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
        T,
        T,
        __map_iterator<__tree_iterator<__value_type<T, T>, *mut __tree_node_2<__value_type<T, T>, pair<T, T>>>>,
    > {
        if Self::using_full_map(this) {
            SmallMapIterator::<
                map<T, T, less<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<__tree_iterator<__value_type<T, T>, *mut __tree_node_2<__value_type<T, T>, pair<T, T>>>>,
            >::with_init_init(map::<T, T, less<T>, allocator<pair<T, T>>>::begin_mut_2((*this).map_value()))
        } else {
            SmallMapIterator::<
                map<T, T, less<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<__tree_iterator<__value_type<T, T>, *mut __tree_node_2<__value_type<T, T>, pair<T, T>>>>,
            >::with_init(&raw mut (*this).array as *mut pair<T, T>)
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn end_mut(
        this: *mut Self,
    ) -> SmallMapIterator<
        map<T, T, less<T>, allocator<pair<T, T>>>,
        4,
        EqualKey,
        SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
        T,
        T,
        __map_iterator<__tree_iterator<__value_type<T, T>, *mut __tree_node_2<__value_type<T, T>, pair<T, T>>>>,
    > {
        if Self::using_full_map(this) {
            SmallMapIterator::<
                map<T, T, less<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<__tree_iterator<__value_type<T, T>, *mut __tree_node_2<__value_type<T, T>, pair<T, T>>>>,
            >::with_init_init(map::<T, T, less<T>, allocator<pair<T, T>>>::end_mut_3((*this).map_value()))
        } else {
            SmallMapIterator::<
                map<T, T, less<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<__tree_iterator<__value_type<T, T>, *mut __tree_node_2<__value_type<T, T>, pair<T, T>>>>,
            >::with_init((&raw mut (*this).array as *mut pair<T, T>).add((*this).size))
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::using_full_map(this) {
            map::<T, T, less<T>, allocator<pair<T, T>>>::size((*this).map_value())
        } else {
            (*this).size
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) {
            map::<T, T, less<T>, allocator<pair<T, T>>>::empty((*this).map_value())
        } else {
            (*this).size == 0
        }
    }

    /// Returns true if we have fallen back to using the underlying map
    /// representation.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn using_full_map(this: *const Self) -> bool { (*this).size == USING_FULL_MAP_SENTINEL }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self)
    where
        map<T, T, less<T>, allocator<pair<T, T>>>: Insert<T>,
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
            rt::new_at(
                (&raw mut temp.array as *mut pair<T, T>).add(i),
                *(&raw mut (*this).array as *mut pair<T, T>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..4usize {
            <map<T, T, less<T>, allocator<pair<T, T>>> as Insert<T>>::insert(
                (*this).map_value(),
                (&raw mut temp.array as *mut pair<T, T>).add(i),
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if Self::using_full_map(this) {
            map::<T, T, less<T>, allocator<pair<T, T>>>::destroy::<__tree_node_2<__value_type<T, T>, pair<T, T>>, ()>(
                (*this).map_value(),
            );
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
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn begin_mut<U: Copy>(
        this: *mut Self,
    ) -> SmallMapIterator<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>
    where
        NormalMap: Begin<U>,
        U: New,
    {
        if Self::using_full_map(this) {
            SmallMapIterator::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>::with_init_init(<NormalMap as Begin<U>>::begin(&raw mut (*this).map))
        } else {
            SmallMapIterator::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>::with_init(
                (*this).array() as *mut pair<i32, T>,
            )
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn end_mut<U: Copy>(
        this: *mut Self,
    ) -> SmallMapIterator<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>
    where
        NormalMap: End<U>,
        U: New,
    {
        if Self::using_full_map(this) {
            SmallMapIterator::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>::with_init_init(<NormalMap as End<U>>::end(&raw mut (*this).map))
        } else {
            SmallMapIterator::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>::with_init(
                ((*this).array() as *mut pair<i32, T>).add((*this).size),
            )
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize
    where
        NormalMap: Size,
    {
        if Self::using_full_map(this) { <NormalMap as Size>::size(&raw const (*this).map) } else { (*this).size }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy, U: Copy>
    SmallMap_3<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, 16, T, U>
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).size = 0; }
}

impl<T: Copy, U: Copy, const ARRAY_SIZE: usize, EqualKey: Copy>
    SmallMap_2<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        ARRAY_SIZE,
        EqualKey,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).size = 0; }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn end(
        this: *mut Self,
    ) -> SmallMapIterator<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        ARRAY_SIZE,
        EqualKey,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
    > {
        if Self::using_full_map(this) {
            SmallMapIterator::<
                map<T, U, less<T>, allocator<pair<T, U>>>,
                ARRAY_SIZE,
                EqualKey,
                SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init_init(map::<T, U, less<T>, allocator<pair<T, U>>>::end_mut((*this).map_value()))
        } else {
            SmallMapIterator::<
                map<T, U, less<T>, allocator<pair<T, U>>>,
                ARRAY_SIZE,
                EqualKey,
                SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init((&raw mut (*this).array as *mut pair<T, U>).add((*this).size))
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::using_full_map(this) {
            map::<T, U, less<T>, allocator<pair<T, U>>>::size((*this).map_value())
        } else {
            (*this).size
        }
    }
}

impl<T: Copy, U: Copy>
    SmallMap_2<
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
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl<MapInit: Copy> SmallMap<unordered_map_add_item, 4, equal_to<i32>, MapInit> {
    #[inline]
    pub unsafe fn with_functor(functor: MapInit) -> Self {
        Self { size: 0, functor, map: rt::room!(unordered_map_add_item), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn find(
        this: *const Self,
        key: *const i32,
    ) -> SmallMapConstIterator<
        unordered_map_add_item,
        4,
        equal_to<i32>,
        MapInit,
        i32,
        i32,
        __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
    > {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return SmallMapConstIterator::from_init(UnorderedMapI32I32::find_i32(
                Self::map(this) as *const UnorderedMapI32I32,
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare.call((*((*this).array() as *const pair<i32, i32>).add(i)).first, *key) {
                return SmallMapConstIterator::<
                    unordered_map_add_item,
                    4,
                    equal_to<i32>,
                    MapInit,
                    i32,
                    i32,
                    __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
                >::from_pair(((*this).array() as *const pair<i32, i32>).add(i));
            }
        }
        SmallMapConstIterator::<
            unordered_map_add_item,
            4,
            equal_to<i32>,
            MapInit,
            i32,
            i32,
            __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
        >::from_pair(((*this).array() as *const pair<i32, i32>).add((*this).size))
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const i32) -> *mut i32
    where
        Self: ConvertToRealMap_2,
    {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return UnorderedMapI32I32::index_copy_i32(&raw mut (*this).map as *mut UnorderedMapI32I32, key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if compare.call((*((*this).array() as *mut pair<i32, i32>).add(index)).first, *key) {
                return &raw mut (*((*this).array() as *mut pair<i32, i32>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            <Self as ConvertToRealMap_2>::convert_to_real_map(this);
            return UnorderedMapI32I32::index_copy_i32(&raw mut (*this).map as *mut UnorderedMapI32I32, key);
        }
        rt::new_at(((*this).array() as *mut pair<i32, i32>).add((*this).size), pair::<i32, i32>::with_u1(*key, 0));
        &raw mut (*((*this).array() as *mut pair<i32, i32>).add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }))
        .second
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> SmallMapConstIterator<
        unordered_map_add_item,
        4,
        equal_to<i32>,
        MapInit,
        i32,
        i32,
        __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
    > {
        if Self::using_full_map(this) {
            SmallMapConstIterator::<
                unordered_map_add_item,
                4,
                equal_to<i32>,
                MapInit,
                i32,
                i32,
                __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
            >::from_init(UnorderedMapI32I32::end(&raw const (*this).map as *const UnorderedMapI32I32))
        } else {
            SmallMapConstIterator::<
                unordered_map_add_item,
                4,
                equal_to<i32>,
                MapInit,
                i32,
                i32,
                __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
            >::from_pair(((*this).array() as *const pair<i32, i32>).add((*this).size))
        }
    }

    #[inline]
    pub unsafe fn count(this: *const Self, key: *const i32) -> usize {
        (if SmallMapConstIterator::<
            unordered_map_add_item,
            4,
            equal_to<i32>,
            MapInit,
            i32,
            i32,
            __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
        >::eq::<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>(
            &Self::find(this, key), &Self::end(this)
        ) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn size_2(this: *const Self) -> usize {
        if Self::using_full_map(this) {
            UnorderedMapI32I32::size(&raw const (*this).map as *const UnorderedMapI32I32)
        } else {
            (*this).size
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) {
            UnorderedMapI32I32::empty(&raw const (*this).map as *const UnorderedMapI32I32)
        } else {
            (*this).size == 0
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: usize>
    SmallMap_3<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>
{
    #[inline]
    pub unsafe fn construct_with_functor(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, less<T>>>) {
        (*this).size = 0;
        (*this).functor = functor;
    }

    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> SmallMapIterator<
        ZoneMap<T, U, less<T>>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, less<T>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
    > {
        if Self::using_full_map(this) {
            SmallMapIterator::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init_init(MapPairZoneAllocator::<
                T,
                U,
                less<T>,
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >::begin_mut((*this).map_value()
                as *mut MapPairZoneAllocator<T, U, less<T>, __tree_node<__value_type<T, U>, pair<T, U>>>))
        } else {
            SmallMapIterator::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init((*this).array() as *mut pair<T, U>)
        }
    }

    #[inline]
    pub unsafe fn end_mut(
        this: *mut Self,
    ) -> SmallMapIterator<
        ZoneMap<T, U, less<T>>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, less<T>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
    > {
        if Self::using_full_map(this) {
            SmallMapIterator::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init_init(MapPairZoneAllocator::<
                T,
                U,
                less<T>,
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >::end_mut((*this).map_value()
                as *mut MapPairZoneAllocator<T, U, less<T>, __tree_node<__value_type<T, U>, pair<T, U>>>))
        } else {
            SmallMapIterator::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init(((*this).array() as *mut pair<T, U>).add((*this).size))
        }
    }

    /// Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        position: *const SmallMapIterator<
            ZoneMap<T, U, less<T>>,
            16,
            equal_to<T>,
            ZoneMapInit<ZoneMap<T, U, less<T>>>,
            T,
            U,
            __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
        >,
    ) -> SmallMapIterator<
        ZoneMap<T, U, less<T>>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, less<T>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
    > {
        if Self::using_full_map(this) {
            return SmallMapIterator::with_init_init(MapPairZoneAllocator::<
                T,
                U,
                less<T>,
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >::erase(
                (*this).map_value()
                    as *mut MapPairZoneAllocator<T, U, less<T>, __tree_node<__value_type<T, U>, pair<T, U>>>,
                (*position).map_iter,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter, (*this).array() as *const pair<T, U>) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, (*this).size, c"i <= size_");
        (*this).size = (*this).size.wrapping_sub(1);
        if i != (*this).size {
            rt::new_at(
                ((*this).array() as *mut pair<T, U>).add(i),
                *((*this).array() as *mut pair<T, U>).add((*this).size),
            );
            return SmallMapIterator::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init(((*this).array() as *mut pair<T, U>).add(i));
        }
        Self::end_mut(this)
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self)
    where
        __tree_2<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >: EmplaceUnique<T, U, __tree_node<__value_type<T, U>, pair<T, U>>>,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(
            temp = ConvertToRealMapStorage::<
                ZoneMap<T, U, less<T>>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, less<T>>>,
                T,
                U,
            >::construct()
        );
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<T, U>).add(i),
                *((*this).array() as *mut pair<T, U>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..16usize {
            MapPairZoneAllocator::<T, U, less<T>, __tree_node<__value_type<T, U>, pair<T, U>>>::insert_pair(
                (*this).map_value()
                    as *mut MapPairZoneAllocator<T, U, less<T>, __tree_node<__value_type<T, U>, pair<T, U>>>,
                (&raw mut (*temp).array as *mut pair<T, U>).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if Self::using_full_map(this) {
            ZoneMap::<T, U, less<T>>::destroy((*this).map_value());
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> SmallMap_2<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U> {
    #[inline]
    pub unsafe fn construct_with_functor(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, V>>) {
        (*this).size = 0;
        (*this).functor = functor;
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> SmallMapIterator<
        ZoneMap<T, U, V>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, V>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
    > {
        if Self::using_full_map(this) {
            SmallMapIterator::<
                ZoneMap<T, U, V>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, V>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init_init(
                MapPairZoneAllocator::<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>::begin_mut(
                    (*this).map_value()
                        as *mut MapPairZoneAllocator<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>,
                ),
            )
        } else {
            SmallMapIterator::<
                ZoneMap<T, U, V>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, V>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init(&raw mut (*this).array as *mut pair<T, U>)
        }
    }

    #[inline]
    pub unsafe fn end(
        this: *mut Self,
    ) -> SmallMapIterator<
        ZoneMap<T, U, V>,
        16,
        equal_to<T>,
        ZoneMapInit<ZoneMap<T, U, V>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
    > {
        if Self::using_full_map(this) {
            SmallMapIterator::<
                ZoneMap<T, U, V>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, V>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init_init(
                MapPairZoneAllocator::<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>::end_mut(
                    (*this).map_value()
                        as *mut MapPairZoneAllocator<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>,
                ),
            )
        } else {
            SmallMapIterator::<
                ZoneMap<T, U, V>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, V>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init((&raw mut (*this).array as *mut pair<T, U>).add((*this).size))
        }
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self)
    where
        __tree_2<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, V>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >: EmplaceUnique<T, U, __tree_node<__value_type<T, U>, pair<T, U>>>,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp = ConvertToRealMapStorage::<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>::construct());
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<T, U>).add(i),
                *(&raw mut (*this).array as *mut pair<T, U>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..16usize {
            MapPairZoneAllocator::<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>::insert_pair(
                (*this).map_value() as *mut MapPairZoneAllocator<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>,
                (&raw mut (*temp).array as *mut pair<T, U>).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if Self::using_full_map(this) {
            ZoneMap::<T, U, V>::destroy((*this).map_value());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy>
    SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy<U: Copy>(this: *mut Self)
    where
        NormalMap: v8_maybe::Destroy<U, (), (), 0, 0, 0>,
    {
        Self::dispose::<U>(this);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn using_full_map(this: *const Self) -> bool { (*this).size == USING_FULL_MAP_SENTINEL }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dispose<U: Copy>(this: *mut Self)
    where
        NormalMap: v8_maybe::Destroy<U, (), (), 0, 0, 0>,
    {
        if Self::using_full_map(this) {
            <NormalMap as v8_maybe::Destroy<U, (), (), 0, 0, 0>>::destroy(&raw mut (*this).map);
        }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, const N: usize, T: Copy, U: Copy>
    SmallMap_3<NormalMap, ARRAY_SIZE, EqualKey, MapInit, N, T, U>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: Destroy,
    {
        <Self as Destroy>::destroy(this);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn using_full_map(this: *const Self) -> bool { (*this).size == USING_FULL_MAP_SENTINEL }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn map_mut(this: *mut Self) -> *mut NormalMap {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        (*this).map_value()
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    SmallMap_2<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: Destroy_2,
    {
        <Self as Destroy_2>::destroy(this);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn using_full_map(this: *const Self) -> bool { (*this).size == USING_FULL_MAP_SENTINEL }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn map_mut(this: *mut Self) -> *mut NormalMap {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        (*this).map_value()
    }
}

impl<T: Copy>
    SmallMap_2<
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
        this: *mut Self,
        key: *const string,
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
                *mut __tree_node<
                    __value_type<string, unique_ptr<T, default_delete<T>>>,
                    pair<string, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    > {
        let compare = rt::room!(equal_to<string>);
        if Self::using_full_map(this) {
            return SmallMapIterator::with_init_init(map::<
                string,
                unique_ptr<T, default_delete<T>>,
                less<string>,
                allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
            >::find_mut_string(Self::map_mut(this), key));
        }
        for i in 0..(*this).size {
            if compare.call(
                &raw const (*(&raw mut (*this).array as *mut pair<string, unique_ptr<T, default_delete<T>>>).add(i))
                    .first,
                key,
            ) {
                return SmallMapIterator::<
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
                            *mut __tree_node<
                                __value_type<string, unique_ptr<T, default_delete<T>>>,
                                pair<string, unique_ptr<T, default_delete<T>>>,
                            >,
                        >,
                    >,
                >::with_init(
                    (&raw mut (*this).array as *mut pair<string, unique_ptr<T, default_delete<T>>>).add(i)
                );
            }
        }
        SmallMapIterator::<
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
                    *mut __tree_node<
                        __value_type<string, unique_ptr<T, default_delete<T>>>,
                        pair<string, unique_ptr<T, default_delete<T>>>,
                    >,
                >,
            >,
        >::with_init(
            (&raw mut (*this).array as *mut pair<string, unique_ptr<T, default_delete<T>>>).add((*this).size)
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const string) -> *mut unique_ptr<T, default_delete<T>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        map<
            string,
            unique_ptr<T, default_delete<T>>,
            less<string>,
            allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
        >: Index<T>,
        Self: ConvertToRealMap,
    {
        let compare = rt::room!(equal_to<string>);
        if Self::using_full_map(this) {
            return <map<
                string,
                unique_ptr<T, default_delete<T>>,
                less<string>,
                allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
            > as Index<T>>::index((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if compare.call(
                &raw const (*(&raw mut (*this).array as *mut pair<string, unique_ptr<T, default_delete<T>>>)
                    .add(index))
                .first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array as *mut pair<string, unique_ptr<T, default_delete<T>>>)
                    .add(index))
                .second;
            }
            i -= 1;
        }
        if (*this).size == 9 {
            <Self as ConvertToRealMap>::convert_to_real_map(this);
            return <map<
                string,
                unique_ptr<T, default_delete<T>>,
                less<string>,
                allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
            > as Index<T>>::index((*this).map_value(), key);
        }
        rt::new_at(
            (&raw mut (*this).array as *mut pair<string, unique_ptr<T, default_delete<T>>>).add((*this).size),
            pair::<string, unique_ptr<T, default_delete<T>>>::with_u1_move_3::<*const string>(
                key,
                &mut rt::scoped(unique_ptr::<T, default_delete<T>>::new()).0,
            ),
        );
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array as *mut pair<string, unique_ptr<T, default_delete<T>>>).add(v)).second
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const ARRAY_SIZE: usize>
    SmallMap_2<
        map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        *mut T,
        HeadAndTail,
    >
{
    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        key: *const *mut T,
    ) -> SmallMapIterator<
        map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        *mut T,
        HeadAndTail,
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, HeadAndTail>,
                *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            >,
        >,
    > {
        let mut compare = rt::room::<
            select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        >();
        if Self::using_full_map(this) {
            return SmallMapIterator::with_init_init(map::<
                *mut T,
                HeadAndTail,
                less<*mut T>,
                allocator<pair<*mut T, HeadAndTail>>,
            >::find_mut_2(Self::map_mut(this), key));
        }
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>::call(&raw mut compare, (*(&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add(i)).first, *key) {
                return SmallMapIterator::<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>, ARRAY_SIZE, select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, *mut T, HeadAndTail, __map_iterator<__tree_iterator<__value_type<*mut T, HeadAndTail>, *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>>>::with_init((&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add(i));
            }
        }
        SmallMapIterator::<
            map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
            ARRAY_SIZE,
            select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
            SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
            *mut T,
            HeadAndTail,
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, HeadAndTail>,
                    *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                >,
            >,
        >::with_init((&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add((*this).size))
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        x: *const pair<*mut T, HeadAndTail>,
    ) -> pair<
        SmallMapIterator<
            map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
            ARRAY_SIZE,
            select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
            SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
            *mut T,
            HeadAndTail,
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, HeadAndTail>,
                    *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                >,
            >,
        >,
        bool,
    >
    where
        __tree<
            __value_type<*mut T, HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, HeadAndTail>, less<*mut T>>,
            allocator<pair<*mut T, HeadAndTail>>,
        >: EmplaceUniqueIsolate<
                *mut T,
                HeadAndTail,
                __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                *const pair<*mut T, HeadAndTail>,
            >,
        Self: ConvertToRealMap_3,
    {
        let mut compare = rt::room::<
            select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        >();
        if Self::using_full_map(this) {
            let ret_ = map::<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>::insert_copy::<
                __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            >((*this).map_value(), x);
            return make_pair::<
                SmallMapIterator<
                    map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                    ARRAY_SIZE,
                    select_equal_key_equal_key<
                        map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                    >,
                    SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
                    *mut T,
                    HeadAndTail,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut T, HeadAndTail>,
                            *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                        >,
                    >,
                >,
                bool,
            >(
                SmallMapIterator::<
                    map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                    ARRAY_SIZE,
                    select_equal_key_equal_key<
                        map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                    >,
                    SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
                    *mut T,
                    HeadAndTail,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut T, HeadAndTail>,
                            *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                        >,
                    >,
                >::with_init_init(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>::call(&raw mut compare, (*(&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add(i)).first, (*x).first) {
                return make_pair::<SmallMapIterator<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>, ARRAY_SIZE, select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, *mut T, HeadAndTail, __map_iterator<__tree_iterator<__value_type<*mut T, HeadAndTail>, *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>>>, bool>(SmallMapIterator::<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>, ARRAY_SIZE, select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, *mut T, HeadAndTail, __map_iterator<__tree_iterator<__value_type<*mut T, HeadAndTail>, *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>>>::with_init((&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add(i)), false);
            }
        }
        if (*this).size == ARRAY_SIZE {
            <Self as ConvertToRealMap_3>::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = map::<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>::insert_copy::<
                __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            >((*this).map_value(), x);
            return make_pair::<
                SmallMapIterator<
                    map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                    ARRAY_SIZE,
                    select_equal_key_equal_key<
                        map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                    >,
                    SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
                    *mut T,
                    HeadAndTail,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut T, HeadAndTail>,
                            *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                        >,
                    >,
                >,
                bool,
            >(
                SmallMapIterator::<
                    map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                    ARRAY_SIZE,
                    select_equal_key_equal_key<
                        map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                    >,
                    SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
                    *mut T,
                    HeadAndTail,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut T, HeadAndTail>,
                            *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                        >,
                    >,
                >::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::new_at((&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add((*this).size), *x);
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        make_pair::<
            SmallMapIterator<
                map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<
                    map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                >,
                SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
                *mut T,
                HeadAndTail,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut T, HeadAndTail>,
                        *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                    >,
                >,
            >,
            bool,
        >(
            SmallMapIterator::<
                map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<
                    map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                >,
                SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
                *mut T,
                HeadAndTail,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut T, HeadAndTail>,
                        *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                    >,
                >,
            >::with_init((&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add(v)),
            true,
        )
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        position: *const SmallMapIterator<
            map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
            ARRAY_SIZE,
            select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
            SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
            *mut T,
            HeadAndTail,
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, HeadAndTail>,
                    *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                >,
            >,
        >,
    ) -> SmallMapIterator<
        map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        *mut T,
        HeadAndTail,
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, HeadAndTail>,
                *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            >,
        >,
    > {
        if Self::using_full_map(this) {
            return SmallMapIterator::with_init_init(map::<
                *mut T,
                HeadAndTail,
                less<*mut T>,
                allocator<pair<*mut T, HeadAndTail>>,
            >::erase_tree_iterator::<
                __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            >((*this).map_value(), (*position).map_iter));
        }
        let i =
            rt::ptr_diff((*position).array_iter, &raw mut (*this).array as *const pair<*mut T, HeadAndTail>) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, (*this).size, c"i <= size_");
        (*this).size = (*this).size.wrapping_sub(1);
        if i != (*this).size {
            rt::new_at(
                (&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add(i),
                *(&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add((*this).size),
            );
            return SmallMapIterator::<
                map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<
                    map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
                >,
                SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
                *mut T,
                HeadAndTail,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut T, HeadAndTail>,
                        *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                    >,
                >,
            >::with_init((&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add(i));
        }
        Self::end(this)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    SmallMap_3<
        ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>,
        16,
        equal_to<*mut TopLevelLiveRange>,
        ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>>,
        32,
        *mut TopLevelLiveRange,
        T,
    >
{
    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        key: *const *mut TopLevelLiveRange,
    ) -> SmallMapIterator<
        ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>,
        16,
        equal_to<*mut TopLevelLiveRange>,
        ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>>,
        *mut TopLevelLiveRange,
        T,
        __map_iterator<
            __tree_iterator<
                __value_type<*mut TopLevelLiveRange, T>,
                *mut __tree_node<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
            >,
        >,
    > {
        let compare = rt::room!(equal_to<*mut TopLevelLiveRange>);
        if Self::using_full_map(this) {
            return SmallMapIterator::with_init_init(MapPairZoneAllocator::<
                *mut TopLevelLiveRange,
                T,
                less<*mut TopLevelLiveRange>,
                __tree_node<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
            >::find_mut(
                Self::map_mut(this)
                    as *mut MapPairZoneAllocator<
                        *mut TopLevelLiveRange,
                        T,
                        less<*mut TopLevelLiveRange>,
                        __tree_node<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
                    >,
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare.call((*((*this).array() as *mut pair<*mut TopLevelLiveRange, T>).add(i)).first, *key) {
                return SmallMapIterator::<
                    ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>,
                    16,
                    equal_to<*mut TopLevelLiveRange>,
                    ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>>,
                    *mut TopLevelLiveRange,
                    T,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, T>,
                            *mut __tree_node<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
                        >,
                    >,
                >::with_init(((*this).array() as *mut pair<*mut TopLevelLiveRange, T>).add(i));
            }
        }
        SmallMapIterator::<
            ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>,
            16,
            equal_to<*mut TopLevelLiveRange>,
            ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>>,
            *mut TopLevelLiveRange,
            T,
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut TopLevelLiveRange, T>,
                    *mut __tree_node<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
                >,
            >,
        >::with_init(((*this).array() as *mut pair<*mut TopLevelLiveRange, T>).add((*this).size))
    }
}

#[cfg(feature = "v8")]
impl<Args1: Copy>
    SmallMap_3<
        ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
        16,
        equal_to<*mut TopLevelLiveRange>,
        ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
        32,
        *mut TopLevelLiveRange,
        Args1,
    >
{
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace<T: Copy>(
        this: *mut Self,
        args: *mut *mut TopLevelLiveRange,
        args_2: *mut Args1,
    ) -> pair<
        SmallMapIterator<
            ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
            16,
            equal_to<*mut TopLevelLiveRange>,
            ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
            *mut TopLevelLiveRange,
            Args1,
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut TopLevelLiveRange, Args1>,
                    *mut __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
                >,
            >,
        >,
        bool,
    >
    where
        __tree_2<
            __value_type<*mut TopLevelLiveRange, Args1>,
            __map_value_compare<
                *mut TopLevelLiveRange,
                pair<*mut TopLevelLiveRange, Args1>,
                less<*mut TopLevelLiveRange>,
            >,
            ZoneAllocator<pair<*mut TopLevelLiveRange, Args1>>,
            ZoneAllocator<
                __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
            >,
        >: EmplaceUniqueMut<
                *mut *mut TopLevelLiveRange,
                *mut Args1,
                *mut TopLevelLiveRange,
                Args1,
                __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
                *mut T,
                Args1,
            > + EmplaceUnique<
                *mut TopLevelLiveRange,
                Args1,
                __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
            >,
    {
        let compare = rt::room!(equal_to<*mut TopLevelLiveRange>);
        if Self::using_full_map(this) {
            let ret_ = MapPairZoneAllocator::<
                *mut TopLevelLiveRange,
                Args1,
                less<*mut TopLevelLiveRange>,
                __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
            >::emplace::<*mut *mut TopLevelLiveRange, *mut Args1, *mut T, Args1>(
                (*this).map_value()
                    as *mut MapPairZoneAllocator<
                        *mut TopLevelLiveRange,
                        Args1,
                        less<*mut TopLevelLiveRange>,
                        __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
                    >,
                args,
                args_2,
            );
            return make_pair::<
                SmallMapIterator<
                    ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
                    16,
                    equal_to<*mut TopLevelLiveRange>,
                    ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
                    *mut TopLevelLiveRange,
                    Args1,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            *mut __tree_node<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                pair<*mut TopLevelLiveRange, Args1>,
                            >,
                        >,
                    >,
                >,
                bool,
            >(
                SmallMapIterator::<
                    ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
                    16,
                    equal_to<*mut TopLevelLiveRange>,
                    ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
                    *mut TopLevelLiveRange,
                    Args1,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            *mut __tree_node<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                pair<*mut TopLevelLiveRange, Args1>,
                            >,
                        >,
                    >,
                >::with_init_init(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::<*mut TopLevelLiveRange, Args1>::with_u1(*args, *args_2);
        for i in 0..(*this).size {
            if compare.call((*((*this).array() as *mut pair<*mut TopLevelLiveRange, Args1>).add(i)).first, x.first) {
                return make_pair::<
                    SmallMapIterator<
                        ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
                        16,
                        equal_to<*mut TopLevelLiveRange>,
                        ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
                        *mut TopLevelLiveRange,
                        Args1,
                        __map_iterator<
                            __tree_iterator<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                *mut __tree_node<
                                    __value_type<*mut TopLevelLiveRange, Args1>,
                                    pair<*mut TopLevelLiveRange, Args1>,
                                >,
                            >,
                        >,
                    >,
                    bool,
                >(
                    SmallMapIterator::<
                        ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
                        16,
                        equal_to<*mut TopLevelLiveRange>,
                        ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
                        *mut TopLevelLiveRange,
                        Args1,
                        __map_iterator<
                            __tree_iterator<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                *mut __tree_node<
                                    __value_type<*mut TopLevelLiveRange, Args1>,
                                    pair<*mut TopLevelLiveRange, Args1>,
                                >,
                            >,
                        >,
                    >::with_init(
                        ((*this).array() as *mut pair<*mut TopLevelLiveRange, Args1>).add(i)
                    ),
                    false,
                );
            }
        }
        if (*this).size == 16 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapPairZoneAllocator::<
                *mut TopLevelLiveRange,
                Args1,
                less<*mut TopLevelLiveRange>,
                __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
            >::emplace_pair(
                (*this).map_value()
                    as *mut MapPairZoneAllocator<
                        *mut TopLevelLiveRange,
                        Args1,
                        less<*mut TopLevelLiveRange>,
                        __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
                    >,
                &raw mut x,
            );
            return make_pair::<
                SmallMapIterator<
                    ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
                    16,
                    equal_to<*mut TopLevelLiveRange>,
                    ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
                    *mut TopLevelLiveRange,
                    Args1,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            *mut __tree_node<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                pair<*mut TopLevelLiveRange, Args1>,
                            >,
                        >,
                    >,
                >,
                bool,
            >(
                SmallMapIterator::<
                    ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
                    16,
                    equal_to<*mut TopLevelLiveRange>,
                    ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
                    *mut TopLevelLiveRange,
                    Args1,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            *mut __tree_node<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                pair<*mut TopLevelLiveRange, Args1>,
                            >,
                        >,
                    >,
                >::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array() as *mut pair<*mut TopLevelLiveRange, Args1>).add((*this).size), x);
        make_pair::<
            SmallMapIterator<
                ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
                16,
                equal_to<*mut TopLevelLiveRange>,
                ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
                *mut TopLevelLiveRange,
                Args1,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut TopLevelLiveRange, Args1>,
                        *mut __tree_node<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            pair<*mut TopLevelLiveRange, Args1>,
                        >,
                    >,
                >,
            >,
            bool,
        >(
            SmallMapIterator::<
                ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>,
                16,
                equal_to<*mut TopLevelLiveRange>,
                ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, Args1, less<*mut TopLevelLiveRange>>>,
                *mut TopLevelLiveRange,
                Args1,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut TopLevelLiveRange, Args1>,
                        *mut __tree_node<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            pair<*mut TopLevelLiveRange, Args1>,
                        >,
                    >,
                >,
            >::with_init(((*this).array() as *mut pair<*mut TopLevelLiveRange, Args1>).add({
                let v = (*this).size;
                (*this).size = v.wrapping_add(1);
                v
            })),
            true,
        )
    }
}

impl<T: Copy, U: Copy, const ARRAY_SIZE: usize>
    SmallMap_2<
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
    pub unsafe fn begin(
        this: *mut Self,
    ) -> SmallMapIterator<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
    > {
        if Self::using_full_map(this) {
            SmallMapIterator::<
                map<T, U, less<T>, allocator<pair<T, U>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
                SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init_init(map::<T, U, less<T>, allocator<pair<T, U>>>::begin_mut((*this).map_value()))
        } else {
            SmallMapIterator::<
                map<T, U, less<T>, allocator<pair<T, U>>>,
                ARRAY_SIZE,
                select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
                SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            >::with_init(&raw mut (*this).array as *mut pair<T, U>)
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<NormalMap: Copy, MapInit: Copy> SmallMap<NormalMap, 4, equal_to<i32>, MapInit> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn map(this: *const Self) -> *const NormalMap {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        &raw const (*this).map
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
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey, MapInit)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    ConvertToRealMapStorage<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
{
    #[inline]
    pub unsafe fn new() -> Self {
        Self { array: rt::room::<[pair<T, U>; ARRAY_SIZE]>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {}
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy>
    ConvertToRealMapStorage<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy> rt::Destroy
    for ConvertToRealMapStorage<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut ConvertToRealMapStorage<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>,
    ) {
        ConvertToRealMapStorage::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>::destroy(
            this,
        )
    }
}

#[cfg(feature = "unittests")]
impl<EqualKey: Copy> rt::Destroy for SmallMapMap<EqualKey> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapMap<EqualKey>) { <SmallMapMap<EqualKey>>::destroy(this) }
}

impl<EqualKey: Copy, T: Copy> v8_maybe::New for SmallMapMap<EqualKey, T> {
    #[inline(always)]
    unsafe fn new() -> Self { SmallMapMap::<EqualKey, T>::new() }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: usize> Construct<T, U, less<T>>
    for SmallMap_3<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, less<T>>>) {
        SmallMap_3::<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>::construct_with_functor(this, functor)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> Construct<T, U, V>
    for SmallMap_2<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, V>>) {
        SmallMap_2::<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>::construct_with_functor(
            this, functor,
        )
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "v8")]
impl<EqualKey: Copy, T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for SmallMapMap<EqualKey, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SmallMapMap::<EqualKey, T>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, const N: usize, T: Copy, U: Copy>
    zone_containers::Destroy_2 for SmallMap_3<NormalMap, ARRAY_SIZE, EqualKey, MapInit, N, T, U>
where
    Self: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        SmallMap_3::<NormalMap, ARRAY_SIZE, EqualKey, MapInit, N, T, U>::destroy(this)
    }
}

#[cfg(feature = "v8")]
impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    zone_containers::Destroy_2 for SmallMap_2<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
where
    Self: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SmallMap_2::<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>::destroy(this) }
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
    *mut Block,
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
    *mut Isolate,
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
    *mut rt::c_void,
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
    __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>,
>;

pub type SmallMapIteratorI8 = SmallMapIterator<
    UnorderedMapI32String,
    4,
    equal_to<string>,
    SmallMapDefaultInit<UnorderedMapI32String>,
    string,
    i32,
    __hash_map_iterator<__hash_iterator<*mut HashNodeI32String>>,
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
    ZoneMap<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy, less<*mut TopLevelLiveRange>>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInitChooseOneOfTwoPredecessorStatesDummy,
    *mut TopLevelLiveRange,
    ChooseOneOfTwoPredecessorStatesDummy,
    MapIteratorChooseOneOfTwoPredecessorStatesDummy,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorTopLevelLiveRange = SmallMapIterator<
    ZoneMap<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>>,
    *mut TopLevelLiveRange,
    ComputeStateFromManyPredecessorsVote,
    MapIteratorComputeStateFromManyPredecessorsVote,
>;

#[cfg(feature = "v8")]
pub type SmallMapIteratorTopLevelLiveRangeI32 = SmallMapIterator<
    ZoneMap<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInitI32,
    *mut TopLevelLiveRange,
    i32,
    MapIteratorI32TopLevelLiveRange,
>;

pub trait Inc_2: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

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
    __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
>;

pub type SmallMapConstIteratorStringUnorderedMap = SmallMapConstIterator<
    UnorderedMapI32String,
    4,
    equal_to<string>,
    SmallMapDefaultInit<UnorderedMapI32String>,
    string,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32String>>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConstIteratorUnorderedMapAddItemInitializer = SmallMapConstIterator<
    unordered_map_add_item,
    4,
    equal_to<i32>,
    unordered_map_add_item_initializer,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConstIteratorFn = SmallMapConstIterator<
    unordered_map_add_item,
    4,
    equal_to<i32>,
    Option<unsafe fn(*mut unordered_map_add_item)>,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>,
>;

#[cfg(feature = "v8")]
pub type SmallMapConstIteratorTopLevelLiveRange = SmallMapConstIterator<
    ZoneMap<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInitI32,
    *mut TopLevelLiveRange,
    i32,
    MapConstIteratorI32TopLevelLiveRange,
>;

pub trait Inc: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

pub trait ConvertToRealMap: Sized {
    unsafe fn convert_to_real_map(this: *mut Self);
}

pub trait ConvertToRealMap_2: Sized {
    unsafe fn convert_to_real_map(this: *mut Self);
}

pub trait Index<T>: Sized {
    unsafe fn index(this: *mut Self, __k: *const string) -> *mut unique_ptr<T, default_delete<T>>;
}

pub trait ConvertToRealMap_3: Sized {
    unsafe fn convert_to_real_map(this: *mut Self);
}

pub trait Begin<T>: Sized {
    unsafe fn begin(this: *mut Self) -> T;
}

pub trait End<T>: Sized {
    unsafe fn end(this: *mut Self) -> T;
}

#[cfg(feature = "v8")]
rt::forward!(SmallMapCalendar as Clear: clear(this: *mut Self) = Self::clear);
#[cfg(feature = "v8")]
rt::forward!(SmallMapDateTimePatternGenerator as Clear: clear(this: *mut Self) = Self::clear);
#[cfg(feature = "v8")]
rt::forward!(SmallMapSimpleDateFormat as Clear: clear(this: *mut Self) = Self::clear);

pub trait Size: Sized {
    unsafe fn size(this: *const Self) -> usize;
}

pub trait Insert<_Key>: Sized {
    unsafe fn insert(
        this: *mut Self,
        __v: *mut pair<_Key, _Key>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
        >,
        bool,
    >;
}

#[cfg(feature = "v8")]
rt::forward!(SmallMapCalendar as ConvertToRealMap: convert_to_real_map(this: *mut Self) = Self::convert_to_real_map);
#[cfg(feature = "v8")]
rt::forward!(SmallMapDateTimePatternGenerator as ConvertToRealMap: convert_to_real_map(this: *mut Self) = Self::convert_to_real_map);
#[cfg(feature = "v8")]
rt::forward!(SmallMapSimpleDateFormat as ConvertToRealMap: convert_to_real_map(this: *mut Self) = Self::convert_to_real_map);
#[cfg(feature = "v8")]
rt::forward!(SmallMapHeadAndTailIsolate as ConvertToRealMap_3: convert_to_real_map(this: *mut Self) = Self::convert_to_real_map);
#[cfg(feature = "v8")]
rt::forward!(SmallMapHeadAndTailVoid as ConvertToRealMap_3: convert_to_real_map(this: *mut Self) = Self::convert_to_real_map);
#[cfg(feature = "unittests")]
rt::forward!(SmallMapUnorderedMapAddItemInitializer as ConvertToRealMap_2: convert_to_real_map(this: *mut Self) = Self::convert_to_real_map);
#[cfg(feature = "unittests")]
rt::forward!(SmallMapFn as ConvertToRealMap_2: convert_to_real_map(this: *mut Self) = Self::convert_to_real_map);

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
    *mut rt::c_void,
    HeadAndTail,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageIsolate = ConvertToRealMapStorage<
    MapHeadAndTailIsolate,
    4,
    select_equal_key_equal_key<MapHeadAndTailIsolate>,
    SmallMapDefaultInit<MapHeadAndTailIsolate>,
    *mut Isolate,
    HeadAndTail,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageTopLevelLiveRangeI32 = ConvertToRealMapStorage<
    ZoneMap<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInitI32,
    *mut TopLevelLiveRange,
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
    *mut Block,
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
pub type ConvertToRealMapStorageTopLevelLiveRange = ConvertToRealMapStorage<
    ZoneMap<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>>,
    *mut TopLevelLiveRange,
    ComputeStateFromManyPredecessorsVote,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageOpIndex = ConvertToRealMapStorage<
    MapOpIndex,
    4,
    select_equal_key_equal_key<MapOpIndex>,
    SmallMapDefaultInit<MapOpIndex>,
    OpIndex,
>;

#[cfg(feature = "v8")]
pub type ConvertToRealMapStorageTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = ConvertToRealMapStorage<
    ZoneMap<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy, less<*mut TopLevelLiveRange>>,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInitChooseOneOfTwoPredecessorStatesDummy,
    *mut TopLevelLiveRange,
    ChooseOneOfTwoPredecessorStatesDummy,
>;

#[cfg(feature = "unittests")]
rt::forward!(SmallMapBlock as Destroy: destroy(this: *mut Self) = Self::dispose);
#[cfg(feature = "unittests")]
rt::forward!(SmallMapUsizeMoveOnlyType as Destroy_2: destroy(this: *mut Self) = Self::dispose);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: usize> Destroy
    for SmallMap_3<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        SmallMap_3::<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>::dispose(
            this,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> Destroy_2
    for SmallMap_2<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        SmallMap_2::<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>::dispose(this)
    }
}
