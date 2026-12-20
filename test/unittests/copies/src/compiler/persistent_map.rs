// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use crate::lib::array::array;
use crate::lib::map::{
    LazySynthThreeWayComparatorI32I32Void, LazySynthThreeWayComparatorU32I32, MapConstIteratorI32I32,
    MapConstIteratorU32I32, MapI32I32ZoneAllocator, MapU32I32ZoneAllocator, ne_tree_const_iterator,
};
use crate::lib::tree::{TreeNodeI32I32ValueType, TreeNodeU32I32};
use crate::src::base::hashing::hash;
use crate::src::compiler::persistent_map::{
    FocusedTreeI32, FocusedTreeU32, HashValue, KeyValue, PersistentMapBit, PersistentMapI32, PersistentMapIteratorI32,
    PersistentMapIteratorU32, ZipIterableI32, may_be_unequal,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneMapLess;
use crate::test_::unittests::compiler::persistent_unittest::bad_hash;

impl may_be_unequal<i32> {
    #[inline]
    pub unsafe fn call_i32(this: *mut Self, a: i32, b: i32) -> bool { a != b }
}

impl may_be_unequal<u32> {
    #[inline]
    pub unsafe fn call_u32(this: *mut Self, a: u32, b: u32) -> bool { a != b }
}

impl PersistentMapI32<i32> {
    #[inline]
    pub unsafe fn get(this: *const Self, key: *const i32) -> *const i32 {
        let key_hash = <HashValue<i32, i32>>::new(rt::zeroed!(hash<i32>).call_i32(*key));
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value(this, tree, key)
    }

    /// Add or overwrite an existing key-value pair.
    pub unsafe fn set(this: *mut Self, key: i32, mut new_value: i32) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut i32| {
            *value = *new_value;
        });
    }

    /// Modify an entry in-place, avoiding repeated search.
    /// `F` is a functional that expects a `Value*` parameter to modify it.
    pub unsafe fn modify(this: *mut Self, mut key: i32, f: impl Fn(*mut i32) + Copy) {
        let key_hash = <HashValue<i32, i32>>::new(rt::zeroed!(hash<i32>).call_i32(key));
        rt::local!(path, array<*const FocusedTreeI32, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapLess<i32, i32> = std::ptr::null_mut::<ZoneMapLess<i32, i32>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !may_be_unequal::<i32>::call_i32(&mut rt::zeroed!(may_be_unequal<i32>), *old_value, new_value) {
            return;
        }
        if !old.is_null() && !((*old).more.is_null() && *<KeyValue<i32, i32>>::key(&raw const (*old).key_value) == key)
        {
            more = Zone::make_zone::<ZoneMapLess<i32, i32>>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapLess::<i32, i32>::assign(more, (*old).more);
            } else {
                MapI32I32ZoneAllocator::erase_k::<LazySynthThreeWayComparatorI32I32Void, (), ()>(
                    more as *mut MapI32I32ZoneAllocator,
                    <KeyValue<i32, i32>>::key(&raw const (*old).key_value),
                );
                MapI32I32ZoneAllocator::emplace::<*const i32, *const i32, *const i32, *const i32>(
                    more as *mut MapI32I32ZoneAllocator,
                    <KeyValue<i32, i32>>::key(&raw const (*old).key_value),
                    <KeyValue<i32, i32>>::value(&raw const (*old).key_value),
                );
            }
            MapI32I32ZoneAllocator::erase_k::<LazySynthThreeWayComparatorI32I32Void, (), ()>(
                more as *mut MapI32I32ZoneAllocator,
                &raw const key,
            );
            MapI32I32ZoneAllocator::emplace::<*mut i32, *mut i32, *mut i32, *mut i32>(
                more as *mut MapI32I32ZoneAllocator,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<FocusedTreeI32>()
            .wrapping_add((length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<*const FocusedTreeI32>()));
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut FocusedTreeI32,
            FocusedTreeI32 {
                key_value: <KeyValue<i32, i32>>::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<FocusedTreeI32>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *FocusedTreeI32::path_mut(tree, i) = *array::<*const FocusedTreeI32, 32>::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

impl PersistentMapI32<u32, bad_hash> {
    #[inline]
    pub unsafe fn get(this: *const Self, key: *const i32) -> *const u32 {
        let key_hash = HashValue::<i32, u32, bad_hash>::new(bad_hash::call(&mut rt::zeroed!(bad_hash), *key as u32));
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value(this, tree, key)
    }

    #[inline]
    pub unsafe fn zip(this: *const Self, other: *const Self) -> ZipIterableI32 {
        ZipIterableI32 { a: *this, b: *other, _of: std::marker::PhantomData }
    }

    pub unsafe fn set(this: *mut Self, key: i32, mut new_value: u32) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut u32| {
            *value = *new_value;
        });
    }

    pub unsafe fn modify(this: *mut Self, mut key: i32, f: impl Fn(*mut u32) + Copy) {
        let key_hash = HashValue::<i32, u32, bad_hash>::new(bad_hash::call(&mut rt::zeroed!(bad_hash), key as u32));
        rt::local!(path, array<*const FocusedTreeU32, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapLess<i32, u32> = std::ptr::null_mut::<ZoneMapLess<i32, u32>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !may_be_unequal::<u32>::call_u32(&mut rt::zeroed!(may_be_unequal<u32>), *old_value, new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *KeyValue::<i32, u32, bad_hash>::key(&raw const (*old).key_value) == key)
        {
            more = Zone::make_zone::<ZoneMapLess<i32, u32>>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapLess::<i32, u32>::assign(more, (*old).more);
            } else {
                MapU32I32ZoneAllocator::erase_k::<LazySynthThreeWayComparatorU32I32, (), ()>(
                    more as *mut MapU32I32ZoneAllocator,
                    KeyValue::<i32, u32, bad_hash>::key(&raw const (*old).key_value),
                );
                MapU32I32ZoneAllocator::emplace::<*const i32, *const u32, *const i32, *const u32>(
                    more as *mut MapU32I32ZoneAllocator,
                    KeyValue::<i32, u32, bad_hash>::key(&raw const (*old).key_value),
                    KeyValue::<i32, u32, bad_hash>::value(&raw const (*old).key_value),
                );
            }
            MapU32I32ZoneAllocator::erase_k::<LazySynthThreeWayComparatorU32I32, (), ()>(
                more as *mut MapU32I32ZoneAllocator,
                &raw const key,
            );
            MapU32I32ZoneAllocator::emplace::<*mut i32, *mut u32, *mut i32, *mut u32>(
                more as *mut MapU32I32ZoneAllocator,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<FocusedTreeU32>()
            .wrapping_add((length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<*const FocusedTreeU32>()));
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut FocusedTreeU32,
            FocusedTreeU32 {
                key_value: KeyValue::<i32, u32, bad_hash>::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<FocusedTreeU32>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *FocusedTreeU32::path_mut(tree, i) = *array::<*const FocusedTreeU32, 32>::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

impl PersistentMapIteratorI32 {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                MapConstIteratorI32I32::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<i32, i32, TreeNodeI32I32ValueType>(
                    (*this).more_iter,
                    MapI32I32ZoneAllocator::end((*(*this).current).more as *const MapI32I32ZoneAllocator),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                Self::assign_move(this, &mut Self::end((*this).def_value));
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while matches!((*(*this).current).key_hash.index((*this).level_), PersistentMapBit::Right)
                || (*array::<*const FocusedTreeI32, 32>::index_mut(&raw mut (*this).path, (*this).level_ as usize))
                    .is_null()
            {
                if (*this).level_ == 0 {
                    Self::assign_move(this, &mut Self::end((*this).def_value));
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *array::<*const FocusedTreeI32, 32>::index_mut(&raw mut (*this).path, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = <PersistentMapI32<i32>>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter =
                    MapI32I32ZoneAllocator::begin((*(*this).current).more as *const MapI32I32ZoneAllocator);
            }
            if Self::deref_2(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin(tree: *const FocusedTreeI32, def_value: i32) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current = <PersistentMapI32<i32>>::find_leftmost(tree, &raw mut (*i).level_, &raw mut (*i).path);
        if !(*(*i).current).more.is_null() {
            (*i).more_iter = MapI32I32ZoneAllocator::begin((*(*i).current).more as *const MapI32I32ZoneAllocator);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::deref_2(i).second == def_value {
            Self::inc(i);
        }
        *i
    }
}

impl PersistentMapIteratorU32 {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                MapConstIteratorU32I32::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<i32, u32, TreeNodeU32I32>(
                    (*this).more_iter,
                    MapU32I32ZoneAllocator::end((*(*this).current).more as *const MapU32I32ZoneAllocator),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                Self::assign_move(this, &mut Self::end((*this).def_value));
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while matches!((*(*this).current).key_hash.index((*this).level_), PersistentMapBit::Right)
                || (*array::<*const FocusedTreeU32, 32>::index_mut(&raw mut (*this).path, (*this).level_ as usize))
                    .is_null()
            {
                if (*this).level_ == 0 {
                    Self::assign_move(this, &mut Self::end((*this).def_value));
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *array::<*const FocusedTreeU32, 32>::index_mut(&raw mut (*this).path, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = PersistentMapI32::<u32, bad_hash>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter =
                    MapU32I32ZoneAllocator::begin((*(*this).current).more as *const MapU32I32ZoneAllocator);
            }
            if Self::deref_2(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin(tree: *const FocusedTreeU32, def_value: u32) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current = PersistentMapI32::<u32, bad_hash>::find_leftmost(tree, &raw mut (*i).level_, &raw mut (*i).path);
        if !(*(*i).current).more.is_null() {
            (*i).more_iter = MapU32I32ZoneAllocator::begin((*(*i).current).more as *const MapU32I32ZoneAllocator);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::deref_2(i).second == def_value {
            Self::inc(i);
        }
        *i
    }
}
