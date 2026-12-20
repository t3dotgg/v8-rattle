// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From src/base/small-map.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::fast::scope::New;
use crate::lib::memory;
use crate::lib::functional::{equal_to, less};
use crate::lib::hash_table::{
    HashConstIteratorString, HashIteratorString_3, HashNodeI32I32, Inc, __hash_const_iterator, __hash_iterator,
    __hash_node,
};
use crate::lib::map::{
    Begin_2, End, LazySynthThreeWayComparatorHeadAndTailVoid, MapCalendar, MapComputeStateFromManyPredecessorsVote,
    MapDateTimePatternGenerator, MapHeadAndTailIsolate, MapHeadAndTailVoid, MapI32I32PairAllocator,
    MapI32TopLevelLiveRange, MapMigrateMovesDummy, MapOpIndex, MapPairZoneAllocator, MapSimpleDateFormat,
    MapUsizeMoveKey, MapValueCompareHeadAndTailVoidLessVoid, New_2, Size, __map_const_iterator, __map_iterator,
    __map_value_compare, eq, map,
};
use crate::lib::memory::{
    Reset, UniquePtrCalendar, UniquePtrDateTimePatternGenerator, UniquePtrSimpleDateFormat, allocator,
    allocator_traits, default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    ConstructNode, FindEqual, GetValue, TreeConstIteratorOpIndexValueTypeOpIndex,
    TreeConstIteratorTopLevelLiveRangeI32, TreeIteratorCalendar, TreeIteratorChooseOneOfTwoPredecessorStatesDummy,
    TreeIteratorComputeStateFromManyPredecessorsVote, TreeIteratorDateTimePatternGenerator,
    TreeIteratorHeadAndTailIsolate, TreeIteratorHeadAndTailVoid, TreeIteratorI32I32ValueType,
    TreeIteratorI32TopLevelLiveRange, TreeIteratorMigrateMovesDummy, TreeIteratorOpIndex, TreeIteratorSimpleDateFormat,
    TreeIteratorUsizeMoveKey, TreeNodeHeadAndTailIsolate, TreeNodeHeadAndTailVoid, TreeNodeOpIndex, __tree, __tree_2,
    __tree_const_iterator, __tree_iterator, __tree_node, __tree_node_2, __tree_node_destructor,
};
use crate::lib::unordered_map::{
    UnorderedMapI32I32PairAllocator, UnorderedMapI32String, __hash_map_const_iterator, __hash_map_iterator,
    unordered_map,
};
use crate::lib::utility::{make_pair, pair};
use crate::opaque::{__hash_value_type, __value_type};
use crate::src::base::logging::{check, check_le};
use crate::src::base::unique_array::Eq;
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, TopLevelLiveRange,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::execution::futex_emulation::HeadAndTail;
use crate::src::execution::isolate::Isolate;
use crate::src::sandbox::segmented_table;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{
    ZoneMap, ZoneMapChooseOneOfTwoPredecessorStatesDummy, ZoneMapComputeStateFromManyPredecessorsVote,
    ZoneMapI32TopLevelLiveRange, ZoneMapInit, ZoneMapMigrateMovesDummy, ZoneMapUsizeMoveKey,
};
#[cfg(feature = "unittests")]
use crate::lib::map::{MapBlock, MapCapturedOperation, MapI32MoveOnlyType, MapUsizeMoveOnlyType};
#[cfg(feature = "unittests")]
use crate::lib::tree::{
    TreeConstIteratorStringValueTypeCapturedOperation, TreeIteratorBlock_2, TreeIteratorCapturedOperation,
    TreeIteratorI32MoveOnlyType, TreeIteratorUsizeMoveOnlyType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::{
    MoveOnlyType, unordered_map_add_item, unordered_map_add_item_initializer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;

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
    pub unsafe fn call_unordered_map_ptr(self, map: *mut unordered_map<T, i32, U, equal_to<T>>) {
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
        !comp.call_i32(left, right) && !comp.call_i32(right, left)
    }
}

impl<T: Copy> select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>> {
    #[inline]
    pub unsafe fn call_ptr(this: *mut Self, left: *mut T, right: *mut T) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room::<less<*mut T>>();
        !comp.call(left, right) && !comp.call(right, left)
    }
}

impl select_equal_key_equal_key<MapOpIndex> {
    #[inline]
    pub unsafe fn call_op_index(this: *mut Self, left: OpIndex, right: OpIndex) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less<OpIndex>);
        !comp.call_op_index(left, right) && !comp.call_op_index(right, left)
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(this: *mut Self, left: T, right: T) -> bool;
}

#[cfg(feature = "unittests")]
impl Call<usize> for select_equal_key_equal_key<MapUsizeMoveOnlyType> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, left: usize, right: usize) -> bool {
        select_equal_key_equal_key::<MapUsizeMoveOnlyType>::call_usize(this, left, right)
    }
}

impl<T: Copy> Call<*mut T>
    for select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, left: *mut T, right: *mut T) -> bool {
        select_equal_key_equal_key::<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>::call_ptr(this, left, right)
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
pub struct SmallMap_2<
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
    SmallMap_2<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>
{
    #[inline(always)]
    pub unsafe fn array(&self) -> *mut [pair<i32, T>; ARRAY_SIZE] {
        &raw const self.map as *mut [pair<i32, T>; ARRAY_SIZE]
    }
}

#[cfg(feature = "unittests")]
pub type SmallMapI32MoveOnlyType = SmallMap_2<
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
pub struct SmallMap<NormalMap, const ARRAY_SIZE: usize, EqualKey, MapInit, T, U> {
    /// When `size == USING_FULL_MAP_SENTINEL`, we have switched storage strategies
    /// from `array[ARRAY_SIZE] to `NormalMap map`. See ConvertToRealMap and
    /// using_full_map.
    pub size: usize,
    pub functor: MapInit,
    pub array: [pair<T, U>; ARRAY_SIZE],
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey)>,
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
{
    #[inline(always)]
    pub unsafe fn map_value(&self) -> *mut NormalMap { &raw const self.array as *mut NormalMap }
}

pub type SmallMapCalendar = SmallMap<
    MapCalendar,
    9,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<MapCalendar>,
    basic_string<i8>,
    UniquePtrCalendar,
>;

pub type SmallMapDateTimePatternGenerator = SmallMap<
    MapDateTimePatternGenerator,
    9,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<MapDateTimePatternGenerator>,
    basic_string<i8>,
    UniquePtrDateTimePatternGenerator,
>;

pub type SmallMapSimpleDateFormat = SmallMap<
    MapSimpleDateFormat,
    9,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<MapSimpleDateFormat>,
    basic_string<i8>,
    UniquePtrSimpleDateFormat,
>;

#[cfg(feature = "unittests")]
pub type SmallMapCapturedOperation = SmallMap<
    MapCapturedOperation,
    4,
    select_equal_key_equal_key<MapCapturedOperation>,
    SmallMapDefaultInit<MapCapturedOperation>,
    basic_string<i8>,
    CapturedOperation,
>;

#[cfg(feature = "unittests")]
pub type SmallMapUsizeMoveOnlyType = SmallMap<
    MapUsizeMoveOnlyType,
    4,
    select_equal_key_equal_key<MapUsizeMoveOnlyType>,
    SmallMapDefaultInit<MapUsizeMoveOnlyType>,
    usize,
    MoveOnlyType<usize>,
>;

pub type SmallMapHeadAndTailIsolate = SmallMap<
    MapHeadAndTailIsolate,
    4,
    select_equal_key_equal_key<MapHeadAndTailIsolate>,
    SmallMapDefaultInit<MapHeadAndTailIsolate>,
    *mut Isolate,
    HeadAndTail,
>;

pub type SmallMapOpIndex = SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex>;

pub type SmallMapHeadAndTailVoid = SmallMap<
    MapHeadAndTailVoid,
    16,
    select_equal_key_equal_key<MapHeadAndTailVoid>,
    SmallMapDefaultInit<MapHeadAndTailVoid>,
    *mut rt::c_void,
    HeadAndTail,
>;

pub type SmallMapI32String = SmallMap_3<
    UnorderedMapI32String,
    4,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<UnorderedMapI32String>,
    16,
    basic_string<i8>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapUnorderedMapAddItemInitializer =
    SmallMap_2<unordered_map_add_item, 4, equal_to<i32>, unordered_map_add_item_initializer>;

#[cfg(feature = "unittests")]
pub type SmallMapFn =
    SmallMap_2<unordered_map_add_item, 4, equal_to<i32>, Option<unsafe fn(*mut unordered_map_add_item)>>;

pub type SmallMapMigrateMovesDummy = SmallMap_3<
    ZoneMapMigrateMovesDummy,
    16,
    equal_to<MoveKey>,
    ZoneMapInit<ZoneMapMigrateMovesDummy>,
    48,
    MoveKey,
    MigrateMovesDummy,
>;

pub type SmallMapUsize =
    SmallMap<ZoneMapUsizeMoveKey, 16, equal_to<MoveKey>, ZoneMapInit<ZoneMapUsizeMoveKey>, MoveKey, usize>;

pub type SmallMapChooseOneOfTwoPredecessorStatesDummy = SmallMap_3<
    ZoneMapChooseOneOfTwoPredecessorStatesDummy,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMapChooseOneOfTwoPredecessorStatesDummy>,
    32,
    *mut TopLevelLiveRange,
    ChooseOneOfTwoPredecessorStatesDummy,
>;

pub type SmallMapComputeStateFromManyPredecessorsVote = SmallMap<
    ZoneMapComputeStateFromManyPredecessorsVote,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMapComputeStateFromManyPredecessorsVote>,
    *mut TopLevelLiveRange,
    ComputeStateFromManyPredecessorsVote,
>;

pub type SmallMapI32TopLevelLiveRange = SmallMap_3<
    ZoneMapI32TopLevelLiveRange,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMapI32TopLevelLiveRange>,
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
    pub unsafe fn with_init(init: *mut pair<T, U>) -> Self
    where
        V: New_2,
    {
        Self { array_iter: init, map_iter: <V as New_2>::new(), _of: std::marker::PhantomData }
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
    pub unsafe fn arrow_2(self) -> *mut pair<T, i32> {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.arrow() }
    }
}

