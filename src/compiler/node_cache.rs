// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-cache.h

use crate::src::compiler::node::Node;
use crate::src::copies::lib::__utility::pair::{
    pair_const_i32_Node_ptr, pair_const_isize_Node_ptr, pair_const_pair_i32_i8_Node_ptr,
    pair_const_pair_isize_i8_Node_ptr, pair_i32_i8, pair_isize_i8,
};
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_60f5, __hash_map_iterator_8e44, __hash_map_iterator_bea4, __hash_map_iterator_e611,
    op_eq___hash_map_iterator_60f5_ref, op_eq___hash_map_iterator_8e44_ref, op_eq___hash_map_iterator_bea4_ref,
    op_eq___hash_map_iterator_e611_ref, unordered_map_i32_Node_ptr_6f58, unordered_map_isize_Node_ptr_dfcb,
    unordered_map_pair_i32_i8_0fc6, unordered_map_pair_isize_i8_38fc,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneUnorderedMap_i32_Node_ptr, ZoneUnorderedMap_isize_Node_ptr, ZoneUnorderedMap_pair_i32_i8_Node_ptr,
    ZoneUnorderedMap_pair_isize_i8_Node_ptr, internal_ZoneVector_Node_ptr_45226,
};

// A cache for nodes based on a key. Useful for implementing canonicalization of
// nodes such as constants, parameters, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32NodeCache {
    pub map_: ZoneUnorderedMap_i32_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64NodeCache {
    pub map_: ZoneUnorderedMap_isize_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocInt32NodeCache {
    pub map_: ZoneUnorderedMap_pair_i32_i8_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocInt64NodeCache {
    pub map_: ZoneUnorderedMap_pair_isize_i8_Node_ptr,
}

impl Int32NodeCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneUnorderedMap_i32_Node_ptr::ctor(&raw mut (*this).map_, zone, 0);
    }
}

impl Int64NodeCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneUnorderedMap_isize_Node_ptr::ctor(&raw mut (*this).map_, zone, 0);
    }
}

impl RelocInt32NodeCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneUnorderedMap_pair_i32_i8_Node_ptr::ctor(&raw mut (*this).map_, zone, 0);
    }
}

impl RelocInt64NodeCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneUnorderedMap_pair_isize_i8_Node_ptr::ctor(&raw mut (*this).map_, zone, 0);
    }
}

impl Int32NodeCache {
    // Search for node associated with {key} and return a pointer to a memory
    // location in this cache that stores an entry for the key. If the location
    // returned by this method contains a non-nullptr node, the caller can use
    // that node. Otherwise it is the responsibility of the caller to fill the
    // entry with a new node.
    #[inline]
    pub unsafe fn Find(this: *mut Self, key: i32) -> *mut *mut Node {
        unordered_map_i32_Node_ptr_6f58::op_index(&raw mut (*this).map_.base, &raw const key)
    }
}

impl Int64NodeCache {
    #[inline]
    pub unsafe fn Find(this: *mut Self, key: isize) -> *mut *mut Node {
        unordered_map_isize_Node_ptr_dfcb::op_index(&raw mut (*this).map_.base, &raw const key)
    }
}

impl RelocInt32NodeCache {
    #[inline]
    pub unsafe fn Find(this: *mut Self, key: pair_i32_i8) -> *mut *mut Node {
        unordered_map_pair_i32_i8_0fc6::op_index(&raw mut (*this).map_.base, &raw const key)
    }
}

impl RelocInt64NodeCache {
    #[inline]
    pub unsafe fn Find(this: *mut Self, key: pair_isize_i8) -> *mut *mut Node {
        unordered_map_pair_isize_i8_38fc::op_index(&raw mut (*this).map_.base, &raw const key)
    }
}

impl Int32NodeCache {
    // Appends all nodes from this cache to {nodes}.
    #[inline]
    pub unsafe fn GetCachedNodes(this: *mut Self, nodes: *mut internal_ZoneVector_Node_ptr_45226) {
        let mut begin_1 = unordered_map_i32_Node_ptr_6f58::begin(&raw mut (*this).map_.base);
        let end_1 = unordered_map_i32_Node_ptr_6f58::end(&raw mut (*this).map_.base);
        while !op_eq___hash_map_iterator_60f5_ref(begin_1, end_1) {
            let entry: *const pair_const_i32_Node_ptr = begin_1.op_deref();
            if !(*entry).second.is_null() {
                internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                    nodes,
                    &raw const (*entry).second,
                );
            }
            __hash_map_iterator_60f5::op_inc(&raw mut begin_1);
        }
    }
}

impl Int64NodeCache {
    #[inline]
    pub unsafe fn GetCachedNodes(this: *mut Self, nodes: *mut internal_ZoneVector_Node_ptr_45226) {
        let mut begin_1 = unordered_map_isize_Node_ptr_dfcb::begin(&raw mut (*this).map_.base);
        let end_1 = unordered_map_isize_Node_ptr_dfcb::end(&raw mut (*this).map_.base);
        while !op_eq___hash_map_iterator_8e44_ref(begin_1, end_1) {
            let entry: *const pair_const_isize_Node_ptr = begin_1.op_deref();
            if !(*entry).second.is_null() {
                internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                    nodes,
                    &raw const (*entry).second,
                );
            }
            __hash_map_iterator_8e44::op_inc(&raw mut begin_1);
        }
    }
}

impl RelocInt32NodeCache {
    #[inline]
    pub unsafe fn GetCachedNodes(this: *mut Self, nodes: *mut internal_ZoneVector_Node_ptr_45226) {
        let mut begin_1 = unordered_map_pair_i32_i8_0fc6::begin(&raw mut (*this).map_.base);
        let end_1 = unordered_map_pair_i32_i8_0fc6::end(&raw mut (*this).map_.base);
        while !op_eq___hash_map_iterator_bea4_ref(begin_1, end_1) {
            let entry: *const pair_const_pair_i32_i8_Node_ptr = begin_1.op_deref();
            if !(*entry).second.is_null() {
                internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                    nodes,
                    &raw const (*entry).second,
                );
            }
            __hash_map_iterator_bea4::op_inc(&raw mut begin_1);
        }
    }
}

impl RelocInt64NodeCache {
    #[inline]
    pub unsafe fn GetCachedNodes(this: *mut Self, nodes: *mut internal_ZoneVector_Node_ptr_45226) {
        let mut begin_1 = unordered_map_pair_isize_i8_38fc::begin(&raw mut (*this).map_.base);
        let end_1 = unordered_map_pair_isize_i8_38fc::end(&raw mut (*this).map_.base);
        while !op_eq___hash_map_iterator_e611_ref(begin_1, end_1) {
            let entry: *const pair_const_pair_isize_i8_Node_ptr = begin_1.op_deref();
            if !(*entry).second.is_null() {
                internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                    nodes,
                    &raw const (*entry).second,
                );
            }
            __hash_map_iterator_e611::op_inc(&raw mut begin_1);
        }
    }
}
