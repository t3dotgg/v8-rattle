// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-cache.h

use std::marker::PhantomData;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{__hash_node, __hash_node_destructor};
use crate::lib::memory::unique_ptr_2;
use crate::lib::unordered_map::{
    UnorderedMapNodeI32, UnorderedMapNodeIsizePair, UnorderedMapPairZoneAllocator, __hash_map_iterator,
    __unordered_map_equal, __unordered_map_hasher, eq,
};
use crate::lib::utility::pair;
use crate::opaque::__hash_value_type;
use crate::src::base::small_map;
use crate::src::base::hashing::{Call, hash};
use crate::src::compiler::node::Node;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{NodeVector, ZoneUnorderedMap};

/// A cache for nodes based on a key. Useful for implementing canonicalization of
/// nodes such as constants, parameters, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCache<Key> {
    pub map: ZoneUnorderedMap<Key, *mut Node, hash<Key>, equal_to<Key>>,
    pub _of: PhantomData<Key>,
}

pub type Int32NodeCache = NodeCache<i32>;

pub type Int64NodeCache = NodeCache<isize>;

pub type RelocInt32NodeCache = NodeCache<pair<i32, i8>>;

pub type RelocInt64NodeCache = NodeCache<pair<isize, i8>>;

impl<Key: Copy> NodeCache<Key> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneUnorderedMap::construct(&raw mut (*this).map, zone, 0);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneUnorderedMap::destroy(&raw mut (*this).map); }

    /// Search for node associated with {key} and return a pointer to a memory
    /// location in this cache that stores an entry for the key. If the location
    /// returned by this method contains a non-nullptr node, the caller can use
    /// that node. Otherwise it is the responsibility of the caller to fill the
    /// entry with a new node.
    #[inline]
    pub unsafe fn find(this: *mut Self, key: Key) -> *mut *mut Node
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<Key, *mut Node>, pair<Key, *mut Node>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<Key, *mut Node>, pair<Key, *mut Node>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<Key, pair<Key, *mut Node>, hash<Key>, equal_to<Key>>:
            Call<Key, ()> + Call<pair<Key, *mut Node>, ()>,
        equal_to<Key>: small_map::Call<Key, Key>,
        __unordered_map_equal<Key, pair<Key, *mut Node>, equal_to<Key>, hash<Key>>:
            small_map::Call<pair<Key, *mut Node>, pair<Key, *mut Node>>,
    {
        UnorderedMapPairZoneAllocator::<Key, *mut Node, hash<Key>, equal_to<Key>>::index_copy(
            &raw mut (*this).map.base,
            &raw const key,
        )
    }

    /// Appends all nodes from this cache to {nodes}.
    #[inline]
    pub unsafe fn get_cached_nodes(this: *mut Self, nodes: *mut NodeVector) {
        let mut begin = UnorderedMapPairZoneAllocator::begin_mut(&raw mut (*this).map.base);
        let end = UnorderedMapPairZoneAllocator::end_mut(&raw mut (*this).map.base);
        while !eq(begin, end) {
            let entry = begin.deref() as *const pair<Key, *mut Node>;
            if !(*entry).second.is_null() {
                NodeVector::push_back_copy(nodes, &raw const (*entry).second);
            }
            __hash_map_iterator::inc(&raw mut begin);
        }
    }
}

impl RelocInt32NodeCache {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, key: pair<i32, i8>) -> *mut *mut Node {
        UnorderedMapNodeI32::index_copy_i32(&raw mut (*this).map.base, &raw const key)
    }
}

impl RelocInt64NodeCache {
    #[inline]
    pub unsafe fn find_isize(this: *mut Self, key: pair<isize, i8>) -> *mut *mut Node {
        UnorderedMapNodeIsizePair::index_copy_2(&raw mut (*this).map.base, &raw const key)
    }
}

impl<Key: Copy> rt::Destroy for NodeCache<Key> {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeCache<Key>) { NodeCache::destroy(this) }
}
