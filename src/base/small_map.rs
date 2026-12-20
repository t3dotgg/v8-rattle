// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From src/base/small-map.h

use crate::lib::__functional::operations::{__Cr_equal_to_7c429, __Cr_less_755af};
use crate::lib::__hash_table::{__hash_const_iterator, __hash_iterator, __hash_node, __hash_node_54df, __hash_node_7495};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_b539b, unique_ptr_Calendar,
    unique_ptr_DateTimePatternGenerator, unique_ptr_SimpleDateFormat,
};
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __tree_const_iterator, __tree_const_iterator_9e79,
    __tree_const_iterator_e1c7, __tree_iterator, __tree_iterator_1ac4, __tree_iterator_2e03, __tree_iterator_317c,
    __tree_iterator_3734, __tree_iterator_678a, __tree_iterator_6c58, __tree_iterator_730f, __tree_iterator_7c45,
    __tree_iterator_b17b, __tree_iterator_d060, __tree_iterator_e836, __tree_iterator_f541, __tree_node_bc6c,
    __tree_node_destructor,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::map::{
    __Cr_map_70abd, __Cr_map_a2b55, __Cr_op_eq_T_T_414b9, __Cr_op_eq_T_T_70eaf, __map_const_iterator, __map_iterator,
    map_2ef9, map_44a7, map_Isolate_ptr_HeadAndTail, map_MoveKey_Dummy_d057, map_MoveKey_usize_5ca7,
    map_OpIndex_OpIndex, map_i32_i32, map_string_41f4, map_string_7210, map_string_unique_ptr_Calendar,
    map_void_ptr_HeadAndTail,
};
use crate::lib::string::string;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __Cr_unordered_map_1adad, __hash_map_const_iterator,
    __hash_map_iterator, unordered_map_i32_i32, unordered_map_string_i32,
};
use crate::opaque::{__hash_value_type, __value_type};
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::compiler::backend::move_optimizer::{MoveKey, MoveOptimizer_MigrateMoves_Dummy};
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, TopLevelLiveRange,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::execution::futex_emulation::FutexWaitList_HeadAndTail;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{
    ZoneMapInit, ZoneMap_MoveKey_Dummy, ZoneMap_MoveKey_usize, ZoneMap_TopLevelLiveRange_ptr_Dummy,
    ZoneMap_TopLevelLiveRange_ptr_i32, ZoneMap_f56d, internal_ZoneMap_b5bd3,
};
#[cfg(feature = "unittests")]
use crate::lib::__tree::{
    __tree_const_iterator_d3b5, __tree_iterator_00d9, __tree_iterator_03f3, __tree_iterator_5447, __tree_iterator_ae44,
};
#[cfg(feature = "unittests")]
use crate::lib::map::{
    map_i32_Block_ptr, map_i32_MoveOnlyType_i32, map_string_CapturedOperation, map_usize_MoveOnlyType_usize,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::{
    MoveOnlyType, unordered_map_add_item, unordered_map_add_item_initializer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;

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
// kArraySize:  The size of the initial array of results. This will be allocated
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
//          exceeds the threshold of kArraySize and we are about to copy values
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

impl<T: Copy, U: Copy> SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>> {
    #[inline]
    pub unsafe fn internal_call_T_const_5460b(
        self,
        map: *mut __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
    ) {
        __Cr_map_a2b55::<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>::ctor(map);
    }
}

impl<T: Copy, U: Copy> SmallMapDefaultInit<__Cr_unordered_map_1adad<T, i32, U, __Cr_equal_to_7c429<T>>> {
    #[inline]
    pub unsafe fn internal_call_T_const_9e0e5(
        self,
        map: *mut __Cr_unordered_map_1adad<T, i32, U, __Cr_equal_to_7c429<T>>,
    ) {
        rt::new_at(map, __Cr_unordered_map_1adad::<T, i32, U, __Cr_equal_to_7c429<T>>::new());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_equal_key<M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<M>,
}

impl<T: Copy> select_equal_key_equal_key<__Cr_map_a2b55<i32, T, __Cr_less_755af<i32>, allocator<pair<i32, T>>>> {
    #[inline]
    pub unsafe fn call_i32_ref(this: *mut Self, left: i32, right: i32) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(__Cr_less_755af<i32>);
        !comp.__Cr_call_T_T_const_07e87(left, right) && !comp.__Cr_call_T_T_const_07e87(right, left)
    }
}

impl<T: Copy>
    select_equal_key_equal_key<
        __Cr_map_a2b55<
            *mut T,
            FutexWaitList_HeadAndTail,
            __Cr_less_755af<*mut T>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(this: *mut Self, left: *mut T, right: *mut T) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room::<__Cr_less_755af<*mut T>>();
        !comp.__Cr_call_T_T_const_2b0dd(left, right) && !comp.__Cr_call_T_T_const_2b0dd(right, left)
    }
}

impl select_equal_key_equal_key<map_OpIndex_OpIndex> {
    #[inline]
    pub unsafe fn call_OpIndex_ref(this: *mut Self, left: OpIndex, right: OpIndex) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(__Cr_less_755af<OpIndex>);
        !comp.call_OpIndex_ref(left, right) && !comp.call_OpIndex_ref(right, left)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallMap_9134b<EqualKey, T> {
    /// When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    /// from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    /// UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit<__Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>>,
    pub pad_9: [u8; 7],
    pub array_: [pair<T, T>; 4],
    pub _of: std::marker::PhantomData<EqualKey>,
}

impl<EqualKey: Copy, T: Copy> base_SmallMap_9134b<EqualKey, T> {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut __Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>> {
        (&raw const *self as *mut u8).add(16) as *mut __Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>
    }
}

pub type SmallMap_map_i32_i32_4_equal_to_i32 = base_SmallMap_9134b<__Cr_equal_to_7c429<i32>, i32>;

impl<EqualKey: Copy> rt::Destroy for base_SmallMap_9134b<EqualKey, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallMap_9134b<EqualKey, i32>) {
        base_SmallMap_9134b::<EqualKey, i32>::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallMap_d1e8f<NormalMap, const kArraySize: usize, EqualKey, MapInit, T> {
    /// When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    /// from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    /// UsingFullMap.
    pub size_: usize,
    pub functor_: MapInit,
    pub map_: NormalMap,
    pub _of: std::marker::PhantomData<(EqualKey, T)>,
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy>
    base_SmallMap_d1e8f<NormalMap, kArraySize, EqualKey, MapInit, T>
{
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair<i32, T>; kArraySize] {
        (&raw const *self as *mut u8).add(16) as *mut [pair<i32, T>; kArraySize]
    }
}

#[cfg(feature = "unittests")]
pub type SmallMap_38ac = base_SmallMap_d1e8f<
    map_i32_MoveOnlyType_i32,
    2,
    select_equal_key_equal_key<map_i32_MoveOnlyType_i32>,
    SmallMapDefaultInit<map_i32_MoveOnlyType_i32>,
    MoveOnlyType<i32>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallMap_c3a61<NormalMap, const kArraySize: usize, EqualKey, MapInit, const N: usize, T, U> {
    /// When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    /// from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    /// UsingFullMap.
    pub size_: usize,
    pub functor_: MapInit,
    pub bytes: [u64; N],
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey, T, U)>,
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, const N: usize, T: Copy, U: Copy>
    base_SmallMap_c3a61<NormalMap, kArraySize, EqualKey, MapInit, N, T, U>
{
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair<T, U>; kArraySize] {
        (&raw const *self as *mut u8).add(16) as *mut [pair<T, U>; kArraySize]
    }

    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut NormalMap { (&raw const *self as *mut u8).add(16) as *mut NormalMap }
}

#[cfg(feature = "unittests")]
pub type SmallMap_map_i32_Block_ptr_8_equal_key = base_SmallMap_c3a61<
    map_i32_Block_ptr,
    8,
    select_equal_key_equal_key<map_i32_Block_ptr>,
    SmallMapDefaultInit<map_i32_Block_ptr>,
    16,
    i32,
    *mut Block,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallMap_8e927<NormalMap, const kArraySize: usize, EqualKey, MapInit, T, U> {
    /// When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    /// from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    /// UsingFullMap.
    pub size_: usize,
    pub functor_: MapInit,
    pub array_: [pair<T, U>; kArraySize],
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey)>,
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    base_SmallMap_8e927<NormalMap, kArraySize, EqualKey, MapInit, T, U>
{
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut NormalMap { (&raw const *self as *mut u8).add(16) as *mut NormalMap }
}

pub type SmallMap_bc8d = base_SmallMap_8e927<
    map_string_unique_ptr_Calendar,
    9,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<map_string_unique_ptr_Calendar>,
    string,
    unique_ptr_Calendar,
>;

pub type SmallMap_abde = base_SmallMap_8e927<
    map_string_41f4,
    9,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<map_string_41f4>,
    string,
    unique_ptr_DateTimePatternGenerator,
>;

pub type SmallMap_6129 = base_SmallMap_8e927<
    map_string_7210,
    9,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<map_string_7210>,
    string,
    unique_ptr_SimpleDateFormat,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_fb36 = base_SmallMap_8e927<
    map_string_CapturedOperation,
    4,
    select_equal_key_equal_key<map_string_CapturedOperation>,
    SmallMapDefaultInit<map_string_CapturedOperation>,
    string,
    TestInstance_CapturedOperation,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_3b85 = base_SmallMap_8e927<
    map_usize_MoveOnlyType_usize,
    4,
    select_equal_key_equal_key<map_usize_MoveOnlyType_usize>,
    SmallMapDefaultInit<map_usize_MoveOnlyType_usize>,
    usize,
    MoveOnlyType<usize>,
>;

pub type SmallMap_7063 = base_SmallMap_8e927<
    map_Isolate_ptr_HeadAndTail,
    4,
    select_equal_key_equal_key<map_Isolate_ptr_HeadAndTail>,
    SmallMapDefaultInit<map_Isolate_ptr_HeadAndTail>,
    *mut Isolate,
    FutexWaitList_HeadAndTail,
>;

pub type SmallMap_map_OpIndex_OpIndex_4_equal_key =
    base_SmallMap_9134b<select_equal_key_equal_key<map_OpIndex_OpIndex>, OpIndex>;

pub type SmallMap_e939 = base_SmallMap_8e927<
    map_void_ptr_HeadAndTail,
    16,
    select_equal_key_equal_key<map_void_ptr_HeadAndTail>,
    SmallMapDefaultInit<map_void_ptr_HeadAndTail>,
    *mut rt::c_void,
    FutexWaitList_HeadAndTail,
>;

pub type SmallMap_a279 = base_SmallMap_d1e8f<
    unordered_map_i32_i32,
    4,
    __Cr_equal_to_7c429<i32>,
    SmallMapDefaultInit<unordered_map_i32_i32>,
    i32,
>;

pub type SmallMap_16a0 = base_SmallMap_c3a61<
    unordered_map_string_i32,
    4,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<unordered_map_string_i32>,
    16,
    string,
    i32,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_2dbe =
    base_SmallMap_d1e8f<unordered_map_add_item, 4, __Cr_equal_to_7c429<i32>, unordered_map_add_item_initializer, i32>;

#[cfg(feature = "unittests")]
pub type SmallMap_1524 = base_SmallMap_d1e8f<
    unordered_map_add_item,
    4,
    __Cr_equal_to_7c429<i32>,
    Option<unsafe fn(*mut unordered_map_add_item)>,
    i32,
>;

pub type SmallMap_c691 = base_SmallMap_c3a61<
    ZoneMap_MoveKey_Dummy,
    16,
    __Cr_equal_to_7c429<MoveKey>,
    ZoneMapInit<ZoneMap_MoveKey_Dummy>,
    48,
    MoveKey,
    MoveOptimizer_MigrateMoves_Dummy,
>;

pub type SmallMap_efe5 = base_SmallMap_8e927<
    ZoneMap_MoveKey_usize,
    16,
    __Cr_equal_to_7c429<MoveKey>,
    ZoneMapInit<ZoneMap_MoveKey_usize>,
    MoveKey,
    usize,
>;

pub type SmallMap_aef9 = base_SmallMap_c3a61<
    ZoneMap_TopLevelLiveRange_ptr_Dummy,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_TopLevelLiveRange_ptr_Dummy>,
    32,
    *mut TopLevelLiveRange,
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
>;

pub type SmallMap_b8ea = base_SmallMap_8e927<
    ZoneMap_f56d,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_f56d>,
    *mut TopLevelLiveRange,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote,
>;

pub type SmallMap_4241 = base_SmallMap_c3a61<
    ZoneMap_TopLevelLiveRange_ptr_i32,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_TopLevelLiveRange_ptr_i32>,
    32,
    *mut TopLevelLiveRange,
    i32,
>;

pub const kUsingFullMapSentinel: usize = usize::MAX;

