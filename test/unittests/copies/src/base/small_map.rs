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
use crate::lib::hash_table::{HashNodeI32I32HashValueType, HashNodeI32String, __hash_const_iterator, __hash_iterator};
use crate::lib::map::{
    MapBlock, MapCapturedOperation, MapConstIteratorCapturedOperation, MapI32I32Allocator, MapI32MoveOnlyType,
    MapIteratorI32I32, MapUsizeMoveOnlyType, __map_iterator,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::{TreeIteratorI32MoveOnlyType, TreeNodeBlock, TreeNodeI32MoveOnlyType, TreeNodeUsizeMoveOnlyType};
use crate::lib::unordered_map::{
    UnorderedMapI32I32, UnorderedMapI32String, __hash_map_const_iterator, __hash_map_iterator, eq,
};
use crate::lib::utility::{make_pair, pair};
use crate::src::base::logging::{check, check_le};
use crate::src::base::small_map::{
    ConvertToRealMapStorageFn, ConvertToRealMapStorageI32Less, ConvertToRealMapStorageI32MoveOnlyType,
    ConvertToRealMapStorageI32Pair, ConvertToRealMapStorageI8, ConvertToRealMapStorageString,
    ConvertToRealMapStorageUnorderedMapAddItemInitializer, ConvertToRealMapStorageUsize, SmallMap, SmallMapBlock,
    SmallMapCapturedOperation, SmallMapConstIteratorI32, SmallMapConstIteratorStringMap,
    SmallMapConstIteratorStringUnorderedMap, SmallMapFn, SmallMapI32MoveOnlyType, SmallMapI32String,
    SmallMapIteratorI32, SmallMapIteratorI32Less, SmallMapIteratorI32MoveOnlyType, SmallMapIteratorI32Pair,
    SmallMapIteratorI8, SmallMapIteratorUsize, SmallMapMap, SmallMapUnorderedMapAddItemInitializer,
    SmallMapUsizeMoveOnlyType, select_equal_key_equal_key,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::copies::base::small_map::USING_FULL_MAP_SENTINEL;
use crate::test_::unittests::base::smallmap_unittest::{MoveOnlyType, unordered_map_add_item_initializer};
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;

impl select_equal_key_equal_key<MapCapturedOperation> {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: *const string, right: *const string) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less<string>);
        !comp.call_string(left, right) && !comp.call_string(right, left)
    }
}

impl select_equal_key_equal_key<MapUsizeMoveOnlyType> {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: usize, right: usize) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less<usize>);
        !comp.call(left, right) && !comp.call(right, left)
    }
}

impl SmallMapIteratorI32Pair {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self {
            array_iter: std::ptr::null_mut::<pair<i32, i32>>(),
            map_iter: __hash_map_iterator::<__hash_iterator<*mut HashNodeI32I32HashValueType>>::new(),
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
    pub unsafe fn deref(self) -> *mut pair<i32, i32> {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.deref() }
    }
}

impl SmallMapIteratorI32 {
    #[inline(always)]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        if !(*this).array_iter.is_null() {
            (*this).array_iter = (*this).array_iter.sub(1);
        } else {
            MapIteratorI32I32::dec(&raw mut (*this).map_iter);
        }
        this
    }
}

