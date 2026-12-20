// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From src/base/small-map.h

use crate::lib::functional::{equal_to, less};
use crate::lib::hash_table::{HashConstIteratorString, HashNodeI32I32, __hash_const_iterator, __hash_iterator};
use crate::lib::map::{
    MapBlock, MapCapturedOperation, MapI32I32PairAllocator, MapI32MoveOnlyType, MapUsizeMoveOnlyType,
    __map_const_iterator, __map_iterator,
};
use crate::lib::memory::{
    AllocatorUsizeValueTypeTreeNodeUsizeMoveOnlyType, UniquePtrStringValueTypeTreeNodeCapturedOperation, allocator,
};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeConstIteratorStringValueTypeCapturedOperation, TreeIteratorI32I32ValueType, TreeIteratorI32MoveOnlyType,
    TreeNodeBlock, __tree_node, __tree_node_2,
};
use crate::lib::unordered_map::{
    UnorderedMapI32I32PairAllocator, UnorderedMapI32String, __hash_map_const_iterator, __hash_map_iterator, eq,
};
use crate::lib::utility::{
    PairI32ConstI32MoveOnlyType, PairStringBasicStringConstCapturedOperation, PairStringBasicStringConstI32,
    PairUsizeConstUsizeMoveOnlyType, make_pair, pair,
};
use crate::opaque::{ValueTypeI32MoveOnlyType, ValueTypeUsizeMoveOnlyType};
use crate::src::base::logging::{check, check_le};
use crate::src::base::small_map::{
    SmallMapBlock, SmallMapCapturedOperation, SmallMapConstIteratorI32,
    SmallMapConstIteratorStringMapSmallMapDefaultInit, SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit,
    SmallMapConvertToRealMapStorageFn, SmallMapConvertToRealMapStorageI32Less,
    SmallMapConvertToRealMapStorageI32MoveOnlyType, SmallMapConvertToRealMapStorageI32Pair,
    SmallMapConvertToRealMapStorageI8, SmallMapConvertToRealMapStorageString,
    SmallMapConvertToRealMapStorageUnorderedMapAddItemInitializer, SmallMapConvertToRealMapStorageUsize, SmallMapFn,
    SmallMapI32MoveOnlyType, SmallMapI32String, SmallMapIteratorI32, SmallMapIteratorI32Less,
    SmallMapIteratorI32MoveOnlyType, SmallMapIteratorI32Pair, SmallMapIteratorI8, SmallMapIteratorUsize, SmallMapMap,
    SmallMapUnorderedMapAddItemInitializer, SmallMapUsizeMoveOnlyType, SmallMap_2, USING_FULL_MAP_SENTINEL,
    select_equal_key_equal_key,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::test_::unittests::base::smallmap_unittest::{MoveOnlyType, unordered_map_add_item_initializer};
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;

impl select_equal_key_equal_key<MapCapturedOperation> {
    #[inline]
    pub unsafe fn call_string(this: *mut Self, left: *const basic_string<i8>, right: *const basic_string<i8>) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less<basic_string<i8>>);
        !comp.call_string_2(left, right) && !comp.call_string_2(right, left)
    }
}

impl select_equal_key_equal_key<MapUsizeMoveOnlyType> {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self, left: usize, right: usize) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less<usize>);
        !comp.call_usize(left, right) && !comp.call_usize(right, left)
    }
}

impl SmallMapIteratorI32Pair {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self {
            array_iter: std::ptr::null_mut::<pair<i32, i32>>(),
            map_iter: __hash_map_iterator::<__hash_iterator<*mut HashNodeI32I32>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let result = *this;
        Self::inc(this);
        result
    }

    #[inline(always)]
    pub unsafe fn deref_i32(self) -> *mut pair<i32, i32> {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.deref() }
    }

    #[inline(always)]
    pub unsafe fn eq_i32(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter.is_null() {
            (*this).array_iter == other.array_iter
        } else {
            other.array_iter.is_null() && eq::<i32, i32>((*this).map_iter, other.map_iter)
        }
    }
}

impl SmallMapIteratorI32 {
    #[inline(always)]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        if !(*this).array_iter.is_null() {
            (*this).array_iter = (*this).array_iter.sub(1);
        } else {
            __map_iterator::<TreeIteratorI32I32ValueType>::dec(&raw mut (*this).map_iter);
        }
        this
    }
}

