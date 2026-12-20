// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-cache.h

use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    ConstructNodePiecewiseConstructTLoadOp, HashTableEmplaceUniqueClosureTuple, HashTableZoneAllocator,
    NodeInsertUniqueLoadOp, __hash_iterator, __hash_node, __hash_node_destructor,
};
use crate::lib::memory::unique_ptr_2;
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::unordered_map::{
    UnorderedMapPairZoneAllocator, __hash_map_iterator, __unordered_map_equal, __unordered_map_hasher, eq,
};
use crate::lib::utility::{CallWithKeyI32PiecewiseConstructT, pair};
use crate::opaque::__hash_value_type;
use crate::src::base::hashing::hash;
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
    pub _of: std::marker::PhantomData<Key>,
}

pub type Int32NodeCache = NodeCache<i32>;

pub type Int64NodeCache = NodeCache<isize>;

pub type RelocInt32NodeCache = NodeCache<pair<i32, i8>>;

pub type RelocInt64NodeCache = NodeCache<pair<isize, i8>>;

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
        unique_ptr_2<
            __hash_node<__hash_value_type<Key, *mut Node>, pair<Key, *mut Node>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<Key, *mut Node>, pair<Key, *mut Node>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<Key, *mut Node>,
            __unordered_map_hasher<Key, pair<Key, *mut Node>, hash<Key>, equal_to<Key>>,
            __unordered_map_equal<Key, pair<Key, *mut Node>, equal_to<Key>, hash<Key>>,
            ZoneAllocator<pair<Key, *mut Node>>,
            tuple_1<*const Key>,
            tuple_0,
            HashTableZoneAllocator<
                __hash_value_type<Key, *mut Node>,
                __unordered_map_hasher<Key, pair<Key, *mut Node>, hash<Key>, equal_to<Key>>,
                __unordered_map_equal<Key, pair<Key, *mut Node>, equal_to<Key>, hash<Key>>,
                pair<Key, *mut Node>,
            >,
        >: CallWithKeyI32PiecewiseConstructT<Key, tuple_1<*const Key>, tuple_0, *mut Node, ()>,
        HashTableZoneAllocator<
            __hash_value_type<Key, *mut Node>,
            __unordered_map_hasher<Key, pair<Key, *mut Node>, hash<Key>, equal_to<Key>>,
            __unordered_map_equal<Key, pair<Key, *mut Node>, equal_to<Key>, hash<Key>>,
            pair<Key, *mut Node>,
        >: ConstructNodePiecewiseConstructTLoadOp<tuple_1<*const Key>, Key, *mut Node, ()>
            + NodeInsertUniqueLoadOp<Key, *mut Node>,
    {
        UnorderedMapPairZoneAllocator::<Key, *mut Node, hash<Key>, equal_to<Key>>::index_copy(
            &raw mut (*this).map.base,
            &raw const key,
        )
    }

    /// Appends all nodes from this cache to {nodes}.
    #[inline]
    pub unsafe fn get_cached_nodes(this: *mut Self, nodes: *mut NodeVector) {
        let mut begin = UnorderedMapPairZoneAllocator::<Key, *mut Node, hash<Key>, equal_to<Key>>::begin_mut(
            &raw mut (*this).map.base,
        );
        let end = UnorderedMapPairZoneAllocator::<Key, *mut Node, hash<Key>, equal_to<Key>>::end_mut(
            &raw mut (*this).map.base,
        );
        while !eq::<Key, *mut Node>(begin, end) {
            let entry = begin.deref() as *const pair<Key, *mut Node>;
            if !(*entry).second.is_null() {
                NodeVector::push_back_copy(nodes, &raw const (*entry).second);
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
