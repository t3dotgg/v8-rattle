// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-cache.h

use std::marker::PhantomData;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{CallBlock, CallLoadOp, __hash_node, __hash_node_destructor};
use crate::lib::memory::unique_ptr_2;
use crate::lib::unordered_map::{UnorderedMapNodeI32, UnorderedMapNodeIsizePair, __unordered_map_hasher, eq};
use crate::lib::utility::pair;
use crate::opaque::__hash_value_type;
use crate::src::base::hashing::hash;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Call;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{NodeVector, ZoneUnorderedMap};
use rt::{Place as _, Ptr, Text as _};

/// A cache for nodes based on a key. Useful for implementing canonicalization of
/// nodes such as constants, parameters, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCache<Key> {
    pub map: ZoneUnorderedMap<Key, Ptr<Node>, hash<Key>, equal_to<Key>>,
    pub _of: PhantomData<Key>,
}

pub type Int32NodeCache = NodeCache<i32>;

pub type Int64NodeCache = NodeCache<isize>;

pub type RelocInt32NodeCache = NodeCache<pair<i32, i8>>;

pub type RelocInt64NodeCache = NodeCache<pair<isize, i8>>;

impl<Key: Copy> NodeCache<Key> {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) { self.map.construct(zone, 0); }

    #[inline]
    pub unsafe fn destroy(&self) { self.map.destroy(); }

    /// Search for node associated with {key} and return a pointer to a memory
    /// location in this cache that stores an entry for the key. If the location
    /// returned by this method contains a non-nullptr node, the caller can use
    /// that node. Otherwise it is the responsibility of the caller to fill the
    /// entry with a new node.
    #[inline]
    pub unsafe fn find(&self, key: Key) -> Ptr<Ptr<Node>>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<Key, Ptr<Node>>, pair<Key, Ptr<Node>>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<Key, Ptr<Node>>, pair<Key, Ptr<Node>>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<Key, pair<Key, Ptr<Node>>, hash<Key>, equal_to<Key>>:
            CallBlock<Key> + CallLoadOp<Key, Ptr<Node>>,
        equal_to<Key>: Call<Key>,
    {
        self.map.index_copy(key.p())
    }

    /// Appends all nodes from this cache to {nodes}.
    #[inline]
    pub unsafe fn get_cached_nodes(&self, nodes: Ptr<NodeVector>) {
        let begin = self.map.begin_mut();
        let end = self.map.end_mut();
        while !eq(begin, end) {
            let entry = begin.deref();
            if !entry.second.is_null() {
                nodes.push_back_copy(entry.second.p());
            }
            begin.inc();
        }
    }
}

impl RelocInt32NodeCache {
    #[inline]
    pub unsafe fn find_i32(&self, key: pair<i32, i8>) -> Ptr<Ptr<Node>> {
        UnorderedMapNodeI32::index_copy_i32(&self.map, key.p())
    }
}

impl RelocInt64NodeCache {
    #[inline]
    pub unsafe fn find_isize(&self, key: pair<isize, i8>) -> Ptr<Ptr<Node>> {
        UnorderedMapNodeIsizePair::index_copy_isize(&self.map, key.p())
    }
}

impl<Key: Copy> rt::Destroy for NodeCache<Key> {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeCache<Key>) { NodeCache::<Key>::destroy(&*this) }
}
