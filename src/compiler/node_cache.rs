// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-cache.h

use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    Call_2, HashTableEmplaceUniqueClosureTuple, HashTableZoneAllocator, __hash_iterator, __hash_node,
};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::unordered_map::{
    UnorderedMapPairZoneAllocator, __hash_map_iterator, __unordered_map_equal, __unordered_map_hasher, eq,
};
use crate::lib::utility::{pair, piecewise_construct_t};
use crate::opaque::__hash_value_type;
use crate::src::base::hashing::hash;
use crate::src::compiler::node::Node;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneUnorderedMap, ZoneVector};

/// A cache for nodes based on a key. Useful for implementing canonicalization of
/// nodes such as constants, parameters, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCache<Key> {
    pub map: ZoneUnorderedMap<Key, *mut Node, hash<Key>, equal_to<Key>>,
    pub _of: std::marker::PhantomData<Key>,
}

pub type NodeCacheI32 = NodeCache<pair<i32, i8>>;

pub type NodeCacheIsize = NodeCache<pair<isize, i8>>;

impl<Key: Copy> NodeCache<Key> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneUnorderedMap::<Key, *mut Node, hash<Key>, equal_to<Key>>::construct(&raw mut (*this).map, zone, 0);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedMap::<Key, *mut Node, hash<Key>, equal_to<Key>>::destroy(&raw mut (*this).map);
    }

    /// Search for node associated with {key} and return a pointer to a memory
    /// location in this cache that stores an entry for the key. If the location
    /// returned by this method contains a non-nullptr node, the caller can use
    /// that node. Otherwise it is the responsibility of the caller to fill the
    /// entry with a new node.
    #[inline]
    pub unsafe fn find(this: *mut Self, key: Key) -> *mut *mut Node
    where
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<Key, *mut Node>,
            __unordered_map_hasher<Key, pair<Key, *mut Node>, hash<Key>, equal_to<Key>>,
            __unordered_map_equal<Key, pair<Key, *mut Node>, equal_to<Key>, hash<Key>>,
            ZoneAllocator<pair<Key, *mut Node>>,
            tuple<*const Key>,
            tuple_5,
            HashTableZoneAllocator<
                __hash_value_type<Key, *mut Node>,
                __unordered_map_hasher<Key, pair<Key, *mut Node>, hash<Key>, equal_to<Key>>,
                __unordered_map_equal<Key, pair<Key, *mut Node>, equal_to<Key>, hash<Key>>,
                pair<Key, *mut Node>,
            >,
        >: Call_2<
                Key,
                *const piecewise_construct_t,
                *const Key,
                *mut tuple_5,
                __hash_iterator<*mut __hash_node<__hash_value_type<Key, *mut Node>, pair<Key, *mut Node>>>,
                (),
                (),
                (),
            >,
    {
        UnorderedMapPairZoneAllocator::<Key, *mut Node, hash<Key>, equal_to<Key>>::index(
            &raw mut (*this).map.base,
            &raw const key,
        )
    }

    /// Appends all nodes from this cache to {nodes}.
    #[inline]
    pub unsafe fn get_cached_nodes(this: *mut Self, nodes: *mut ZoneVector<*mut Node>) {
        let mut begin =
            UnorderedMapPairZoneAllocator::<Key, *mut Node, hash<Key>, equal_to<Key>>::begin(&raw mut (*this).map.base);
        let end =
            UnorderedMapPairZoneAllocator::<Key, *mut Node, hash<Key>, equal_to<Key>>::end(&raw mut (*this).map.base);
        while !eq::<Key, *mut Node>(begin, end) {
            let entry = begin.deref() as *const pair<Key, *mut Node>;
            if !(*entry).second.is_null() {
                ZoneVector::<*mut Node>::push_back(nodes, &raw const (*entry).second);
            }
            __hash_map_iterator::<
                __hash_iterator<*mut __hash_node<__hash_value_type<Key, *mut Node>, pair<Key, *mut Node>>>,
            >::inc(&raw mut begin);
        }
    }
}

impl<Key: Copy> rt::Destroy for NodeCache<Key> {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeCache<Key>) { NodeCache::<Key>::destroy(this) }
}
