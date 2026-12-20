// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-node-cache.cc, src/compiler/common-node-cache.h

use crate::lib::utility::make_pair;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_cache::{Int32NodeCache, Int64NodeCache, RelocInt32NodeCache, RelocInt64NodeCache};
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;

/// Bundles various caches for common nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonNodeCache {
    pub int32_constants: Int32NodeCache,
    pub int64_constants: Int64NodeCache,
    pub tagged_index_constants: Int32NodeCache,
    pub float32_constants: Int32NodeCache,
    pub float64_constants: Int64NodeCache,
    pub external_constants: Int64NodeCache,
    pub pointer_constants: Int64NodeCache,
    pub number_constants: Int64NodeCache,
    pub heap_constants: Int64NodeCache,
    pub relocatable_int32_constants: RelocInt32NodeCache,
    pub relocatable_int64_constants: RelocInt64NodeCache,
}

impl CommonNodeCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        Int32NodeCache::construct(&raw mut (*this).int32_constants, zone);
        Int64NodeCache::construct(&raw mut (*this).int64_constants, zone);
        Int32NodeCache::construct(&raw mut (*this).tagged_index_constants, zone);
        Int32NodeCache::construct(&raw mut (*this).float32_constants, zone);
        Int64NodeCache::construct(&raw mut (*this).float64_constants, zone);
        Int64NodeCache::construct(&raw mut (*this).external_constants, zone);
        Int64NodeCache::construct(&raw mut (*this).pointer_constants, zone);
        Int64NodeCache::construct(&raw mut (*this).number_constants, zone);
        Int64NodeCache::construct(&raw mut (*this).heap_constants, zone);
        RelocInt32NodeCache::construct(&raw mut (*this).relocatable_int32_constants, zone);
        RelocInt64NodeCache::construct(&raw mut (*this).relocatable_int64_constants, zone);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RelocInt64NodeCache::destroy(&raw mut (*this).relocatable_int64_constants);
        RelocInt32NodeCache::destroy(&raw mut (*this).relocatable_int32_constants);
        Int64NodeCache::destroy(&raw mut (*this).heap_constants);
        Int64NodeCache::destroy(&raw mut (*this).number_constants);
        Int64NodeCache::destroy(&raw mut (*this).pointer_constants);
        Int64NodeCache::destroy(&raw mut (*this).external_constants);
        Int64NodeCache::destroy(&raw mut (*this).float64_constants);
        Int32NodeCache::destroy(&raw mut (*this).float32_constants);
        Int32NodeCache::destroy(&raw mut (*this).tagged_index_constants);
        Int64NodeCache::destroy(&raw mut (*this).int64_constants);
        Int32NodeCache::destroy(&raw mut (*this).int32_constants);
    }

    #[inline]
    pub unsafe fn find_int32_constant(this: *mut Self, value: i32) -> *mut *mut Node {
        Int32NodeCache::find(&raw mut (*this).int32_constants, value)
    }

    #[inline]
    pub unsafe fn find_int64_constant(this: *mut Self, value: isize) -> *mut *mut Node {
        Int64NodeCache::find(&raw mut (*this).int64_constants, value)
    }

    #[inline]
    pub unsafe fn find_tagged_index_constant(this: *mut Self, value: i32) -> *mut *mut Node {
        Int32NodeCache::find(&raw mut (*this).tagged_index_constants, value)
    }

    #[inline]
    pub unsafe fn find_float32_constant(this: *mut Self, value: f32) -> *mut *mut Node {
        // We canonicalize float constants at the bit representation level.
        Int32NodeCache::find(&raw mut (*this).float32_constants, bit_cast::<f32, i32>(&raw const value))
    }

    #[inline]
    pub unsafe fn find_float64_constant(this: *mut Self, value: Float64) -> *mut *mut Node {
        // We canonicalize double constants at the bit representation level.
        Int64NodeCache::find(&raw mut (*this).float64_constants, value.get_bits() as isize)
    }

    #[inline]
    pub unsafe fn find_pointer_constant(this: *mut Self, value: isize) -> *mut *mut Node {
        Int64NodeCache::find(&raw mut (*this).pointer_constants, value)
    }

    #[inline]
    pub unsafe fn find_number_constant(this: *mut Self, value: f64) -> *mut *mut Node {
        // We canonicalize double constants at the bit representation level.
        Int64NodeCache::find(&raw mut (*this).number_constants, bit_cast::<f64, isize>(&raw const value))
    }

    #[inline]
    pub unsafe fn find_relocatable_int32_constant(this: *mut Self, value: i32, rmode: i8) -> *mut *mut Node {
        RelocInt32NodeCache::find(&raw mut (*this).relocatable_int32_constants, make_pair::<i32, i8>(value, rmode))
    }

    #[inline]
    pub unsafe fn find_relocatable_int64_constant(this: *mut Self, value: isize, rmode: i8) -> *mut *mut Node {
        RelocInt64NodeCache::find(&raw mut (*this).relocatable_int64_constants, make_pair::<isize, i8>(value, rmode))
    }

    pub unsafe fn find_external_constant(this: *mut Self, value: ExternalReference) -> *mut *mut Node {
        Int64NodeCache::find(&raw mut (*this).external_constants, bit_cast::<usize, isize>(&value.raw()))
    }

    pub unsafe fn find_heap_constant(this: *mut Self, value: Handle<HeapObject>) -> *mut *mut Node {
        Int64NodeCache::find(&raw mut (*this).heap_constants, bit_cast::<usize, isize>(&value.base.address()))
    }

    /// Return all nodes from the cache.
    pub unsafe fn get_cached_nodes(this: *mut Self, nodes: *mut NodeVector) {
        Int32NodeCache::get_cached_nodes(&raw mut (*this).int32_constants, nodes);
        Int64NodeCache::get_cached_nodes(&raw mut (*this).int64_constants, nodes);
        Int32NodeCache::get_cached_nodes(&raw mut (*this).tagged_index_constants, nodes);
        Int32NodeCache::get_cached_nodes(&raw mut (*this).float32_constants, nodes);
        Int64NodeCache::get_cached_nodes(&raw mut (*this).float64_constants, nodes);
        Int64NodeCache::get_cached_nodes(&raw mut (*this).external_constants, nodes);
        Int64NodeCache::get_cached_nodes(&raw mut (*this).pointer_constants, nodes);
        Int64NodeCache::get_cached_nodes(&raw mut (*this).number_constants, nodes);
        Int64NodeCache::get_cached_nodes(&raw mut (*this).heap_constants, nodes);
        RelocInt32NodeCache::get_cached_nodes(&raw mut (*this).relocatable_int32_constants, nodes);
        RelocInt64NodeCache::get_cached_nodes(&raw mut (*this).relocatable_int64_constants, nodes);
    }
}
