// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-cache.h

use crate::src::compiler::node_cache::{Int32NodeCache, Int64NodeCache, RelocInt32NodeCache, RelocInt64NodeCache};
use crate::src::zone::zone_containers::{
    ZoneUnorderedMap_i32_Node_ptr, ZoneUnorderedMap_isize_Node_ptr, ZoneUnorderedMap_pair_i32_i8_Node_ptr,
    ZoneUnorderedMap_pair_isize_i8_Node_ptr,
};

// A cache for nodes based on a key. Useful for implementing canonicalization of
// nodes such as constants, parameters, etc.
impl rt::Destroy for Int32NodeCache {
    #[inline(always)]
    unsafe fn destroy(this: *mut Int32NodeCache) { Int32NodeCache::dtor(this) }
}

impl rt::Destroy for Int64NodeCache {
    #[inline(always)]
    unsafe fn destroy(this: *mut Int64NodeCache) { Int64NodeCache::dtor(this) }
}

impl Int32NodeCache {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneUnorderedMap_i32_Node_ptr::dtor(&raw mut (*this).map_); }
}

impl Int64NodeCache {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneUnorderedMap_isize_Node_ptr::dtor(&raw mut (*this).map_); }
}

impl RelocInt32NodeCache {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneUnorderedMap_pair_i32_i8_Node_ptr::dtor(&raw mut (*this).map_); }
}

impl RelocInt64NodeCache {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneUnorderedMap_pair_isize_i8_Node_ptr::dtor(&raw mut (*this).map_); }
}