impl SmallMapConstIteratorI32 {
    /// Non-explicit constructor lets us convert regular iterators to const
    /// iterators.
    #[inline(always)]
    pub unsafe fn new(other: SmallMapIteratorI32Pair) -> Self {
        Self { array_iter: other.array_iter, map_iter: __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeI32I32HashValueType>>::from___hash_value_type_hash_iterator(other.map_iter), _of: std::marker::PhantomData }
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

impl SmallMapConstIteratorStringMap {
    #[inline(always)]
    pub unsafe fn arrow(this: *const Self) -> *const pair<string, CapturedOperation> {
        if !(*this).array_iter.is_null() {
            (*this).array_iter
        } else {
            MapConstIteratorCapturedOperation::arrow(&raw const (*this).map_iter)
        }
    }
}

impl SmallMap<UnorderedMapI32I32> {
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
        Self::dispose_i32(this);
        Self::init_from(this, src);
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { Self::dispose_i32(this); }

    #[inline]
    pub unsafe fn find_mut(this: *mut Self, key: *const i32) -> SmallMapIteratorI32Pair {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return SmallMapIteratorI32Pair::with_init_init(UnorderedMapI32I32::find_mut_i32(Self::map_mut(this), key));
        }
        for i in 0..(*this).size {
            if compare.call((*((*this).array() as *mut pair<i32, i32>).add(i)).first, *key) {
                return SmallMapIteratorI32Pair::with_init(((*this).array() as *mut pair<i32, i32>).add(i));
            }
        }
        SmallMapIteratorI32Pair::with_init(((*this).array() as *mut pair<i32, i32>).add((*this).size))
    }

    #[inline]
    pub unsafe fn find(this: *const Self, key: *const i32) -> SmallMapConstIteratorI32 {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return SmallMapConstIteratorI32::from_init(UnorderedMapI32I32::find_i32(Self::map(this), key));
        }
        for i in 0..(*this).size {
            if compare.call((*((*this).array() as *const pair<i32, i32>).add(i)).first, *key) {
                return SmallMapConstIteratorI32::from_pair(((*this).array() as *const pair<i32, i32>).add(i));
            }
        }
        SmallMapConstIteratorI32::from_pair(((*this).array() as *const pair<i32, i32>).add((*this).size))
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return UnorderedMapI32I32::index_copy_i32(&raw mut (*this).map, key);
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
            Self::convert_to_real_map(this);
            return UnorderedMapI32I32::index_copy_i32(&raw mut (*this).map, key);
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
            let ret_ = UnorderedMapI32I32::insert(&raw mut (*this).map, x);
            return make_pair::<SmallMapIteratorI32Pair, bool>(
                SmallMapIteratorI32Pair::with_init_init(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size {
            if compare.call((*((*this).array() as *mut pair<i32, i32>).add(i)).first, (*x).first) {
                return make_pair::<SmallMapIteratorI32Pair, bool>(
                    SmallMapIteratorI32Pair::with_init(((*this).array() as *mut pair<i32, i32>).add(i)),
                    false,
                );
            }
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = UnorderedMapI32I32::insert(&raw mut (*this).map, x);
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
        mut f: __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>,
        l: __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>,
    ) {
        while !eq::<i32, i32>(f, l) {
            Self::insert(this, f.deref());
            __hash_map_iterator::<__hash_iterator<*mut HashNodeI32I32HashValueType>>::inc(&raw mut f);
        }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> SmallMapConstIteratorI32 {
        if Self::using_full_map(this) {
            SmallMapConstIteratorI32::from_init(UnorderedMapI32I32::begin(&raw const (*this).map))
        } else {
            SmallMapConstIteratorI32::from_pair((*this).array() as *const pair<i32, i32>)
        }
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> SmallMapConstIteratorI32 {
        if Self::using_full_map(this) {
            SmallMapConstIteratorI32::from_init(UnorderedMapI32I32::end(&raw const (*this).map))
        } else {
            SmallMapConstIteratorI32::from_pair(((*this).array() as *const pair<i32, i32>).add((*this).size))
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) { UnorderedMapI32I32::empty(&raw const (*this).map) } else { (*this).size == 0 }
    }

    #[inline(always)]
    pub unsafe fn map_mut(this: *mut Self) -> *mut UnorderedMapI32I32 {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        &raw mut (*this).map
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageI32Pair::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
                *((*this).array() as *mut pair<i32, i32>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call(&raw mut (*this).map);
        // Insert elements into it.
        for i in 0..4usize {
            UnorderedMapI32I32::insert_move_i32(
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
            (*this).functor.call(&raw mut (*this).map);
            UnorderedMapI32I32::assign(&raw mut (*this).map, &raw const (*src).map);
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
    pub unsafe fn dispose_i32(this: *mut Self) {
        if Self::using_full_map(this) {
            UnorderedMapI32I32::destroy(&raw mut (*this).map);
        }
    }
}

impl SmallMapCapturedOperation {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { Self::dispose(this); }

    #[inline]
    pub unsafe fn find_string(this: *const Self, key: *const string) -> SmallMapConstIteratorStringMap {
        let mut compare = rt::room!(select_equal_key_equal_key<MapCapturedOperation>);
        if Self::using_full_map(this) {
            return SmallMapConstIteratorStringMap::from_init(MapCapturedOperation::find(Self::map(this), key));
        }
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<MapCapturedOperation>::call(
                &raw mut compare,
                &raw const (*(&raw const (*this).array as *const pair<string, CapturedOperation>).add(i)).first,
                key,
            ) {
                return SmallMapConstIteratorStringMap::from_pair(
                    (&raw const (*this).array as *const pair<string, CapturedOperation>).add(i),
                );
            }
        }
        SmallMapConstIteratorStringMap::from_pair(
            (&raw const (*this).array as *const pair<string, CapturedOperation>).add((*this).size),
        )
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const string) -> *mut CapturedOperation {
        let mut compare = rt::room!(select_equal_key_equal_key<MapCapturedOperation>);
        if Self::using_full_map(this) {
            return MapCapturedOperation::index_copy_captured_operation((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if select_equal_key_equal_key::<MapCapturedOperation>::call(
                &raw mut compare,
                &raw const (*(&raw mut (*this).array as *mut pair<string, CapturedOperation>).add(index)).first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array as *mut pair<string, CapturedOperation>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this);
            return MapCapturedOperation::index_copy_captured_operation((*this).map_value(), key);
        }
        {
            rt::temp!(t, CapturedOperation);
            let p = (&raw mut (*this).array as *mut pair<string, CapturedOperation>).add((*this).size);
            *t.p() = rt::zeroed!(CapturedOperation);
            CapturedOperation::construct(t.p());
            pair::<string, CapturedOperation>::construct_with_u1_2(p, key, t.live());
        }
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array as *mut pair<string, CapturedOperation>).add(v)).second
    }

    #[inline(always)]
    pub unsafe fn map(this: *const Self) -> *const MapCapturedOperation {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        (*this).map_value()
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::object!(temp = ConvertToRealMapStorageString::construct());
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            pair::<string, CapturedOperation>::construct_move_string_const(
                (&raw mut (*temp).array as *mut pair<string, CapturedOperation>).add(i),
                (&raw mut (*this).array as *mut pair<string, CapturedOperation>).add(i),
            );
            pair::<string, CapturedOperation>::destroy_3(
                (&raw mut (*this).array as *mut pair<string, CapturedOperation>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..4usize {
            MapCapturedOperation::insert_captured_operation(
                (*this).map_value(),
                (&raw mut (*temp).array as *mut pair<string, CapturedOperation>).add(i),
            );
            pair::<string, CapturedOperation>::destroy_3(
                (&raw mut (*temp).array as *mut pair<string, CapturedOperation>).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if Self::using_full_map(this) {
            MapCapturedOperation::destroy_5((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                pair::<string, CapturedOperation>::destroy_3(
                    (&raw mut (*this).array as *mut pair<string, CapturedOperation>).add(i),
                );
                i += 1;
            }
        }
    }
}

impl SmallMapI32String {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { Self::dispose(this); }

    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const string) -> SmallMapIteratorI8 {
        let compare = rt::room!(equal_to<string>);
        if Self::using_full_map(this) {
            return SmallMapIteratorI8::with_init_init(UnorderedMapI32String::find_mut(Self::map_mut(this), key));
        }
        for i in 0..(*this).size {
            if compare.call(&raw const (*((*this).array() as *mut pair<string, i32>).add(i)).first, key) {
                return SmallMapIteratorI8::with_init(((*this).array() as *mut pair<string, i32>).add(i));
            }
        }
        SmallMapIteratorI8::with_init(((*this).array() as *mut pair<string, i32>).add((*this).size))
    }

    #[inline]
    pub unsafe fn find_string(this: *const Self, key: *const string) -> SmallMapConstIteratorStringUnorderedMap {
        let compare = rt::room!(equal_to<string>);
        if Self::using_full_map(this) {
            return SmallMapConstIteratorStringUnorderedMap::from_init(UnorderedMapI32String::find(
                Self::map(this),
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare.call(&raw const (*((*this).array() as *const pair<string, i32>).add(i)).first, key) {
                return SmallMapConstIteratorStringUnorderedMap::from_pair(
                    ((*this).array() as *const pair<string, i32>).add(i),
                );
            }
        }
        SmallMapConstIteratorStringUnorderedMap::from_pair(
            ((*this).array() as *const pair<string, i32>).add((*this).size),
        )
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const string) -> *mut i32 {
        let compare = rt::room!(equal_to<string>);
        if Self::using_full_map(this) {
            return UnorderedMapI32String::index_copy_5((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if compare.call(&raw const (*((*this).array() as *mut pair<string, i32>).add(index)).first, key) {
                return &raw mut (*((*this).array() as *mut pair<string, i32>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this);
            return UnorderedMapI32String::index_copy_5((*this).map_value(), key);
        }
        rt::new_at(
            ((*this).array() as *mut pair<string, i32>).add((*this).size),
            pair::<string, i32>::with_u1_5::<*const string>(key, &mut 0),
        );
        &raw mut (*((*this).array() as *mut pair<string, i32>).add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }))
        .second
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> SmallMapIteratorI8 {
        if Self::using_full_map(this) {
            SmallMapIteratorI8::with_init_init(UnorderedMapI32String::begin_mut((*this).map_value()))
        } else {
            SmallMapIteratorI8::with_init((*this).array() as *mut pair<string, i32>)
        }
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> SmallMapIteratorI8 {
        if Self::using_full_map(this) {
            SmallMapIteratorI8::with_init_init(UnorderedMapI32String::end_mut((*this).map_value()))
        } else {
            SmallMapIteratorI8::with_init(((*this).array() as *mut pair<string, i32>).add((*this).size))
        }
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> SmallMapConstIteratorStringUnorderedMap {
        if Self::using_full_map(this) {
            SmallMapConstIteratorStringUnorderedMap::from_init(UnorderedMapI32String::end((*this).map_value()))
        } else {
            SmallMapConstIteratorStringUnorderedMap::from_pair(
                ((*this).array() as *const pair<string, i32>).add((*this).size),
            )
        }
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::using_full_map(this) {
            UnorderedMapI32String::destroy_5((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                pair::<string, i32>::destroy_2(((*this).array() as *mut pair<string, i32>).add(i));
                i += 1;
            }
        }
        (*this).size = 0;
    }

    /// Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase(this: *mut Self, position: *const SmallMapIteratorI8) -> SmallMapIteratorI8 {
        if Self::using_full_map(this) {
            return SmallMapIteratorI8::with_init_init(UnorderedMapI32String::erase(
                (*this).map_value(),
                (*position).map_iter,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter, (*this).array() as *const pair<string, i32>) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, (*this).size, c"i <= size_");
        pair::<string, i32>::destroy_2(((*this).array() as *mut pair<string, i32>).add(i));
        (*this).size = (*this).size.wrapping_sub(1);
        if i != (*this).size {
            rt::new_at(
                ((*this).array() as *mut pair<string, i32>).add(i),
                pair::<string, i32>::new_move_string_pair_2(
                    ((*this).array() as *mut pair<string, i32>).add((*this).size),
                ),
            );
            pair::<string, i32>::destroy_2(((*this).array() as *mut pair<string, i32>).add((*this).size));
            return SmallMapIteratorI8::with_init(((*this).array() as *mut pair<string, i32>).add(i));
        }
        Self::end_mut(this)
    }

    #[inline]
    pub unsafe fn erase_string(this: *mut Self, key: *const string) -> usize {
        let iter = Self::find(this, key);
        if SmallMapIteratorI8::eq::<__hash_iterator<*mut HashNodeI32String>>(&raw const iter, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, &raw const iter);
        1
    }

    #[inline]
    pub unsafe fn count(this: *const Self, key: *const string) -> usize {
        (if SmallMapConstIteratorStringUnorderedMap::eq::<__hash_const_iterator<*mut HashNodeI32String>>(
            &Self::find_string(this, key),
            &Self::end(this),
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
    pub unsafe fn map(this: *const Self) -> *const UnorderedMapI32String {
        check!(Self::using_full_map(this), c"UsingFullMap()");
        (*this).map_value()
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::scoped!(ConvertToRealMapStorageI8, temp = ConvertToRealMapStorageI8::new());
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<string, i32>).add(i),
                pair::<string, i32>::new_move_string_pair_2(((*this).array() as *mut pair<string, i32>).add(i)),
            );
            pair::<string, i32>::destroy_2(((*this).array() as *mut pair<string, i32>).add(i));
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..4usize {
            UnorderedMapI32String::insert_move::<*mut pair<string, i32>>(
                (*this).map_value(),
                (&raw mut temp.array as *mut pair<string, i32>).add(i),
            );
            pair::<string, i32>::destroy_2((&raw mut temp.array as *mut pair<string, i32>).add(i));
        }
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if Self::using_full_map(this) {
            UnorderedMapI32String::destroy_5((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                pair::<string, i32>::destroy_2(((*this).array() as *mut pair<string, i32>).add(i));
                i += 1;
            }
        }
    }
}

impl SmallMapBlock {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const i32) -> SmallMapIteratorI32Less {
        let mut compare = rt::room!(select_equal_key_equal_key<MapBlock>);
        if Self::using_full_map(this) {
            return SmallMapIteratorI32Less::with_init_init(MapBlock::find_mut_4(Self::map_mut(this), key));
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
            return MapBlock::index_copy_2((*this).map_value(), key);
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
            Self::convert_to_real_map(this);
            return MapBlock::index_copy_2((*this).map_value(), key);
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
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageI32Less::new();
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
            MapBlock::insert((*this).map_value(), (&raw mut temp.array as *mut pair<i32, *mut Block>).add(i));
        }
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if Self::using_full_map(this) {
            MapBlock::destroy_2::<allocator<TreeNodeBlock>>((*this).map_value());
        }
    }
}

impl SmallMapUsizeMoveOnlyType {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const usize) -> SmallMapIteratorUsize {
        let mut compare = rt::room!(select_equal_key_equal_key<MapUsizeMoveOnlyType>);
        if Self::using_full_map(this) {
            return SmallMapIteratorUsize::with_init_init(MapUsizeMoveOnlyType::find_mut_3(Self::map_mut(this), key));
        }
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<MapUsizeMoveOnlyType>::call(
                &raw mut compare,
                (*(&raw mut (*this).array as *mut pair<usize, MoveOnlyType<usize>>).add(i)).first,
                *key,
            ) {
                return SmallMapIteratorUsize::with_init(
                    (&raw mut (*this).array as *mut pair<usize, MoveOnlyType<usize>>).add(i),
                );
            }
        }
        SmallMapIteratorUsize::with_init(
            (&raw mut (*this).array as *mut pair<usize, MoveOnlyType<usize>>).add((*this).size),
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        args: *mut usize,
        args_2: *mut MoveOnlyType<usize>,
    ) -> pair<SmallMapIteratorUsize, bool> {
        let mut compare = rt::room!(select_equal_key_equal_key<MapUsizeMoveOnlyType>);
        if Self::using_full_map(this) {
            let ret_ = MapUsizeMoveOnlyType::emplace::<
                *mut usize,
                *mut MoveOnlyType<usize>,
                TreeNodeUsizeMoveOnlyType,
                *mut usize,
                MoveOnlyType<usize>,
                (),
            >((*this).map_value(), args, args_2);
            return make_pair::<SmallMapIteratorUsize, bool>(
                SmallMapIteratorUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::local!(pair<usize, MoveOnlyType<usize>>, x = pair::<usize, MoveOnlyType<usize>>::construct_with_u1::<*mut MoveOnlyType<usize>, 0>(*args, args_2));
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<MapUsizeMoveOnlyType>::call(
                &raw mut compare,
                (*(&raw mut (*this).array as *mut pair<usize, MoveOnlyType<usize>>).add(i)).first,
                (*x).first,
            ) {
                return make_pair::<SmallMapIteratorUsize, bool>(
                    SmallMapIteratorUsize::with_init(
                        (&raw mut (*this).array as *mut pair<usize, MoveOnlyType<usize>>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapUsizeMoveOnlyType::emplace_usize((*this).map_value(), x);
            return make_pair::<SmallMapIteratorUsize, bool>(
                SmallMapIteratorUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        pair::<usize, MoveOnlyType<usize>>::construct_move::<0>(
            (&raw mut (*this).array as *mut pair<usize, MoveOnlyType<usize>>).add((*this).size),
            x,
        );
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        make_pair::<SmallMapIteratorUsize, bool>(
            SmallMapIteratorUsize::with_init((&raw mut (*this).array as *mut pair<usize, MoveOnlyType<usize>>).add(v)),
            true,
        )
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) { MapUsizeMoveOnlyType::empty((*this).map_value()) } else { (*this).size == 0 }
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageUsize::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            pair::<usize, MoveOnlyType<usize>>::construct_move::<0>(
                (&raw mut temp.array as *mut pair<usize, MoveOnlyType<usize>>).add(i),
                (&raw mut (*this).array as *mut pair<usize, MoveOnlyType<usize>>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..4usize {
            MapUsizeMoveOnlyType::insert(
                (*this).map_value(),
                (&raw mut temp.array as *mut pair<usize, MoveOnlyType<usize>>).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if Self::using_full_map(this) {
            MapUsizeMoveOnlyType::destroy_2::<allocator<TreeNodeUsizeMoveOnlyType>>((*this).map_value());
        }
    }
}

impl SmallMapMap<equal_to<i32>> {
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(equal_to<i32>);
        if Self::using_full_map(this) {
            return MapI32I32Allocator::index_copy((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if compare.call((*(&raw mut (*this).array as *mut pair<i32, i32>).add(index)).first, *key) {
                return &raw mut (*(&raw mut (*this).array as *mut pair<i32, i32>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this);
            return MapI32I32Allocator::index_copy((*this).map_value(), key);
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
    pub unsafe fn index(this: *mut Self, key: *const i32) -> *mut MoveOnlyType<i32> {
        let mut compare = rt::room!(select_equal_key_equal_key<MapI32MoveOnlyType>);
        if Self::using_full_map(this) {
            return MapI32MoveOnlyType::index_copy_4(&raw mut (*this).map, key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if select_equal_key_equal_key::<MapI32MoveOnlyType>::call(
                &raw mut compare,
                (*((*this).array() as *mut pair<i32, MoveOnlyType<i32>>).add(index)).first,
                *key,
            ) {
                return &raw mut (*((*this).array() as *mut pair<i32, MoveOnlyType<i32>>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 2 {
            Self::convert_to_real_map(this);
            return MapI32MoveOnlyType::index_copy_4(&raw mut (*this).map, key);
        }
        pair::<i32, MoveOnlyType<i32>>::construct_with_u1::<*mut MoveOnlyType<i32>, 0>(
            ((*this).array() as *mut pair<i32, MoveOnlyType<i32>>).add((*this).size),
            *key,
            &mut MoveOnlyType::<i32>::new(),
        );
        &raw mut (*((*this).array() as *mut pair<i32, MoveOnlyType<i32>>).add({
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
                TreeNodeI32MoveOnlyType,
            >(
                &raw mut (*this).map, (*position).map_iter
            ));
        }
        let i = rt::ptr_diff((*position).array_iter, (*this).array() as *const pair<i32, MoveOnlyType<i32>>) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, (*this).size, c"i <= size_");
        (*this).size = (*this).size.wrapping_sub(1);
        if i != (*this).size {
            pair::<i32, MoveOnlyType<i32>>::construct_move::<0>(
                ((*this).array() as *mut pair<i32, MoveOnlyType<i32>>).add(i),
                ((*this).array() as *mut pair<i32, MoveOnlyType<i32>>).add((*this).size),
            );
            return SmallMapIteratorI32MoveOnlyType::with_init(
                ((*this).array() as *mut pair<i32, MoveOnlyType<i32>>).add(i),
            );
        }
        Self::end_mut::<__map_iterator<TreeIteratorI32MoveOnlyType>>(this)
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageI32MoveOnlyType::new();
        // Move the current elements into a temporary array.
        for i in 0..2usize {
            pair::<i32, MoveOnlyType<i32>>::construct_move::<0>(
                (&raw mut temp.array as *mut pair<i32, MoveOnlyType<i32>>).add(i),
                ((*this).array() as *mut pair<i32, MoveOnlyType<i32>>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call(&raw mut (*this).map);
        // Insert elements into it.
        for i in 0..2usize {
            MapI32MoveOnlyType::insert(
                &raw mut (*this).map,
                (&raw mut temp.array as *mut pair<i32, MoveOnlyType<i32>>).add(i),
            );
        }
    }
}

impl SmallMapUnorderedMapAddItemInitializer {
    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageUnorderedMapAddItemInitializer::new();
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
            UnorderedMapI32I32::insert_move_i32(
                &raw mut (*this).map as *mut UnorderedMapI32I32,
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
        let mut temp = ConvertToRealMapStorageFn::new();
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
            UnorderedMapI32I32::insert_move_i32(
                &raw mut (*this).map as *mut UnorderedMapI32I32,
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
            );
        }
    }
}

impl rt::Destroy for SmallMapI32MoveOnlyType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapI32MoveOnlyType) {
        SmallMapI32MoveOnlyType::destroy::<TreeNodeI32MoveOnlyType>(this)
    }
}

impl rt::Destroy for SmallMapUsizeMoveOnlyType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapUsizeMoveOnlyType) { SmallMapUsizeMoveOnlyType::destroy(this) }
}

impl rt::Destroy for SmallMap<UnorderedMapI32I32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap<UnorderedMapI32I32>) { <SmallMap<UnorderedMapI32I32>>::destroy_i32(this) }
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