impl<EqualKey: Copy, T: Copy> base_SmallMap_9134b<EqualKey, T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed::<SmallMapDefaultInit<__Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>>>(
            ),
            pad_9: [0; 7],
            array_: rt::room::<[pair<T, T>; 4]>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> SmallMap_iterator<
        __Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>,
        4,
        EqualKey,
        SmallMapDefaultInit<__Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>>,
        T,
        T,
        __map_iterator<
            __tree_iterator<__value_type<T, T>, *mut __Cr___tree_node_51565<__value_type<T, T>, pair<T, T>>>,
        >,
    > {
        if Self::UsingFullMap(this) {
            SmallMap_iterator::<
                __Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<__Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<
                    __tree_iterator<__value_type<T, T>, *mut __Cr___tree_node_51565<__value_type<T, T>, pair<T, T>>>,
                >,
            >::base_new_T_c4bef(__Cr_map_a2b55::<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>::begin::<
                __Cr___tree_node_51565<__value_type<T, T>, pair<T, T>>,
            >((*this).map_()))
        } else {
            SmallMap_iterator::<
                __Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<__Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<
                    __tree_iterator<__value_type<T, T>, *mut __Cr___tree_node_51565<__value_type<T, T>, pair<T, T>>>,
                >,
            >::base_new_T_19fff(&raw mut (*this).array_ as *mut pair<T, T>)
        }
    }

    #[inline]
    pub unsafe fn end(
        this: *mut Self,
    ) -> SmallMap_iterator<
        __Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>,
        4,
        EqualKey,
        SmallMapDefaultInit<__Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>>,
        T,
        T,
        __map_iterator<
            __tree_iterator<__value_type<T, T>, *mut __Cr___tree_node_51565<__value_type<T, T>, pair<T, T>>>,
        >,
    > {
        if Self::UsingFullMap(this) {
            SmallMap_iterator::<
                __Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<__Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<
                    __tree_iterator<__value_type<T, T>, *mut __Cr___tree_node_51565<__value_type<T, T>, pair<T, T>>>,
                >,
            >::base_new_T_c4bef(__Cr_map_a2b55::<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>::end::<
                __Cr___tree_node_51565<__value_type<T, T>, pair<T, T>>,
            >((*this).map_()))
        } else {
            SmallMap_iterator::<
                __Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>,
                4,
                EqualKey,
                SmallMapDefaultInit<__Cr_map_a2b55<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>>,
                T,
                T,
                __map_iterator<
                    __tree_iterator<__value_type<T, T>, *mut __Cr___tree_node_51565<__value_type<T, T>, pair<T, T>>>,
                >,
            >::base_new_T_19fff((&raw mut (*this).array_ as *mut pair<T, T>).add((*this).size_))
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) {
            __Cr_map_a2b55::<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>::size((*this).map_())
        } else {
            (*this).size_
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            __Cr_map_a2b55::<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>::empty((*this).map_())
        } else {
            (*this).size_ == 0
        }
    }

    /// Returns true if we have fallen back to using the underlying map
    /// representation.
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == kUsingFullMapSentinel }

    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            __Cr_map_a2b55::<T, T, __Cr_less_755af<T>, allocator<pair<T, T>>>::__Cr_dtor_d26fd((*this).map_());
        }
    }
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, T: Copy>
    base_SmallMap_d1e8f<NormalMap, kArraySize, EqualKey, SmallMapDefaultInit<NormalMap>, T>
{
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed::<SmallMapDefaultInit<NormalMap>>(),
            map_: rt::room::<NormalMap>(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, T: Copy, U: Copy>
    base_SmallMap_c3a61<NormalMap, kArraySize, EqualKey, SmallMapDefaultInit<NormalMap>, 16, T, U>
{
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = 0; }
}

impl<T: Copy, U: Copy, const kArraySize: usize, EqualKey: Copy>
    base_SmallMap_8e927<
        __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
        kArraySize,
        EqualKey,
        SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
        T,
        U,
    >
{
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = 0; }

    #[inline]
    pub unsafe fn base_end_fbda3(
        this: *mut Self,
    ) -> SmallMap_iterator<
        __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
        kArraySize,
        EqualKey,
        SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
        T,
        U,
        __map_iterator<
            __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
        >,
    > {
        if Self::UsingFullMap(this) {
            SmallMap_iterator::<
                __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
                kArraySize,
                EqualKey,
                SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_c4bef(__Cr_map_a2b55::<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>::end::<
                __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
            >((*this).map_()))
        } else {
            SmallMap_iterator::<
                __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
                kArraySize,
                EqualKey,
                SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_19fff((&raw mut (*this).array_ as *mut pair<T, U>).add((*this).size_))
        }
    }

    #[inline]
    pub unsafe fn base_size_const_3e44b(this: *const Self) -> usize {
        if Self::UsingFullMap(this) {
            __Cr_map_a2b55::<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>::size((*this).map_())
        } else {
            (*this).size_
        }
    }
}

