// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-node-cache.cc, src/compiler/common-node-cache.h

use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_cache::{NodeCache, RelocInt32NodeCache, RelocInt64NodeCache};
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl CommonNodeCache {
    pub unsafe fn FindExternalConstant(this: *mut Self, value: ExternalReference) -> *mut *mut Node {
        NodeCache::<isize>::Find_isize(
            &raw mut (*this).external_constants_,
            base_bit_cast_T_144_2b5b3::<usize, isize>(&value.raw()),
        )
    }

    pub unsafe fn FindHeapConstant(this: *mut Self, value: Handle<HeapObject>) -> *mut *mut Node {
        NodeCache::<isize>::Find_isize(
            &raw mut (*this).heap_constants_,
            base_bit_cast_T_144_2b5b3::<usize, isize>(&value.base.address()),
        )
    }

    /// Return all nodes from the cache.
    pub unsafe fn GetCachedNodes(this: *mut Self, nodes: *mut ZoneVector<*mut Node>) {
        NodeCache::<i32>::GetCachedNodes(&raw mut (*this).int32_constants_, nodes);
        NodeCache::<isize>::GetCachedNodes(&raw mut (*this).int64_constants_, nodes);
        NodeCache::<i32>::GetCachedNodes(&raw mut (*this).tagged_index_constants_, nodes);
        NodeCache::<i32>::GetCachedNodes(&raw mut (*this).float32_constants_, nodes);
        NodeCache::<isize>::GetCachedNodes(&raw mut (*this).float64_constants_, nodes);
        NodeCache::<isize>::GetCachedNodes(&raw mut (*this).external_constants_, nodes);
        NodeCache::<isize>::GetCachedNodes(&raw mut (*this).pointer_constants_, nodes);
        NodeCache::<isize>::GetCachedNodes(&raw mut (*this).number_constants_, nodes);
        NodeCache::<isize>::GetCachedNodes(&raw mut (*this).heap_constants_, nodes);
        RelocInt32NodeCache::GetCachedNodes(&raw mut (*this).relocatable_int32_constants_, nodes);
        RelocInt64NodeCache::GetCachedNodes(&raw mut (*this).relocatable_int64_constants_, nodes);
    }
}

/// Bundles various caches for common nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonNodeCache {
    pub int32_constants_: NodeCache<i32>,
    pub int64_constants_: NodeCache<isize>,
    pub tagged_index_constants_: NodeCache<i32>,
    pub float32_constants_: NodeCache<i32>,
    pub float64_constants_: NodeCache<isize>,
    pub external_constants_: NodeCache<isize>,
    pub pointer_constants_: NodeCache<isize>,
    pub number_constants_: NodeCache<isize>,
    pub heap_constants_: NodeCache<isize>,
    pub relocatable_int32_constants_: RelocInt32NodeCache,
    pub relocatable_int64_constants_: RelocInt64NodeCache,
}

impl CommonNodeCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        NodeCache::<i32>::ctor(&raw mut (*this).int32_constants_, zone);
        NodeCache::<isize>::ctor(&raw mut (*this).int64_constants_, zone);
        NodeCache::<i32>::ctor(&raw mut (*this).tagged_index_constants_, zone);
        NodeCache::<i32>::ctor(&raw mut (*this).float32_constants_, zone);
        NodeCache::<isize>::ctor(&raw mut (*this).float64_constants_, zone);
        NodeCache::<isize>::ctor(&raw mut (*this).external_constants_, zone);
        NodeCache::<isize>::ctor(&raw mut (*this).pointer_constants_, zone);
        NodeCache::<isize>::ctor(&raw mut (*this).number_constants_, zone);
        NodeCache::<isize>::ctor(&raw mut (*this).heap_constants_, zone);
        RelocInt32NodeCache::ctor(&raw mut (*this).relocatable_int32_constants_, zone);
        RelocInt64NodeCache::ctor(&raw mut (*this).relocatable_int64_constants_, zone);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RelocInt64NodeCache::dtor(&raw mut (*this).relocatable_int64_constants_);
        RelocInt32NodeCache::dtor(&raw mut (*this).relocatable_int32_constants_);
        NodeCache::<isize>::dtor(&raw mut (*this).heap_constants_);
        NodeCache::<isize>::dtor(&raw mut (*this).number_constants_);
        NodeCache::<isize>::dtor(&raw mut (*this).pointer_constants_);
        NodeCache::<isize>::dtor(&raw mut (*this).external_constants_);
        NodeCache::<isize>::dtor(&raw mut (*this).float64_constants_);
        NodeCache::<i32>::dtor(&raw mut (*this).float32_constants_);
        NodeCache::<i32>::dtor(&raw mut (*this).tagged_index_constants_);
        NodeCache::<isize>::dtor(&raw mut (*this).int64_constants_);
        NodeCache::<i32>::dtor(&raw mut (*this).int32_constants_);
    }

    #[inline]
    pub unsafe fn FindInt32Constant(this: *mut Self, value: i32) -> *mut *mut Node {
        NodeCache::<i32>::Find(&raw mut (*this).int32_constants_, value)
    }

    #[inline]
    pub unsafe fn FindInt64Constant(this: *mut Self, value: isize) -> *mut *mut Node {
        NodeCache::<isize>::Find_isize(&raw mut (*this).int64_constants_, value)
    }

    #[inline]
    pub unsafe fn FindTaggedIndexConstant(this: *mut Self, value: i32) -> *mut *mut Node {
        NodeCache::<i32>::Find(&raw mut (*this).tagged_index_constants_, value)
    }

    #[inline]
    pub unsafe fn FindFloat32Constant(this: *mut Self, value: f32) -> *mut *mut Node {
        // We canonicalize float constants at the bit representation level.
        NodeCache::<i32>::Find(
            &raw mut (*this).float32_constants_,
            base_bit_cast_T_144_2b5b3::<f32, i32>(&raw const value),
        )
    }

    #[inline]
    pub unsafe fn FindFloat64Constant(this: *mut Self, value: Float64) -> *mut *mut Node {
        // We canonicalize double constants at the bit representation level.
        NodeCache::<isize>::Find_isize(&raw mut (*this).float64_constants_, value.get_bits() as isize)
    }

    #[inline]
    pub unsafe fn FindPointerConstant(this: *mut Self, value: isize) -> *mut *mut Node {
        NodeCache::<isize>::Find_isize(&raw mut (*this).pointer_constants_, value)
    }

    #[inline]
    pub unsafe fn FindNumberConstant(this: *mut Self, value: f64) -> *mut *mut Node {
        // We canonicalize double constants at the bit representation level.
        NodeCache::<isize>::Find_isize(
            &raw mut (*this).number_constants_,
            base_bit_cast_T_144_2b5b3::<f64, isize>(&raw const value),
        )
    }

    #[inline]
    pub unsafe fn FindRelocatableInt32Constant(this: *mut Self, value: i32, rmode: i8) -> *mut *mut Node {
        RelocInt32NodeCache::Find_pair_i32_i8(
            &raw mut (*this).relocatable_int32_constants_,
            __Cr_make_pair_T_T_525_9be21::<i32, i8>(value, rmode),
        )
    }

    #[inline]
    pub unsafe fn FindRelocatableInt64Constant(this: *mut Self, value: isize, rmode: i8) -> *mut *mut Node {
        RelocInt64NodeCache::Find_pair_isize_i8(
            &raw mut (*this).relocatable_int64_constants_,
            __Cr_make_pair_T_T_525_9be21::<isize, i8>(value, rmode),
        )
    }
}
