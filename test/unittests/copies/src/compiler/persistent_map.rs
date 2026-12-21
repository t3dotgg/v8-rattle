// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use std::marker::PhantomData;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::ne_tree_const_iterator;
use crate::src::base::hashing::hash;
use crate::src::compiler::persistent_map::{
    FocusedTreeI32BadHash, FocusedTreeI32BadHash_2, FocusedTreeI32I32, FocusedTreeU32, ForEachDifferenceClosureI32,
    HashValue, IterationOrder, KeyValue, PersistentMapBit, PersistentMapI32, PersistentMapIteratorU32, may_be_unequal,
};
use crate::src::zone::zone_containers::ZoneMapLess;
use crate::test_::unittests::compiler::persistent_unittest::{
    PersistentMapTestForEachDifferenceTestTestBodyBadHash, PersistentMapTestIterationOrderTestTestBodyBadHash,
    PersistentMapTestZipTestTestBodyBadHash,
};
use rt::{Place as _, Ptr, Text as _};

impl may_be_unequal<i32> {
    #[inline]
    pub unsafe fn call(&self, a: i32, b: i32) -> bool { a != b }
}

impl may_be_unequal<u32> {
    #[inline]
    pub unsafe fn call(&self, a: u32, b: u32) -> bool { a != b }
}

impl IterationOrder<i32, i32, PersistentMapTestIterationOrderTestTestBodyBadHash> {
    #[inline]
    pub unsafe fn call(self, a: Ptr<i32>, b: Ptr<i32>) -> bool {
        let hash_a = HashValue::<i32, i32, PersistentMapTestIterationOrderTestTestBodyBadHash>::new(
            Ptr::to(&mut rt::zeroed!(PersistentMapTestIterationOrderTestTestBodyBadHash)).call(*a as u32),
        );
        let hash_b = HashValue::<i32, i32, PersistentMapTestIterationOrderTestTestBodyBadHash>::new(
            Ptr::to(&mut rt::zeroed!(PersistentMapTestIterationOrderTestTestBodyBadHash)).call(*b as u32),
        );
        if hash_a.eq(hash_b) { *a < *b } else { hash_a.lt(hash_b) }
    }
}

impl PersistentMapI32<i32> {
    #[inline]
    pub unsafe fn get(&self, key: Ptr<i32>) -> Ptr<i32> {
        let key_hash = <HashValue<i32, i32>>::new(rt::zeroed!(hash<i32>).call_i32(*key));
        let tree = self.find_hash(key_hash);
        self.get_focused_value(tree, key)
    }

    /// Modify an entry in-place, avoiding repeated search.
    /// `F` is a functional that expects a `Value*` parameter to modify it.
    pub unsafe fn modify(&self, mut key: i32, f: impl Fn(Ptr<i32>) + Copy) {
        let key_hash = <HashValue<i32, i32>>::new(rt::zeroed!(hash<i32>).call_i32(key));
        rt::local!(path, array<Ptr<FocusedTreeI32I32>, 32>);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMapLess<i32, i32>> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !Ptr::to(&mut rt::zeroed!(may_be_unequal<i32>)).call(*old_value, new_value) {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && *old.key_value.key() == key) {
            more = self.zone.make_i32::<i32>(self.zone);
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                more.erase_value(old.key_value.key());
                more.emplace_i32(old.key_value.key(), old.key_value.value());
            }
            more.erase_value(key.p());
            more.emplace(key.p(), new_value.p());
        }
        let size: usize = size_of::<FocusedTreeI32I32>()
            .wrapping_add((length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<Ptr<FocusedTreeI32I32>>()));
        let tree = rt::new_at(
            self.zone.allocate(size).cast::<FocusedTreeI32I32>(),
            FocusedTreeI32I32 {
                key_value: KeyValue::new(key, new_value),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }
}

impl PersistentMapI32<u32, PersistentMapTestZipTestTestBodyBadHash> {
    #[inline]
    pub unsafe fn get(&self, key: Ptr<i32>) -> Ptr<u32> {
        let key_hash = HashValue::<i32, u32, PersistentMapTestZipTestTestBodyBadHash>::new(
            Ptr::to(&mut rt::zeroed!(PersistentMapTestZipTestTestBodyBadHash)).call(*key as u32),
        );
        let tree = self.find_hash(key_hash);
        self.get_focused_value(tree, key)
    }

