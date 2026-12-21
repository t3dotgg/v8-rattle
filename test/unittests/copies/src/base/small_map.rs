// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From src/base/small-map.h

use std::marker::PhantomData;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashNodeI32I32HashValueType, HashNodeI32String, __hash_const_iterator, __hash_iterator};
use crate::lib::map::{MapBlock, MapCapturedOperation, MapI32MoveOnlyType, MapUsizeMoveOnlyType};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeBlock, TreeNodeUsizeMoveOnlyType};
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
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
use rt::{Place as _, Ptr, Text as _};

impl SmallMapIteratorI32Pair {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { array_iter: Ptr::null(), map_iter: __hash_map_iterator::new(), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let result = *self;
        self.inc();
        result
    }

    #[inline(always)]
    pub unsafe fn deref(self) -> Ptr<pair<i32, i32>> {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.deref() }
    }
}

impl SmallMapIteratorI32 {
    #[inline(always)]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        if !self.array_iter.is_null() {
            self.m().array_iter = self.array_iter.sub(1);
        } else {
            self.map_iter.dec();
        }
        self.p()
    }
}

rt::leads!(SmallMapIteratorI32 => pair<i32, i32>, |this| this.arrow());

rt::leads!(SmallMapIteratorI32Less => pair<i32, Ptr<Block>>, |this| this.arrow());

rt::leads!(SmallMapIteratorUsize => pair<usize, MoveOnlyType<usize>>, |this| this.arrow());

rt::leads!(SmallMapIteratorI32Pair => pair<i32, i32>, |this| this.arrow());

rt::leads!(SmallMapIteratorI8 => pair<string, i32>, |this| this.arrow());

impl SmallMapConstIteratorI32 {
    /// Non-explicit constructor lets us convert regular iterators to const
    /// iterators.
    #[inline(always)]
    pub unsafe fn new(other: SmallMapIteratorI32Pair) -> Self {
        Self {
            array_iter: other.array_iter,
            map_iter: __hash_map_const_iterator::from___hash_value_type_hash_iterator(other.map_iter),
            _of: PhantomData,
        }
    }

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
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let result = *self;
        self.inc();
        result
    }

    #[inline(always)]
    pub unsafe fn arrow(self) -> Ptr<pair<i32, i32>> {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.arrow() }
    }
}

impl SmallMapConstIteratorStringMap {
    #[inline(always)]
    pub unsafe fn arrow(&self) -> Ptr<pair<string, CapturedOperation>> {
        if !self.array_iter.is_null() { self.array_iter } else { self.map_iter.arrow() }
    }
}

rt::leads!(SmallMapConstIteratorStringMap => pair<string, CapturedOperation>, |this| this.arrow());

rt::leads!(SmallMapConstIteratorI32 => pair<i32, i32>, |this| this.arrow());

impl SmallMap<UnorderedMapI32I32> {
    /// Allow copy-constructor and assignment, since STL allows them too.
    #[inline]
    pub unsafe fn construct_copy(&self, src: Ptr<Self>) {
        // size and functor are initted in init_from()
        self.init_from(src);
    }

    #[inline]
    pub unsafe fn assign(&self, src: Ptr<Self>) {
        if src == self.p() {
            return;
        }
        // This is not optimal. If src and dest are both using the small array, we
        // could skip the teardown and reconstruct. One problem to be resolved is
        // that the value_type itself is pair<const K, V>, and const K is not
        // assignable.
        self.dispose();
        self.init_from(src);
    }

    #[inline]
    pub unsafe fn find_mut(&self, key: Ptr<i32>) -> SmallMapIteratorI32Pair {
        let compare = rt::room!(equal_to<i32>);
        if self.using_full_map() {
            return SmallMapIteratorI32Pair::with_init_init(self.map_mut().find_mut_2(key));
        }
        for i in 0..self.size {
            if compare.call_2(self.array().cast::<pair<i32, i32>>().add(i).first, *key) {
                return SmallMapIteratorI32Pair::with_init(self.array().cast::<pair<i32, i32>>().add(i));
            }
        }
        SmallMapIteratorI32Pair::with_init(self.array().cast::<pair<i32, i32>>().add(self.size))
    }