impl SmallMapIteratorI8 {
    #[inline(always)]
    pub unsafe fn eq_string(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter.is_null() {
            (*this).array_iter == other.array_iter
        } else {
            other.array_iter.is_null() && eq::<basic_string<i8>, i32>((*this).map_iter, other.map_iter)
        }
    }
}

impl SmallMapConstIteratorI32 {
    /// Non-explicit constructor lets us convert regular iterators to const
    /// iterators.
    #[inline(always)]
    pub unsafe fn new(other: SmallMapIteratorI32Pair) -> Self {
        Self { array_iter: other.array_iter, map_iter: __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeI32I32>>::from___hash_value_type_hash_iterator(other.map_iter), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let result = *this;
        Self::inc(this);
        result
    }

    #[inline(always)]
    pub unsafe fn arrow(self) -> *const pair<i32, i32> {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.arrow() }
    }
}

impl SmallMapConstIteratorStringMapSmallMapDefaultInit {
    #[inline(always)]
    pub unsafe fn arrow(this: *const Self) -> *const PairStringBasicStringConstCapturedOperation {
        if !(*this).array_iter.is_null() {
            (*this).array_iter
        } else {
            __map_const_iterator::<TreeConstIteratorStringValueTypeCapturedOperation>::arrow(
                &raw const (*this).map_iter,
            )
        }
    }
}

