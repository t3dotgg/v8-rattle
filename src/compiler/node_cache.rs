// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-cache.h

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{__hash_iterator, __hash_node};
use crate::lib::__utility::pair::pair;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, __Cr_unordered_map_7b685, __hash_map_iterator, unordered_map_i32_Node_ptr_6f58,
    unordered_map_isize_Node_ptr_dfcb, unordered_map_pair_i32_i8_0fc6, unordered_map_pair_isize_i8_38fc,
};
use crate::opaque::__hash_value_type;
use crate::src::base::hashing::hash;
use crate::src::compiler::node::Node;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneUnorderedMap, ZoneVector};

/// A cache for nodes based on a key. Useful for implementing canonicalization of
/// nodes such as constants, parameters, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCache<Key> {
    pub map_: ZoneUnorderedMap<Key, *mut Node, hash<Key>, __Cr_equal_to_7c429<Key>>,
    pub _of: std::marker::PhantomData<Key>,
}

impl<Key: Copy> rt::Destroy for NodeCache<Key> {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeCache<Key>) { NodeCache::<Key>::dtor(this) }
}

pub type RelocInt32NodeCache = NodeCache<pair<i32, i8>>;

pub type RelocInt64NodeCache = NodeCache<pair<isize, i8>>;

impl<Key: Copy> NodeCache<Key> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneUnorderedMap::<Key, *mut Node, hash<Key>, __Cr_equal_to_7c429<Key>>::ctor_Zone_ptr(
            &raw mut (*this).map_,
            zone,
            0,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap::<Key, *mut Node, hash<Key>, __Cr_equal_to_7c429<Key>>::internal_dtor_01029(
            &raw mut (*this).map_,
        );
    }

    /// Appends all nodes from this cache to {nodes}.
    #[inline]
    pub unsafe fn GetCachedNodes(this: *mut Self, nodes: *mut ZoneVector<*mut Node>) {
        let mut begin_1 = __Cr_unordered_map_7b685::<Key, *mut Node, hash<Key>, __Cr_equal_to_7c429<Key>>::begin(
            &raw mut (*this).map_.base,
        );
        let end_1 = __Cr_unordered_map_7b685::<Key, *mut Node, hash<Key>, __Cr_equal_to_7c429<Key>>::end(
            &raw mut (*this).map_.base,
        );
        while !__Cr_op_eq_T_T_95895::<Key, *mut Node>(begin_1, end_1) {
            let entry = begin_1.op_deref() as *const pair<Key, *mut Node>;
            if !(*entry).second.is_null() {
                ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*entry).second);
            }
            __hash_map_iterator::<
                __hash_iterator<*mut __hash_node<__hash_value_type<Key, *mut Node>, pair<Key, *mut Node>>>,
            >::op_inc(&raw mut begin_1);
        }
    }
}

impl NodeCache<i32> {
    /// Search for node associated with {key} and return a pointer to a memory
    /// location in this cache that stores an entry for the key. If the location
    /// returned by this method contains a non-nullptr node, the caller can use
    /// that node. Otherwise it is the responsibility of the caller to fill the
    /// entry with a new node.
    #[inline]
    pub unsafe fn Find(this: *mut Self, key: i32) -> *mut *mut Node {
        unordered_map_i32_Node_ptr_6f58::__Cr_op_index_i32_ref_8fa26(&raw mut (*this).map_.base, &raw const key)
    }
}

impl NodeCache<isize> {
    #[inline]
    pub unsafe fn Find_isize(this: *mut Self, key: isize) -> *mut *mut Node {
        unordered_map_isize_Node_ptr_dfcb::op_index_isize_ref(&raw mut (*this).map_.base, &raw const key)
    }
}

impl RelocInt32NodeCache {
    #[inline]
    pub unsafe fn Find_pair_i32_i8(this: *mut Self, key: pair<i32, i8>) -> *mut *mut Node {
        unordered_map_pair_i32_i8_0fc6::op_index_pair_i32_i8_ref(&raw mut (*this).map_.base, &raw const key)
    }
}

impl RelocInt64NodeCache {
    #[inline]
    pub unsafe fn Find_pair_isize_i8(this: *mut Self, key: pair<isize, i8>) -> *mut *mut Node {
        unordered_map_pair_isize_i8_38fc::op_index_pair_isize_i8_ref(&raw mut (*this).map_.base, &raw const key)
    }
}
