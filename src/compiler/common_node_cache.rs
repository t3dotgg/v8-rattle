// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-node-cache.cc, src/compiler/common-node-cache.h

use crate::lib::utility::make_pair;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_cache::{NodeCache, NodeCacheI32, NodeCacheIsize};
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// Bundles various caches for common nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonNodeCache {
    pub int32_constants: NodeCache<i32>,
    pub int64_constants: NodeCache<isize>,
    pub tagged_index_constants: NodeCache<i32>,
    pub float32_constants: NodeCache<i32>,
    pub float64_constants: NodeCache<isize>,
    pub external_constants: NodeCache<isize>,
    pub pointer_constants: NodeCache<isize>,
    pub number_constants: NodeCache<isize>,
    pub heap_constants: NodeCache<isize>,
    pub relocatable_int32_constants: NodeCacheI32,
    pub relocatable_int64_constants: NodeCacheIsize,
}

impl CommonNodeCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        NodeCache::<i32>::construct(&raw mut (*this).int32_constants, zone);
        NodeCache::<isize>::construct(&raw mut (*this).int64_constants, zone);
        NodeCache::<i32>::construct(&raw mut (*this).tagged_index_constants, zone);
        NodeCache::<i32>::construct(&raw mut (*this).float32_constants, zone);
        NodeCache::<isize>::construct(&raw mut (*this).float64_constants, zone);
        NodeCache::<isize>::construct(&raw mut (*this).external_constants, zone);
        NodeCache::<isize>::construct(&raw mut (*this).pointer_constants, zone);
        NodeCache::<isize>::construct(&raw mut (*this).number_constants, zone);
        NodeCache::<isize>::construct(&raw mut (*this).heap_constants, zone);
        NodeCacheI32::construct(&raw mut (*this).relocatable_int32_constants, zone);
        NodeCacheIsize::construct(&raw mut (*this).relocatable_int64_constants, zone);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NodeCacheIsize::destroy(&raw mut (*this).relocatable_int64_constants);
        NodeCacheI32::destroy(&raw mut (*this).relocatable_int32_constants);
        NodeCache::<isize>::destroy(&raw mut (*this).heap_constants);
        NodeCache::<isize>::destroy(&raw mut (*this).number_constants);
        NodeCache::<isize>::destroy(&raw mut (*this).pointer_constants);
        NodeCache::<isize>::destroy(&raw mut (*this).external_constants);
        NodeCache::<isize>::destroy(&raw mut (*this).float64_constants);
        NodeCache::<i32>::destroy(&raw mut (*this).float32_constants);
        NodeCache::<i32>::destroy(&raw mut (*this).tagged_index_constants);
        NodeCache::<isize>::destroy(&raw mut (*this).int64_constants);
        NodeCache::<i32>::destroy(&raw mut (*this).int32_constants);
    }

    #[inline]
    pub unsafe fn find_int32_constant(this: *mut Self, value: i32) -> *mut *mut Node {
        NodeCache::<i32>::find(&raw mut (*this).int32_constants, value)
    }

    #[inline]
    pub unsafe fn find_int64_constant(this: *mut Self, value: isize) -> *mut *mut Node {
        NodeCache::<isize>::find(&raw mut (*this).int64_constants, value)
    }

    #[inline]
    pub unsafe fn find_tagged_index_constant(this: *mut Self, value: i32) -> *mut *mut Node {
        NodeCache::<i32>::find(&raw mut (*this).tagged_index_constants, value)
    }

    #[inline]
    pub unsafe fn find_float32_constant(this: *mut Self, value: f32) -> *mut *mut Node {
        // We canonicalize float constants at the bit representation level.
        NodeCache::<i32>::find(&raw mut (*this).float32_constants, bit_cast::<f32, i32>(&raw const value))
    }

    #[inline]
    pub unsafe fn find_float64_constant(this: *mut Self, value: Float64) -> *mut *mut Node {
        // We canonicalize double constants at the bit representation level.
        NodeCache::<isize>::find(&raw mut (*this).float64_constants, value.get_bits() as isize)
    }

    #[inline]
    pub unsafe fn find_pointer_constant(this: *mut Self, value: isize) -> *mut *mut Node {
        NodeCache::<isize>::find(&raw mut (*this).pointer_constants, value)
    }

    #[inline]
    pub unsafe fn find_number_constant(this: *mut Self, value: f64) -> *mut *mut Node {
        // We canonicalize double constants at the bit representation level.
        NodeCache::<isize>::find(&raw mut (*this).number_constants, bit_cast::<f64, isize>(&raw const value))
    }

    #[inline]
    pub unsafe fn find_relocatable_int32_constant(this: *mut Self, value: i32, rmode: i8) -> *mut *mut Node {
        NodeCacheI32::find(&raw mut (*this).relocatable_int32_constants, make_pair::<i32, i8>(value, rmode))
    }

    #[inline]
    pub unsafe fn find_relocatable_int64_constant(this: *mut Self, value: isize, rmode: i8) -> *mut *mut Node {
        NodeCacheIsize::find(&raw mut (*this).relocatable_int64_constants, make_pair::<isize, i8>(value, rmode))
    }

    pub unsafe fn find_external_constant(this: *mut Self, value: ExternalReference) -> *mut *mut Node {
        NodeCache::<isize>::find(&raw mut (*this).external_constants, bit_cast::<usize, isize>(&value.raw()))
    }

    pub unsafe fn find_heap_constant(this: *mut Self, value: Handle<HeapObject>) -> *mut *mut Node {
        NodeCache::<isize>::find(&raw mut (*this).heap_constants, bit_cast::<usize, isize>(&value.base.address()))
    }

    /// Return all nodes from the cache.
    pub unsafe fn get_cached_nodes(this: *mut Self, nodes: *mut ZoneVector<*mut Node>) {
        NodeCache::<i32>::get_cached_nodes(&raw mut (*this).int32_constants, nodes);
        NodeCache::<isize>::get_cached_nodes(&raw mut (*this).int64_constants, nodes);
        NodeCache::<i32>::get_cached_nodes(&raw mut (*this).tagged_index_constants, nodes);
        NodeCache::<i32>::get_cached_nodes(&raw mut (*this).float32_constants, nodes);
        NodeCache::<isize>::get_cached_nodes(&raw mut (*this).float64_constants, nodes);
        NodeCache::<isize>::get_cached_nodes(&raw mut (*this).external_constants, nodes);
        NodeCache::<isize>::get_cached_nodes(&raw mut (*this).pointer_constants, nodes);
        NodeCache::<isize>::get_cached_nodes(&raw mut (*this).number_constants, nodes);
        NodeCache::<isize>::get_cached_nodes(&raw mut (*this).heap_constants, nodes);
        NodeCacheI32::get_cached_nodes(&raw mut (*this).relocatable_int32_constants, nodes);
        NodeCacheIsize::get_cached_nodes(&raw mut (*this).relocatable_int64_constants, nodes);
    }
}