    pub unsafe fn modify(&self, mut key: i32, f: impl Fn(Ptr<u32>) + Copy) {
        let key_hash = HashValue::<i32, u32, PersistentMapTestZipTestTestBodyBadHash>::new(
            Ptr::to(&mut rt::zeroed!(PersistentMapTestZipTestTestBodyBadHash)).call(key as u32),
        );
        rt::local!(path, array<Ptr<FocusedTreeU32>, 32>);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMapLess<i32, u32>> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !Ptr::to(&mut rt::zeroed!(may_be_unequal<u32>)).call(*old_value, new_value) {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && *old.key_value.key() == key) {
            more = self.zone.make_i32::<u32>(self.zone);
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                more.erase_value(old.key_value.key());
                more.emplace_i32(old.key_value.key(), old.key_value.value());
            }
            more.erase_value(key.p());
            more.emplace_ref(key.p(), new_value.p());
        }
        let size: usize = size_of::<FocusedTreeU32>()
            .wrapping_add((length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<Ptr<FocusedTreeU32>>()));
        let tree = rt::new_at(
            self.zone.allocate(size).cast::<FocusedTreeU32>(),
            FocusedTreeU32 {
                key_value: KeyValue::new(key, new_value),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }
}

impl PersistentMapI32<i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash> {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.tree == other.tree {
            return true;
        }
        if self.def_value != other.def_value {
            return false;
        }
        self.for_each_difference::<Ptr<i32>>(other, |_: Ptr<i32>, _: Ptr<i32>, _: Ptr<i32>| -> bool { false })
    }

    pub unsafe fn modify(&self, mut key: i32, f: impl Fn(Ptr<i32>) + Copy) {
        let key_hash = HashValue::<i32, i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash>::new(
            Ptr::to(&mut rt::zeroed!(PersistentMapTestForEachDifferenceTestTestBodyBadHash)).call(key as u32),
        );
        rt::local!(path, array<Ptr<FocusedTreeI32BadHash>, 32>);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMapLess<i32, i32>> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !Ptr::to(&mut rt::zeroed!(may_be_unequal<i32>)).call(*old_value, new_value) {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && *old.key_value.key() == key) {
            more = self.zone.make_i32::<i32>(self.zone);
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                more.erase_value(old.key_value.key());
                more.emplace_i32(old.key_value.key(), old.key_value.value());
            }
            more.erase_value(key.p());
            more.emplace(key.p(), new_value.p());
        }
        let size: usize = size_of::<FocusedTreeI32BadHash>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<Ptr<FocusedTreeI32BadHash>>()),
        );
        let tree = rt::new_at(
            self.zone.allocate(size).cast::<FocusedTreeI32BadHash>(),
            FocusedTreeI32BadHash {
                key_value: KeyValue::new(key, new_value),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }

    /// {ForEachDifference} for the nodes at tree level {level} on the paths of {a}
    /// and {b}. {nullptr} stands for an empty tree.
    pub unsafe fn for_each_difference_focused_tree_i32(
        &self,
        a: Ptr<FocusedTreeI32BadHash>,
        b: Ptr<FocusedTreeI32BadHash>,
        level_: i32,
        f: impl Fn(Ptr<i32>, Ptr<i32>, Ptr<i32>) -> bool + Copy,
    ) -> bool {
        if a == b {
            return true;
        }
        if (!a.is_null() && level_ < a.length as i32)
            || (!b.is_null() && level_ < b.length as i32)
            || (!a.is_null() && !b.is_null() && a.key_hash.ne(b.key_hash))
        {
            {
                let mut t = rt::room!([PersistentMapBit; 2]);
                *t.p().cast::<PersistentMapBit>().m() = PersistentMapBit::Left;
                *t.p().cast::<PersistentMapBit>().add(1).m() = PersistentMapBit::Right;
                let range = initializer_list::<PersistentMapBit>::of(t.p().raw());
                for bit in rt::values(range.begin(), range.end()) {
                    if !self.for_each_difference_focused_tree_i32(
                        if !a.is_null() { Self::get_child(a, level_, bit) } else { Ptr::null() },
                        if !b.is_null() { Self::get_child(b, level_, bit) } else { Ptr::null() },
                        level_.wrapping_add(1),
                        f,
                    ) {
                        return false;
                    }
                }
            }
            return true;
        }
        // Both are leaves with the same hash value, or one of them is empty.
        let for_each_value = ForEachDifferenceClosureI32 { this_: self.p(), _of: PhantomData };
        for_each_value.call(a, move |key: Ptr<i32>, value_a: Ptr<i32>| -> bool {
            let value_b = self.get_focused_value(b, key);
            *value_a == *value_b || f(key, value_a, value_b)
        }) && for_each_value.call(b, move |key: Ptr<i32>, value_b: Ptr<i32>| -> bool {
            // The keys with a value in {a} had their turn above.
            let value_a = self.get_focused_value(a, key);
            *value_a != self.def_value || f(key, value_a, value_b)
        })
    }
}