impl SmallMap_2<UnorderedMapI32I32PairAllocator> {
    /// Allow copy-constructor and assignment, since STL allows them too.
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, src: *const Self) {
        // size and functor are initted in init_from()
        Self::init_from(this, src);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, src: *const Self) {
        if src == this as *const Self {
            return;
        }
        // This is not optimal. If src and dest are both using the small array, we
        // could skip the teardown and reconstruct. One problem to be resolved is
        // that the value_type itself is pair<const K, V>, and const K is not
        // assignable.
        Self::destroy_i32_2(this);
        Self::init_from(this, src);
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { Self::destroy_i32_2(this); }

    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const i32) -> SmallMapIteratorI32Pair {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return SmallMapIteratorI32Pair::with_init_init(UnorderedMapI32I32PairAllocator::find_i32(
                Self::map(this),
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare.call_5((*((*this).array() as *mut pair<i32, i32>).add(i)).first, *key) {
                return SmallMapIteratorI32Pair::with_init(((*this).array() as *mut pair<i32, i32>).add(i));
            }
        }
        SmallMapIteratorI32Pair::with_init(((*this).array() as *mut pair<i32, i32>).add((*this).size))
    }

    #[inline]
    pub unsafe fn find_const_i32(this: *const Self, key: *const i32) -> SmallMapConstIteratorI32 {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return SmallMapConstIteratorI32::from_init(UnorderedMapI32I32PairAllocator::find_const_i32(
                Self::map_const(this),
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare.call_5((*((*this).array() as *const pair<i32, i32>).add(i)).first, *key) {
                return SmallMapConstIteratorI32::from_pair(((*this).array() as *const pair<i32, i32>).add(i));
            }
        }
        SmallMapConstIteratorI32::from_pair(((*this).array() as *const pair<i32, i32>).add((*this).size))
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn index_i32_unordered_map(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return UnorderedMapI32I32PairAllocator::index_i32(&raw mut (*this).map, key);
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
            Self::convert_to_real_map(this);
            return UnorderedMapI32I32PairAllocator::index_i32(&raw mut (*this).map, key);
        }
        rt::new_at(((*this).array() as *mut pair<i32, i32>).add((*this).size), pair::<i32, i32>::with_u1(*key, 0));
        &raw mut (*((*this).array() as *mut pair<i32, i32>).add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }))
        .second
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert(this: *mut Self, x: *const pair<i32, i32>) -> pair<SmallMapIteratorI32Pair, bool> {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            let ret_ = UnorderedMapI32I32PairAllocator::insert(&raw mut (*this).map, x);
            return make_pair::<SmallMapIteratorI32Pair, bool>(
                SmallMapIteratorI32Pair::with_init_init(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size {
            if compare.call_5((*((*this).array() as *mut pair<i32, i32>).add(i)).first, (*x).first) {
                return make_pair::<SmallMapIteratorI32Pair, bool>(
                    SmallMapIteratorI32Pair::with_init(((*this).array() as *mut pair<i32, i32>).add(i)),
                    false,
                );
            }
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = UnorderedMapI32I32PairAllocator::insert(&raw mut (*this).map, x);
            return make_pair::<SmallMapIteratorI32Pair, bool>(
                SmallMapIteratorI32Pair::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array() as *mut pair<i32, i32>).add((*this).size), *x);
        make_pair::<SmallMapIteratorI32Pair, bool>(
            SmallMapIteratorI32Pair::with_init(((*this).array() as *mut pair<i32, i32>).add({
                let v = (*this).size;
                (*this).size = v.wrapping_add(1);
                v
            })),
            true,
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert_hash_value_type(
        this: *mut Self,
        mut f: __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
        l: __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
    ) {
        while !eq::<i32, i32>(f, l) {
            Self::insert(this, f.deref());
            __hash_map_iterator::<__hash_iterator<*mut HashNodeI32I32>>::inc(&raw mut f);
        }
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> SmallMapConstIteratorI32 {
        if Self::using_full_map(this) {
            SmallMapConstIteratorI32::from_init(UnorderedMapI32I32PairAllocator::begin_const(&raw const (*this).map))
        } else {
            SmallMapConstIteratorI32::from_pair((*this).array() as *const pair<i32, i32>)
        }
    }

    #[inline]
    pub unsafe fn end_const_i32(this: *const Self) -> SmallMapConstIteratorI32 {
        if Self::using_full_map(this) {
            SmallMapConstIteratorI32::from_init(UnorderedMapI32I32PairAllocator::end_const(&raw const (*this).map))
        } else {
            SmallMapConstIteratorI32::from_pair(((*this).array() as *const pair<i32, i32>).add((*this).size))
        }
    }

    #[inline]
    pub unsafe fn empty_i32(this: *const Self) -> bool {
        if Self::using_full_map(this) {
            UnorderedMapI32I32PairAllocator::empty(&raw const (*this).map)
        } else {
            (*this).size == 0
        }
    }

    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut UnorderedMapI32I32PairAllocator {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        &raw mut (*this).map
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMapConvertToRealMapStorageI32Pair::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
                *((*this).array() as *mut pair<i32, i32>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call_unordered_map_ptr(&raw mut (*this).map);
        // Insert elements into it.
        for i in 0..4usize {
            UnorderedMapI32I32PairAllocator::insert_move_i32(
                &raw mut (*this).map,
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
            );
        }
    }

    /// Helpers for constructors and destructors.
    #[inline]
    pub unsafe fn init_from(this: *mut Self, src: *const Self) {
        (*this).size = (*src).size;
        if Self::using_full_map(src) {
            (*this).functor.call_unordered_map_ptr(&raw mut (*this).map);
            UnorderedMapI32I32PairAllocator::assign(&raw mut (*this).map, &raw const (*src).map);
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                rt::new_at(
                    ((*this).array() as *mut pair<i32, i32>).add(i),
                    *((*src).array() as *const pair<i32, i32>).add(i),
                );
                i += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn destroy_i32_2(this: *mut Self) {
        if Self::using_full_map(this) {
            UnorderedMapI32I32PairAllocator::destroy(&raw mut (*this).map);
        }
    }
}

impl SmallMapCapturedOperation {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { Self::destroy_string_2(this); }

    #[inline]
    pub unsafe fn find_string_2(
        this: *const Self,
        key: *const basic_string<i8>,
    ) -> SmallMapConstIteratorStringMapSmallMapDefaultInit {
        let mut compare = rt::room!(select_equal_key_equal_key<MapCapturedOperation>);
        if Self::using_full_map(this) {
            return SmallMapConstIteratorStringMapSmallMapDefaultInit::from_init(MapCapturedOperation::find_const(
                Self::map_const(this),
                key,
            ));
        }
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<MapCapturedOperation>::call_string(
                &raw mut compare,
                &raw const (*(&raw const (*this).array as *const PairStringBasicStringConstCapturedOperation).add(i))
                    .first,
                key,
            ) {
                return SmallMapConstIteratorStringMapSmallMapDefaultInit::from_pair(
                    (&raw const (*this).array as *const PairStringBasicStringConstCapturedOperation).add(i),
                );
            }
        }
        SmallMapConstIteratorStringMapSmallMapDefaultInit::from_pair(
            (&raw const (*this).array as *const PairStringBasicStringConstCapturedOperation).add((*this).size),
        )
    }

    #[inline]
    pub unsafe fn index_string(this: *mut Self, key: *const basic_string<i8>) -> *mut CapturedOperation {
        let mut compare = rt::room!(select_equal_key_equal_key<MapCapturedOperation>);
        if Self::using_full_map(this) {
            return MapCapturedOperation::index((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if select_equal_key_equal_key::<MapCapturedOperation>::call_string(
                &raw mut compare,
                &raw const (*(&raw mut (*this).array as *mut PairStringBasicStringConstCapturedOperation).add(index))
                    .first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array as *mut PairStringBasicStringConstCapturedOperation)
                    .add(index))
                .second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            Self::convert_to_real_map_string(this);
            return MapCapturedOperation::index((*this).map_value(), key);
        }
        {
            rt::temp!(t, CapturedOperation);
            let p = (&raw mut (*this).array as *mut PairStringBasicStringConstCapturedOperation).add((*this).size);
            *t.p() = rt::zeroed!(CapturedOperation);
            CapturedOperation::construct(t.p());
            PairStringBasicStringConstCapturedOperation::construct_with_u1_4::<
                *const basic_string<i8>,
                *mut CapturedOperation,
            >(p, key, t.live());
        }
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array as *mut PairStringBasicStringConstCapturedOperation).add(v)).second
    }

    #[inline(always)]
    pub unsafe fn map_const(this: *const Self) -> *const MapCapturedOperation {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        (*this).map_value()
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map_string(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::object!(temp = SmallMapConvertToRealMapStorageString::construct());
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            PairStringBasicStringConstCapturedOperation::construct_move_string_pair_move_3(
                (&raw mut (*temp).array as *mut PairStringBasicStringConstCapturedOperation).add(i),
                (&raw mut (*this).array as *mut PairStringBasicStringConstCapturedOperation).add(i),
            );
            PairStringBasicStringConstCapturedOperation::destroy_6(
                (&raw mut (*this).array as *mut PairStringBasicStringConstCapturedOperation).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..4usize {
            MapCapturedOperation::insert_string_3::<UniquePtrStringValueTypeTreeNodeCapturedOperation>(
                (*this).map_value(),
                (&raw mut (*temp).array as *mut PairStringBasicStringConstCapturedOperation).add(i),
            );
            PairStringBasicStringConstCapturedOperation::destroy_6(
                (&raw mut (*temp).array as *mut PairStringBasicStringConstCapturedOperation).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_string_2(this: *mut Self) {
        if Self::using_full_map(this) {
            MapCapturedOperation::destroy_3((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                PairStringBasicStringConstCapturedOperation::destroy_6(
                    (&raw mut (*this).array as *mut PairStringBasicStringConstCapturedOperation).add(i),
                );
                i += 1;
            }
        }
    }
}

impl SmallMapI32String {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { Self::destroy_string_2(this); }

    #[inline]
    pub unsafe fn find_string(this: *mut Self, key: *const basic_string<i8>) -> SmallMapIteratorI8 {
        let compare = rt::room!(equal_to<basic_string<i8>>);
        if Self::using_full_map(this) {
            return SmallMapIteratorI8::with_init_init(UnorderedMapI32String::find(Self::map(this), key));
        }
        for i in 0..(*this).size {
            if compare
                .call_string(&raw const (*((*this).array() as *mut PairStringBasicStringConstI32).add(i)).first, key)
            {
                return SmallMapIteratorI8::with_init(((*this).array() as *mut PairStringBasicStringConstI32).add(i));
            }
        }
        SmallMapIteratorI8::with_init(((*this).array() as *mut PairStringBasicStringConstI32).add((*this).size))
    }

    #[inline]
    pub unsafe fn find_string_2(
        this: *const Self,
        key: *const basic_string<i8>,
    ) -> SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit {
        let compare = rt::room!(equal_to<basic_string<i8>>);
        if Self::using_full_map(this) {
            return SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit::from_init(
                UnorderedMapI32String::find_const(Self::map_const(this), key),
            );
        }
        for i in 0..(*this).size {
            if compare
                .call_string(&raw const (*((*this).array() as *const PairStringBasicStringConstI32).add(i)).first, key)
            {
                return SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit::from_pair(
                    ((*this).array() as *const PairStringBasicStringConstI32).add(i),
                );
            }
        }
        SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit::from_pair(
            ((*this).array() as *const PairStringBasicStringConstI32).add((*this).size),
        )
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const basic_string<i8>) -> *mut i32 {
        let compare = rt::room!(equal_to<basic_string<i8>>);
        if Self::using_full_map(this) {
            return UnorderedMapI32String::index((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if compare.call_string(
                &raw const (*((*this).array() as *mut PairStringBasicStringConstI32).add(index)).first,
                key,
            ) {
                return &raw mut (*((*this).array() as *mut PairStringBasicStringConstI32).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            Self::convert_to_real_map_string(this);
            return UnorderedMapI32String::index((*this).map_value(), key);
        }
        PairStringBasicStringConstI32::construct_with_u1_3::<*const basic_string<i8>>(
            ((*this).array() as *mut PairStringBasicStringConstI32).add((*this).size),
            key,
            &mut 0,
        );
        &raw mut (*((*this).array() as *mut PairStringBasicStringConstI32).add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }))
        .second
    }

    #[inline]
    pub unsafe fn begin_string(this: *mut Self) -> SmallMapIteratorI8 {
        if Self::using_full_map(this) {
            SmallMapIteratorI8::with_init_init(UnorderedMapI32String::begin((*this).map_value()))
        } else {
            SmallMapIteratorI8::with_init((*this).array() as *mut PairStringBasicStringConstI32)
        }
    }

    #[inline]
    pub unsafe fn end_string(this: *mut Self) -> SmallMapIteratorI8 {
        if Self::using_full_map(this) {
            SmallMapIteratorI8::with_init_init(UnorderedMapI32String::end((*this).map_value()))
        } else {
            SmallMapIteratorI8::with_init(((*this).array() as *mut PairStringBasicStringConstI32).add((*this).size))
        }
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit {
        if Self::using_full_map(this) {
            SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit::from_init(UnorderedMapI32String::end_const(
                (*this).map_value(),
            ))
        } else {
            SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit::from_pair(
                ((*this).array() as *const PairStringBasicStringConstI32).add((*this).size),
            )
        }
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::using_full_map(this) {
            UnorderedMapI32String::destroy_6((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                PairStringBasicStringConstI32::destroy_4(
                    ((*this).array() as *mut PairStringBasicStringConstI32).add(i),
                );
                i += 1;
            }
        }
        (*this).size = 0;
    }

    /// Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase_string(this: *mut Self, position: *const SmallMapIteratorI8) -> SmallMapIteratorI8 {
        if Self::using_full_map(this) {
            return SmallMapIteratorI8::with_init_init(UnorderedMapI32String::erase(
                (*this).map_value(),
                (*position).map_iter,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter, (*this).array() as *const PairStringBasicStringConstI32) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, (*this).size, c"i <= size_");
        PairStringBasicStringConstI32::destroy_4(((*this).array() as *mut PairStringBasicStringConstI32).add(i));
        (*this).size = (*this).size.wrapping_sub(1);
        if i != (*this).size {
            PairStringBasicStringConstI32::construct_move_string_pair_move(
                ((*this).array() as *mut PairStringBasicStringConstI32).add(i),
                ((*this).array() as *mut PairStringBasicStringConstI32).add((*this).size),
            );
            PairStringBasicStringConstI32::destroy_4(
                ((*this).array() as *mut PairStringBasicStringConstI32).add((*this).size),
            );
            return SmallMapIteratorI8::with_init(((*this).array() as *mut PairStringBasicStringConstI32).add(i));
        }
        Self::end_string(this)
    }

    #[inline]
    pub unsafe fn erase_string_2(this: *mut Self, key: *const basic_string<i8>) -> usize {
        let iter = Self::find_string(this, key);
        if SmallMapIteratorI8::eq_string(&raw const iter, Self::end_string(this)) {
            return 0;
        }
        Self::erase_string(this, &raw const iter);
        1
    }

    #[inline]
    pub unsafe fn count(this: *const Self, key: *const basic_string<i8>) -> usize {
        (if SmallMapConstIteratorStringUnorderedMapSmallMapDefaultInit::eq::<HashConstIteratorString>(
            &Self::find_string_2(this, key),
            &Self::end_const(this),
        ) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::using_full_map(this) { UnorderedMapI32String::size((*this).map_value()) } else { (*this).size }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) { UnorderedMapI32String::empty((*this).map_value()) } else { (*this).size == 0 }
    }

    #[inline(always)]
    pub unsafe fn map_const(this: *const Self) -> *const UnorderedMapI32String {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        (*this).map_value()
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map_string(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::scoped!(SmallMapConvertToRealMapStorageI8, temp = SmallMapConvertToRealMapStorageI8::new());
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            PairStringBasicStringConstI32::construct_move_string_pair_move(
                (&raw mut temp.array as *mut PairStringBasicStringConstI32).add(i),
                ((*this).array() as *mut PairStringBasicStringConstI32).add(i),
            );
            PairStringBasicStringConstI32::destroy_4(((*this).array() as *mut PairStringBasicStringConstI32).add(i));
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call_unordered_map_ptr((*this).map_value());
        // Insert elements into it.
        for i in 0..4usize {
            UnorderedMapI32String::insert_move(
                (*this).map_value(),
                (&raw mut temp.array as *mut PairStringBasicStringConstI32).add(i),
            );
            PairStringBasicStringConstI32::destroy_4(
                (&raw mut temp.array as *mut PairStringBasicStringConstI32).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_string_2(this: *mut Self) {
        if Self::using_full_map(this) {
            UnorderedMapI32String::destroy_6((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                PairStringBasicStringConstI32::destroy_4(
                    ((*this).array() as *mut PairStringBasicStringConstI32).add(i),
                );
                i += 1;
            }
        }
    }
}

impl SmallMapBlock {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, key: *const i32) -> SmallMapIteratorI32Less {
        let mut compare = rt::room!(select_equal_key_equal_key<MapBlock>);
        if Self::using_full_map(this) {
            return SmallMapIteratorI32Less::with_init_init(MapBlock::find(Self::map(this), key));
        }
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<MapBlock>::call(
                &raw mut compare,
                (*((*this).array() as *mut pair<i32, *mut Block>).add(i)).first,
                *key,
            ) {
                return SmallMapIteratorI32Less::with_init(((*this).array() as *mut pair<i32, *mut Block>).add(i));
            }
        }
        SmallMapIteratorI32Less::with_init(((*this).array() as *mut pair<i32, *mut Block>).add((*this).size))
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const i32) -> *mut *mut Block {
        let mut compare = rt::room!(select_equal_key_equal_key<MapBlock>);
        if Self::using_full_map(this) {
            return MapBlock::index_4((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if select_equal_key_equal_key::<MapBlock>::call(
                &raw mut compare,
                (*((*this).array() as *mut pair<i32, *mut Block>).add(index)).first,
                *key,
            ) {
                return &raw mut (*((*this).array() as *mut pair<i32, *mut Block>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 8 {
            Self::convert_to_real_map_i32(this);
            return MapBlock::index_4((*this).map_value(), key);
        }
        rt::new_at(
            ((*this).array() as *mut pair<i32, *mut Block>).add((*this).size),
            pair::<i32, *mut Block>::with_u1(*key, std::ptr::null_mut::<Block>()),
        );
        &raw mut (*((*this).array() as *mut pair<i32, *mut Block>).add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }))
        .second
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map_i32(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMapConvertToRealMapStorageI32Less::new();
        // Move the current elements into a temporary array.
        for i in 0..8usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, *mut Block>).add(i),
                *((*this).array() as *mut pair<i32, *mut Block>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..8usize {
            MapBlock::insert_pair_move::<TreeNodeBlock>(
                (*this).map_value(),
                (&raw mut temp.array as *mut pair<i32, *mut Block>).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        if Self::using_full_map(this) {
            MapBlock::destroy_4::<allocator<TreeNodeBlock>>((*this).map_value());
        }
    }
}

impl SmallMapMap<equal_to<i32>> {
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return MapI32I32PairAllocator::index_5((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if compare.call_5((*(&raw mut (*this).array as *mut pair<i32, i32>).add(index)).first, *key) {
                return &raw mut (*(&raw mut (*this).array as *mut pair<i32, i32>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this);
            return MapI32I32PairAllocator::index_5((*this).map_value(), key);
        }
        rt::new_at(
            (&raw mut (*this).array as *mut pair<i32, i32>).add((*this).size),
            pair::<i32, i32>::with_u1(*key, 0),
        );
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array as *mut pair<i32, i32>).add(v)).second
    }
}

impl SmallMapI32MoveOnlyType {
    #[inline]
    pub unsafe fn index_i32_map(this: *mut Self, key: *const i32) -> *mut MoveOnlyType<i32> {
        let mut compare = rt::room!(select_equal_key_equal_key<MapI32MoveOnlyType>);
        if Self::using_full_map(this) {
            return MapI32MoveOnlyType::index_6(&raw mut (*this).map, key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if select_equal_key_equal_key::<MapI32MoveOnlyType>::call(
                &raw mut compare,
                (*((*this).array() as *mut PairI32ConstI32MoveOnlyType).add(index)).first,
                *key,
            ) {
                return &raw mut (*((*this).array() as *mut PairI32ConstI32MoveOnlyType).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 2 {
            Self::convert_to_real_map(this);
            return MapI32MoveOnlyType::index_6(&raw mut (*this).map, key);
        }
        PairI32ConstI32MoveOnlyType::construct_with_u1_2::<*mut MoveOnlyType<i32>, 0>(
            ((*this).array() as *mut PairI32ConstI32MoveOnlyType).add((*this).size),
            *key,
            &mut MoveOnlyType::<i32>::new(),
        );
        &raw mut (*((*this).array() as *mut PairI32ConstI32MoveOnlyType).add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }))
        .second
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        position: *const SmallMapIteratorI32MoveOnlyType,
    ) -> SmallMapIteratorI32MoveOnlyType {
        if Self::using_full_map(this) {
            return SmallMapIteratorI32MoveOnlyType::with_init_init(MapI32MoveOnlyType::erase_tree_iterator::<
                __tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>,
            >(
                &raw mut (*this).map, (*position).map_iter
            ));
        }
        let i = rt::ptr_diff((*position).array_iter, (*this).array() as *const PairI32ConstI32MoveOnlyType) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, (*this).size, c"i <= size_");
        (*this).size = (*this).size.wrapping_sub(1);
        if i != (*this).size {
            PairI32ConstI32MoveOnlyType::construct_move_pair_move::<0, 0>(
                ((*this).array() as *mut PairI32ConstI32MoveOnlyType).add(i),
                ((*this).array() as *mut PairI32ConstI32MoveOnlyType).add((*this).size),
            );
            return SmallMapIteratorI32MoveOnlyType::with_init(
                ((*this).array() as *mut PairI32ConstI32MoveOnlyType).add(i),
            );
        }
        Self::end::<__map_iterator<TreeIteratorI32MoveOnlyType>>(this)
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMapConvertToRealMapStorageI32MoveOnlyType::new();
        // Move the current elements into a temporary array.
        for i in 0..2usize {
            PairI32ConstI32MoveOnlyType::construct_move_pair_move::<0, 0>(
                (&raw mut temp.array as *mut PairI32ConstI32MoveOnlyType).add(i),
                ((*this).array() as *mut PairI32ConstI32MoveOnlyType).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call(&raw mut (*this).map);
        // Insert elements into it.
        for i in 0..2usize {
            MapI32MoveOnlyType::insert_2::<__tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>, (), ()>(
                &raw mut (*this).map,
                (&raw mut temp.array as *mut PairI32ConstI32MoveOnlyType).add(i),
            );
        }
    }
}

impl SmallMapUsizeMoveOnlyType {
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        args: *mut usize,
        args_2: *mut MoveOnlyType<usize>,
    ) -> pair<SmallMapIteratorUsize, bool> {
        let mut compare = rt::room!(select_equal_key_equal_key<MapUsizeMoveOnlyType>);
        if Self::using_full_map(this) {
            let ret_ = MapUsizeMoveOnlyType::emplace_ref_move::<MoveOnlyType<usize>>((*this).map_value(), args, args_2);
            return make_pair::<SmallMapIteratorUsize, bool>(
                SmallMapIteratorUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::local!(
            PairUsizeConstUsizeMoveOnlyType,
            x = PairUsizeConstUsizeMoveOnlyType::construct_with_u1_2::<*mut MoveOnlyType<usize>, 0>(*args, args_2)
        );
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<MapUsizeMoveOnlyType>::call_usize(
                &raw mut compare,
                (*(&raw mut (*this).array as *mut PairUsizeConstUsizeMoveOnlyType).add(i)).first,
                (*x).first,
            ) {
                return make_pair::<SmallMapIteratorUsize, bool>(
                    SmallMapIteratorUsize::with_init(
                        (&raw mut (*this).array as *mut PairUsizeConstUsizeMoveOnlyType).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 4 {
            Self::convert_to_real_map_usize(this); // Invalidates all iterators!
            let ret_ = MapUsizeMoveOnlyType::emplace_usize((*this).map_value(), x);
            return make_pair::<SmallMapIteratorUsize, bool>(
                SmallMapIteratorUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        PairUsizeConstUsizeMoveOnlyType::construct_move_pair_move::<0, 0>(
            (&raw mut (*this).array as *mut PairUsizeConstUsizeMoveOnlyType).add((*this).size),
            x,
        );
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        make_pair::<SmallMapIteratorUsize, bool>(
            SmallMapIteratorUsize::with_init((&raw mut (*this).array as *mut PairUsizeConstUsizeMoveOnlyType).add(v)),
            true,
        )
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) { MapUsizeMoveOnlyType::empty((*this).map_value()) } else { (*this).size == 0 }
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map_usize(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMapConvertToRealMapStorageUsize::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            PairUsizeConstUsizeMoveOnlyType::construct_move_pair_move::<0, 0>(
                (&raw mut temp.array as *mut PairUsizeConstUsizeMoveOnlyType).add(i),
                (&raw mut (*this).array as *mut PairUsizeConstUsizeMoveOnlyType).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..4usize {
            MapUsizeMoveOnlyType::insert_2::<
                __tree_node<ValueTypeUsizeMoveOnlyType, PairUsizeConstUsizeMoveOnlyType>,
                (),
                (),
            >((*this).map_value(), (&raw mut temp.array as *mut PairUsizeConstUsizeMoveOnlyType).add(i));
        }
    }

    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        if Self::using_full_map(this) {
            MapUsizeMoveOnlyType::destroy_4::<AllocatorUsizeValueTypeTreeNodeUsizeMoveOnlyType>((*this).map_value());
        }
    }
}

impl SmallMapUnorderedMapAddItemInitializer {
    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMapConvertToRealMapStorageUnorderedMapAddItemInitializer::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
                *((*this).array() as *mut pair<i32, i32>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        unordered_map_add_item_initializer::call(&raw const (*this).functor, &raw mut (*this).map);
        // Insert elements into it.
        for i in 0..4usize {
            UnorderedMapI32I32PairAllocator::insert_move_i32(
                &raw mut (*this).map as *mut UnorderedMapI32I32PairAllocator,
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
            );
        }
    }
}

impl SmallMapFn {
    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMapConvertToRealMapStorageFn::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
                *((*this).array() as *mut pair<i32, i32>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        rt::known((*this).functor)(&raw mut (*this).map);
        // Insert elements into it.
        for i in 0..4usize {
            UnorderedMapI32I32PairAllocator::insert_move_i32(
                &raw mut (*this).map as *mut UnorderedMapI32I32PairAllocator,
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
            );
        }
    }
}

impl rt::Destroy for SmallMapI32MoveOnlyType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapI32MoveOnlyType) {
        SmallMapI32MoveOnlyType::destroy::<__tree_node_2<ValueTypeI32MoveOnlyType, PairI32ConstI32MoveOnlyType>>(this)
    }
}

impl rt::Destroy for SmallMapUsizeMoveOnlyType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapUsizeMoveOnlyType) { SmallMapUsizeMoveOnlyType::destroy(this) }
}

impl rt::Destroy for SmallMap_2<UnorderedMapI32I32PairAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_2<UnorderedMapI32I32PairAllocator>) {
        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::destroy_i32(this)
    }
}

impl rt::Destroy for SmallMapI32String {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapI32String) { SmallMapI32String::destroy_string(this) }
}

impl rt::Destroy for SmallMapUnorderedMapAddItemInitializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapUnorderedMapAddItemInitializer) {
        SmallMapUnorderedMapAddItemInitializer::destroy::<()>(this)
    }
}

impl rt::Destroy for SmallMapFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapFn) { SmallMapFn::destroy::<()>(this) }
}