impl<T: Copy, U: Copy>
    base_SmallMap_8e927<
        __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
        4,
        select_equal_key_equal_key<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
        T,
        U,
    >
{
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed::<SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>>(
            ),
            array_: rt::room::<[pair<T, U>; 4]>(),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl<MapInit: Copy> base_SmallMap_d1e8f<unordered_map_add_item, 4, __Cr_equal_to_7c429<i32>, MapInit, i32> {
    #[inline]
    pub unsafe fn new_T(functor: MapInit) -> Self {
        Self { size_: 0, functor_: functor, map_: rt::room!(unordered_map_add_item), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn base_dtor_d3b21(this: *mut Self) { Self::base_Destroy_dcf55(this); }

    #[inline]
    pub unsafe fn base_find_i32_ref_const_59805(
        this: *const Self,
        key: *const i32,
    ) -> SmallMap_const_iterator<
        unordered_map_add_item,
        4,
        __Cr_equal_to_7c429<i32>,
        MapInit,
        i32,
        i32,
        __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
    > {
        let compare = rt::room!(__Cr_equal_to_7c429<i32>);
        if Self::UsingFullMap(this) {
            return SmallMap_const_iterator::<
                unordered_map_add_item,
                4,
                __Cr_equal_to_7c429<i32>,
                MapInit,
                i32,
                i32,
                __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
            >::base_new_T_e878b(unordered_map_i32_i32::__Cr_find_i32_ref_const_65ce9(
                Self::map_const(this) as *const unordered_map_i32_i32,
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.__Cr_call_T_T_const_d51b9((*((*this).array_() as *const pair<i32, i32>).add(i)).first, *key) {
                return SmallMap_const_iterator::<
                    unordered_map_add_item,
                    4,
                    __Cr_equal_to_7c429<i32>,
                    MapInit,
                    i32,
                    i32,
                    __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
                >::base_new_T_2ab5f(((*this).array_() as *const pair<i32, i32>).add(i));
            }
        }
        SmallMap_const_iterator::<
            unordered_map_add_item,
            4,
            __Cr_equal_to_7c429<i32>,
            MapInit,
            i32,
            i32,
            __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
        >::base_new_T_2ab5f(((*this).array_() as *const pair<i32, i32>).add((*this).size_))
    }

    #[inline]
    pub unsafe fn base_end_const_f7e17(
        this: *const Self,
    ) -> SmallMap_const_iterator<
        unordered_map_add_item,
        4,
        __Cr_equal_to_7c429<i32>,
        MapInit,
        i32,
        i32,
        __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
    > {
        if Self::UsingFullMap(this) {
            SmallMap_const_iterator::<
                unordered_map_add_item,
                4,
                __Cr_equal_to_7c429<i32>,
                MapInit,
                i32,
                i32,
                __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
            >::base_new_T_e878b(unordered_map_i32_i32::end_const(
                &raw const (*this).map_ as *const unordered_map_i32_i32,
            ))
        } else {
            SmallMap_const_iterator::<
                unordered_map_add_item,
                4,
                __Cr_equal_to_7c429<i32>,
                MapInit,
                i32,
                i32,
                __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
            >::base_new_T_2ab5f(((*this).array_() as *const pair<i32, i32>).add((*this).size_))
        }
    }

    #[inline]
    pub unsafe fn count(this: *const Self, key: *const i32) -> usize {
        (if SmallMap_const_iterator::<
            unordered_map_add_item,
            4,
            __Cr_equal_to_7c429<i32>,
            MapInit,
            i32,
            i32,
            __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
        >::base_op_eq_const_iterator_ref_const_e43b9(
            &Self::base_find_i32_ref_const_59805(this, key),
            &Self::base_end_const_f7e17(this),
        ) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn base_size_const_deb35(this: *const Self) -> usize {
        if Self::UsingFullMap(this) {
            unordered_map_i32_i32::size(&raw const (*this).map_ as *const unordered_map_i32_i32)
        } else {
            (*this).size_
        }
    }

    #[inline]
    pub unsafe fn base_empty_const_26417(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            unordered_map_i32_i32::empty(&raw const (*this).map_ as *const unordered_map_i32_i32)
        } else {
            (*this).size_ == 0
        }
    }

    #[inline]
    pub unsafe fn base_Destroy_dcf55(this: *mut Self) {
        if Self::UsingFullMap(this) {
            unordered_map_add_item::dtor(&raw mut (*this).map_);
        }
    }
}

impl<T: Copy, U: Copy, const N: usize>
    base_SmallMap_c3a61<
        internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
        16,
        __Cr_equal_to_7c429<T>,
        ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
        N,
        T,
        U,
    >
{
    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, functor: ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>) {
        (*this).size_ = 0;
        (*this).functor_ = functor;
    }

    #[inline]
    pub unsafe fn base_dtor_9489d(this: *mut Self) { Self::base_Destroy_c4455(this); }

    #[inline]
    pub unsafe fn base_begin_fc31d(
        this: *mut Self,
    ) -> SmallMap_iterator<
        internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
        16,
        __Cr_equal_to_7c429<T>,
        ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
        T,
        U,
        __map_iterator<
            __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
        >,
    > {
        if Self::UsingFullMap(this) {
            SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_c4bef(__Cr_map_70abd::<
                T,
                U,
                __Cr_less_755af<T>,
                __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
            >::begin((*this).map_()
                as *mut __Cr_map_70abd<
                    T,
                    U,
                    __Cr_less_755af<T>,
                    __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
                >))
        } else {
            SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_19fff((*this).array_() as *mut pair<T, U>)
        }
    }

    #[inline]
    pub unsafe fn base_end_0742d(
        this: *mut Self,
    ) -> SmallMap_iterator<
        internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
        16,
        __Cr_equal_to_7c429<T>,
        ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
        T,
        U,
        __map_iterator<
            __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
        >,
    > {
        if Self::UsingFullMap(this) {
            SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_c4bef(__Cr_map_70abd::<
                T,
                U,
                __Cr_less_755af<T>,
                __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
            >::end((*this).map_()
                as *mut __Cr_map_70abd<
                    T,
                    U,
                    __Cr_less_755af<T>,
                    __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
                >))
        } else {
            SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_19fff(((*this).array_() as *mut pair<T, U>).add((*this).size_))
        }
    }

    /// Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn base_erase_iterator_ref_968f3(
        this: *mut Self,
        position: *const SmallMap_iterator<
            internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
            16,
            __Cr_equal_to_7c429<T>,
            ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
            T,
            U,
            __map_iterator<
                __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
            >,
        >,
    ) -> SmallMap_iterator<
        internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
        16,
        __Cr_equal_to_7c429<T>,
        ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
        T,
        U,
        __map_iterator<
            __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
        >,
    > {
        if Self::UsingFullMap(this) {
            return SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_c4bef(__Cr_map_70abd::<
                T,
                U,
                __Cr_less_755af<T>,
                __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
            >::erase(
                (*this).map_()
                    as *mut __Cr_map_70abd<
                        T,
                        U,
                        __Cr_less_755af<T>,
                        __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
                    >,
                (*position).map_iter_,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter_, (*this).array_() as *const pair<T, U>) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            rt::new_at(
                ((*this).array_() as *mut pair<T, U>).add(i),
                *((*this).array_() as *mut pair<T, U>).add((*this).size_),
            );
            return SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, __Cr_less_755af<T>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_19fff(((*this).array_() as *mut pair<T, U>).add(i));
        }
        Self::base_end_0742d(this)
    }

    #[inline]
    pub unsafe fn base_Destroy_c4455(this: *mut Self) {
        if Self::UsingFullMap(this) {
            internal_ZoneMap_b5bd3::<T, U, __Cr_less_755af<T>>::dtor((*this).map_());
        }
    }
}

impl<T: Copy, U: Copy, V: Copy>
    base_SmallMap_8e927<
        internal_ZoneMap_b5bd3<T, U, V>,
        16,
        __Cr_equal_to_7c429<T>,
        ZoneMapInit<internal_ZoneMap_b5bd3<T, U, V>>,
        T,
        U,
    >
{
    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, functor: ZoneMapInit<internal_ZoneMap_b5bd3<T, U, V>>) {
        (*this).size_ = 0;
        (*this).functor_ = functor;
    }

    #[inline]
    pub unsafe fn base_dtor_adf25(this: *mut Self) { Self::base_Destroy_4c2fd(this); }

    #[inline]
    pub unsafe fn base_begin_0637f(
        this: *mut Self,
    ) -> SmallMap_iterator<
        internal_ZoneMap_b5bd3<T, U, V>,
        16,
        __Cr_equal_to_7c429<T>,
        ZoneMapInit<internal_ZoneMap_b5bd3<T, U, V>>,
        T,
        U,
        __map_iterator<
            __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
        >,
    > {
        if Self::UsingFullMap(this) {
            SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, V>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, V>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_c4bef(__Cr_map_70abd::<
                T,
                U,
                V,
                __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
            >::begin(
                (*this).map_() as *mut __Cr_map_70abd<T, U, V, __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>
            ))
        } else {
            SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, V>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, V>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_19fff(&raw mut (*this).array_ as *mut pair<T, U>)
        }
    }

    #[inline]
    pub unsafe fn base_end_df363(
        this: *mut Self,
    ) -> SmallMap_iterator<
        internal_ZoneMap_b5bd3<T, U, V>,
        16,
        __Cr_equal_to_7c429<T>,
        ZoneMapInit<internal_ZoneMap_b5bd3<T, U, V>>,
        T,
        U,
        __map_iterator<
            __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
        >,
    > {
        if Self::UsingFullMap(this) {
            SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, V>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, V>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_c4bef(__Cr_map_70abd::<
                T,
                U,
                V,
                __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
            >::end(
                (*this).map_() as *mut __Cr_map_70abd<T, U, V, __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>
            ))
        } else {
            SmallMap_iterator::<
                internal_ZoneMap_b5bd3<T, U, V>,
                16,
                __Cr_equal_to_7c429<T>,
                ZoneMapInit<internal_ZoneMap_b5bd3<T, U, V>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_19fff((&raw mut (*this).array_ as *mut pair<T, U>).add((*this).size_))
        }
    }

    #[inline]
    pub unsafe fn base_Destroy_4c2fd(this: *mut Self) {
        if Self::UsingFullMap(this) {
            internal_ZoneMap_b5bd3::<T, U, V>::dtor((*this).map_());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_iterator<NormalMap, const kArraySize: usize, EqualKey, MapInit, T, U, V> {
    pub array_iter_: *mut pair<T, U>,
    pub map_iter_: V,
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey, MapInit)>,
}

pub type SmallMap_map_i32_i32_4_equal_to_i32_iterator = SmallMap_iterator<
    map_i32_i32,
    4,
    __Cr_equal_to_7c429<i32>,
    SmallMapDefaultInit<map_i32_i32>,
    i32,
    i32,
    __map_iterator<__tree_iterator_730f>,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_38ac_iterator = SmallMap_iterator<
    map_i32_MoveOnlyType_i32,
    2,
    select_equal_key_equal_key<map_i32_MoveOnlyType_i32>,
    SmallMapDefaultInit<map_i32_MoveOnlyType_i32>,
    i32,
    MoveOnlyType<i32>,
    __map_iterator<__tree_iterator_5447>,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_map_i32_Block_ptr_8_equal_key_iterator = SmallMap_iterator<
    map_i32_Block_ptr,
    8,
    select_equal_key_equal_key<map_i32_Block_ptr>,
    SmallMapDefaultInit<map_i32_Block_ptr>,
    i32,
    *mut Block,
    __map_iterator<__tree_iterator_00d9>,
>;

pub type SmallMap_bc8d_iterator = SmallMap_iterator<
    map_string_unique_ptr_Calendar,
    9,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<map_string_unique_ptr_Calendar>,
    string,
    unique_ptr_Calendar,
    __map_iterator<__tree_iterator_678a>,
>;

pub type SmallMap_abde_iterator = SmallMap_iterator<
    map_string_41f4,
    9,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<map_string_41f4>,
    string,
    unique_ptr_DateTimePatternGenerator,
    __map_iterator<__tree_iterator_f541>,
>;

pub type SmallMap_6129_iterator = SmallMap_iterator<
    map_string_7210,
    9,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<map_string_7210>,
    string,
    unique_ptr_SimpleDateFormat,
    __map_iterator<__tree_iterator_7c45>,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_fb36_iterator = SmallMap_iterator<
    map_string_CapturedOperation,
    4,
    select_equal_key_equal_key<map_string_CapturedOperation>,
    SmallMapDefaultInit<map_string_CapturedOperation>,
    string,
    TestInstance_CapturedOperation,
    __map_iterator<__tree_iterator_03f3>,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_3b85_iterator = SmallMap_iterator<
    map_usize_MoveOnlyType_usize,
    4,
    select_equal_key_equal_key<map_usize_MoveOnlyType_usize>,
    SmallMapDefaultInit<map_usize_MoveOnlyType_usize>,
    usize,
    MoveOnlyType<usize>,
    __map_iterator<__tree_iterator_ae44>,
>;

pub type SmallMap_7063_iterator = SmallMap_iterator<
    map_Isolate_ptr_HeadAndTail,
    4,
    select_equal_key_equal_key<map_Isolate_ptr_HeadAndTail>,
    SmallMapDefaultInit<map_Isolate_ptr_HeadAndTail>,
    *mut Isolate,
    FutexWaitList_HeadAndTail,
    __map_iterator<__tree_iterator_317c>,
>;

pub type SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator = SmallMap_iterator<
    map_OpIndex_OpIndex,
    4,
    select_equal_key_equal_key<map_OpIndex_OpIndex>,
    SmallMapDefaultInit<map_OpIndex_OpIndex>,
    OpIndex,
    OpIndex,
    __map_iterator<__tree_iterator_3734>,
>;

pub type SmallMap_e939_iterator = SmallMap_iterator<
    map_void_ptr_HeadAndTail,
    16,
    select_equal_key_equal_key<map_void_ptr_HeadAndTail>,
    SmallMapDefaultInit<map_void_ptr_HeadAndTail>,
    *mut rt::c_void,
    FutexWaitList_HeadAndTail,
    __map_iterator<__tree_iterator_b17b>,
>;

pub type SmallMap_a279_iterator = SmallMap_iterator<
    unordered_map_i32_i32,
    4,
    __Cr_equal_to_7c429<i32>,
    SmallMapDefaultInit<unordered_map_i32_i32>,
    i32,
    i32,
    __hash_map_iterator<__hash_iterator<*mut __hash_node_54df>>,
>;

pub type SmallMap_16a0_iterator = SmallMap_iterator<
    unordered_map_string_i32,
    4,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<unordered_map_string_i32>,
    string,
    i32,
    __hash_map_iterator<__hash_iterator<*mut __hash_node_7495>>,
>;

pub type SmallMap_c691_iterator = SmallMap_iterator<
    ZoneMap_MoveKey_Dummy,
    16,
    __Cr_equal_to_7c429<MoveKey>,
    ZoneMapInit<ZoneMap_MoveKey_Dummy>,
    MoveKey,
    MoveOptimizer_MigrateMoves_Dummy,
    __map_iterator<__tree_iterator_e836>,
>;

pub type SmallMap_efe5_iterator = SmallMap_iterator<
    ZoneMap_MoveKey_usize,
    16,
    __Cr_equal_to_7c429<MoveKey>,
    ZoneMapInit<ZoneMap_MoveKey_usize>,
    MoveKey,
    usize,
    __map_iterator<__tree_iterator_2e03>,
>;

pub type SmallMap_aef9_iterator = SmallMap_iterator<
    ZoneMap_TopLevelLiveRange_ptr_Dummy,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_TopLevelLiveRange_ptr_Dummy>,
    *mut TopLevelLiveRange,
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    __map_iterator<__tree_iterator_d060>,
>;

pub type SmallMap_b8ea_iterator = SmallMap_iterator<
    ZoneMap_f56d,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_f56d>,
    *mut TopLevelLiveRange,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote,
    __map_iterator<__tree_iterator_1ac4>,
>;

pub type SmallMap_4241_iterator = SmallMap_iterator<
    ZoneMap_TopLevelLiveRange_ptr_i32,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_TopLevelLiveRange_ptr_i32>,
    *mut TopLevelLiveRange,
    i32,
    __map_iterator<__tree_iterator_6c58>,
>;

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMap_iterator<
        NormalMap,
        kArraySize,
        EqualKey,
        MapInit,
        T,
        U,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    >
{
    #[inline(always)]
    pub unsafe fn base_op_inc_20aad(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }

    #[inline(always)]
    pub unsafe fn base_op_eq_iterator_ref_const_965ef(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && __Cr_op_eq_T_T_414b9::<T, U, V>((*this).map_iter_, other.map_iter_)
        }
    }

    #[inline(always)]
    pub unsafe fn base_new_T_19fff(init: *mut pair<T, U>) -> Self {
        Self {
            array_iter_: init,
            map_iter_: __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy>
    SmallMap_iterator<
        __Cr_unordered_map_1adad<T, i32, U, __Cr_equal_to_7c429<T>>,
        4,
        __Cr_equal_to_7c429<T>,
        SmallMapDefaultInit<__Cr_unordered_map_1adad<T, i32, U, __Cr_equal_to_7c429<T>>>,
        T,
        i32,
        __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>>>,
    >
{
    #[inline(always)]
    pub unsafe fn base_op_inc_05b81(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>>>::op_inc(
                &raw mut (*this).map_iter_,
            );
        }
        this
    }

    #[inline(always)]
    pub unsafe fn base_op_arrow_const_81631(self) -> *mut pair<T, i32> {
        if !self.array_iter_.is_null() { self.array_iter_ } else { self.map_iter_.op_arrow() }
    }

    #[inline(always)]
    pub unsafe fn base_op_eq_iterator_ref_const_0f9bf(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && __Cr_op_eq_T_T_95895::<T, i32>((*this).map_iter_, other.map_iter_)
        }
    }

    #[inline(always)]
    pub unsafe fn base_new_T_edb6b(init: *mut pair<T, i32>) -> Self {
        Self {
            array_iter_: init,
            map_iter_:
                __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>>>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    SmallMap_iterator<
        NormalMap,
        kArraySize,
        EqualKey,
        MapInit,
        T,
        U,
        __map_iterator<
            __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
        >,
    >
{
    #[inline(always)]
    pub unsafe fn base_op_arrow_const_945fd(this: *const Self) -> *mut pair<T, U> {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator::<
                __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
            >::__Cr_op_arrow_const_f7497(&raw const (*this).map_iter_)
        }
    }

    #[inline(always)]
    pub unsafe fn base_op_deref_const_335bd(this: *const Self) -> *mut pair<T, U> {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator::<
                __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
            >::__Cr_op_deref_const_c8ca7(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator {
    #[inline(always)]
    pub unsafe fn base_op_deref_const_76471(this: *const Self) -> *mut pair<OpIndex, OpIndex> {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator::<__tree_iterator_3734>::__Cr_op_deref_const_a5d6b(&raw const (*this).map_iter_)
        }
    }
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMap_iterator<NormalMap, kArraySize, EqualKey, MapInit, T, U, V>
{
    #[inline(always)]
    pub unsafe fn base_new_T_c4bef(init: V) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair<T, U>>(), map_iter_: init, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_const_iterator<NormalMap, const kArraySize: usize, EqualKey, MapInit, T, U, V> {
    pub array_iter_: *const pair<T, U>,
    pub map_iter_: V,
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey, MapInit)>,
}

#[cfg(feature = "unittests")]
pub type SmallMap_fb36_const_iterator = SmallMap_const_iterator<
    map_string_CapturedOperation,
    4,
    select_equal_key_equal_key<map_string_CapturedOperation>,
    SmallMapDefaultInit<map_string_CapturedOperation>,
    string,
    TestInstance_CapturedOperation,
    __map_const_iterator<__tree_const_iterator_d3b5>,
>;

pub type SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator = SmallMap_const_iterator<
    map_OpIndex_OpIndex,
    4,
    select_equal_key_equal_key<map_OpIndex_OpIndex>,
    SmallMapDefaultInit<map_OpIndex_OpIndex>,
    OpIndex,
    OpIndex,
    __map_const_iterator<__tree_const_iterator_9e79>,
>;

pub type SmallMap_a279_const_iterator = SmallMap_const_iterator<
    unordered_map_i32_i32,
    4,
    __Cr_equal_to_7c429<i32>,
    SmallMapDefaultInit<unordered_map_i32_i32>,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
>;

pub type SmallMap_16a0_const_iterator = SmallMap_const_iterator<
    unordered_map_string_i32,
    4,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<unordered_map_string_i32>,
    string,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_7495>>,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_2dbe_const_iterator = SmallMap_const_iterator<
    unordered_map_add_item,
    4,
    __Cr_equal_to_7c429<i32>,
    unordered_map_add_item_initializer,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_1524_const_iterator = SmallMap_const_iterator<
    unordered_map_add_item,
    4,
    __Cr_equal_to_7c429<i32>,
    Option<unsafe fn(*mut unordered_map_add_item)>,
    i32,
    i32,
    __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_54df>>,
>;

pub type SmallMap_4241_const_iterator = SmallMap_const_iterator<
    ZoneMap_TopLevelLiveRange_ptr_i32,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_TopLevelLiveRange_ptr_i32>,
    *mut TopLevelLiveRange,
    i32,
    __map_const_iterator<__tree_const_iterator_e1c7>,
>;

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMap_const_iterator<
        NormalMap,
        kArraySize,
        EqualKey,
        MapInit,
        T,
        U,
        __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    >
{
    #[inline(always)]
    pub unsafe fn base_op_inc_c565b(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::op_inc(
                &raw mut (*this).map_iter_,
            );
        }
        this
    }

    #[inline(always)]
    pub unsafe fn base_op_eq_const_iterator_ref_const_181a5(this: *const Self, other: *const Self) -> bool {
        if !(*this).array_iter_.is_null() {
            return (*this).array_iter_ == (*other).array_iter_;
        }
        (*other).array_iter_.is_null() && __Cr_op_eq_T_T_70eaf::<T, U, V>((*this).map_iter_, (*other).map_iter_)
    }

    #[inline(always)]
    pub unsafe fn base_new_T_007fd(init: *const pair<T, U>) -> Self {
        Self {
            array_iter_: init,
            map_iter_: __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
    #[inline(always)]
    pub unsafe fn base_op_deref_const_4b696(this: *const Self) -> *const pair<OpIndex, OpIndex> {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_const_iterator::<__tree_const_iterator_9e79>::__Cr_op_deref_const_cfabb(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_4241_const_iterator {
    #[inline(always)]
    pub unsafe fn base_op_deref_const_466d4(this: *const Self) -> *const pair<*mut TopLevelLiveRange, i32> {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_const_iterator::<__tree_const_iterator_e1c7>::__Cr_op_deref_const_ff0ab(&raw const (*this).map_iter_)
        }
    }
}

impl<NormalMap: Copy, T: Copy, MapInit: Copy>
    SmallMap_const_iterator<
        NormalMap,
        4,
        __Cr_equal_to_7c429<T>,
        MapInit,
        T,
        i32,
        __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>>>,
    >
{
    #[inline(always)]
    pub unsafe fn base_op_eq_const_iterator_ref_const_e43b9(this: *const Self, other: *const Self) -> bool {
        if !(*this).array_iter_.is_null() {
            return (*this).array_iter_ == (*other).array_iter_;
        }
        (*other).array_iter_.is_null() && __Cr_op_eq_T_T_7a4cb::<T, i32>((*this).map_iter_, (*other).map_iter_)
    }

    #[inline(always)]
    pub unsafe fn base_new_T_2ab5f(init: *const pair<T, i32>) -> Self {
        Self {
            array_iter_: init,
            map_iter_: __hash_map_const_iterator::<
                __hash_const_iterator<*mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>>,
            >::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy, V: Copy>
    SmallMap_const_iterator<NormalMap, kArraySize, EqualKey, MapInit, T, U, V>
{
    #[inline(always)]
    pub unsafe fn base_new_T_e878b(init: V) -> Self {
        Self { array_iter_: std::ptr::null::<pair<T, U>>(), map_iter_: init, _of: std::marker::PhantomData }
    }
}

impl<T: Copy>
    base_SmallMap_8e927<
        __Cr_map_a2b55<
            string,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr_less_755af<string>,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
        9,
        __Cr_equal_to_7c429<string>,
        SmallMapDefaultInit<
            __Cr_map_a2b55<
                string,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr_less_755af<string>,
                allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
            >,
        >,
        string,
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    >
{
    #[inline]
    pub unsafe fn find_string_ref(
        this: *mut Self,
        key: *const string,
    ) -> SmallMap_iterator<
        __Cr_map_a2b55<
            string,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr_less_755af<string>,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
        9,
        __Cr_equal_to_7c429<string>,
        SmallMapDefaultInit<
            __Cr_map_a2b55<
                string,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr_less_755af<string>,
                allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
            >,
        >,
        string,
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __map_iterator<
            __tree_iterator<
                __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
    > {
        let compare = rt::room!(__Cr_equal_to_7c429<string>);
        if Self::UsingFullMap(this) {
            return SmallMap_iterator::<
                __Cr_map_a2b55<
                    string,
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    __Cr_less_755af<string>,
                    allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
                >,
                9,
                __Cr_equal_to_7c429<string>,
                SmallMapDefaultInit<
                    __Cr_map_a2b55<
                        string,
                        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                        __Cr_less_755af<string>,
                        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
                    >,
                >,
                string,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __map_iterator<
                    __tree_iterator<
                        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        >,
                    >,
                >,
            >::base_new_T_c4bef(__Cr_map_a2b55::<
                string,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr_less_755af<string>,
                allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
            >::__Cr_find_string_ref_ad113(Self::map(this), key));
        }
        for i in 0..(*this).size_ {
            if compare.call_string_ref(
                &raw const (*(&raw mut (*this).array_
                    as *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>)
                    .add(i))
                .first,
                key,
            ) {
                return SmallMap_iterator::<
                    __Cr_map_a2b55<
                        string,
                        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                        __Cr_less_755af<string>,
                        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
                    >,
                    9,
                    __Cr_equal_to_7c429<string>,
                    SmallMapDefaultInit<
                        __Cr_map_a2b55<
                            string,
                            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                            __Cr_less_755af<string>,
                            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
                        >,
                    >,
                    string,
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                            *mut __Cr___tree_node_c55ed<
                                __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                            >,
                        >,
                    >,
                >::base_new_T_19fff(
                    (&raw mut (*this).array_
                        as *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>)
                        .add(i),
                );
            }
        }
        SmallMap_iterator::<
            __Cr_map_a2b55<
                string,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr_less_755af<string>,
                allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
            >,
            9,
            __Cr_equal_to_7c429<string>,
            SmallMapDefaultInit<
                __Cr_map_a2b55<
                    string,
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    __Cr_less_755af<string>,
                    allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
                >,
            >,
            string,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __map_iterator<
                __tree_iterator<
                    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    >,
                >,
            >,
        >::base_new_T_19fff(
            (&raw mut (*this).array_ as *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>)
                .add((*this).size_),
        )
    }
}

impl<T: Copy, const kArraySize: usize>
    base_SmallMap_8e927<
        __Cr_map_a2b55<
            *mut T,
            FutexWaitList_HeadAndTail,
            __Cr_less_755af<*mut T>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
        kArraySize,
        select_equal_key_equal_key<
            __Cr_map_a2b55<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >,
        >,
        SmallMapDefaultInit<
            __Cr_map_a2b55<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >,
        >,
        *mut T,
        FutexWaitList_HeadAndTail,
    >
{
    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        key: *const *mut T,
    ) -> SmallMap_iterator<
        __Cr_map_a2b55<
            *mut T,
            FutexWaitList_HeadAndTail,
            __Cr_less_755af<*mut T>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
        kArraySize,
        select_equal_key_equal_key<
            __Cr_map_a2b55<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >,
        >,
        SmallMapDefaultInit<
            __Cr_map_a2b55<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >,
        >,
        *mut T,
        FutexWaitList_HeadAndTail,
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, FutexWaitList_HeadAndTail>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    pair<*mut T, FutexWaitList_HeadAndTail>,
                >,
            >,
        >,
    > {
        let mut compare = rt::room::<
            select_equal_key_equal_key<
                __Cr_map_a2b55<
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __Cr_less_755af<*mut T>,
                    allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                >,
            >,
        >();
        if Self::UsingFullMap(this) {
            return SmallMap_iterator::<
                __Cr_map_a2b55<
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __Cr_less_755af<*mut T>,
                    allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                >,
                kArraySize,
                select_equal_key_equal_key<
                    __Cr_map_a2b55<
                        *mut T,
                        FutexWaitList_HeadAndTail,
                        __Cr_less_755af<*mut T>,
                        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                    >,
                >,
                SmallMapDefaultInit<
                    __Cr_map_a2b55<
                        *mut T,
                        FutexWaitList_HeadAndTail,
                        __Cr_less_755af<*mut T>,
                        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                    >,
                >,
                *mut T,
                FutexWaitList_HeadAndTail,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut T, FutexWaitList_HeadAndTail>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<*mut T, FutexWaitList_HeadAndTail>,
                            pair<*mut T, FutexWaitList_HeadAndTail>,
                        >,
                    >,
                >,
            >::base_new_T_c4bef(__Cr_map_a2b55::<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >::__Cr_find_T_395df(Self::map(this), key));
        }
        for i in 0..(*this).size_ {
            if select_equal_key_equal_key::<
                __Cr_map_a2b55<
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __Cr_less_755af<*mut T>,
                    allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                >,
            >::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair<*mut T, FutexWaitList_HeadAndTail>).add(i)).first,
                *key,
            ) {
                return SmallMap_iterator::<
                    __Cr_map_a2b55<
                        *mut T,
                        FutexWaitList_HeadAndTail,
                        __Cr_less_755af<*mut T>,
                        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                    >,
                    kArraySize,
                    select_equal_key_equal_key<
                        __Cr_map_a2b55<
                            *mut T,
                            FutexWaitList_HeadAndTail,
                            __Cr_less_755af<*mut T>,
                            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                        >,
                    >,
                    SmallMapDefaultInit<
                        __Cr_map_a2b55<
                            *mut T,
                            FutexWaitList_HeadAndTail,
                            __Cr_less_755af<*mut T>,
                            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                        >,
                    >,
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut T, FutexWaitList_HeadAndTail>,
                            *mut __Cr___tree_node_c55ed<
                                __value_type<*mut T, FutexWaitList_HeadAndTail>,
                                pair<*mut T, FutexWaitList_HeadAndTail>,
                            >,
                        >,
                    >,
                >::base_new_T_19fff(
                    (&raw mut (*this).array_ as *mut pair<*mut T, FutexWaitList_HeadAndTail>).add(i)
                );
            }
        }
        SmallMap_iterator::<
            __Cr_map_a2b55<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >,
            kArraySize,
            select_equal_key_equal_key<
                __Cr_map_a2b55<
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __Cr_less_755af<*mut T>,
                    allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                >,
            >,
            SmallMapDefaultInit<
                __Cr_map_a2b55<
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __Cr_less_755af<*mut T>,
                    allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                >,
            >,
            *mut T,
            FutexWaitList_HeadAndTail,
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<*mut T, FutexWaitList_HeadAndTail>,
                        pair<*mut T, FutexWaitList_HeadAndTail>,
                    >,
                >,
            >,
        >::base_new_T_19fff(
            (&raw mut (*this).array_ as *mut pair<*mut T, FutexWaitList_HeadAndTail>).add((*this).size_),
        )
    }

    #[inline]
    pub unsafe fn base_erase_iterator_ref_04807(
        this: *mut Self,
        position: *const SmallMap_iterator<
            __Cr_map_a2b55<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >,
            kArraySize,
            select_equal_key_equal_key<
                __Cr_map_a2b55<
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __Cr_less_755af<*mut T>,
                    allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                >,
            >,
            SmallMapDefaultInit<
                __Cr_map_a2b55<
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __Cr_less_755af<*mut T>,
                    allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                >,
            >,
            *mut T,
            FutexWaitList_HeadAndTail,
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<*mut T, FutexWaitList_HeadAndTail>,
                        pair<*mut T, FutexWaitList_HeadAndTail>,
                    >,
                >,
            >,
        >,
    ) -> SmallMap_iterator<
        __Cr_map_a2b55<
            *mut T,
            FutexWaitList_HeadAndTail,
            __Cr_less_755af<*mut T>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
        kArraySize,
        select_equal_key_equal_key<
            __Cr_map_a2b55<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >,
        >,
        SmallMapDefaultInit<
            __Cr_map_a2b55<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >,
        >,
        *mut T,
        FutexWaitList_HeadAndTail,
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, FutexWaitList_HeadAndTail>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    pair<*mut T, FutexWaitList_HeadAndTail>,
                >,
            >,
        >,
    > {
        if Self::UsingFullMap(this) {
            return SmallMap_iterator::<
                __Cr_map_a2b55<
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __Cr_less_755af<*mut T>,
                    allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                >,
                kArraySize,
                select_equal_key_equal_key<
                    __Cr_map_a2b55<
                        *mut T,
                        FutexWaitList_HeadAndTail,
                        __Cr_less_755af<*mut T>,
                        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                    >,
                >,
                SmallMapDefaultInit<
                    __Cr_map_a2b55<
                        *mut T,
                        FutexWaitList_HeadAndTail,
                        __Cr_less_755af<*mut T>,
                        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                    >,
                >,
                *mut T,
                FutexWaitList_HeadAndTail,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut T, FutexWaitList_HeadAndTail>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<*mut T, FutexWaitList_HeadAndTail>,
                            pair<*mut T, FutexWaitList_HeadAndTail>,
                        >,
                    >,
                >,
            >::base_new_T_c4bef(__Cr_map_a2b55::<
                *mut T,
                FutexWaitList_HeadAndTail,
                __Cr_less_755af<*mut T>,
                allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
            >::__Cr_erase_T_e90f1::<
                __Cr___tree_node_c55ed<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    pair<*mut T, FutexWaitList_HeadAndTail>,
                >,
            >((*this).map_(), (*position).map_iter_));
        }
        let i = rt::ptr_diff(
            (*position).array_iter_,
            &raw mut (*this).array_ as *const pair<*mut T, FutexWaitList_HeadAndTail>,
        ) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            rt::new_at(
                (&raw mut (*this).array_ as *mut pair<*mut T, FutexWaitList_HeadAndTail>).add(i),
                *(&raw mut (*this).array_ as *mut pair<*mut T, FutexWaitList_HeadAndTail>).add((*this).size_),
            );
            return SmallMap_iterator::<
                __Cr_map_a2b55<
                    *mut T,
                    FutexWaitList_HeadAndTail,
                    __Cr_less_755af<*mut T>,
                    allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                >,
                kArraySize,
                select_equal_key_equal_key<
                    __Cr_map_a2b55<
                        *mut T,
                        FutexWaitList_HeadAndTail,
                        __Cr_less_755af<*mut T>,
                        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                    >,
                >,
                SmallMapDefaultInit<
                    __Cr_map_a2b55<
                        *mut T,
                        FutexWaitList_HeadAndTail,
                        __Cr_less_755af<*mut T>,
                        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
                    >,
                >,
                *mut T,
                FutexWaitList_HeadAndTail,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut T, FutexWaitList_HeadAndTail>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<*mut T, FutexWaitList_HeadAndTail>,
                            pair<*mut T, FutexWaitList_HeadAndTail>,
                        >,
                    >,
                >,
            >::base_new_T_19fff(
                (&raw mut (*this).array_ as *mut pair<*mut T, FutexWaitList_HeadAndTail>).add(i)
            );
        }
        Self::base_end_fbda3(this)
    }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn find_MoveKey_ref(this: *mut Self, key: *const MoveKey) -> SmallMap_c691_iterator {
        let compare = rt::room!(__Cr_equal_to_7c429<MoveKey>);
        if Self::UsingFullMap(this) {
            return SmallMap_c691_iterator::base_new_T_c4bef(map_MoveKey_Dummy_d057::find_MoveKey_ref(
                Self::map(this) as *mut map_MoveKey_Dummy_d057,
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.call_MoveKey_ref(
                &raw const (*((*this).array_() as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add(i)).first,
                key,
            ) {
                return SmallMap_c691_iterator::base_new_T_19fff(
                    ((*this).array_() as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add(i),
                );
            }
        }
        SmallMap_c691_iterator::base_new_T_19fff(
            ((*this).array_() as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add((*this).size_),
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace_MoveKey_ref_Dummy(
        this: *mut Self,
        args: *mut MoveKey,
        args_2: *mut MoveOptimizer_MigrateMoves_Dummy,
    ) -> pair<SmallMap_c691_iterator, bool> {
        let compare = rt::room!(__Cr_equal_to_7c429<MoveKey>);
        if Self::UsingFullMap(this) {
            let ret_ = map_MoveKey_Dummy_d057::emplace_MoveKey_ref_Dummy(
                (*this).map_() as *mut map_MoveKey_Dummy_d057,
                args,
                args_2,
            );
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_c691_iterator, bool>(
                SmallMap_c691_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::<MoveKey, MoveOptimizer_MigrateMoves_Dummy>::__Cr_new_T_T_155_a811d(*args, *args_2);
        for i in 0..(*this).size_ {
            if compare.call_MoveKey_ref(
                &raw const (*((*this).array_() as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add(i)).first,
                &raw const x.first,
            ) {
                return __Cr_make_pair_T_T_525_9be21::<SmallMap_c691_iterator, bool>(
                    SmallMap_c691_iterator::base_new_T_19fff(
                        ((*this).array_() as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::base_ConvertToRealMap_99811(this); // Invalidates all iterators!
            let ret_ = map_MoveKey_Dummy_d057::__Cr_emplace_T_1185_f36c1(
                (*this).map_() as *mut map_MoveKey_Dummy_d057,
                &raw mut x,
            );
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_c691_iterator, bool>(
                SmallMap_c691_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array_() as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add((*this).size_), x);
        __Cr_make_pair_T_T_525_9be21::<SmallMap_c691_iterator, bool>(
            SmallMap_c691_iterator::base_new_T_19fff(
                ((*this).array_() as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add({
                    let v_2 = (*this).size_;
                    (*this).size_ = v_2.wrapping_add(1);
                    v_2
                }),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn base_empty_const_ed267(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            map_MoveKey_Dummy_d057::empty((*this).map_() as *const map_MoveKey_Dummy_d057)
        } else {
            (*this).size_ == 0
        }
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_99811(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp, SmallMap_c691_ConvertToRealMap_Storage);
        SmallMap_c691_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add(i),
                *((*this).array_() as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_MoveKey_Dummy_d057::__Cr_insert_T_786c9(
                (*this).map_() as *mut map_MoveKey_Dummy_d057,
                (&raw mut (*temp).array as *mut pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>).add(i),
            );
        }
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn find_MoveKey_ref(this: *mut Self, key: *const MoveKey) -> SmallMap_efe5_iterator {
        let compare = rt::room!(__Cr_equal_to_7c429<MoveKey>);
        if Self::UsingFullMap(this) {
            return SmallMap_efe5_iterator::base_new_T_c4bef(map_MoveKey_usize_5ca7::find_MoveKey_ref(
                Self::map(this) as *mut map_MoveKey_usize_5ca7,
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.call_MoveKey_ref(
                &raw const (*(&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add(i)).first,
                key,
            ) {
                return SmallMap_efe5_iterator::base_new_T_19fff(
                    (&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add(i),
                );
            }
        }
        SmallMap_efe5_iterator::base_new_T_19fff(
            (&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add((*this).size_),
        )
    }

    #[inline]
    pub unsafe fn emplace_MoveKey_ref_i32(
        this: *mut Self,
        args: *mut MoveKey,
        args_2: *mut i32,
    ) -> pair<SmallMap_efe5_iterator, bool> {
        let compare = rt::room!(__Cr_equal_to_7c429<MoveKey>);
        if Self::UsingFullMap(this) {
            let ret_ = map_MoveKey_usize_5ca7::emplace_MoveKey_ref_i32(
                (*this).map_() as *mut map_MoveKey_usize_5ca7,
                args,
                args_2,
            );
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_efe5_iterator, bool>(
                SmallMap_efe5_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::<MoveKey, usize>::__Cr_new_T_i32_ref_155_2f429(*args, *args_2);
        for i in 0..(*this).size_ {
            if compare.call_MoveKey_ref(
                &raw const (*(&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add(i)).first,
                &raw const x.first,
            ) {
                return __Cr_make_pair_T_T_525_9be21::<SmallMap_efe5_iterator, bool>(
                    SmallMap_efe5_iterator::base_new_T_19fff(
                        (&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::base_ConvertToRealMap_5b1d0(this); // Invalidates all iterators!
            let ret_ = map_MoveKey_usize_5ca7::__Cr_emplace_T_1185_f36c1(
                (*this).map_() as *mut map_MoveKey_usize_5ca7,
                &raw mut x,
            );
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_efe5_iterator, bool>(
                SmallMap_efe5_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        rt::new_at((&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add((*this).size_), x);
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_T_T_525_9be21::<SmallMap_efe5_iterator, bool>(
            SmallMap_efe5_iterator::base_new_T_19fff((&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add(v_2)),
            true,
        )
    }

    #[inline]
    pub unsafe fn base_erase_iterator_ref_39d1c(
        this: *mut Self,
        position: *const SmallMap_efe5_iterator,
    ) -> SmallMap_efe5_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_efe5_iterator::base_new_T_c4bef(map_MoveKey_usize_5ca7::erase(
                (*this).map_() as *mut map_MoveKey_usize_5ca7,
                (*position).map_iter_,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter_, &raw mut (*this).array_ as *const pair<MoveKey, usize>) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            rt::new_at(
                (&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add(i),
                *(&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add((*this).size_),
            );
            return SmallMap_efe5_iterator::base_new_T_19fff(
                (&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add(i),
            );
        }
        Self::base_end_df363(this)
    }

    #[inline]
    pub unsafe fn base_size_const_a991d(this: *const Self) -> usize {
        if Self::UsingFullMap(this) {
            map_MoveKey_usize_5ca7::size((*this).map_() as *const map_MoveKey_usize_5ca7)
        } else {
            (*this).size_
        }
    }

    #[inline]
    pub unsafe fn base_empty_const_97cb3(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            map_MoveKey_usize_5ca7::empty((*this).map_() as *const map_MoveKey_usize_5ca7)
        } else {
            (*this).size_ == 0
        }
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_5b1d0(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp, SmallMap_efe5_ConvertToRealMap_Storage);
        SmallMap_efe5_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<MoveKey, usize>).add(i),
                *(&raw mut (*this).array_ as *mut pair<MoveKey, usize>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_MoveKey_usize_5ca7::__Cr_insert_T_786c9(
                (*this).map_() as *mut map_MoveKey_usize_5ca7,
                (&raw mut (*temp).array as *mut pair<MoveKey, usize>).add(i),
            );
        }
    }
}

impl<T: Copy>
    base_SmallMap_c3a61<
        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>,
        16,
        __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
        ZoneMapInit<internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>>,
        32,
        *mut TopLevelLiveRange,
        T,
    >
{
    #[inline]
    pub unsafe fn find_TopLevelLiveRange_ptr_ref(
        this: *mut Self,
        key: *const *mut TopLevelLiveRange,
    ) -> SmallMap_iterator<
        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>,
        16,
        __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
        ZoneMapInit<internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>>,
        *mut TopLevelLiveRange,
        T,
        __map_iterator<
            __tree_iterator<
                __value_type<*mut TopLevelLiveRange, T>,
                *mut __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
            >,
        >,
    > {
        let compare = rt::room!(__Cr_equal_to_7c429<*mut TopLevelLiveRange>);
        if Self::UsingFullMap(this) {
            return SmallMap_iterator::<
                internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>,
                16,
                __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                ZoneMapInit<internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>>,
                *mut TopLevelLiveRange,
                T,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut TopLevelLiveRange, T>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<*mut TopLevelLiveRange, T>,
                            pair<*mut TopLevelLiveRange, T>,
                        >,
                    >,
                >,
            >::base_new_T_c4bef(__Cr_map_70abd::<
                *mut TopLevelLiveRange,
                T,
                __Cr_less_755af<*mut TopLevelLiveRange>,
                __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
            >::find(
                Self::map(this)
                    as *mut __Cr_map_70abd<
                        *mut TopLevelLiveRange,
                        T,
                        __Cr_less_755af<*mut TopLevelLiveRange>,
                        __Cr___tree_node_c55ed<
                            __value_type<*mut TopLevelLiveRange, T>,
                            pair<*mut TopLevelLiveRange, T>,
                        >,
                    >,
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.__Cr_call_T_T_const_5f213(
                (*((*this).array_() as *mut pair<*mut TopLevelLiveRange, T>).add(i)).first,
                *key,
            ) {
                return SmallMap_iterator::<
                    internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    16,
                    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                    ZoneMapInit<
                        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    >,
                    *mut TopLevelLiveRange,
                    T,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, T>,
                            *mut __Cr___tree_node_c55ed<
                                __value_type<*mut TopLevelLiveRange, T>,
                                pair<*mut TopLevelLiveRange, T>,
                            >,
                        >,
                    >,
                >::base_new_T_19fff(
                    ((*this).array_() as *mut pair<*mut TopLevelLiveRange, T>).add(i)
                );
            }
        }
        SmallMap_iterator::<
            internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>,
            16,
            __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
            ZoneMapInit<internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>>,
            *mut TopLevelLiveRange,
            T,
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut TopLevelLiveRange, T>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<*mut TopLevelLiveRange, T>,
                        pair<*mut TopLevelLiveRange, T>,
                    >,
                >,
            >,
        >::base_new_T_19fff(((*this).array_() as *mut pair<*mut TopLevelLiveRange, T>).add((*this).size_))
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_6a12f(this: *mut Self)
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
                >,
            >,
            __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
        >: rt::Destroy,
    {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::local!(
            temp,
            SmallMap_ConvertToRealMap_Storage<
                internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>,
                16,
                __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                ZoneMapInit<internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>>,
                *mut TopLevelLiveRange,
                T,
            >
        );
        SmallMap_ConvertToRealMap_Storage::<
            internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>,
            16,
            __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
            ZoneMapInit<internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, T, __Cr_less_755af<*mut TopLevelLiveRange>>>,
            *mut TopLevelLiveRange,
            T,
        >::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<*mut TopLevelLiveRange, T>).add(i),
                *((*this).array_() as *mut pair<*mut TopLevelLiveRange, T>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            __Cr_map_70abd::<
                *mut TopLevelLiveRange,
                T,
                __Cr_less_755af<*mut TopLevelLiveRange>,
                __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, T>, pair<*mut TopLevelLiveRange, T>>,
            >::__Cr_insert_T_4f065(
                (*this).map_()
                    as *mut __Cr_map_70abd<
                        *mut TopLevelLiveRange,
                        T,
                        __Cr_less_755af<*mut TopLevelLiveRange>,
                        __Cr___tree_node_c55ed<
                            __value_type<*mut TopLevelLiveRange, T>,
                            pair<*mut TopLevelLiveRange, T>,
                        >,
                    >,
                (&raw mut (*temp).array as *mut pair<*mut TopLevelLiveRange, T>).add(i),
            );
        }
    }
}

impl SmallMap_bc8d {
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn base_op_index_string_ref_c56c9(this: *mut Self, key: *const string) -> *mut unique_ptr_Calendar {
        let compare = rt::room!(__Cr_equal_to_7c429<string>);
        if Self::UsingFullMap(this) {
            return map_string_unique_ptr_Calendar::__Cr_op_index_string_ref_26663((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if compare.call_string_ref(
                &raw const (*(&raw mut (*this).array_ as *mut pair<string, unique_ptr_Calendar>).add(index)).first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair<string, unique_ptr_Calendar>).add(index))
                    .second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 9 {
            Self::base_ConvertToRealMap_6a3f2(this);
            return map_string_unique_ptr_Calendar::__Cr_op_index_string_ref_26663((*this).map_(), key);
        }
        {
            rt::temp!(t_2, unique_ptr_Calendar);
            let p_1 = (&raw mut (*this).array_ as *mut pair<string, unique_ptr_Calendar>).add((*this).size_);
            *t_2.p() = unique_ptr_Calendar::new_157();
            pair::<string, unique_ptr_Calendar>::__Cr_ctor_string_ref_T_155_98837(p_1, key, t_2.live());
        }
        let v_3 = (*this).size_;
        (*this).size_ = v_3.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair<string, unique_ptr_Calendar>).add(v_3)).second
    }

    #[inline]
    pub unsafe fn base_clear_46de7(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_string_unique_ptr_Calendar::__Cr_dtor_592bb((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair::<string, unique_ptr_Calendar>::__Cr_dtor_6cda5(
                    (&raw mut (*this).array_ as *mut pair<string, unique_ptr_Calendar>).add(i),
                );
                i = i.wrapping_add(1);
            }
        }
        (*this).size_ = 0;
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_6a3f2(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp, SmallMap_bc8d_ConvertToRealMap_Storage);
        SmallMap_bc8d_ConvertToRealMap_Storage::ctor(temp);
        let _temp = rt::guard(temp);
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            pair::<string, unique_ptr_Calendar>::__Cr_ctor_T_06c59(
                (&raw mut (*temp).array as *mut pair<string, unique_ptr_Calendar>).add(i),
                (&raw mut (*this).array_ as *mut pair<string, unique_ptr_Calendar>).add(i),
            );
            pair::<string, unique_ptr_Calendar>::__Cr_dtor_6cda5(
                (&raw mut (*this).array_ as *mut pair<string, unique_ptr_Calendar>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..9usize {
            map_string_unique_ptr_Calendar::__Cr_insert_T_bd097(
                (*this).map_(),
                (&raw mut (*temp).array as *mut pair<string, unique_ptr_Calendar>).add(i),
            );
            pair::<string, unique_ptr_Calendar>::__Cr_dtor_6cda5(
                (&raw mut (*temp).array as *mut pair<string, unique_ptr_Calendar>).add(i),
            );
        }
    }
}

impl SmallMap_abde {
    #[inline]
    pub unsafe fn base_op_index_string_ref_8d712(
        this: *mut Self,
        key: *const string,
    ) -> *mut unique_ptr_DateTimePatternGenerator {
        let compare = rt::room!(__Cr_equal_to_7c429<string>);
        if Self::UsingFullMap(this) {
            return map_string_41f4::__Cr_op_index_string_ref_26663((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if compare.call_string_ref(
                &raw const (*(&raw mut (*this).array_ as *mut pair<string, unique_ptr_DateTimePatternGenerator>)
                    .add(index))
                .first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair<string, unique_ptr_DateTimePatternGenerator>)
                    .add(index))
                .second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 9 {
            Self::base_ConvertToRealMap_84dc8(this);
            return map_string_41f4::__Cr_op_index_string_ref_26663((*this).map_(), key);
        }
        {
            rt::temp!(t_2, unique_ptr_DateTimePatternGenerator);
            let p_1 =
                (&raw mut (*this).array_ as *mut pair<string, unique_ptr_DateTimePatternGenerator>).add((*this).size_);
            *t_2.p() = unique_ptr_DateTimePatternGenerator::new_157();
            pair::<string, unique_ptr_DateTimePatternGenerator>::__Cr_ctor_string_ref_T_155_98837(p_1, key, t_2.live());
        }
        let v_3 = (*this).size_;
        (*this).size_ = v_3.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair<string, unique_ptr_DateTimePatternGenerator>).add(v_3)).second
    }

    #[inline]
    pub unsafe fn base_clear_de15f(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_string_41f4::__Cr_dtor_0c69e((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair::<string, unique_ptr_DateTimePatternGenerator>::__Cr_dtor_18611(
                    (&raw mut (*this).array_ as *mut pair<string, unique_ptr_DateTimePatternGenerator>).add(i),
                );
                i = i.wrapping_add(1);
            }
        }
        (*this).size_ = 0;
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_84dc8(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp, SmallMap_abde_ConvertToRealMap_Storage);
        SmallMap_abde_ConvertToRealMap_Storage::ctor(temp);
        let _temp = rt::guard(temp);
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            pair::<string, unique_ptr_DateTimePatternGenerator>::__Cr_ctor_T_06c59(
                (&raw mut (*temp).array as *mut pair<string, unique_ptr_DateTimePatternGenerator>).add(i),
                (&raw mut (*this).array_ as *mut pair<string, unique_ptr_DateTimePatternGenerator>).add(i),
            );
            pair::<string, unique_ptr_DateTimePatternGenerator>::__Cr_dtor_18611(
                (&raw mut (*this).array_ as *mut pair<string, unique_ptr_DateTimePatternGenerator>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..9usize {
            map_string_41f4::__Cr_insert_T_bd097(
                (*this).map_(),
                (&raw mut (*temp).array as *mut pair<string, unique_ptr_DateTimePatternGenerator>).add(i),
            );
            pair::<string, unique_ptr_DateTimePatternGenerator>::__Cr_dtor_18611(
                (&raw mut (*temp).array as *mut pair<string, unique_ptr_DateTimePatternGenerator>).add(i),
            );
        }
    }
}

impl SmallMap_6129 {
    #[inline]
    pub unsafe fn base_op_index_string_ref_af1d7(
        this: *mut Self,
        key: *const string,
    ) -> *mut unique_ptr_SimpleDateFormat {
        let compare = rt::room!(__Cr_equal_to_7c429<string>);
        if Self::UsingFullMap(this) {
            return map_string_7210::__Cr_op_index_string_ref_26663((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if compare.call_string_ref(
                &raw const (*(&raw mut (*this).array_ as *mut pair<string, unique_ptr_SimpleDateFormat>).add(index))
                    .first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair<string, unique_ptr_SimpleDateFormat>)
                    .add(index))
                .second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 9 {
            Self::base_ConvertToRealMap_d66df(this);
            return map_string_7210::__Cr_op_index_string_ref_26663((*this).map_(), key);
        }
        {
            rt::temp!(t_2, unique_ptr_SimpleDateFormat);
            let p_1 = (&raw mut (*this).array_ as *mut pair<string, unique_ptr_SimpleDateFormat>).add((*this).size_);
            *t_2.p() = unique_ptr_SimpleDateFormat::new_157();
            pair::<string, unique_ptr_SimpleDateFormat>::__Cr_ctor_string_ref_T_155_98837(p_1, key, t_2.live());
        }
        let v_3 = (*this).size_;
        (*this).size_ = v_3.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair<string, unique_ptr_SimpleDateFormat>).add(v_3)).second
    }

    #[inline]
    pub unsafe fn base_clear_ff1f9(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_string_7210::__Cr_dtor_1d491((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair::<string, unique_ptr_SimpleDateFormat>::__Cr_dtor_8bfc3(
                    (&raw mut (*this).array_ as *mut pair<string, unique_ptr_SimpleDateFormat>).add(i),
                );
                i = i.wrapping_add(1);
            }
        }
        (*this).size_ = 0;
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_d66df(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp, SmallMap_6129_ConvertToRealMap_Storage);
        SmallMap_6129_ConvertToRealMap_Storage::ctor(temp);
        let _temp = rt::guard(temp);
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            pair::<string, unique_ptr_SimpleDateFormat>::__Cr_ctor_T_06c59(
                (&raw mut (*temp).array as *mut pair<string, unique_ptr_SimpleDateFormat>).add(i),
                (&raw mut (*this).array_ as *mut pair<string, unique_ptr_SimpleDateFormat>).add(i),
            );
            pair::<string, unique_ptr_SimpleDateFormat>::__Cr_dtor_8bfc3(
                (&raw mut (*this).array_ as *mut pair<string, unique_ptr_SimpleDateFormat>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..9usize {
            map_string_7210::__Cr_insert_T_bd097(
                (*this).map_(),
                (&raw mut (*temp).array as *mut pair<string, unique_ptr_SimpleDateFormat>).add(i),
            );
            pair::<string, unique_ptr_SimpleDateFormat>::__Cr_dtor_8bfc3(
                (&raw mut (*temp).array as *mut pair<string, unique_ptr_SimpleDateFormat>).add(i),
            );
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn op_index_OpIndex_ref(this: *mut Self, key: *const OpIndex) -> *mut OpIndex {
        let mut compare = rt::room!(select_equal_key_equal_key<map_OpIndex_OpIndex>);
        if Self::UsingFullMap(this) {
            return map_OpIndex_OpIndex::__Cr_op_index_OpIndex_ref_74a7c((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if select_equal_key_equal_key::<map_OpIndex_OpIndex>::call_OpIndex_ref(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair<OpIndex, OpIndex>).add(index)).first,
                *key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair<OpIndex, OpIndex>).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_e06a9(this);
            return map_OpIndex_OpIndex::__Cr_op_index_OpIndex_ref_74a7c((*this).map_(), key);
        }
        rt::new_at(
            (&raw mut (*this).array_ as *mut pair<OpIndex, OpIndex>).add((*this).size_),
            pair::<OpIndex, OpIndex>::__Cr_new_T_T_155_a811d(*key, OpIndex::new()),
        );
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair<OpIndex, OpIndex>).add(v_2)).second
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        x: *const pair<OpIndex, OpIndex>,
    ) -> pair<SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator, bool> {
        let mut compare = rt::room!(select_equal_key_equal_key<map_OpIndex_OpIndex>);
        if Self::UsingFullMap(this) {
            let ret_ = map_OpIndex_OpIndex::__Cr_insert_pair_const_OpIndex_OpIndex_ref_7512b((*this).map_(), x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator, bool>(
                SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if select_equal_key_equal_key::<map_OpIndex_OpIndex>::call_OpIndex_ref(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair<OpIndex, OpIndex>).add(i)).first,
                (*x).first,
            ) {
                return __Cr_make_pair_T_T_525_9be21::<SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator, bool>(
                    SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::base_new_T_19fff(
                        (&raw mut (*this).array_ as *mut pair<OpIndex, OpIndex>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_e06a9(this); // Invalidates all iterators!
            let ret_ = map_OpIndex_OpIndex::__Cr_insert_pair_const_OpIndex_OpIndex_ref_7512b((*this).map_(), x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator, bool>(
                SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        rt::new_at((&raw mut (*this).array_ as *mut pair<OpIndex, OpIndex>).add((*this).size_), *x);
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_T_T_525_9be21::<SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator, bool>(
            SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::base_new_T_19fff(
                (&raw mut (*this).array_ as *mut pair<OpIndex, OpIndex>).add(v_2),
            ),
            true,
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert_iterator(
        this: *mut Self,
        mut f: SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator,
        l: SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator,
    ) {
        while !SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::base_op_eq_iterator_ref_const_965ef(&raw const f, l) {
            Self::insert(
                this,
                SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::base_op_deref_const_76471(&raw const f),
            );
            SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::base_op_inc_20aad(&raw mut f);
        }
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::base_new_T_e878b(
                map_OpIndex_OpIndex::begin_const::<__tree_node_bc6c>((*this).map_()),
            )
        } else {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::base_new_T_007fd(
                &raw const (*this).array_ as *const pair<OpIndex, OpIndex>,
            )
        }
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::base_new_T_e878b(map_OpIndex_OpIndex::end_const::<
                __tree_node_bc6c,
            >((*this).map_()))
        } else {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::base_new_T_007fd(
                (&raw const (*this).array_ as *const pair<OpIndex, OpIndex>).add((*this).size_),
            )
        }
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_e06a9(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_map_OpIndex_OpIndex_4_equal_key_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<OpIndex, OpIndex>).add(i),
                *(&raw mut (*this).array_ as *mut pair<OpIndex, OpIndex>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_OpIndex_OpIndex::__Cr_insert_pair_const_OpIndex_OpIndex_ref_44393(
                (*this).map_(),
                (&raw mut temp.array as *mut pair<OpIndex, OpIndex>).add(i),
            );
        }
    }
}

impl SmallMap_7063 {
    #[inline]
    pub unsafe fn insert_pair_const_Isolate_ptr_HeadAndTail_ref(
        this: *mut Self,
        x: *const pair<*mut Isolate, FutexWaitList_HeadAndTail>,
    ) -> pair<SmallMap_7063_iterator, bool> {
        let mut compare = rt::room!(select_equal_key_equal_key<map_Isolate_ptr_HeadAndTail>);
        if Self::UsingFullMap(this) {
            let ret_ = map_Isolate_ptr_HeadAndTail::__Cr_insert_T_128cf((*this).map_(), x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_7063_iterator, bool>(
                SmallMap_7063_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if select_equal_key_equal_key::<map_Isolate_ptr_HeadAndTail>::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair<*mut Isolate, FutexWaitList_HeadAndTail>).add(i)).first,
                (*x).first,
            ) {
                return __Cr_make_pair_T_T_525_9be21::<SmallMap_7063_iterator, bool>(
                    SmallMap_7063_iterator::base_new_T_19fff(
                        (&raw mut (*this).array_ as *mut pair<*mut Isolate, FutexWaitList_HeadAndTail>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_53ab1(this); // Invalidates all iterators!
            let ret_ = map_Isolate_ptr_HeadAndTail::__Cr_insert_T_128cf((*this).map_(), x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_7063_iterator, bool>(
                SmallMap_7063_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(
            (&raw mut (*this).array_ as *mut pair<*mut Isolate, FutexWaitList_HeadAndTail>).add((*this).size_),
            *x,
        );
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_T_T_525_9be21::<SmallMap_7063_iterator, bool>(
            SmallMap_7063_iterator::base_new_T_19fff(
                (&raw mut (*this).array_ as *mut pair<*mut Isolate, FutexWaitList_HeadAndTail>).add(v_2),
            ),
            true,
        )
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_53ab1(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_7063_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<*mut Isolate, FutexWaitList_HeadAndTail>).add(i),
                *(&raw mut (*this).array_ as *mut pair<*mut Isolate, FutexWaitList_HeadAndTail>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_Isolate_ptr_HeadAndTail::__Cr_insert_T_c66e3(
                (*this).map_(),
                (&raw mut temp.array as *mut pair<*mut Isolate, FutexWaitList_HeadAndTail>).add(i),
            );
        }
    }
}

impl SmallMap_e939 {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        x: *const pair<*mut rt::c_void, FutexWaitList_HeadAndTail>,
    ) -> pair<SmallMap_e939_iterator, bool> {
        let mut compare = rt::room!(select_equal_key_equal_key<map_void_ptr_HeadAndTail>);
        if Self::UsingFullMap(this) {
            let ret_ = map_void_ptr_HeadAndTail::__Cr_insert_T_128cf((*this).map_(), x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_e939_iterator, bool>(
                SmallMap_e939_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if select_equal_key_equal_key::<map_void_ptr_HeadAndTail>::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair<*mut rt::c_void, FutexWaitList_HeadAndTail>).add(i)).first,
                (*x).first,
            ) {
                return __Cr_make_pair_T_T_525_9be21::<SmallMap_e939_iterator, bool>(
                    SmallMap_e939_iterator::base_new_T_19fff(
                        (&raw mut (*this).array_ as *mut pair<*mut rt::c_void, FutexWaitList_HeadAndTail>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::base_ConvertToRealMap_82b68(this); // Invalidates all iterators!
            let ret_ = map_void_ptr_HeadAndTail::__Cr_insert_T_128cf((*this).map_(), x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_e939_iterator, bool>(
                SmallMap_e939_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(
            (&raw mut (*this).array_ as *mut pair<*mut rt::c_void, FutexWaitList_HeadAndTail>).add((*this).size_),
            *x,
        );
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_T_T_525_9be21::<SmallMap_e939_iterator, bool>(
            SmallMap_e939_iterator::base_new_T_19fff(
                (&raw mut (*this).array_ as *mut pair<*mut rt::c_void, FutexWaitList_HeadAndTail>).add(v_2),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn erase_void_ptr_ref(this: *mut Self, key: *const *mut rt::c_void) -> usize {
        let iter = Self::find(this, key);
        if SmallMap_e939_iterator::base_op_eq_iterator_ref_const_965ef(&raw const iter, Self::base_end_fbda3(this)) {
            return 0;
        }
        Self::base_erase_iterator_ref_04807(this, &raw const iter);
        1
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_82b68(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp, SmallMap_e939_ConvertToRealMap_Storage);
        SmallMap_e939_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<*mut rt::c_void, FutexWaitList_HeadAndTail>).add(i),
                *(&raw mut (*this).array_ as *mut pair<*mut rt::c_void, FutexWaitList_HeadAndTail>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_void_ptr_HeadAndTail::__Cr_insert_T_c66e3(
                (*this).map_(),
                (&raw mut (*temp).array as *mut pair<*mut rt::c_void, FutexWaitList_HeadAndTail>).add(i),
            );
        }
    }
}

impl<Args1: Copy>
    base_SmallMap_c3a61<
        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
        16,
        __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
        ZoneMapInit<internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>>,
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
        SmallMap_iterator<
            internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
            16,
            __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
            ZoneMapInit<internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>>,
            *mut TopLevelLiveRange,
            Args1,
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut TopLevelLiveRange, Args1>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<*mut TopLevelLiveRange, Args1>,
                        pair<*mut TopLevelLiveRange, Args1>,
                    >,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __Cr___tree_node_c55ed<
                        __value_type<*mut TopLevelLiveRange, Args1>,
                        pair<*mut TopLevelLiveRange, Args1>,
                    >,
                >,
            >,
            __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, Args1>, pair<*mut TopLevelLiveRange, Args1>>,
        >: rt::Destroy,
    {
        let compare = rt::room!(__Cr_equal_to_7c429<*mut TopLevelLiveRange>);
        if Self::UsingFullMap(this) {
            let ret_ = __Cr_map_70abd::<
                *mut TopLevelLiveRange,
                Args1,
                __Cr_less_755af<*mut TopLevelLiveRange>,
                __Cr___tree_node_c55ed<
                    __value_type<*mut TopLevelLiveRange, Args1>,
                    pair<*mut TopLevelLiveRange, Args1>,
                >,
            >::__Cr_emplace_T_T_1185_2289f::<T, Args1>(
                (*this).map_()
                    as *mut __Cr_map_70abd<
                        *mut TopLevelLiveRange,
                        Args1,
                        __Cr_less_755af<*mut TopLevelLiveRange>,
                        __Cr___tree_node_c55ed<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            pair<*mut TopLevelLiveRange, Args1>,
                        >,
                    >,
                args,
                args_2,
            );
            return __Cr_make_pair_T_T_525_9be21::<
                SmallMap_iterator<
                    internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    16,
                    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                    ZoneMapInit<
                        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    >,
                    *mut TopLevelLiveRange,
                    Args1,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            *mut __Cr___tree_node_c55ed<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                pair<*mut TopLevelLiveRange, Args1>,
                            >,
                        >,
                    >,
                >,
                bool,
            >(
                SmallMap_iterator::<
                    internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    16,
                    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                    ZoneMapInit<
                        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    >,
                    *mut TopLevelLiveRange,
                    Args1,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            *mut __Cr___tree_node_c55ed<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                pair<*mut TopLevelLiveRange, Args1>,
                            >,
                        >,
                    >,
                >::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::<*mut TopLevelLiveRange, Args1>::__Cr_new_T_T_155_a811d(*args, *args_2);
        for i in 0..(*this).size_ {
            if compare.__Cr_call_T_T_const_5f213(
                (*((*this).array_() as *mut pair<*mut TopLevelLiveRange, Args1>).add(i)).first,
                x.first,
            ) {
                return __Cr_make_pair_T_T_525_9be21::<
                    SmallMap_iterator<
                        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                        16,
                        __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                        ZoneMapInit<
                            internal_ZoneMap_b5bd3<
                                *mut TopLevelLiveRange,
                                Args1,
                                __Cr_less_755af<*mut TopLevelLiveRange>,
                            >,
                        >,
                        *mut TopLevelLiveRange,
                        Args1,
                        __map_iterator<
                            __tree_iterator<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                *mut __Cr___tree_node_c55ed<
                                    __value_type<*mut TopLevelLiveRange, Args1>,
                                    pair<*mut TopLevelLiveRange, Args1>,
                                >,
                            >,
                        >,
                    >,
                    bool,
                >(
                    SmallMap_iterator::<
                        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                        16,
                        __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                        ZoneMapInit<
                            internal_ZoneMap_b5bd3<
                                *mut TopLevelLiveRange,
                                Args1,
                                __Cr_less_755af<*mut TopLevelLiveRange>,
                            >,
                        >,
                        *mut TopLevelLiveRange,
                        Args1,
                        __map_iterator<
                            __tree_iterator<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                *mut __Cr___tree_node_c55ed<
                                    __value_type<*mut TopLevelLiveRange, Args1>,
                                    pair<*mut TopLevelLiveRange, Args1>,
                                >,
                            >,
                        >,
                    >::base_new_T_19fff(
                        ((*this).array_() as *mut pair<*mut TopLevelLiveRange, Args1>).add(i)
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::base_ConvertToRealMap_6a12f(this); // Invalidates all iterators!
            let ret_ = __Cr_map_70abd::<
                *mut TopLevelLiveRange,
                Args1,
                __Cr_less_755af<*mut TopLevelLiveRange>,
                __Cr___tree_node_c55ed<
                    __value_type<*mut TopLevelLiveRange, Args1>,
                    pair<*mut TopLevelLiveRange, Args1>,
                >,
            >::__Cr_emplace_T_1185_2e45b(
                (*this).map_()
                    as *mut __Cr_map_70abd<
                        *mut TopLevelLiveRange,
                        Args1,
                        __Cr_less_755af<*mut TopLevelLiveRange>,
                        __Cr___tree_node_c55ed<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            pair<*mut TopLevelLiveRange, Args1>,
                        >,
                    >,
                &raw mut x,
            );
            return __Cr_make_pair_T_T_525_9be21::<
                SmallMap_iterator<
                    internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    16,
                    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                    ZoneMapInit<
                        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    >,
                    *mut TopLevelLiveRange,
                    Args1,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            *mut __Cr___tree_node_c55ed<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                pair<*mut TopLevelLiveRange, Args1>,
                            >,
                        >,
                    >,
                >,
                bool,
            >(
                SmallMap_iterator::<
                    internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    16,
                    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                    ZoneMapInit<
                        internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                    >,
                    *mut TopLevelLiveRange,
                    Args1,
                    __map_iterator<
                        __tree_iterator<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            *mut __Cr___tree_node_c55ed<
                                __value_type<*mut TopLevelLiveRange, Args1>,
                                pair<*mut TopLevelLiveRange, Args1>,
                            >,
                        >,
                    >,
                >::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array_() as *mut pair<*mut TopLevelLiveRange, Args1>).add((*this).size_), x);
        __Cr_make_pair_T_T_525_9be21::<
            SmallMap_iterator<
                internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                16,
                __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                ZoneMapInit<
                    internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                >,
                *mut TopLevelLiveRange,
                Args1,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut TopLevelLiveRange, Args1>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            pair<*mut TopLevelLiveRange, Args1>,
                        >,
                    >,
                >,
            >,
            bool,
        >(
            SmallMap_iterator::<
                internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                16,
                __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
                ZoneMapInit<
                    internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, Args1, __Cr_less_755af<*mut TopLevelLiveRange>>,
                >,
                *mut TopLevelLiveRange,
                Args1,
                __map_iterator<
                    __tree_iterator<
                        __value_type<*mut TopLevelLiveRange, Args1>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<*mut TopLevelLiveRange, Args1>,
                            pair<*mut TopLevelLiveRange, Args1>,
                        >,
                    >,
                >,
            >::base_new_T_19fff(((*this).array_() as *mut pair<*mut TopLevelLiveRange, Args1>).add({
                let v_2 = (*this).size_;
                (*this).size_ = v_2.wrapping_add(1);
                v_2
            })),
            true,
        )
    }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn emplace_f1a1(
        this: *mut Self,
        args: *const *mut TopLevelLiveRange,
        args_2: *mut i32,
    ) -> pair<SmallMap_4241_iterator, bool> {
        let compare = rt::room!(__Cr_equal_to_7c429<*mut TopLevelLiveRange>);
        if Self::UsingFullMap(this) {
            let ret_ = map_44a7::emplace_9c50((*this).map_() as *mut map_44a7, args, args_2);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_4241_iterator, bool>(
                SmallMap_4241_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::<*mut TopLevelLiveRange, i32>::__Cr_new_T_T_155_a811d(*args, *args_2);
        for i in 0..(*this).size_ {
            if compare.__Cr_call_T_T_const_5f213(
                (*((*this).array_() as *mut pair<*mut TopLevelLiveRange, i32>).add(i)).first,
                x.first,
            ) {
                return __Cr_make_pair_T_T_525_9be21::<SmallMap_4241_iterator, bool>(
                    SmallMap_4241_iterator::base_new_T_19fff(
                        ((*this).array_() as *mut pair<*mut TopLevelLiveRange, i32>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::base_ConvertToRealMap_6a12f(this); // Invalidates all iterators!
            let ret_ = map_44a7::__Cr_emplace_T_1185_2e45b((*this).map_() as *mut map_44a7, &raw mut x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_4241_iterator, bool>(
                SmallMap_4241_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array_() as *mut pair<*mut TopLevelLiveRange, i32>).add((*this).size_), x);
        __Cr_make_pair_T_T_525_9be21::<SmallMap_4241_iterator, bool>(
            SmallMap_4241_iterator::base_new_T_19fff(((*this).array_() as *mut pair<*mut TopLevelLiveRange, i32>).add(
                {
                    let v_2 = (*this).size_;
                    (*this).size_ = v_2.wrapping_add(1);
                    v_2
                },
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> SmallMap_4241_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_4241_const_iterator::base_new_T_e878b(map_44a7::begin_const((*this).map_() as *const map_44a7))
        } else {
            SmallMap_4241_const_iterator::base_new_T_007fd((*this).array_() as *const pair<*mut TopLevelLiveRange, i32>)
        }
    }

    #[inline]
    pub unsafe fn base_end_const_6f0b0(this: *const Self) -> SmallMap_4241_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_4241_const_iterator::base_new_T_e878b(map_44a7::end_const((*this).map_() as *const map_44a7))
        } else {
            SmallMap_4241_const_iterator::base_new_T_007fd(
                ((*this).array_() as *const pair<*mut TopLevelLiveRange, i32>).add((*this).size_),
            )
        }
    }
}

impl SmallMap_b8ea {
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn try_emplace_i32(
        this: *mut Self,
        key: *const *mut TopLevelLiveRange,
        args: *mut i32,
    ) -> pair<SmallMap_b8ea_iterator, bool> {
        let compare = rt::room!(__Cr_equal_to_7c429<*mut TopLevelLiveRange>);
        if Self::UsingFullMap(this) {
            let ret_ = map_2ef9::try_emplace_i32_TopLevelLiveRange_ptr_ref((*this).map_() as *mut map_2ef9, key, args);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_b8ea_iterator, bool>(
                SmallMap_b8ea_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if compare.__Cr_call_T_T_const_5f213(
                (*(&raw mut (*this).array_
                    as *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>)
                    .add(i))
                .first,
                *key,
            ) {
                return __Cr_make_pair_T_T_525_9be21::<SmallMap_b8ea_iterator, bool>(
                    SmallMap_b8ea_iterator::base_new_T_19fff(
                        (&raw mut (*this).array_
                            as *mut pair<
                                *mut TopLevelLiveRange,
                                LinearScanAllocator_ComputeStateFromManyPredecessors_Vote,
                            >)
                            .add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::base_ConvertToRealMap_90ebe(this); // Invalidates all iterators!
            let ret_ = map_2ef9::try_emplace_i32_TopLevelLiveRange_ptr_ref((*this).map_() as *mut map_2ef9, key, args);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_b8ea_iterator, bool>(
                SmallMap_b8ea_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        pair::<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>::ctor_TopLevelLiveRange_ptr_ref_i32_0((&raw mut (*this).array_ as *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>).add((*this).size_), *key, *args);
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_T_T_525_9be21::<SmallMap_b8ea_iterator, bool>(
            SmallMap_b8ea_iterator::base_new_T_19fff(
                (&raw mut (*this).array_
                    as *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>)
                    .add(v_2),
            ),
            true,
        )
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_90ebe(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp, SmallMap_b8ea_ConvertToRealMap_Storage);
        SmallMap_b8ea_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array
                    as *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>)
                    .add(i),
                *(&raw mut (*this).array_
                    as *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>)
                    .add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_2ef9::insert_pair_const_TopLevelLiveRange_ptr_Vote_ref(
                (*this).map_() as *mut map_2ef9,
                (&raw mut (*temp).array
                    as *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>)
                    .add(i),
            );
        }
    }
}

impl<T: Copy, U: Copy, const kArraySize: usize>
    base_SmallMap_8e927<
        __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
        kArraySize,
        select_equal_key_equal_key<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
        T,
        U,
    >
{
    #[inline]
    pub unsafe fn base_begin_cb9fb(
        this: *mut Self,
    ) -> SmallMap_iterator<
        __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
        kArraySize,
        select_equal_key_equal_key<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
        SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
        T,
        U,
        __map_iterator<
            __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
        >,
    > {
        if Self::UsingFullMap(this) {
            SmallMap_iterator::<
                __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
                kArraySize,
                select_equal_key_equal_key<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
                SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_c4bef(__Cr_map_a2b55::<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>::begin::<
                __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
            >((*this).map_()))
        } else {
            SmallMap_iterator::<
                __Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>,
                kArraySize,
                select_equal_key_equal_key<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
                SmallMapDefaultInit<__Cr_map_a2b55<T, U, __Cr_less_755af<T>, allocator<pair<T, U>>>>,
                T,
                U,
                __map_iterator<
                    __tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
                >,
            >::base_new_T_19fff(&raw mut (*this).array_ as *mut pair<T, U>)
        }
    }
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy>
    base_SmallMap_d1e8f<NormalMap, kArraySize, EqualKey, MapInit, T>
{
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == kUsingFullMapSentinel }
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, const N: usize, T: Copy, U: Copy>
    base_SmallMap_c3a61<NormalMap, kArraySize, EqualKey, MapInit, N, T, U>
{
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == kUsingFullMapSentinel }

    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut NormalMap {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    base_SmallMap_8e927<NormalMap, kArraySize, EqualKey, MapInit, T, U>
{
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == kUsingFullMapSentinel }

    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut NormalMap {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl<NormalMap: Copy, MapInit: Copy> base_SmallMap_d1e8f<NormalMap, 4, __Cr_equal_to_7c429<i32>, MapInit, i32> {
    #[inline(always)]
    pub unsafe fn map_const(this: *const Self) -> *const NormalMap {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        &raw const (*this).map_
    }
}

/// Storage for the elements in the temporary array. This is intentionally
/// declared as a union to avoid having to default-construct |kArraySize|
/// elements, only to move construct over them in the initial loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_ConvertToRealMap_Storage<NormalMap, const kArraySize: usize, EqualKey, MapInit, T, U> {
    pub array: [pair<T, U>; kArraySize],
    pub _of: std::marker::PhantomData<(NormalMap, EqualKey, MapInit)>,
}

#[cfg(feature = "unittests")]
pub type SmallMap_fb36_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_string_CapturedOperation,
    4,
    select_equal_key_equal_key<map_string_CapturedOperation>,
    SmallMapDefaultInit<map_string_CapturedOperation>,
    string,
    TestInstance_CapturedOperation,
>;

pub type SmallMap_e939_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_void_ptr_HeadAndTail,
    16,
    select_equal_key_equal_key<map_void_ptr_HeadAndTail>,
    SmallMapDefaultInit<map_void_ptr_HeadAndTail>,
    *mut rt::c_void,
    FutexWaitList_HeadAndTail,
>;

pub type SmallMap_7063_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_Isolate_ptr_HeadAndTail,
    4,
    select_equal_key_equal_key<map_Isolate_ptr_HeadAndTail>,
    SmallMapDefaultInit<map_Isolate_ptr_HeadAndTail>,
    *mut Isolate,
    FutexWaitList_HeadAndTail,
>;

pub type SmallMap_4241_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    ZoneMap_TopLevelLiveRange_ptr_i32,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_TopLevelLiveRange_ptr_i32>,
    *mut TopLevelLiveRange,
    i32,
>;

pub type SmallMap_16a0_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    unordered_map_string_i32,
    4,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<unordered_map_string_i32>,
    string,
    i32,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_2dbe_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    unordered_map_add_item,
    4,
    __Cr_equal_to_7c429<i32>,
    unordered_map_add_item_initializer,
    i32,
    i32,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_1524_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    unordered_map_add_item,
    4,
    __Cr_equal_to_7c429<i32>,
    Option<unsafe fn(*mut unordered_map_add_item)>,
    i32,
    i32,
>;

pub type SmallMap_map_i32_i32_4_equal_to_i32_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_i32_i32,
    4,
    __Cr_equal_to_7c429<i32>,
    SmallMapDefaultInit<map_i32_i32>,
    i32,
    i32,
>;

pub type SmallMap_a279_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    unordered_map_i32_i32,
    4,
    __Cr_equal_to_7c429<i32>,
    SmallMapDefaultInit<unordered_map_i32_i32>,
    i32,
    i32,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_3b85_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_usize_MoveOnlyType_usize,
    4,
    select_equal_key_equal_key<map_usize_MoveOnlyType_usize>,
    SmallMapDefaultInit<map_usize_MoveOnlyType_usize>,
    usize,
    MoveOnlyType<usize>,
>;

pub type SmallMap_6129_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_string_7210,
    9,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<map_string_7210>,
    string,
    unique_ptr_SimpleDateFormat,
>;

pub type SmallMap_bc8d_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_string_unique_ptr_Calendar,
    9,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<map_string_unique_ptr_Calendar>,
    string,
    unique_ptr_Calendar,
>;

pub type SmallMap_abde_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_string_41f4,
    9,
    __Cr_equal_to_7c429<string>,
    SmallMapDefaultInit<map_string_41f4>,
    string,
    unique_ptr_DateTimePatternGenerator,
>;

pub type SmallMap_c691_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    ZoneMap_MoveKey_Dummy,
    16,
    __Cr_equal_to_7c429<MoveKey>,
    ZoneMapInit<ZoneMap_MoveKey_Dummy>,
    MoveKey,
    MoveOptimizer_MigrateMoves_Dummy,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_38ac_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_i32_MoveOnlyType_i32,
    2,
    select_equal_key_equal_key<map_i32_MoveOnlyType_i32>,
    SmallMapDefaultInit<map_i32_MoveOnlyType_i32>,
    i32,
    MoveOnlyType<i32>,
>;

#[cfg(feature = "unittests")]
pub type SmallMap_map_i32_Block_ptr_8_equal_key_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_i32_Block_ptr,
    8,
    select_equal_key_equal_key<map_i32_Block_ptr>,
    SmallMapDefaultInit<map_i32_Block_ptr>,
    i32,
    *mut Block,
>;

pub type SmallMap_efe5_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    ZoneMap_MoveKey_usize,
    16,
    __Cr_equal_to_7c429<MoveKey>,
    ZoneMapInit<ZoneMap_MoveKey_usize>,
    MoveKey,
    usize,
>;

pub type SmallMap_b8ea_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    ZoneMap_f56d,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_f56d>,
    *mut TopLevelLiveRange,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote,
>;

pub type SmallMap_map_OpIndex_OpIndex_4_equal_key_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    map_OpIndex_OpIndex,
    4,
    select_equal_key_equal_key<map_OpIndex_OpIndex>,
    SmallMapDefaultInit<map_OpIndex_OpIndex>,
    OpIndex,
    OpIndex,
>;

pub type SmallMap_aef9_ConvertToRealMap_Storage = SmallMap_ConvertToRealMap_Storage<
    ZoneMap_TopLevelLiveRange_ptr_Dummy,
    16,
    __Cr_equal_to_7c429<*mut TopLevelLiveRange>,
    ZoneMapInit<ZoneMap_TopLevelLiveRange_ptr_Dummy>,
    *mut TopLevelLiveRange,
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
>;

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, T: Copy> rt::Destroy
    for SmallMap_ConvertToRealMap_Storage<NormalMap, kArraySize, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SmallMap_ConvertToRealMap_Storage<
            NormalMap,
            kArraySize,
            EqualKey,
            SmallMapDefaultInit<NormalMap>,
            string,
            T,
        >,
    ) {
        SmallMap_ConvertToRealMap_Storage::<NormalMap, kArraySize, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>::dtor(this)
    }
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, MapInit: Copy, T: Copy, U: Copy>
    SmallMap_ConvertToRealMap_Storage<NormalMap, kArraySize, EqualKey, MapInit, T, U>
{
    #[inline]
    pub unsafe fn new() -> Self {
        Self { array: rt::room::<[pair<T, U>; kArraySize]>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl<NormalMap: Copy, const kArraySize: usize, EqualKey: Copy, T: Copy>
    SmallMap_ConvertToRealMap_Storage<NormalMap, kArraySize, EqualKey, SmallMapDefaultInit<NormalMap>, string, T>
{
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