impl PersistentMapIteratorU32 {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        loop {
            if self.current.is_null() {
                // Iterator is past the end.
                return self.p();
            }
            if !self.current.more.is_null() {
                // DCHECK(more_iter != current->more->end());
                self.more_iter.inc();
                if ne_tree_const_iterator(self.more_iter, self.current.more.end()) {
                    return self.p();
                }
            }
            if self.level_ == 0 {
                self.assign_move(Ptr::to(&mut Self::end(self.def_value)));
                return self.p();
            }
            self.m().level_ = self.level_.wrapping_sub(1);
            while matches!(self.current.key_hash.index(self.level_), PersistentMapBit::Right)
                || (*self.path.index_mut(self.level_ as usize)).is_null()
            {
                if self.level_ == 0 {
                    self.assign_move(Ptr::to(&mut Self::end(self.def_value)));
                    return self.p();
                }
                self.m().level_ = self.level_.wrapping_sub(1);
            }
            let first_right_alternative = *self.path.index_mut(self.level_ as usize);
            self.m().level_ = self.level_.wrapping_add(1);
            self.m().current = PersistentMapI32::find_leftmost(first_right_alternative, self.level_.p(), self.path.p());
            if !self.current.more.is_null() {
                self.m().more_iter = self.current.more.begin();
            }
            if self.deref().second != *self.def_value() {
                break;
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn begin(tree: Ptr<FocusedTreeU32>, def_value: u32) -> Self {
        rt::local!(i = Self::construct(def_value));
        i.m().current = PersistentMapI32::find_leftmost(tree, i.level_.p(), i.path.p());
        if !i.current.more.is_null() {
            i.m().more_iter = i.current.more.begin();
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !i.is_end() && (*i).deref().second == def_value {
            i.inc();
        }
        *i
    }
}

impl PersistentMapI32<i32, PersistentMapTestIterationOrderTestTestBodyBadHash> {
    pub unsafe fn modify(&self, mut key: i32, f: impl Fn(Ptr<i32>) + Copy) {
        let key_hash = HashValue::<i32, i32, PersistentMapTestIterationOrderTestTestBodyBadHash>::new(
            Ptr::to(&mut rt::zeroed!(PersistentMapTestIterationOrderTestTestBodyBadHash)).call(key as u32),
        );
        rt::local!(path, array<Ptr<FocusedTreeI32BadHash_2>, 32>);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMapLess<i32, i32>> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !Ptr::to(&mut rt::zeroed!(may_be_unequal<i32>)).call(*old_value, new_value) {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && *old.key_value.key() == key) {
            more = self.zone.make_i32::<i32>(self.zone);
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                more.erase_value(old.key_value.key());
                more.emplace_i32(old.key_value.key(), old.key_value.value());
            }
            more.erase_value(key.p());
            more.emplace(key.p(), new_value.p());
        }
        let size: usize = size_of::<FocusedTreeI32BadHash_2>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<Ptr<FocusedTreeI32BadHash_2>>()),
        );
        let tree = rt::new_at(
            self.zone.allocate(size).cast::<FocusedTreeI32BadHash_2>(),
            FocusedTreeI32BadHash_2 {
                key_value: KeyValue::new(key, new_value),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }
}
