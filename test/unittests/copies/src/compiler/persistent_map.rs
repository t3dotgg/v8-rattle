// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use crate::lib::array::array;
use crate::lib::map::{
    MapI32I32PairZoneAllocator, MapU32I32PairZoneAllocator, __map_const_iterator, ne_tree_const_iterator,
};
use crate::lib::tree::{TreeConstIteratorI32ValueTypeI32, TreeConstIteratorI32ValueTypeU32, TreeNodeI32I32, TreeNodeU32I32};
use crate::src::base::hashing::hash;
use crate::src::compiler::persistent_map::{
    PersistentMapBit, PersistentMapFocusedTreeI32, PersistentMapFocusedTreeU32, PersistentMapHashValue,
    PersistentMapHashValueBadHash, PersistentMapIteratorBadHash, PersistentMapIteratorI32I32, PersistentMapKeyValue,
    PersistentMapKeyValueBadHash, PersistentMapSetClosure, PersistentMapSetClosureBadHash,
    PersistentMapZipIterableBadHash, PersistentMap_2, may_be_unequal,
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

impl PersistentMap_2<i32> {
    #[inline]
    pub unsafe fn get(this: *const Self, key: *const i32) -> *const i32 {
        let key_hash = <PersistentMapHashValue<i32, i32>>::new(rt::zeroed!(hash<i32>).call_i32(*key));
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value(this, tree, key)
    }

    /// Modify an entry in-place, avoiding repeated search.
    /// `F` is a functional that expects a `Value*` parameter to modify it.
    pub unsafe fn modify(this: *mut Self, mut key: i32, f: PersistentMapSetClosure<i32, i32>) {
        let key_hash = <PersistentMapHashValue<i32, i32>>::new(rt::zeroed!(hash<i32>).call_i32(key));
        rt::local!(path, array<*const PersistentMapFocusedTreeI32, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapLess<i32, i32> = std::ptr::null_mut::<ZoneMapLess<i32, i32>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        <PersistentMapSetClosure<i32, i32>>::call(&raw const f, &raw mut new_value);
        if !may_be_unequal::<i32>::call_i32(&mut rt::zeroed!(may_be_unequal<i32>), *old_value, new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *<PersistentMapKeyValue<i32, i32>>::key(&raw const (*old).key_value) == key)
        {
            more = Zone::make_zone::<ZoneMapLess<i32, i32>>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapLess::<i32, i32>::assign(more, (*old).more);
            } else {
                MapI32I32PairZoneAllocator::erase_k::<(), ()>(
                    more as *mut MapI32I32PairZoneAllocator,
                    <PersistentMapKeyValue<i32, i32>>::key(&raw const (*old).key_value),
                );
                MapI32I32PairZoneAllocator::emplace::<*const i32, *const i32, *const i32, *const i32, (), ()>(
                    more as *mut MapI32I32PairZoneAllocator,
                    <PersistentMapKeyValue<i32, i32>>::key(&raw const (*old).key_value),
                    <PersistentMapKeyValue<i32, i32>>::value(&raw const (*old).key_value),
                );
            }
            MapI32I32PairZoneAllocator::erase_k::<(), ()>(more as *mut MapI32I32PairZoneAllocator, &raw const key);
            MapI32I32PairZoneAllocator::emplace::<*mut i32, *mut i32, *mut i32, *mut i32, (), ()>(
                more as *mut MapI32I32PairZoneAllocator,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMapFocusedTreeI32>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<*const PersistentMapFocusedTreeI32>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut PersistentMapFocusedTreeI32,
            PersistentMapFocusedTreeI32 {
                key_value: <PersistentMapKeyValue<i32, i32>>::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMapFocusedTreeI32>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMapFocusedTreeI32::path(tree, i) =
                *array::<*const PersistentMapFocusedTreeI32, 32>::index(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

impl PersistentMap_2<u32, bad_hash> {
    #[inline]
    pub unsafe fn get(this: *const Self, key: *const i32) -> *const u32 {
        let key_hash = PersistentMapHashValueBadHash::new(bad_hash::call(&mut rt::zeroed!(bad_hash), *key as u32));
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value(this, tree, key)
    }

    #[inline]
    pub unsafe fn zip(this: *const Self, other: *const Self) -> PersistentMapZipIterableBadHash {
        PersistentMapZipIterableBadHash { a: *this, b: *other, _of: std::marker::PhantomData }
    }

    pub unsafe fn modify(this: *mut Self, mut key: i32, f: PersistentMapSetClosureBadHash) {
        let key_hash = PersistentMapHashValueBadHash::new(bad_hash::call(&mut rt::zeroed!(bad_hash), key as u32));
        rt::local!(path, array<*const PersistentMapFocusedTreeU32, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapLess<i32, u32> = std::ptr::null_mut::<ZoneMapLess<i32, u32>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMapSetClosureBadHash::call(&raw const f, &raw mut new_value);
        if !may_be_unequal::<u32>::call_u32(&mut rt::zeroed!(may_be_unequal<u32>), *old_value, new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *PersistentMapKeyValueBadHash::key(&raw const (*old).key_value) == key)
        {
            more = Zone::make_zone::<ZoneMapLess<i32, u32>>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapLess::<i32, u32>::assign(more, (*old).more);
            } else {
                MapU32I32PairZoneAllocator::erase_k::<(), ()>(
                    more as *mut MapU32I32PairZoneAllocator,
                    PersistentMapKeyValueBadHash::key(&raw const (*old).key_value),
                );
                MapU32I32PairZoneAllocator::emplace::<*const i32, *const u32, *const i32, *const u32, (), ()>(
                    more as *mut MapU32I32PairZoneAllocator,
                    PersistentMapKeyValueBadHash::key(&raw const (*old).key_value),
                    PersistentMapKeyValueBadHash::value(&raw const (*old).key_value),
                );
            }
            MapU32I32PairZoneAllocator::erase_k::<(), ()>(more as *mut MapU32I32PairZoneAllocator, &raw const key);
            MapU32I32PairZoneAllocator::emplace::<*mut i32, *mut u32, *mut i32, *mut u32, (), ()>(
                more as *mut MapU32I32PairZoneAllocator,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMapFocusedTreeU32>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<*const PersistentMapFocusedTreeU32>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut PersistentMapFocusedTreeU32,
            PersistentMapFocusedTreeU32 {
                key_value: PersistentMapKeyValueBadHash::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMapFocusedTreeU32>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMapFocusedTreeU32::path(tree, i) =
                *array::<*const PersistentMapFocusedTreeU32, 32>::index(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

impl PersistentMapIteratorI32I32 {
    #[inline]
    pub unsafe fn inc_i32(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                __map_const_iterator::<TreeConstIteratorI32ValueTypeI32>::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<i32, i32, TreeNodeI32I32>(
                    (*this).more_iter,
                    MapI32I32PairZoneAllocator::end_const((*(*this).current).more as *const MapI32I32PairZoneAllocator),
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
                || (*array::<*const PersistentMapFocusedTreeI32, 32>::index(
                    &raw mut (*this).path,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    Self::assign_move(this, &mut Self::end((*this).def_value));
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *array::<*const PersistentMapFocusedTreeI32, 32>::index(&raw mut (*this).path, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = <PersistentMap_2<i32>>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter = MapI32I32PairZoneAllocator::begin_const(
                    (*(*this).current).more as *const MapI32I32PairZoneAllocator,
                );
            }
            if Self::deref_2(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin_i32(tree: *const PersistentMapFocusedTreeI32, def_value: i32) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current = <PersistentMap_2<i32>>::find_leftmost(tree, &raw mut (*i).level_, &raw mut (*i).path);
        if !(*(*i).current).more.is_null() {
            (*i).more_iter =
                MapI32I32PairZoneAllocator::begin_const((*(*i).current).more as *const MapI32I32PairZoneAllocator);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::deref_2(i).second == def_value {
            Self::inc_i32(i);
        }
        *i
    }
}

impl PersistentMapIteratorBadHash {
    #[inline]
    pub unsafe fn inc_u32(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                __map_const_iterator::<TreeConstIteratorI32ValueTypeU32>::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<i32, u32, TreeNodeU32I32>(
                    (*this).more_iter,
                    MapU32I32PairZoneAllocator::end_const((*(*this).current).more as *const MapU32I32PairZoneAllocator),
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
                || (*array::<*const PersistentMapFocusedTreeU32, 32>::index(
                    &raw mut (*this).path,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    Self::assign_move(this, &mut Self::end((*this).def_value));
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *array::<*const PersistentMapFocusedTreeU32, 32>::index(&raw mut (*this).path, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = PersistentMap_2::<u32, bad_hash>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter = MapU32I32PairZoneAllocator::begin_const(
                    (*(*this).current).more as *const MapU32I32PairZoneAllocator,
                );
            }
            if Self::deref_2(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin_u32(tree: *const PersistentMapFocusedTreeU32, def_value: u32) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current = PersistentMap_2::<u32, bad_hash>::find_leftmost(tree, &raw mut (*i).level_, &raw mut (*i).path);
        if !(*(*i).current).more.is_null() {
            (*i).more_iter =
                MapU32I32PairZoneAllocator::begin_const((*(*i).current).more as *const MapU32I32PairZoneAllocator);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::deref_2(i).second == def_value {
            Self::inc_u32(i);
        }
        *i
    }
}