impl<T: Copy, EqualKey: Copy>
    SmallMapIterator<
        map<T, T, less<T>, allocator<pair<T, T>>>,
        4,
        EqualKey,
        SmallMapDefaultInit<map<T, T, less<T>, allocator<pair<T, T>>>>,
        T,
        T,
        __map_iterator<__tree_iterator<__value_type<T, T>, *mut __tree_node_2<__value_type<T, T>, pair<T, T>>>>,
    >
{
    #[inline(always)]
    pub unsafe fn eq_small_map_iterator(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter.is_null() {
            (*this).array_iter == other.array_iter
        } else {
            other.array_iter.is_null()
                && eq::<T, T, __tree_node_2<__value_type<T, T>, pair<T, T>>>((*this).map_iter, other.map_iter)
        }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    SmallMapIterator<
        NormalMap,
        ARRAY_SIZE,
        EqualKey,
        MapInit,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
{
    #[inline(always)]
    pub unsafe fn eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter.is_null() {
            (*this).array_iter == other.array_iter
        } else {
            other.array_iter.is_null()
                && eq::<T, U, __tree_node<__value_type<T, U>, pair<T, U>>>((*this).map_iter, other.map_iter)
        }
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
        V: segmented_table::Inc,
    {
        if !(*this).array_iter.is_null() {
            (*this).array_iter = (*this).array_iter.add(1);
        } else {
            <V as segmented_table::Inc>::inc(&raw mut (*this).map_iter);
        }
        this
    }

    #[inline(always)]
    pub unsafe fn eq<W: Copy>(this: *const Self, other: *const Self) -> bool
    where
        V: Eq<W>,
    {
        if !(*this).array_iter.is_null() {
            return (*this).array_iter == (*other).array_iter;
        }
        (*other).array_iter.is_null() && <V as Eq<W>>::eq((*this).map_iter, (*other).map_iter)
    }

    #[inline(always)]
    pub unsafe fn from_pair(init: *const pair<T, U>) -> Self
    where
        V: New,
    {
        Self { array_iter: init, map_iter: <V as New>::new(), _of: std::marker::PhantomData }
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

pub const USING_FULL_MAP_SENTINEL: usize = usize::MAX;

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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::destroy_2(this); }

    #[inline]
    pub unsafe fn begin(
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
            >::with_init_init(map::<T, T, less<T>, allocator<pair<T, T>>>::begin_2((*this).map_value()))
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

    #[inline]
    pub unsafe fn end(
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
            >::with_init_init(map::<T, T, less<T>, allocator<pair<T, T>>>::end_2((*this).map_value()))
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

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::using_full_map(this) {
            map::<T, T, less<T>, allocator<pair<T, T>>>::size((*this).map_value())
        } else {
            (*this).size
        }
    }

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
    #[inline]
    pub unsafe fn using_full_map(this: *const Self) -> bool { (*this).size == USING_FULL_MAP_SENTINEL }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self)
    where
        unique_ptr_2<
            __tree_node_2<__value_type<T, T>, pair<T, T>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, T>, pair<T, T>>>>,
        >: rt::Destroy,
        __tree<__value_type<T, T>, __map_value_compare<T, pair<T, T>, less<T>>, allocator<pair<T, T>>>: FindEqual<T, (), ()>
            + ConstructNode<
                pair<T, T>,
                unique_ptr_2<
                    __tree_node_2<__value_type<T, T>, pair<T, T>>,
                    __tree_node_destructor<allocator<__tree_node_2<__value_type<T, T>, pair<T, T>>>>,
                >,
                pair<T, T>,
            >,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = <SmallMapConvertToRealMapStorage<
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
            map::<T, T, less<T>, allocator<pair<T, T>>>::insert_pair_move::<
                __tree_node_2<__value_type<T, T>, pair<T, T>>,
            >((*this).map_value(), (&raw mut temp.array as *mut pair<T, T>).add(i));
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if Self::using_full_map(this) {
            map::<T, T, less<T>, allocator<pair<T, T>>>::destroy::<__tree_node_2<__value_type<T, T>, pair<T, T>>, ()>(
                (*this).map_value(),
            );
        }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy>
    SmallMap_2<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, T>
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

    #[inline]
    pub unsafe fn begin<U: Copy>(
        this: *mut Self,
    ) -> SmallMapIterator<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>
    where
        NormalMap: Begin_2<U>,
        U: New_2,
    {
        if Self::using_full_map(this) {
            SmallMapIterator::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>::with_init_init(<NormalMap as Begin_2<U>>::begin(&raw mut (*this).map))
        } else {
            SmallMapIterator::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>::with_init(
                (*this).array() as *mut pair<i32, T>,
            )
        }
    }

    #[inline]
    pub unsafe fn end<U: Copy>(
        this: *mut Self,
    ) -> SmallMapIterator<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>
    where
        NormalMap: End<U>,
        U: New_2,
    {
        if Self::using_full_map(this) {
            SmallMapIterator::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>::with_init_init(<NormalMap as End<U>>::end(&raw mut (*this).map))
        } else {
            SmallMapIterator::<NormalMap, ARRAY_SIZE, EqualKey, SmallMapDefaultInit<NormalMap>, i32, T, U>::with_init(
                ((*this).array() as *mut pair<i32, T>).add((*this).size),
            )
        }
    }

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
    SmallMap<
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
            >::with_init_init(map::<T, U, less<T>, allocator<pair<T, U>>>::end((*this).map_value()))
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
    SmallMap<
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

    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        key: *const T,
    ) -> SmallMapIterator<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        4,
        select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>>:
            FindEqual<T, (), ()>,
        select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>: Call<T>,
    {
        let mut compare = rt::room::<select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>>();
        if Self::using_full_map(this) {
            return SmallMapIterator::with_init_init(map::<T, U, less<T>, allocator<pair<T, U>>>::find(
                Self::map(this),
                key,
            ));
        }
        for i in 0..(*this).size {
            if <select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>> as Call<T>>::call(
                &raw mut compare,
                (*(&raw mut (*this).array as *mut pair<T, U>).add(i)).first,
                *key,
            ) {
                return SmallMapIterator::<
                    map<T, U, less<T>, allocator<pair<T, U>>>,
                    4,
                    select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
                    SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
                    T,
                    U,
                    __map_iterator<
                        __tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>,
                    >,
                >::with_init((&raw mut (*this).array as *mut pair<T, U>).add(i));
            }
        }
        SmallMapIterator::<
            map<T, U, less<T>, allocator<pair<T, U>>>,
            4,
            select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
            SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
            T,
            U,
            __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
        >::with_init((&raw mut (*this).array as *mut pair<T, U>).add((*this).size))
    }
}

#[cfg(feature = "unittests")]
impl<MapInit: Copy> SmallMap_2<unordered_map_add_item, 4, equal_to<i32>, MapInit> {
    #[inline]
    pub unsafe fn with_functor(functor: MapInit) -> Self {
        Self { size: 0, functor, map: rt::room!(unordered_map_add_item), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn find_const(
        this: *const Self,
        key: *const i32,
    ) -> SmallMapConstIterator<
        unordered_map_add_item,
        4,
        equal_to<i32>,
        MapInit,
        i32,
        i32,
        __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
    > {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return SmallMapConstIterator::from_init(UnorderedMapI32I32PairAllocator::find_const_i32(
                Self::map_const(this) as *const UnorderedMapI32I32PairAllocator,
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare.call_5((*((*this).array() as *const pair<i32, i32>).add(i)).first, *key) {
                return SmallMapConstIterator::<
                    unordered_map_add_item,
                    4,
                    equal_to<i32>,
                    MapInit,
                    i32,
                    i32,
                    __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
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
            __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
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
            return UnorderedMapI32I32PairAllocator::index_i32(
                &raw mut (*this).map as *mut UnorderedMapI32I32PairAllocator,
                key,
            );
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if compare.call_5((*((*this).array() as *mut pair<i32, i32>).add(index)).first, *key) {
                return &raw mut (*((*this).array() as *mut pair<i32, i32>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            <Self as ConvertToRealMap_2>::convert_to_real_map(this);
            return UnorderedMapI32I32PairAllocator::index_i32(
                &raw mut (*this).map as *mut UnorderedMapI32I32PairAllocator,
                key,
            );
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
    pub unsafe fn end_const(
        this: *const Self,
    ) -> SmallMapConstIterator<
        unordered_map_add_item,
        4,
        equal_to<i32>,
        MapInit,
        i32,
        i32,
        __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
    > {
        if Self::using_full_map(this) {
            SmallMapConstIterator::<
                unordered_map_add_item,
                4,
                equal_to<i32>,
                MapInit,
                i32,
                i32,
                __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
            >::from_init(UnorderedMapI32I32PairAllocator::end_const(
                &raw const (*this).map as *const UnorderedMapI32I32PairAllocator,
            ))
        } else {
            SmallMapConstIterator::<
                unordered_map_add_item,
                4,
                equal_to<i32>,
                MapInit,
                i32,
                i32,
                __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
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
            __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
        >::eq::<__hash_const_iterator<*mut HashNodeI32I32>>(
            &Self::find_const(this, key), &Self::end_const(this)
        ) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn size_2(this: *const Self) -> usize {
        if Self::using_full_map(this) {
            UnorderedMapI32I32PairAllocator::size(&raw const (*this).map as *const UnorderedMapI32I32PairAllocator)
        } else {
            (*this).size
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) {
            UnorderedMapI32I32PairAllocator::empty(&raw const (*this).map as *const UnorderedMapI32I32PairAllocator)
        } else {
            (*this).size == 0
        }
    }
}

impl<T: Copy, U: Copy, const N: usize>
    SmallMap_3<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>
{
    #[inline]
    pub unsafe fn construct_with_functor(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, less<T>>>) {
        (*this).size = 0;
        (*this).functor = functor;
    }

    #[inline]
    pub unsafe fn begin(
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
            >::begin((*this).map_value()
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
    pub unsafe fn end(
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
            >::end((*this).map_value()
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
        Self::end(this)
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if Self::using_full_map(this) {
            ZoneMap::<T, U, less<T>>::destroy((*this).map_value());
        }
    }
}

impl<T: Copy, U: Copy, V: Copy> SmallMap<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U> {
    #[inline]
    pub unsafe fn construct_with_functor(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, V>>) {
        (*this).size = 0;
        (*this).functor = functor;
    }

    #[inline]
    pub unsafe fn begin_2(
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
                MapPairZoneAllocator::<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>::begin(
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
    pub unsafe fn end_2(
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
                MapPairZoneAllocator::<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>::end((*this).map_value()
                    as *mut MapPairZoneAllocator<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>),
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
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, V>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >: FindEqual<T, (), ()>
            + ConstructNode<
                *mut pair<T, U>,
                unique_ptr_2<
                    __tree_node<__value_type<T, U>, pair<T, U>>,
                    __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                >,
                pair<T, U>,
            >,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(
            temp = SmallMapConvertToRealMapStorage::<
                ZoneMap<T, U, V>,
                16,
                equal_to<T>,
                ZoneMapInit<ZoneMap<T, U, V>>,
                T,
                U,
            >::construct()
        );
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
            MapPairZoneAllocator::<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>::insert_pair_2::<(), ()>(
                (*this).map_value() as *mut MapPairZoneAllocator<T, U, V, __tree_node<__value_type<T, U>, pair<T, U>>>,
                (&raw mut (*temp).array as *mut pair<T, U>).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if Self::using_full_map(this) {
            ZoneMap::<T, U, V>::destroy((*this).map_value());
        }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy>
    SmallMap_2<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T>
{
    #[inline]
    pub unsafe fn destroy<U: Copy>(this: *mut Self)
    where
        NormalMap: modules_fuzztest::Destroy<U, (), (), 0, 0, 0>,
    {
        Self::destroy_2::<U>(this);
    }

    #[inline]
    pub unsafe fn using_full_map(this: *const Self) -> bool { (*this).size == USING_FULL_MAP_SENTINEL }

    #[inline]
    pub unsafe fn destroy_2<U: Copy>(this: *mut Self)
    where
        NormalMap: modules_fuzztest::Destroy<U, (), (), 0, 0, 0>,
    {
        if Self::using_full_map(this) {
            <NormalMap as modules_fuzztest::Destroy<U, (), (), 0, 0, 0>>::destroy(&raw mut (*this).map);
        }
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, const N: usize, T: Copy, U: Copy>
    SmallMap_3<NormalMap, ARRAY_SIZE, EqualKey, MapInit, N, T, U>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: Destroy_2,
    {
        <Self as Destroy_2>::destroy(this);
    }

    #[inline]
    pub unsafe fn using_full_map(this: *const Self) -> bool { (*this).size == USING_FULL_MAP_SENTINEL }

    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut NormalMap {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        (*this).map_value()
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: Destroy_3,
    {
        <Self as Destroy_3>::destroy(this);
    }

    #[inline]
    pub unsafe fn using_full_map(this: *const Self) -> bool { (*this).size == USING_FULL_MAP_SENTINEL }

    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut NormalMap {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        (*this).map_value()
    }
}

impl<T: Copy>
    SmallMap<
        map<
            basic_string<i8>,
            unique_ptr<T, default_delete<T>>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
        >,
        9,
        equal_to<basic_string<i8>>,
        SmallMapDefaultInit<
            map<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >,
        >,
        basic_string<i8>,
        unique_ptr<T, default_delete<T>>,
    >
{
    #[inline]
    pub unsafe fn find_string(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> SmallMapIterator<
        map<
            basic_string<i8>,
            unique_ptr<T, default_delete<T>>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
        >,
        9,
        equal_to<basic_string<i8>>,
        SmallMapDefaultInit<
            map<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >,
        >,
        basic_string<i8>,
        unique_ptr<T, default_delete<T>>,
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                *mut __tree_node<
                    __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                    pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    > {
        let compare = rt::room!(equal_to<basic_string<i8>>);
        if Self::using_full_map(this) {
            return SmallMapIterator::with_init_init(map::<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >::find(Self::map(this), key));
        }
        for i in 0..(*this).size {
            if compare.call_string(
                &raw const (*(&raw mut (*this).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>)
                    .add(i))
                .first,
                key,
            ) {
                return SmallMapIterator::<
                    map<
                        basic_string<i8>,
                        unique_ptr<T, default_delete<T>>,
                        less<basic_string<i8>>,
                        allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
                    >,
                    9,
                    equal_to<basic_string<i8>>,
                    SmallMapDefaultInit<
                        map<
                            basic_string<i8>,
                            unique_ptr<T, default_delete<T>>,
                            less<basic_string<i8>>,
                            allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
                        >,
                    >,
                    basic_string<i8>,
                    unique_ptr<T, default_delete<T>>,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                            *mut __tree_node<
                                __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                                pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                            >,
                        >,
                    >,
                >::with_init(
                    (&raw mut (*this).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>).add(i),
                );
            }
        }
        SmallMapIterator::<
            map<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >,
            9,
            equal_to<basic_string<i8>>,
            SmallMapDefaultInit<
                map<
                    basic_string<i8>,
                    unique_ptr<T, default_delete<T>>,
                    less<basic_string<i8>>,
                    allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
                >,
            >,
            basic_string<i8>,
            unique_ptr<T, default_delete<T>>,
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                    *mut __tree_node<
                        __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                        pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                    >,
                >,
            >,
        >::with_init(
            (&raw mut (*this).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>).add((*this).size),
        )
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const basic_string<i8>) -> *mut unique_ptr<T, default_delete<T>>
    where
        unique_ptr_2<
            __tree_node<
                __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __tree_node<
                        __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                        pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        unique_ptr<T, default_delete<T>>: rt::Destroy + Reset<T, (), (), ()>,
    {
        let compare = rt::room!(equal_to<basic_string<i8>>);
        if Self::using_full_map(this) {
            return map::<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >::index((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if compare.call_string(
                &raw const (*(&raw mut (*this).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>)
                    .add(index))
                .first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array
                    as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>)
                    .add(index))
                .second;
            }
            i -= 1;
        }
        if (*this).size == 9 {
            Self::convert_to_real_map_2(this);
            return map::<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >::index((*this).map_value(), key);
        }
        {
            rt::temp!(t, unique_ptr<T, default_delete<T>>);
            let p = (&raw mut (*this).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>)
                .add((*this).size);
            *t.p() = unique_ptr::<T, default_delete<T>>::new();
            pair::<basic_string<i8>, unique_ptr<T, default_delete<T>>>::construct_with_u1_move::<*const basic_string<i8>>(
                p,
                key,
                t.live(),
            );
        }
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>).add(v))
            .second
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        unique_ptr<T, default_delete<T>>: Reset<T, (), (), ()>,
    {
        if Self::using_full_map(this) {
            map::<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >::destroy_3((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                pair::<basic_string<i8>, unique_ptr<T, default_delete<T>>>::destroy_6(
                    (&raw mut (*this).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>).add(i),
                );
                i += 1;
            }
        }
        (*this).size = 0;
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map_2(this: *mut Self)
    where
        unique_ptr_2<
            __tree_node<
                __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __tree_node<
                        __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                        pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        unique_ptr<T, default_delete<T>>: Reset<T, (), (), ()>,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::object!(
            temp = SmallMapConvertToRealMapStorage::<
                map<
                    basic_string<i8>,
                    unique_ptr<T, default_delete<T>>,
                    less<basic_string<i8>>,
                    allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
                >,
                9,
                equal_to<basic_string<i8>>,
                SmallMapDefaultInit<
                    map<
                        basic_string<i8>,
                        unique_ptr<T, default_delete<T>>,
                        less<basic_string<i8>>,
                        allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
            >::construct()
        );
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            pair::<basic_string<i8>, unique_ptr<T, default_delete<T>>>::construct_move_string_pair_move_4(
                (&raw mut (*temp).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>).add(i),
                (&raw mut (*this).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>).add(i),
            );
            pair::<basic_string<i8>, unique_ptr<T, default_delete<T>>>::destroy_6(
                (&raw mut (*this).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..9usize {
            map::<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >::insert_2::<
                __tree_node<
                    __value_type<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                    pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
                >,
                (),
                (),
            >(
                (*this).map_value(),
                (&raw mut (*temp).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>).add(i),
            );
            pair::<basic_string<i8>, unique_ptr<T, default_delete<T>>>::destroy_6(
                (&raw mut (*temp).array as *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>).add(i),
            );
        }
    }
}

impl SmallMapHeadAndTailVoid {
    #[inline]
    pub unsafe fn find_void(this: *mut Self, key: *const *mut rt::c_void) -> SmallMapIteratorVoid {
        let mut compare = rt::room!(select_equal_key_equal_key<MapHeadAndTailVoid>);
        if Self::using_full_map(this) {
            return SmallMapIteratorVoid::with_init_init(MapHeadAndTailVoid::find_3(Self::map(this), key));
        }
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<MapHeadAndTailVoid>::call_ptr(
                &raw mut compare,
                (*(&raw mut (*this).array as *mut pair<*mut rt::c_void, HeadAndTail>).add(i)).first,
                *key,
            ) {
                return SmallMapIteratorVoid::with_init(
                    (&raw mut (*this).array as *mut pair<*mut rt::c_void, HeadAndTail>).add(i),
                );
            }
        }
        SmallMapIteratorVoid::with_init(
            (&raw mut (*this).array as *mut pair<*mut rt::c_void, HeadAndTail>).add((*this).size),
        )
    }

    #[inline]
    pub unsafe fn erase_void(this: *mut Self, key: *const *mut rt::c_void) -> usize {
        let iter = Self::find_void(this, key);
        if SmallMapIteratorVoid::eq(&raw const iter, Self::end(this)) {
            return 0;
        }
        Self::erase(this, &raw const iter);
        1
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map_void(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp = SmallMapConvertToRealMapStorageVoid::construct());
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<*mut rt::c_void, HeadAndTail>).add(i),
                *(&raw mut (*this).array as *mut pair<*mut rt::c_void, HeadAndTail>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..16usize {
            MapHeadAndTailVoid::insert_2::<
                TreeNodeHeadAndTailVoid,
                MapValueCompareHeadAndTailVoidLessVoid,
                LazySynthThreeWayComparatorHeadAndTailVoid,
            >(
                (*this).map_value(), (&raw mut (*temp).array as *mut pair<*mut rt::c_void, HeadAndTail>).add(i)
            );
        }
    }
}

impl SmallMapMigrateMovesDummy {
    #[inline]
    pub unsafe fn find_move_key(this: *mut Self, key: *const MoveKey) -> SmallMapIteratorMoveKeyMigrateMovesDummy {
        let compare = rt::room!(equal_to<MoveKey>);
        if Self::using_full_map(this) {
            return SmallMapIteratorMoveKeyMigrateMovesDummy::with_init_init(MapMigrateMovesDummy::find(
                Self::map(this) as *mut MapMigrateMovesDummy,
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare
                .call_7(&raw const (*((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i)).first, key)
            {
                return SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
                    ((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
                );
            }
        }
        SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
            ((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add((*this).size),
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace_move_key(
        this: *mut Self,
        args: *mut MoveKey,
        args_2: *mut MigrateMovesDummy,
    ) -> pair<SmallMapIteratorMoveKeyMigrateMovesDummy, bool> {
        let compare = rt::room!(equal_to<MoveKey>);
        if Self::using_full_map(this) {
            let ret_ = MapMigrateMovesDummy::emplace::<
                *mut MoveKey,
                *mut MigrateMovesDummy,
                *mut MoveKey,
                MigrateMovesDummy,
                (),
                (),
            >((*this).map_value() as *mut MapMigrateMovesDummy, args, args_2);
            return make_pair::<SmallMapIteratorMoveKeyMigrateMovesDummy, bool>(
                SmallMapIteratorMoveKeyMigrateMovesDummy::with_init_init(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::<MoveKey, MigrateMovesDummy>::with_u1(*args, *args_2);
        for i in 0..(*this).size {
            if compare.call_7(
                &raw const (*((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i)).first,
                &raw const x.first,
            ) {
                return make_pair::<SmallMapIteratorMoveKeyMigrateMovesDummy, bool>(
                    SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
                        ((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 16 {
            Self::convert_to_real_map_move_key(this); // Invalidates all iterators!
            let ret_ =
                MapMigrateMovesDummy::emplace_move_key((*this).map_value() as *mut MapMigrateMovesDummy, &raw mut x);
            return make_pair::<SmallMapIteratorMoveKeyMigrateMovesDummy, bool>(
                SmallMapIteratorMoveKeyMigrateMovesDummy::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add((*this).size), x);
        make_pair::<SmallMapIteratorMoveKeyMigrateMovesDummy, bool>(
            SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
                ((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add({
                    let v = (*this).size;
                    (*this).size = v.wrapping_add(1);
                    v
                }),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) {
            MapMigrateMovesDummy::empty((*this).map_value() as *const MapMigrateMovesDummy)
        } else {
            (*this).size == 0
        }
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map_move_key(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp = SmallMapConvertToRealMapStorageMoveKeyMigrateMovesDummy::construct());
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
                *((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..16usize {
            MapMigrateMovesDummy::insert_pair_2::<(), ()>(
                (*this).map_value() as *mut MapMigrateMovesDummy,
                (&raw mut (*temp).array as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
            );
        }
    }
}

impl SmallMapUsize {
    #[inline]
    pub unsafe fn find_move_key(this: *mut Self, key: *const MoveKey) -> SmallMapIteratorMoveKeyUsize {
        let compare = rt::room!(equal_to<MoveKey>);
        if Self::using_full_map(this) {
            return SmallMapIteratorMoveKeyUsize::with_init_init(MapUsizeMoveKey::find(
                Self::map(this) as *mut MapUsizeMoveKey,
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare.call_7(&raw const (*(&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i)).first, key) {
                return SmallMapIteratorMoveKeyUsize::with_init(
                    (&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i),
                );
            }
        }
        SmallMapIteratorMoveKeyUsize::with_init((&raw mut (*this).array as *mut pair<MoveKey, usize>).add((*this).size))
    }

    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        args: *mut MoveKey,
        args_2: *mut i32,
    ) -> pair<SmallMapIteratorMoveKeyUsize, bool> {
        let compare = rt::room!(equal_to<MoveKey>);
        if Self::using_full_map(this) {
            let ret_ = MapUsizeMoveKey::emplace::<*mut MoveKey, *mut i32, *mut MoveKey, i32, (), ()>(
                (*this).map_value() as *mut MapUsizeMoveKey,
                args,
                args_2,
            );
            return make_pair::<SmallMapIteratorMoveKeyUsize, bool>(
                SmallMapIteratorMoveKeyUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::<MoveKey, usize>::with_u1_i32(*args, *args_2);
        for i in 0..(*this).size {
            if compare.call_7(
                &raw const (*(&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i)).first,
                &raw const x.first,
            ) {
                return make_pair::<SmallMapIteratorMoveKeyUsize, bool>(
                    SmallMapIteratorMoveKeyUsize::with_init(
                        (&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 16 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapUsizeMoveKey::emplace_move_key((*this).map_value() as *mut MapUsizeMoveKey, &raw mut x);
            return make_pair::<SmallMapIteratorMoveKeyUsize, bool>(
                SmallMapIteratorMoveKeyUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::new_at((&raw mut (*this).array as *mut pair<MoveKey, usize>).add((*this).size), x);
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        make_pair::<SmallMapIteratorMoveKeyUsize, bool>(
            SmallMapIteratorMoveKeyUsize::with_init((&raw mut (*this).array as *mut pair<MoveKey, usize>).add(v)),
            true,
        )
    }

    #[inline]
    pub unsafe fn erase_move_key(
        this: *mut Self,
        position: *const SmallMapIteratorMoveKeyUsize,
    ) -> SmallMapIteratorMoveKeyUsize {
        if Self::using_full_map(this) {
            return SmallMapIteratorMoveKeyUsize::with_init_init(MapUsizeMoveKey::erase(
                (*this).map_value() as *mut MapUsizeMoveKey,
                (*position).map_iter,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter, &raw mut (*this).array as *const pair<MoveKey, usize>) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, (*this).size, c"i <= size_");
        (*this).size = (*this).size.wrapping_sub(1);
        if i != (*this).size {
            rt::new_at(
                (&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i),
                *(&raw mut (*this).array as *mut pair<MoveKey, usize>).add((*this).size),
            );
            return SmallMapIteratorMoveKeyUsize::with_init(
                (&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i),
            );
        }
        Self::end_2(this)
    }

    #[inline]
    pub unsafe fn size_move_key(this: *const Self) -> usize {
        if Self::using_full_map(this) {
            MapUsizeMoveKey::size((*this).map_value() as *const MapUsizeMoveKey)
        } else {
            (*this).size
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) {
            MapUsizeMoveKey::empty((*this).map_value() as *const MapUsizeMoveKey)
        } else {
            (*this).size == 0
        }
    }
}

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
            >::find(
                Self::map(this)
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
            if compare.call_ptr((*((*this).array() as *mut pair<*mut TopLevelLiveRange, T>).add(i)).first, *key) {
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

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self)
    where
        unique_ptr_2<
            __tree_node<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
            __tree_node_destructor<
                ZoneAllocator<__tree_node<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>>,
            >,
        >: rt::Destroy,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(
            temp = SmallMapConvertToRealMapStorage::<
                ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>,
                16,
                equal_to<*mut TopLevelLiveRange>,
                ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, T, less<*mut TopLevelLiveRange>>>,
                *mut TopLevelLiveRange,
                T,
            >::construct()
        );
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<*mut TopLevelLiveRange, T>).add(i),
                *((*this).array() as *mut pair<*mut TopLevelLiveRange, T>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..16usize {
            MapPairZoneAllocator::<
                *mut TopLevelLiveRange,
                T,
                less<*mut TopLevelLiveRange>,
                __tree_node<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
            >::insert_pair_3::<(), ()>(
                (*this).map_value()
                    as *mut MapPairZoneAllocator<
                        *mut TopLevelLiveRange,
                        T,
                        less<*mut TopLevelLiveRange>,
                        __tree_node<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
                    >,
                (&raw mut (*temp).array as *mut pair<*mut TopLevelLiveRange, T>).add(i),
            );
        }
    }
}

impl SmallMapOpIndex {
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const OpIndex) -> *mut OpIndex {
        let mut compare = rt::room!(select_equal_key_equal_key<MapOpIndex>);
        if Self::using_full_map(this) {
            return MapOpIndex::index_5((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if select_equal_key_equal_key::<MapOpIndex>::call_op_index(
                &raw mut compare,
                (*(&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(index)).first,
                *key,
            ) {
                return &raw mut (*(&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this);
            return MapOpIndex::index_5((*this).map_value(), key);
        }
        rt::new_at(
            (&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add((*this).size),
            pair::<OpIndex, OpIndex>::with_u1(*key, OpIndex::new()),
        );
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(v)).second
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert(this: *mut Self, x: *const pair<OpIndex, OpIndex>) -> pair<SmallMapIteratorOpIndex, bool> {
        let mut compare = rt::room!(select_equal_key_equal_key<MapOpIndex>);
        if Self::using_full_map(this) {
            let ret_ = MapOpIndex::insert_v::<TreeNodeOpIndex, (), ()>((*this).map_value(), x);
            return make_pair::<SmallMapIteratorOpIndex, bool>(
                SmallMapIteratorOpIndex::with_init_init(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<MapOpIndex>::call_op_index(
                &raw mut compare,
                (*(&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(i)).first,
                (*x).first,
            ) {
                return make_pair::<SmallMapIteratorOpIndex, bool>(
                    SmallMapIteratorOpIndex::with_init((&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(i)),
                    false,
                );
            }
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapOpIndex::insert_v::<TreeNodeOpIndex, (), ()>((*this).map_value(), x);
            return make_pair::<SmallMapIteratorOpIndex, bool>(
                SmallMapIteratorOpIndex::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::new_at((&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add((*this).size), *x);
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        make_pair::<SmallMapIteratorOpIndex, bool>(
            SmallMapIteratorOpIndex::with_init((&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(v)),
            true,
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert_small_map_iterator(
        this: *mut Self,
        mut f: SmallMapIteratorOpIndex,
        l: SmallMapIteratorOpIndex,
    ) {
        while !SmallMapIteratorOpIndex::eq_small_map_iterator(&raw const f, l) {
            Self::insert(this, SmallMapIteratorOpIndex::deref(&raw const f));
            SmallMapIteratorOpIndex::inc(&raw mut f);
        }
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> SmallMapConstIteratorOpIndex {
        if Self::using_full_map(this) {
            SmallMapConstIteratorOpIndex::from_init(MapOpIndex::begin_const_2((*this).map_value()))
        } else {
            SmallMapConstIteratorOpIndex::from_pair(&raw const (*this).array as *const pair<OpIndex, OpIndex>)
        }
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> SmallMapConstIteratorOpIndex {
        if Self::using_full_map(this) {
            SmallMapConstIteratorOpIndex::from_init(MapOpIndex::end_const_2((*this).map_value()))
        } else {
            SmallMapConstIteratorOpIndex::from_pair(
                (&raw const (*this).array as *const pair<OpIndex, OpIndex>).add((*this).size),
            )
        }
    }
}

impl<T: Copy, const ARRAY_SIZE: usize>
    SmallMap<
        map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        *mut T,
        HeadAndTail,
    >
{
    #[inline]
    pub unsafe fn insert<U: Copy, V: Copy>(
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
        unique_ptr_2<
            __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>,
            >,
        >: rt::Destroy,
        __tree<
            __value_type<*mut T, HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, HeadAndTail>, less<*mut T>>,
            allocator<pair<*mut T, HeadAndTail>>,
        >: FindEqual<*mut T, U, V>,
        Self: ConvertToRealMap,
    {
        let mut compare = rt::room::<
            select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>,
        >();
        if Self::using_full_map(this) {
            let ret_ = map::<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>::insert_v::<
                __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                U,
                V,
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
            if select_equal_key_equal_key::<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>::call_ptr(&raw mut compare, (*(&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add(i)).first, (*x).first) {
                return make_pair::<SmallMapIterator<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>, ARRAY_SIZE, select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, *mut T, HeadAndTail, __map_iterator<__tree_iterator<__value_type<*mut T, HeadAndTail>, *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>>>, bool>(SmallMapIterator::<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>, ARRAY_SIZE, select_equal_key_equal_key<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, SmallMapDefaultInit<map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>>, *mut T, HeadAndTail, __map_iterator<__tree_iterator<__value_type<*mut T, HeadAndTail>, *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>>>::with_init((&raw mut (*this).array as *mut pair<*mut T, HeadAndTail>).add(i)), false);
            }
        }
        if (*this).size == ARRAY_SIZE {
            <Self as ConvertToRealMap>::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = map::<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>>::insert_v::<
                __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                U,
                V,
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
        unique_ptr_2<
            __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
                >,
            >,
        >: rt::Destroy,
        allocator_traits<
            ZoneAllocator<
                __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
            >,
        >: memory::Construct<
                *mut ZoneAllocator<
                    __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
                >,
                pair<*mut TopLevelLiveRange, Args1>,
                *mut TopLevelLiveRange,
                Args1,
                *mut T,
                Args1,
            >,
    {
        let compare = rt::room!(equal_to<*mut TopLevelLiveRange>);
        if Self::using_full_map(this) {
            let ret_ = MapPairZoneAllocator::<
                *mut TopLevelLiveRange,
                Args1,
                less<*mut TopLevelLiveRange>,
                __tree_node<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
            >::emplace::<*mut *mut TopLevelLiveRange, *mut Args1, *mut T, Args1, (), ()>(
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
            if compare.call_ptr((*((*this).array() as *mut pair<*mut TopLevelLiveRange, Args1>).add(i)).first, x.first)
            {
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
            >::emplace_top_level_live_range(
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

impl SmallMapI32TopLevelLiveRange {
    #[inline]
    pub unsafe fn emplace_top_level_live_range(
        this: *mut Self,
        args: *const *mut TopLevelLiveRange,
        args_2: *mut i32,
    ) -> pair<SmallMapIteratorTopLevelLiveRangeI32, bool> {
        let compare = rt::room!(equal_to<*mut TopLevelLiveRange>);
        if Self::using_full_map(this) {
            let ret_ = MapI32TopLevelLiveRange::emplace::<
                *const *mut TopLevelLiveRange,
                *mut i32,
                *const *mut TopLevelLiveRange,
                *mut i32,
                (),
                (),
            >((*this).map_value() as *mut MapI32TopLevelLiveRange, args, args_2);
            return make_pair::<SmallMapIteratorTopLevelLiveRangeI32, bool>(
                SmallMapIteratorTopLevelLiveRangeI32::with_init_init(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::<*mut TopLevelLiveRange, i32>::with_u1(*args, *args_2);
        for i in 0..(*this).size {
            if compare.call_ptr((*((*this).array() as *mut pair<*mut TopLevelLiveRange, i32>).add(i)).first, x.first) {
                return make_pair::<SmallMapIteratorTopLevelLiveRangeI32, bool>(
                    SmallMapIteratorTopLevelLiveRangeI32::with_init(
                        ((*this).array() as *mut pair<*mut TopLevelLiveRange, i32>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 16 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapI32TopLevelLiveRange::emplace_top_level_live_range(
                (*this).map_value() as *mut MapI32TopLevelLiveRange,
                &raw mut x,
            );
            return make_pair::<SmallMapIteratorTopLevelLiveRangeI32, bool>(
                SmallMapIteratorTopLevelLiveRangeI32::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array() as *mut pair<*mut TopLevelLiveRange, i32>).add((*this).size), x);
        make_pair::<SmallMapIteratorTopLevelLiveRangeI32, bool>(
            SmallMapIteratorTopLevelLiveRangeI32::with_init(
                ((*this).array() as *mut pair<*mut TopLevelLiveRange, i32>).add({
                    let v = (*this).size;
                    (*this).size = v.wrapping_add(1);
                    v
                }),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> SmallMapConstIteratorTopLevelLiveRange {
        if Self::using_full_map(this) {
            SmallMapConstIteratorTopLevelLiveRange::from_init(MapI32TopLevelLiveRange::begin_const(
                (*this).map_value() as *const MapI32TopLevelLiveRange
            ))
        } else {
            SmallMapConstIteratorTopLevelLiveRange::from_pair(
                (*this).array() as *const pair<*mut TopLevelLiveRange, i32>
            )
        }
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> SmallMapConstIteratorTopLevelLiveRange {
        if Self::using_full_map(this) {
            SmallMapConstIteratorTopLevelLiveRange::from_init(MapI32TopLevelLiveRange::end_const(
                (*this).map_value() as *const MapI32TopLevelLiveRange
            ))
        } else {
            SmallMapConstIteratorTopLevelLiveRange::from_pair(
                ((*this).array() as *const pair<*mut TopLevelLiveRange, i32>).add((*this).size),
            )
        }
    }
}

impl SmallMapComputeStateFromManyPredecessorsVote {
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn try_emplace(
        this: *mut Self,
        key: *const *mut TopLevelLiveRange,
        args: *mut i32,
    ) -> pair<SmallMapIteratorTopLevelLiveRange, bool> {
        let compare = rt::room!(equal_to<*mut TopLevelLiveRange>);
        if Self::using_full_map(this) {
            let ret_ = MapComputeStateFromManyPredecessorsVote::try_emplace::<i32, (), ()>(
                (*this).map_value() as *mut MapComputeStateFromManyPredecessorsVote,
                key,
                args,
            );
            return make_pair::<SmallMapIteratorTopLevelLiveRange, bool>(
                SmallMapIteratorTopLevelLiveRange::with_init_init(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size {
            if compare.call_ptr(
                (*(&raw mut (*this).array as *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>)
                    .add(i))
                .first,
                *key,
            ) {
                return make_pair::<SmallMapIteratorTopLevelLiveRange, bool>(
                    SmallMapIteratorTopLevelLiveRange::with_init(
                        (&raw mut (*this).array
                            as *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>)
                            .add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 16 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapComputeStateFromManyPredecessorsVote::try_emplace::<i32, (), ()>(
                (*this).map_value() as *mut MapComputeStateFromManyPredecessorsVote,
                key,
                args,
            );
            return make_pair::<SmallMapIteratorTopLevelLiveRange, bool>(
                SmallMapIteratorTopLevelLiveRange::with_init_init(ret_.first),
                ret_.second,
            );
        }
        pair::<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>::construct_with_u1_2::<i32, 0>(
            (&raw mut (*this).array as *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>)
                .add((*this).size),
            *key,
            *args,
        );
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        make_pair::<SmallMapIteratorTopLevelLiveRange, bool>(
            SmallMapIteratorTopLevelLiveRange::with_init(
                (&raw mut (*this).array as *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>)
                    .add(v),
            ),
            true,
        )
    }
}

impl<T: Copy, U: Copy, const ARRAY_SIZE: usize>
    SmallMap<
        map<T, U, less<T>, allocator<pair<T, U>>>,
        ARRAY_SIZE,
        select_equal_key_equal_key<map<T, U, less<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<map<T, U, less<T>, allocator<pair<T, U>>>>,
        T,
        U,
    >
{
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
            >::with_init_init(map::<T, U, less<T>, allocator<pair<T, U>>>::begin((*this).map_value()))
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

impl<NormalMap: Copy, MapInit: Copy> SmallMap_2<NormalMap, 4, equal_to<i32>, MapInit> {
    #[inline(always)]
    pub unsafe fn map_const(this: *const Self) -> *const NormalMap {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        &raw const (*this).map
    }
}

impl SmallMapHeadAndTailIsolate {
    #[inline(never)]
    pub unsafe fn convert_to_real_map_isolate(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMapConvertToRealMapStorageIsolate::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<*mut Isolate, HeadAndTail>).add(i),
                *(&raw mut (*this).array as *mut pair<*mut Isolate, HeadAndTail>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..4usize {
            MapHeadAndTailIsolate::insert_2::<TreeNodeHeadAndTailIsolate, (), ()>(
                (*this).map_value(),
                (&raw mut temp.array as *mut pair<*mut Isolate, HeadAndTail>).add(i),
            );
        }
    }
}

/// Storage for the elements in the temporary array. This is intentionally
/// declared as a union to avoid having to default-construct |ARRAY_SIZE|
/// elements, only to move construct over them in the initial loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapConvertToRealMapStorage<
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
    SmallMapConvertToRealMapStorage<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
{
    #[inline]
    pub unsafe fn new() -> Self {
        Self { array: rt::room::<[pair<T, U>; ARRAY_SIZE]>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {}
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy>
    SmallMapConvertToRealMapStorage<
        NormalMap,
        ARRAY_SIZE,
        EqualKey,
        SmallMapDefaultInit<NormalMap>,
        basic_string<i8>,
        T,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, T: Copy> rt::Destroy
    for SmallMapConvertToRealMapStorage<
        NormalMap,
        ARRAY_SIZE,
        EqualKey,
        SmallMapDefaultInit<NormalMap>,
        basic_string<i8>,
        T,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SmallMapConvertToRealMapStorage<
            NormalMap,
            ARRAY_SIZE,
            EqualKey,
            SmallMapDefaultInit<NormalMap>,
            basic_string<i8>,
            T,
        >,
    ) {
        SmallMapConvertToRealMapStorage::<
            NormalMap,
            ARRAY_SIZE,
            EqualKey,
            SmallMapDefaultInit<NormalMap>,
            basic_string<i8>,
            T,
        >::destroy(this)
    }
}

impl<EqualKey: Copy> rt::Destroy for SmallMapMap<EqualKey> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapMap<EqualKey>) { <SmallMapMap<EqualKey>>::destroy(this) }
}

impl<EqualKey: Copy, T: Copy> New for SmallMapMap<EqualKey, T> {
    #[inline(always)]
    unsafe fn new() -> Self { SmallMapMap::<EqualKey, T>::new() }
}

pub trait Construct<T, U, V>: Sized {
    unsafe fn construct(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, V>>);
}

impl<T: Copy, U: Copy, const N: usize> Construct<T, U, less<T>>
    for SmallMap_3<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, less<T>>>) {
        SmallMap_3::<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>::construct_with_functor(this, functor)
    }
}

impl<T: Copy, U: Copy, V: Copy> Construct<T, U, V>
    for SmallMap<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, V>>) {
        SmallMap::<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>::construct_with_functor(
            this, functor,
        )
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<EqualKey: Copy, T: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for SmallMapMap<EqualKey, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SmallMapMap::<EqualKey, T>::destroy(this) }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, const N: usize, T: Copy, U: Copy> Destroy
    for SmallMap_3<NormalMap, ARRAY_SIZE, EqualKey, MapInit, N, T, U>
where
    Self: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        SmallMap_3::<NormalMap, ARRAY_SIZE, EqualKey, MapInit, N, T, U>::destroy(this)
    }
}

impl<NormalMap: Copy, const ARRAY_SIZE: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy> Destroy
    for SmallMap<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>
where
    Self: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SmallMap::<NormalMap, ARRAY_SIZE, EqualKey, MapInit, T, U>::destroy(this) }
}

pub type SmallMapIteratorI32 = SmallMapIterator<
    MapI32I32PairAllocator,
    4,
    equal_to<i32>,
    SmallMapDefaultInit<MapI32I32PairAllocator>,
    i32,
    i32,
    __map_iterator<TreeIteratorI32I32ValueType>,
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
    __map_iterator<TreeIteratorBlock_2>,
>;

pub type SmallMapIteratorCalendar = SmallMapIterator<
    MapCalendar,
    9,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<MapCalendar>,
    basic_string<i8>,
    UniquePtrCalendar,
    __map_iterator<TreeIteratorCalendar>,
>;

pub type SmallMapIteratorDateTimePatternGenerator = SmallMapIterator<
    MapDateTimePatternGenerator,
    9,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<MapDateTimePatternGenerator>,
    basic_string<i8>,
    UniquePtrDateTimePatternGenerator,
    __map_iterator<TreeIteratorDateTimePatternGenerator>,
>;

pub type SmallMapIteratorSimpleDateFormat = SmallMapIterator<
    MapSimpleDateFormat,
    9,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<MapSimpleDateFormat>,
    basic_string<i8>,
    UniquePtrSimpleDateFormat,
    __map_iterator<TreeIteratorSimpleDateFormat>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapIteratorString = SmallMapIterator<
    MapCapturedOperation,
    4,
    select_equal_key_equal_key<MapCapturedOperation>,
    SmallMapDefaultInit<MapCapturedOperation>,
    basic_string<i8>,
    CapturedOperation,
    __map_iterator<TreeIteratorCapturedOperation>,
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

pub type SmallMapIteratorIsolate = SmallMapIterator<
    MapHeadAndTailIsolate,
    4,
    select_equal_key_equal_key<MapHeadAndTailIsolate>,
    SmallMapDefaultInit<MapHeadAndTailIsolate>,
    *mut Isolate,
    HeadAndTail,
    __map_iterator<TreeIteratorHeadAndTailIsolate>,
>;

pub type SmallMapIteratorOpIndex = SmallMapIterator<
    MapOpIndex,
    4,
    select_equal_key_equal_key<MapOpIndex>,
    SmallMapDefaultInit<MapOpIndex>,
    OpIndex,
    OpIndex,
    __map_iterator<TreeIteratorOpIndex>,
>;

pub type SmallMapIteratorVoid = SmallMapIterator<
    MapHeadAndTailVoid,
    16,
    select_equal_key_equal_key<MapHeadAndTailVoid>,
    SmallMapDefaultInit<MapHeadAndTailVoid>,
    *mut rt::c_void,
    HeadAndTail,
    __map_iterator<TreeIteratorHeadAndTailVoid>,
>;

pub type SmallMapIteratorI32Pair = SmallMapIterator<
    UnorderedMapI32I32PairAllocator,
    4,
    equal_to<i32>,
    SmallMapDefaultInit<UnorderedMapI32I32PairAllocator>,
    i32,
    i32,
    __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
>;

pub type SmallMapIteratorI8 = SmallMapIterator<
    UnorderedMapI32String,
    4,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<UnorderedMapI32String>,
    basic_string<i8>,
    i32,
    __hash_map_iterator<HashIteratorString_3>,
>;

pub type SmallMapIteratorMoveKeyMigrateMovesDummy = SmallMapIterator<
    ZoneMapMigrateMovesDummy,
    16,
    equal_to<MoveKey>,
    ZoneMapInit<ZoneMapMigrateMovesDummy>,
    MoveKey,
    MigrateMovesDummy,
    __map_iterator<TreeIteratorMigrateMovesDummy>,
>;

pub type SmallMapIteratorMoveKeyUsize = SmallMapIterator<
    ZoneMapUsizeMoveKey,
    16,
    equal_to<MoveKey>,
    ZoneMapInit<ZoneMapUsizeMoveKey>,
    MoveKey,
    usize,
    __map_iterator<TreeIteratorUsizeMoveKey>,
>;

pub type SmallMapIteratorTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = SmallMapIterator<
    ZoneMapChooseOneOfTwoPredecessorStatesDummy,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMapChooseOneOfTwoPredecessorStatesDummy>,
    *mut TopLevelLiveRange,
    ChooseOneOfTwoPredecessorStatesDummy,
    __map_iterator<TreeIteratorChooseOneOfTwoPredecessorStatesDummy>,
>;

pub type SmallMapIteratorTopLevelLiveRange = SmallMapIterator<
    ZoneMapComputeStateFromManyPredecessorsVote,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMapComputeStateFromManyPredecessorsVote>,
    *mut TopLevelLiveRange,
    ComputeStateFromManyPredecessorsVote,
    __map_iterator<TreeIteratorComputeStateFromManyPredecessorsVote>,
>;

pub type SmallMapIteratorTopLevelLiveRangeI32 = SmallMapIterator<
    ZoneMapI32TopLevelLiveRange,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMapI32TopLevelLiveRange>,
    *mut TopLevelLiveRange,
    i32,
    __map_iterator<TreeIteratorI32TopLevelLiveRange>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConstIteratorStringMapSmallMapDefaultInit = SmallMapConstIterator<
    MapCapturedOperation,
    4,
    select_equal_key_equal_key<MapCapturedOperation>,
    SmallMapDefaultInit<MapCapturedOperation>,
    basic_string<i8>,
    CapturedOperation,
    __map_const_iterator<TreeConstIteratorStringValueTypeCapturedOperation>,
>;

pub type SmallMapConstIteratorOpIndex = SmallMapConstIterator<
    MapOpIndex,
    4,
    select_equal_key_equal_key<MapOpIndex>,
    SmallMapDefaultInit<MapOpIndex>,
    OpIndex,
    OpIndex,
    __map_const_iterator<TreeConstIteratorOpIndexValueTypeOpIndex>,
>;

pub type SmallMapConstIteratorI32 = SmallMapConstIterator<
    UnorderedMapI32I32PairAllocator,
    4,
    equal_to<i32>,
    SmallMapDefaultInit<UnorderedMapI32I32PairAllocator>,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
>;

pub type SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit = SmallMapConstIterator<
    UnorderedMapI32String,
    4,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<UnorderedMapI32String>,
    basic_string<i8>,
    i32,
    __hash_map_const_iterator<HashConstIteratorString>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConstIteratorUnorderedMapAddItemInitializer = SmallMapConstIterator<
    unordered_map_add_item,
    4,
    equal_to<i32>,
    unordered_map_add_item_initializer,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConstIteratorFn = SmallMapConstIterator<
    unordered_map_add_item,
    4,
    equal_to<i32>,
    Option<unsafe fn(*mut unordered_map_add_item)>,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32>>,
>;

pub type SmallMapConstIteratorTopLevelLiveRange = SmallMapConstIterator<
    ZoneMapI32TopLevelLiveRange,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMapI32TopLevelLiveRange>,
    *mut TopLevelLiveRange,
    i32,
    __map_const_iterator<TreeConstIteratorTopLevelLiveRangeI32>,
>;

pub trait ConvertToRealMap: Sized {
    unsafe fn convert_to_real_map(this: *mut Self);
}

pub trait ConvertToRealMap_2: Sized {
    unsafe fn convert_to_real_map(this: *mut Self);
}

impl ConvertToRealMap for SmallMapHeadAndTailIsolate {
    #[inline(always)]
    unsafe fn convert_to_real_map(this: *mut Self) { SmallMapHeadAndTailIsolate::convert_to_real_map_isolate(this) }
}

impl ConvertToRealMap for SmallMapHeadAndTailVoid {
    #[inline(always)]
    unsafe fn convert_to_real_map(this: *mut Self) { SmallMapHeadAndTailVoid::convert_to_real_map_void(this) }
}

#[cfg(feature = "unittests")]
impl ConvertToRealMap_2 for SmallMapUnorderedMapAddItemInitializer {
    #[inline(always)]
    unsafe fn convert_to_real_map(this: *mut Self) { SmallMapUnorderedMapAddItemInitializer::convert_to_real_map(this) }
}

#[cfg(feature = "unittests")]
impl ConvertToRealMap_2 for SmallMapFn {
    #[inline(always)]
    unsafe fn convert_to_real_map(this: *mut Self) { SmallMapFn::convert_to_real_map(this) }
}

#[cfg(feature = "unittests")]
pub type SmallMapConvertToRealMapStorageString = SmallMapConvertToRealMapStorage<
    MapCapturedOperation,
    4,
    select_equal_key_equal_key<MapCapturedOperation>,
    SmallMapDefaultInit<MapCapturedOperation>,
    basic_string<i8>,
    CapturedOperation,
>;

pub type SmallMapConvertToRealMapStorageVoid = SmallMapConvertToRealMapStorage<
    MapHeadAndTailVoid,
    16,
    select_equal_key_equal_key<MapHeadAndTailVoid>,
    SmallMapDefaultInit<MapHeadAndTailVoid>,
    *mut rt::c_void,
    HeadAndTail,
>;

pub type SmallMapConvertToRealMapStorageIsolate = SmallMapConvertToRealMapStorage<
    MapHeadAndTailIsolate,
    4,
    select_equal_key_equal_key<MapHeadAndTailIsolate>,
    SmallMapDefaultInit<MapHeadAndTailIsolate>,
    *mut Isolate,
    HeadAndTail,
>;

pub type SmallMapConvertToRealMapStorageTopLevelLiveRangeI32 = SmallMapConvertToRealMapStorage<
    ZoneMapI32TopLevelLiveRange,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMapI32TopLevelLiveRange>,
    *mut TopLevelLiveRange,
    i32,
>;

pub type SmallMapConvertToRealMapStorageI8 = SmallMapConvertToRealMapStorage<
    UnorderedMapI32String,
    4,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<UnorderedMapI32String>,
    basic_string<i8>,
    i32,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConvertToRealMapStorageUnorderedMapAddItemInitializer =
    SmallMapConvertToRealMapStorage<unordered_map_add_item, 4, equal_to<i32>, unordered_map_add_item_initializer>;

#[cfg(feature = "unittests")]
pub type SmallMapConvertToRealMapStorageFn = SmallMapConvertToRealMapStorage<
    unordered_map_add_item,
    4,
    equal_to<i32>,
    Option<unsafe fn(*mut unordered_map_add_item)>,
>;

pub type SmallMapConvertToRealMapStorageI32 = SmallMapConvertToRealMapStorage<
    MapI32I32PairAllocator,
    4,
    equal_to<i32>,
    SmallMapDefaultInit<MapI32I32PairAllocator>,
>;

pub type SmallMapConvertToRealMapStorageI32Pair = SmallMapConvertToRealMapStorage<
    UnorderedMapI32I32PairAllocator,
    4,
    equal_to<i32>,
    SmallMapDefaultInit<UnorderedMapI32I32PairAllocator>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConvertToRealMapStorageUsize = SmallMapConvertToRealMapStorage<
    MapUsizeMoveOnlyType,
    4,
    select_equal_key_equal_key<MapUsizeMoveOnlyType>,
    SmallMapDefaultInit<MapUsizeMoveOnlyType>,
    usize,
    MoveOnlyType<usize>,
>;

pub type SmallMapConvertToRealMapStorageSimpleDateFormat = SmallMapConvertToRealMapStorage<
    MapSimpleDateFormat,
    9,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<MapSimpleDateFormat>,
    basic_string<i8>,
    UniquePtrSimpleDateFormat,
>;

pub type SmallMapConvertToRealMapStorageCalendar = SmallMapConvertToRealMapStorage<
    MapCalendar,
    9,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<MapCalendar>,
    basic_string<i8>,
    UniquePtrCalendar,
>;

pub type SmallMapConvertToRealMapStorageDateTimePatternGenerator = SmallMapConvertToRealMapStorage<
    MapDateTimePatternGenerator,
    9,
    equal_to<basic_string<i8>>,
    SmallMapDefaultInit<MapDateTimePatternGenerator>,
    basic_string<i8>,
    UniquePtrDateTimePatternGenerator,
>;

pub type SmallMapConvertToRealMapStorageMoveKeyMigrateMovesDummy = SmallMapConvertToRealMapStorage<
    ZoneMapMigrateMovesDummy,
    16,
    equal_to<MoveKey>,
    ZoneMapInit<ZoneMapMigrateMovesDummy>,
    MoveKey,
    MigrateMovesDummy,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConvertToRealMapStorageI32MoveOnlyType = SmallMapConvertToRealMapStorage<
    MapI32MoveOnlyType,
    2,
    select_equal_key_equal_key<MapI32MoveOnlyType>,
    SmallMapDefaultInit<MapI32MoveOnlyType>,
    i32,
    MoveOnlyType<i32>,
>;

#[cfg(feature = "unittests")]
pub type SmallMapConvertToRealMapStorageI32Less = SmallMapConvertToRealMapStorage<
    MapBlock,
    8,
    select_equal_key_equal_key<MapBlock>,
    SmallMapDefaultInit<MapBlock>,
    i32,
    *mut Block,
>;

pub type SmallMapConvertToRealMapStorageMoveKeyUsize = SmallMapConvertToRealMapStorage<
    ZoneMapUsizeMoveKey,
    16,
    equal_to<MoveKey>,
    ZoneMapInit<ZoneMapUsizeMoveKey>,
    MoveKey,
    usize,
>;

pub type SmallMapConvertToRealMapStorageTopLevelLiveRange = SmallMapConvertToRealMapStorage<
    ZoneMapComputeStateFromManyPredecessorsVote,
    16,
    equal_to<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMapComputeStateFromManyPredecessorsVote>,
    *mut TopLevelLiveRange,
    ComputeStateFromManyPredecessorsVote,
>;

pub type SmallMapConvertToRealMapStorageOpIndex = SmallMapConvertToRealMapStorage<
    MapOpIndex,
    4,
    select_equal_key_equal_key<MapOpIndex>,
    SmallMapDefaultInit<MapOpIndex>,
    OpIndex,
>;

pub type SmallMapConvertToRealMapStorageTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy =
    SmallMapConvertToRealMapStorage<
        ZoneMapChooseOneOfTwoPredecessorStatesDummy,
        16,
        equal_to<*mut TopLevelLiveRange>,
        ZoneMapInit<ZoneMapChooseOneOfTwoPredecessorStatesDummy>,
        *mut TopLevelLiveRange,
        ChooseOneOfTwoPredecessorStatesDummy,
    >;

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl Destroy_2 for SmallMapBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SmallMapBlock::destroy_i32(this) }
}

#[cfg(feature = "unittests")]
impl Destroy_3 for SmallMapUsizeMoveOnlyType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SmallMapUsizeMoveOnlyType::destroy_usize(this) }
}

impl<T: Copy, U: Copy, const N: usize> Destroy_2
    for SmallMap_3<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        SmallMap_3::<ZoneMap<T, U, less<T>>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, less<T>>>, N, T, U>::destroy_2(
            this,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> Destroy_3
    for SmallMap<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        SmallMap::<ZoneMap<T, U, V>, 16, equal_to<T>, ZoneMapInit<ZoneMap<T, U, V>>, T, U>::destroy_2(this)
    }
}