    #[inline]
    pub unsafe fn find(&self, key: Ptr<i32>) -> SmallMapConstIteratorI32 {
        let compare = rt::room!(equal_to<i32>);
        if self.using_full_map() {
            return SmallMapConstIteratorI32::from_init(self.map().find(key));
        }
        for i in 0..self.size {
            if compare.call_2(self.array().cast::<pair<i32, i32>>().add(i).first, *key) {
                return SmallMapConstIteratorI32::from_pair(self.array().cast::<pair<i32, i32>>().add(i));
            }
        }
        SmallMapConstIteratorI32::from_pair(self.array().cast::<pair<i32, i32>>().add(self.size))
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn index(&self, key: Ptr<i32>) -> Ptr<i32> {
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
            self.convert_to_real_map();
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

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert(&self, x: Ptr<pair<i32, i32>>) -> pair<SmallMapIteratorI32Pair, bool> {
        let compare = rt::room!(equal_to<i32>);
        if self.using_full_map() {
            let ret_ = self.map.insert(x);
            return make_pair::<SmallMapIteratorI32Pair, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorI32Pair::with_init_init(ret_.first),
                ret_.second,
            );
        }
        for i in 0..self.size {
            if compare.call_2(self.array().cast::<pair<i32, i32>>().add(i).first, x.first) {
                return make_pair::<SmallMapIteratorI32Pair, bool, _, _, _, _>(
                    SmallMapIteratorI32Pair::with_init(self.array().cast::<pair<i32, i32>>().add(i)),
                    false,
                );
            }
        }
        if self.size == 4 {
            self.convert_to_real_map(); // Invalidates all iterators!
            let ret_ = self.map.insert(x);
            return make_pair::<SmallMapIteratorI32Pair, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorI32Pair::with_init_init(ret_.first),
                ret_.second,
            );
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(self.array().cast::<pair<i32, i32>>().add(self.size), *x);
        make_pair::<SmallMapIteratorI32Pair, bool, _, _, SmallMapIteratorI32Pair, bool>(
            SmallMapIteratorI32Pair::with_init(self.array().cast::<pair<i32, i32>>().add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })),
            true,
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert_hash_value_type(
        &self,
        f: __hash_map_iterator<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>,
        l: __hash_map_iterator<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>,
    ) {
        while !eq(f, l) {
            self.insert(f.deref());
            f.inc();
        }
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> SmallMapIteratorI32Pair {
        if self.using_full_map() {
            SmallMapIteratorI32Pair::with_init_init(self.map.begin_mut())
        } else {
            SmallMapIteratorI32Pair::with_init(self.array().cast())
        }
    }

    #[inline]
    pub unsafe fn begin(&self) -> SmallMapConstIteratorI32 {
        if self.using_full_map() {
            SmallMapConstIteratorI32::from_init(self.map.begin())
        } else {
            SmallMapConstIteratorI32::from_pair(self.array().cast())
        }
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> SmallMapIteratorI32Pair {
        if self.using_full_map() {
            SmallMapIteratorI32Pair::with_init_init(self.map.end_mut())
        } else {
            SmallMapIteratorI32Pair::with_init(self.array().cast::<pair<i32, i32>>().add(self.size))
        }
    }

    #[inline]
    pub unsafe fn end(&self) -> SmallMapConstIteratorI32 {
        if self.using_full_map() {
            SmallMapConstIteratorI32::from_init(self.map.end())
        } else {
            SmallMapConstIteratorI32::from_pair(self.array().cast::<pair<i32, i32>>().add(self.size))
        }
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { if self.using_full_map() { self.map.size() } else { self.size } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { if self.using_full_map() { self.map.empty() } else { self.size == 0 } }

    #[inline(always)]
    pub unsafe fn map_mut(&self) -> Ptr<UnorderedMapI32I32> {
        check!(self.using_full_map(), c"UsingFullMap()");
        self.map.p()
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageI32Pair::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(temp.array.p().cast::<pair<i32, i32>>().add(i), *self.array().cast::<pair<i32, i32>>().add(i));
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map.p());
        // Insert elements into it.
        for i in 0..4usize {
            self.map.insert_move(temp.array.p().cast::<pair<i32, i32>>().add(i));
        }
    }

    /// Helpers for constructors and destructors.
    #[inline]
    pub unsafe fn init_from(&self, src: Ptr<Self>) {
        self.m().size = src.size;
        if src.using_full_map() {
            self.functor.call(self.map.p());
            self.map.assign(src.map.p());
        } else {
            let mut i: usize = 0;
            while i < self.size {
                rt::new_at(self.array().cast::<pair<i32, i32>>().add(i), *src.array().cast::<pair<i32, i32>>().add(i));
                i += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map.destroy_2();
        }
    }
}

impl SmallMapBlock {
    #[inline]
    pub unsafe fn find(&self, key: Ptr<i32>) -> SmallMapIteratorI32Less {
        let compare = rt::room!(select_equal_key_equal_key<MapBlock>);
        if self.using_full_map() {
            return SmallMapIteratorI32Less::with_init_init(self.map_mut().find_mut(key));
        }
        for i in 0..self.size {
            if compare.call(self.array().cast::<pair<i32, Ptr<Block>>>().add(i).first, *key) {
                return SmallMapIteratorI32Less::with_init(self.array().cast::<pair<i32, Ptr<Block>>>().add(i));
            }
        }
        SmallMapIteratorI32Less::with_init(self.array().cast::<pair<i32, Ptr<Block>>>().add(self.size))
    }

    #[inline]
    pub unsafe fn index(&self, key: Ptr<i32>) -> Ptr<Ptr<Block>> {
        let compare = rt::room!(select_equal_key_equal_key<MapBlock>);
        if self.using_full_map() {
            return self.map_value().index_copy_3(key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = self.size;
        while i > 0 {
            let index = i - 1;
            if compare.call(self.array().cast::<pair<i32, Ptr<Block>>>().add(index).first, *key) {
                return self.array().cast::<pair<i32, Ptr<Block>>>().add(index).second.p();
            }
            i -= 1;
        }
        if self.size == 8 {
            self.convert_to_real_map();
            return self.map_value().index_copy_3(key);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(
            self.array().cast::<pair<i32, Ptr<Block>>>().add(self.size),
            pair::<i32, Ptr<Block>>::with_u1(*key, Ptr::null()),
        );
        self.array()
            .cast::<pair<i32, Ptr<Block>>>()
            .add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })
            .second
            .p()
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageI32Less::new();
        // Move the current elements into a temporary array.
        for i in 0..8usize {
            rt::new_at(
                temp.array.p().cast::<pair<i32, Ptr<Block>>>().add(i),
                *self.array().cast::<pair<i32, Ptr<Block>>>().add(i),
            );
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..8usize {
            self.map_value().insert_pair_move::<TreeNodeBlock, allocator<TreeNodeBlock>>(
                temp.array.p().cast::<pair<i32, Ptr<Block>>>().add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map_value().destroy_3::<allocator<TreeNodeBlock>>();
        }
    }
}

impl SmallMapI32String {
    #[inline]
    pub unsafe fn find(&self, key: Ptr<string>) -> SmallMapIteratorI8 {
        let compare = rt::room!(equal_to<string>);
        if self.using_full_map() {
            return SmallMapIteratorI8::with_init_init(self.map_mut().find_mut(key));
        }
        for i in 0..self.size {
            if compare.call_string(self.array().cast::<pair<string, i32>>().add(i).first.p(), key) {
                return SmallMapIteratorI8::with_init(self.array().cast::<pair<string, i32>>().add(i));
            }
        }
        SmallMapIteratorI8::with_init(self.array().cast::<pair<string, i32>>().add(self.size))
    }

    #[inline]
    pub unsafe fn find_string(&self, key: Ptr<string>) -> SmallMapConstIteratorStringUnorderedMap {
        let compare = rt::room!(equal_to<string>);
        if self.using_full_map() {
            return SmallMapConstIteratorStringUnorderedMap::from_init(self.map().find_3(key));
        }
        for i in 0..self.size {
            if compare.call_string(self.array().cast::<pair<string, i32>>().add(i).first.p(), key) {
                return SmallMapConstIteratorStringUnorderedMap::from_pair(
                    self.array().cast::<pair<string, i32>>().add(i),
                );
            }
        }
        SmallMapConstIteratorStringUnorderedMap::from_pair(self.array().cast::<pair<string, i32>>().add(self.size))
    }

    #[inline]
    pub unsafe fn index(&self, key: Ptr<string>) -> Ptr<i32> {
        let compare = rt::room!(equal_to<string>);
        if self.using_full_map() {
            return self.map_value().index_copy_string(key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = self.size;
        while i > 0 {
            let index = i - 1;
            if compare.call_string(self.array().cast::<pair<string, i32>>().add(index).first.p(), key) {
                return self.array().cast::<pair<string, i32>>().add(index).second.p();
            }
            i -= 1;
        }
        if self.size == 4 {
            self.convert_to_real_map();
            return self.map_value().index_copy_string(key);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(
            self.array().cast::<pair<string, i32>>().add(self.size),
            pair::<string, i32>::with_u1_3(key, Ptr::to(&mut 0)),
        );
        self.array()
            .cast::<pair<string, i32>>()
            .add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })
            .second
            .p()
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> SmallMapIteratorI8 {
        if self.using_full_map() {
            SmallMapIteratorI8::with_init_init(self.map_value().begin_mut())
        } else {
            SmallMapIteratorI8::with_init(self.array().cast())
        }
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> SmallMapIteratorI8 {
        if self.using_full_map() {
            SmallMapIteratorI8::with_init_init(self.map_value().end_mut())
        } else {
            SmallMapIteratorI8::with_init(self.array().cast::<pair<string, i32>>().add(self.size))
        }
    }

    #[inline]
    pub unsafe fn end(&self) -> SmallMapConstIteratorStringUnorderedMap {
        if self.using_full_map() {
            SmallMapConstIteratorStringUnorderedMap::from_init(self.map_value().end())
        } else {
            SmallMapConstIteratorStringUnorderedMap::from_pair(self.array().cast::<pair<string, i32>>().add(self.size))
        }
    }

    #[inline]
    pub unsafe fn clear(&self) {
        if self.using_full_map() {
            self.map_value().destroy();
        } else {
            let mut i: usize = 0;
            while i < self.size {
                self.array().cast::<pair<string, i32>>().add(i).destroy();
                i += 1;
            }
        }
        self.m().size = 0;
    }

    /// Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase(&self, position: Ptr<SmallMapIteratorI8>) -> SmallMapIteratorI8 {
        if self.using_full_map() {
            return SmallMapIteratorI8::with_init_init(self.map_value().erase(position.map_iter));
        }
        let i = rt::ptr_diff(position.array_iter, self.array().cast::<pair<string, i32>>()) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, self.size, c"i <= size_");
        self.array().cast::<pair<string, i32>>().add(i).destroy();
        self.m().size = self.size.wrapping_sub(1);
        if i != self.size {
            rt::new_at(
                self.array().cast::<pair<string, i32>>().add(i),
                pair::new_move_string_pair_2(self.array().cast::<pair<string, i32>>().add(self.size)),
            );
            self.array().cast::<pair<string, i32>>().add(self.size).destroy();
            return SmallMapIteratorI8::with_init(self.array().cast::<pair<string, i32>>().add(i));
        }
        self.end_mut()
    }

    #[inline]
    pub unsafe fn erase_string(&self, key: Ptr<string>) -> usize {
        let iter = self.find(key);
        if iter.eq::<__hash_iterator<Ptr<HashNodeI32String>>>(self.end_mut()) {
            return 0;
        }
        self.erase(iter.p());
        1
    }

    #[inline]
    pub unsafe fn count(&self, key: Ptr<string>) -> usize {
        (if self.find_string(key).eq::<__hash_const_iterator<Ptr<HashNodeI32String>>>(Ptr::to(&mut self.end())) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { if self.using_full_map() { self.map_value().size() } else { self.size } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { if self.using_full_map() { self.map_value().empty() } else { self.size == 0 } }

    #[inline(always)]
    pub unsafe fn map(&self) -> Ptr<UnorderedMapI32String> {
        check!(self.using_full_map(), c"UsingFullMap()");
        self.map_value()
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::scoped!(ConvertToRealMapStorageI8, temp = ConvertToRealMapStorageI8::new());
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                temp.array.p().cast::<pair<string, i32>>().add(i),
                pair::new_move_string_pair_2(self.array().cast::<pair<string, i32>>().add(i)),
            );
            self.array().cast::<pair<string, i32>>().add(i).destroy();
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..4usize {
            self.map_value().insert_move_string(temp.array.p().cast::<pair<string, i32>>().add(i));
            temp.array.p().cast::<pair<string, i32>>().add(i).destroy();
        }
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map_value().destroy();
        } else {
            let mut i: usize = 0;
            while i < self.size {
                self.array().cast::<pair<string, i32>>().add(i).destroy();
                i += 1;
            }
        }
    }
}

impl SmallMapCapturedOperation {
    #[inline]
    pub unsafe fn find_string(&self, key: Ptr<string>) -> SmallMapConstIteratorStringMap {
        let compare = rt::room!(select_equal_key_equal_key<MapCapturedOperation>);
        if self.using_full_map() {
            return SmallMapConstIteratorStringMap::from_init(self.map().find(key));
        }
        for i in 0..self.size {
            if compare.call(self.array.p().cast::<pair<string, CapturedOperation>>().add(i).first.p(), key) {
                return SmallMapConstIteratorStringMap::from_pair(
                    self.array.p().cast::<pair<string, CapturedOperation>>().add(i),
                );
            }
        }
        SmallMapConstIteratorStringMap::from_pair(
            self.array.p().cast::<pair<string, CapturedOperation>>().add(self.size),
        )
    }

    #[inline]
    pub unsafe fn index(&self, key: Ptr<string>) -> Ptr<CapturedOperation> {
        let compare = rt::room!(select_equal_key_equal_key<MapCapturedOperation>);
        if self.using_full_map() {
            return self.map_value().index_copy(key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = self.size;
        while i > 0 {
            let index = i - 1;
            if compare.call(self.array.p().cast::<pair<string, CapturedOperation>>().add(index).first.p(), key) {
                return self.array.p().cast::<pair<string, CapturedOperation>>().add(index).second.p();
            }
            i -= 1;
        }
        if self.size == 4 {
            self.convert_to_real_map();
            return self.map_value().index_copy(key);
        }
        // DCHECK(size < ARRAY_SIZE);
        {
            let p = self.array.p().cast::<pair<string, CapturedOperation>>().add(self.size);
            rt::temp!(t, CapturedOperation);
            *t.p().m() = rt::zeroed!(CapturedOperation);
            t.p().construct();
            p.construct_with_u1(key, t.live());
        }
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        self.array.p().cast::<pair<string, CapturedOperation>>().add(v).second.p()
    }

    #[inline(always)]
    pub unsafe fn map(&self) -> Ptr<MapCapturedOperation> {
        check!(self.using_full_map(), c"UsingFullMap()");
        self.map_value()
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::object!(temp = ConvertToRealMapStorageString::construct());
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            temp.array
                .p()
                .cast::<pair<string, CapturedOperation>>()
                .add(i)
                .construct_move(self.array.p().cast::<pair<string, CapturedOperation>>().add(i));
            self.array.p().cast::<pair<string, CapturedOperation>>().add(i).destroy_captured_operation();
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..4usize {
            self.map_value().insert(temp.array.p().cast::<pair<string, CapturedOperation>>().add(i));
            temp.array.p().cast::<pair<string, CapturedOperation>>().add(i).destroy_captured_operation();
        }
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map_value().destroy();
        } else {
            let mut i: usize = 0;
            while i < self.size {
                self.array.p().cast::<pair<string, CapturedOperation>>().add(i).destroy_captured_operation();
                i += 1;
            }
        }
    }
}

impl SmallMapMap<equal_to<i32>> {
    #[inline]
    pub unsafe fn index(&self, key: Ptr<i32>) -> Ptr<i32> {
        let compare = rt::room!(equal_to<i32>);
        if self.using_full_map() {
            return self.map_value().index_copy_2(key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = self.size;
        while i > 0 {
            let index = i - 1;
            if compare.call_2(self.array.p().cast::<pair<i32, i32>>().add(index).first, *key) {
                return self.array.p().cast::<pair<i32, i32>>().add(index).second.p();
            }
            i -= 1;
        }
        if self.size == 4 {
            self.convert_to_real_map();
            return self.map_value().index_copy_2(key);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(self.array.p().cast::<pair<i32, i32>>().add(self.size), pair::<i32, i32>::with_u1(*key, 0));
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        self.array.p().cast::<pair<i32, i32>>().add(v).second.p()
    }
}

impl SmallMapI32MoveOnlyType {
    #[inline]
    pub unsafe fn index(&self, key: Ptr<i32>) -> Ptr<MoveOnlyType<i32>> {
        let compare = rt::room!(select_equal_key_equal_key<MapI32MoveOnlyType>);
        if self.using_full_map() {
            return self.map.index_copy_5(key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = self.size;
        while i > 0 {
            let index = i - 1;
            if compare.call(self.array().cast::<pair<i32, MoveOnlyType<i32>>>().add(index).first, *key) {
                return self.array().cast::<pair<i32, MoveOnlyType<i32>>>().add(index).second.p();
            }
            i -= 1;
        }
        if self.size == 2 {
            self.convert_to_real_map();
            return self.map.index_copy_5(key);
        }
        // DCHECK(size < ARRAY_SIZE);
        self.array()
            .cast::<pair<i32, MoveOnlyType<i32>>>()
            .add(self.size)
            .construct_with_u1(*key, Ptr::to(&mut MoveOnlyType::<i32>::new()));
        self.array()
            .cast::<pair<i32, MoveOnlyType<i32>>>()
            .add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })
            .second
            .p()
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> SmallMapIteratorI32MoveOnlyType {
        if self.using_full_map() {
            SmallMapIteratorI32MoveOnlyType::with_init_init(self.map.begin_mut_4())
        } else {
            SmallMapIteratorI32MoveOnlyType::with_init(self.array().cast())
        }
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> SmallMapIteratorI32MoveOnlyType {
        if self.using_full_map() {
            SmallMapIteratorI32MoveOnlyType::with_init_init(self.map.end_mut_4())
        } else {
            SmallMapIteratorI32MoveOnlyType::with_init(
                self.array().cast::<pair<i32, MoveOnlyType<i32>>>().add(self.size),
            )
        }
    }

    #[inline]
    pub unsafe fn erase(&self, position: Ptr<SmallMapIteratorI32MoveOnlyType>) -> SmallMapIteratorI32MoveOnlyType {
        if self.using_full_map() {
            return SmallMapIteratorI32MoveOnlyType::with_init_init(self.map.erase_tree_iterator_2(position.map_iter));
        }
        let i = rt::ptr_diff(position.array_iter, self.array().cast::<pair<i32, MoveOnlyType<i32>>>()) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, self.size, c"i <= size_");
        self.m().size = self.size.wrapping_sub(1);
        if i != self.size {
            self.array()
                .cast::<pair<i32, MoveOnlyType<i32>>>()
                .add(i)
                .construct_move(self.array().cast::<pair<i32, MoveOnlyType<i32>>>().add(self.size));
            return SmallMapIteratorI32MoveOnlyType::with_init(
                self.array().cast::<pair<i32, MoveOnlyType<i32>>>().add(i),
            );
        }
        self.end_mut()
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { if self.using_full_map() { self.map.size() } else { self.size } }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageI32MoveOnlyType::new();
        // Move the current elements into a temporary array.
        for i in 0..2usize {
            temp.array
                .p()
                .cast::<pair<i32, MoveOnlyType<i32>>>()
                .add(i)
                .construct_move(self.array().cast::<pair<i32, MoveOnlyType<i32>>>().add(i));
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map.p());
        // Insert elements into it.
        for i in 0..2usize {
            self.map.insert_i32(temp.array.p().cast::<pair<i32, MoveOnlyType<i32>>>().add(i));
        }
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map.destroy_4();
        }
    }
}

impl SmallMapUsizeMoveOnlyType {
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace(
        &self,
        args: Ptr<usize>,
        args_2: Ptr<MoveOnlyType<usize>>,
    ) -> pair<SmallMapIteratorUsize, bool> {
        let compare = rt::room!(select_equal_key_equal_key<MapUsizeMoveOnlyType>);
        if self.using_full_map() {
            let ret_ = self.map_value().emplace_ref(args, args_2);
            return make_pair::<SmallMapIteratorUsize, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        rt::local!(x = pair::<usize, MoveOnlyType<usize>>::construct_with_u1(*args, args_2));
        for i in 0..self.size {
            if compare.call(self.array.p().cast::<pair<usize, MoveOnlyType<usize>>>().add(i).first, x.first) {
                return make_pair::<SmallMapIteratorUsize, bool, _, _, _, _>(
                    SmallMapIteratorUsize::with_init(self.array.p().cast::<pair<usize, MoveOnlyType<usize>>>().add(i)),
                    false,
                );
            }
        }
        if self.size == 4 {
            self.convert_to_real_map(); // Invalidates all iterators!
            let ret_ = self.map_value().emplace_usize_pair(x);
            return make_pair::<SmallMapIteratorUsize, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        // DCHECK(size < ARRAY_SIZE);
        self.array.p().cast::<pair<usize, MoveOnlyType<usize>>>().add(self.size).construct_move(x);
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        make_pair::<SmallMapIteratorUsize, bool, _, _, _, _>(
            SmallMapIteratorUsize::with_init(self.array.p().cast::<pair<usize, MoveOnlyType<usize>>>().add(v)),
            true,
        )
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { if self.using_full_map() { self.map_value().empty() } else { self.size == 0 } }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageUsize::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            temp.array
                .p()
                .cast::<pair<usize, MoveOnlyType<usize>>>()
                .add(i)
                .construct_move(self.array.p().cast::<pair<usize, MoveOnlyType<usize>>>().add(i));
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..4usize {
            self.map_value().insert(temp.array.p().cast::<pair<usize, MoveOnlyType<usize>>>().add(i));
        }
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.using_full_map() {
            self.map_value().destroy_3::<allocator<TreeNodeUsizeMoveOnlyType>>();
        }
    }
}

impl SmallMapUnorderedMapAddItemInitializer {
    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageUnorderedMapAddItemInitializer::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(temp.array.p().cast::<pair<i32, i32>>().add(i), *self.array().cast::<pair<i32, i32>>().add(i));
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map.p());
        // Insert elements into it.
        for i in 0..4usize {
            self.map.insert_move(temp.array.p().cast::<pair<i32, i32>>().add(i));
        }
    }
}

impl SmallMapFn {
    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageFn::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(temp.array.p().cast::<pair<i32, i32>>().add(i), *self.array().cast::<pair<i32, i32>>().add(i));
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        rt::known(self.functor)(self.map.p().raw());
        // Insert elements into it.
        for i in 0..4usize {
            self.map.insert_move(temp.array.p().cast::<pair<i32, i32>>().add(i));
        }
    }
}

impl rt::Destroy for SmallMapUsizeMoveOnlyType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapUsizeMoveOnlyType) { SmallMapUsizeMoveOnlyType::destroy(&*this) }
}

impl rt::Destroy for SmallMapI32String {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMapI32String) { SmallMapI32String::destroy(&*this) }
}
