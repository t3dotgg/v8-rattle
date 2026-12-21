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
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.int32_constants.construct(zone);
        self.int64_constants.construct(zone);
        self.tagged_index_constants.construct(zone);
        self.float32_constants.construct(zone);
        self.float64_constants.construct(zone);
        self.external_constants.construct(zone);
        self.pointer_constants.construct(zone);
        self.number_constants.construct(zone);
        self.heap_constants.construct(zone);
        self.relocatable_int32_constants.construct(zone);
        self.relocatable_int64_constants.construct(zone);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.relocatable_int64_constants.destroy();
        self.relocatable_int32_constants.destroy();
        self.heap_constants.destroy();
        self.number_constants.destroy();
        self.pointer_constants.destroy();
        self.external_constants.destroy();
        self.float64_constants.destroy();
        self.float32_constants.destroy();
        self.tagged_index_constants.destroy();
        self.int64_constants.destroy();
        self.int32_constants.destroy();
    }

    #[inline]
    pub unsafe fn find_int32_constant(&self, value: i32) -> Ptr<Ptr<Node>> { self.int32_constants.find(value) }

    #[inline]
    pub unsafe fn find_int64_constant(&self, value: isize) -> Ptr<Ptr<Node>> { self.int64_constants.find(value) }

    #[inline]
    pub unsafe fn find_tagged_index_constant(&self, value: i32) -> Ptr<Ptr<Node>> {
        self.tagged_index_constants.find(value)
    }

    #[inline]
    pub unsafe fn find_float32_constant(&self, value: f32) -> Ptr<Ptr<Node>> {
        // We canonicalize float constants at the bit representation level.
        self.float32_constants.find(bit_cast::<i32, _>(value.p()))
    }

    #[inline]
    pub unsafe fn find_float64_constant(&self, value: Float64) -> Ptr<Ptr<Node>> {
        // We canonicalize double constants at the bit representation level.
        self.float64_constants.find(value.get_bits() as isize)
    }

    #[inline]
    pub unsafe fn find_pointer_constant(&self, value: isize) -> Ptr<Ptr<Node>> { self.pointer_constants.find(value) }

    #[inline]
    pub unsafe fn find_number_constant(&self, value: f64) -> Ptr<Ptr<Node>> {
        // We canonicalize double constants at the bit representation level.
        self.number_constants.find(bit_cast::<isize, _>(value.p()))
    }

    #[inline]
    pub unsafe fn find_relocatable_int32_constant(&self, value: i32, rmode: i8) -> Ptr<Ptr<Node>> {
        self.relocatable_int32_constants.find_i32(make_pair::<Ptr<i32>, Ptr<i8>, _, _, _, _>(value, rmode))
    }

    #[inline]
    pub unsafe fn find_relocatable_int64_constant(&self, value: isize, rmode: i8) -> Ptr<Ptr<Node>> {
        self.relocatable_int64_constants.find_isize(make_pair::<Ptr<isize>, Ptr<i8>, _, _, _, _>(value, rmode))
    }

    pub unsafe fn find_external_constant(&self, value: ExternalReference) -> Ptr<Ptr<Node>> {
        self.external_constants.find(bit_cast::<isize, _>(Ptr::to(&mut value.raw())))
    }

    pub unsafe fn find_heap_constant(&self, value: Handle_2<HeapObject>) -> Ptr<Ptr<Node>> {
        self.heap_constants.find(bit_cast::<isize, _>(Ptr::to(&mut value.base.address())))
    }

    /// Return all nodes from the cache.
    pub unsafe fn get_cached_nodes(&self, nodes: Ptr<NodeVector>) {
        self.int32_constants.get_cached_nodes(nodes);
        self.int64_constants.get_cached_nodes(nodes);
        self.tagged_index_constants.get_cached_nodes(nodes);
        self.float32_constants.get_cached_nodes(nodes);
        self.float64_constants.get_cached_nodes(nodes);
        self.external_constants.get_cached_nodes(nodes);
        self.pointer_constants.get_cached_nodes(nodes);
        self.number_constants.get_cached_nodes(nodes);
        self.heap_constants.get_cached_nodes(nodes);
        self.relocatable_int32_constants.get_cached_nodes(nodes);
        self.relocatable_int64_constants.get_cached_nodes(nodes);
    }
}
