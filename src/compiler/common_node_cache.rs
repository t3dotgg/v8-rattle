// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-node-cache.cc, src/compiler/common-node-cache.h

use crate::src::base::macros::bit_cast_isize_usize;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_cache::{Int32NodeCache, Int64NodeCache, RelocInt32NodeCache, RelocInt64NodeCache};
use crate::src::copies::base::macros::{bit_cast_i32_f32, bit_cast_isize_f64};
use crate::src::copies::lib::__utility::pair::{make_pair_i32_ref_i8_ref, make_pair_isize_ref_i8_ref};
use crate::src::handles::handles::Handle_HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_Node_ptr_45226;

impl CommonNodeCache {
    pub unsafe fn FindExternalConstant(this: *mut Self, value: ExternalReference) -> *mut *mut Node {
        Int64NodeCache::Find(&raw mut (*this).external_constants_, bit_cast_isize_usize(&value.raw()))
    }

    pub unsafe fn FindHeapConstant(this: *mut Self, value: Handle_HeapObject) -> *mut *mut Node {
        Int64NodeCache::Find(&raw mut (*this).heap_constants_, bit_cast_isize_usize(&value.base.address()))
    }

    pub unsafe fn GetCachedNodes(this: *mut Self, nodes: *mut internal_ZoneVector_Node_ptr_45226) {
        Int32NodeCache::GetCachedNodes(&raw mut (*this).int32_constants_, nodes);
        Int64NodeCache::GetCachedNodes(&raw mut (*this).int64_constants_, nodes);
        Int32NodeCache::GetCachedNodes(&raw mut (*this).tagged_index_constants_, nodes);
        Int32NodeCache::GetCachedNodes(&raw mut (*this).float32_constants_, nodes);
        Int64NodeCache::GetCachedNodes(&raw mut (*this).float64_constants_, nodes);
        Int64NodeCache::GetCachedNodes(&raw mut (*this).external_constants_, nodes);
        Int64NodeCache::GetCachedNodes(&raw mut (*this).pointer_constants_, nodes);
        Int64NodeCache::GetCachedNodes(&raw mut (*this).number_constants_, nodes);
        Int64NodeCache::GetCachedNodes(&raw mut (*this).heap_constants_, nodes);
        RelocInt32NodeCache::GetCachedNodes(&raw mut (*this).relocatable_int32_constants_, nodes);
        RelocInt64NodeCache::GetCachedNodes(&raw mut (*this).relocatable_int64_constants_, nodes);
    }
}

// Bundles various caches for common nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonNodeCache {
    pub int32_constants_: Int32NodeCache,
    pub int64_constants_: Int64NodeCache,
    pub tagged_index_constants_: Int32NodeCache,
    pub float32_constants_: Int32NodeCache,
    pub float64_constants_: Int64NodeCache,
    pub external_constants_: Int64NodeCache,
    pub pointer_constants_: Int64NodeCache,
    pub number_constants_: Int64NodeCache,
    pub heap_constants_: Int64NodeCache,
    pub relocatable_int32_constants_: RelocInt32NodeCache,
    pub relocatable_int64_constants_: RelocInt64NodeCache,
}

impl CommonNodeCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        Int32NodeCache::ctor(&raw mut (*this).int32_constants_, zone);
        Int64NodeCache::ctor(&raw mut (*this).int64_constants_, zone);
        Int32NodeCache::ctor(&raw mut (*this).tagged_index_constants_, zone);
        Int32NodeCache::ctor(&raw mut (*this).float32_constants_, zone);
        Int64NodeCache::ctor(&raw mut (*this).float64_constants_, zone);
        Int64NodeCache::ctor(&raw mut (*this).external_constants_, zone);
        Int64NodeCache::ctor(&raw mut (*this).pointer_constants_, zone);
        Int64NodeCache::ctor(&raw mut (*this).number_constants_, zone);
        Int64NodeCache::ctor(&raw mut (*this).heap_constants_, zone);
        RelocInt32NodeCache::ctor(&raw mut (*this).relocatable_int32_constants_, zone);
        RelocInt64NodeCache::ctor(&raw mut (*this).relocatable_int64_constants_, zone);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RelocInt64NodeCache::dtor(&raw mut (*this).relocatable_int64_constants_);
        RelocInt32NodeCache::dtor(&raw mut (*this).relocatable_int32_constants_);
        Int64NodeCache::dtor(&raw mut (*this).heap_constants_);
        Int64NodeCache::dtor(&raw mut (*this).number_constants_);
        Int64NodeCache::dtor(&raw mut (*this).pointer_constants_);
        Int64NodeCache::dtor(&raw mut (*this).external_constants_);
        Int64NodeCache::dtor(&raw mut (*this).float64_constants_);
        Int32NodeCache::dtor(&raw mut (*this).float32_constants_);
        Int32NodeCache::dtor(&raw mut (*this).tagged_index_constants_);
        Int64NodeCache::dtor(&raw mut (*this).int64_constants_);
        Int32NodeCache::dtor(&raw mut (*this).int32_constants_);
    }

    #[inline]
    pub unsafe fn FindInt32Constant(this: *mut Self, value: i32) -> *mut *mut Node {
        Int32NodeCache::Find(&raw mut (*this).int32_constants_, value)
    }

    #[inline]
    pub unsafe fn FindInt64Constant(this: *mut Self, value: isize) -> *mut *mut Node {
        Int64NodeCache::Find(&raw mut (*this).int64_constants_, value)
    }

    #[inline]
    pub unsafe fn FindTaggedIndexConstant(this: *mut Self, value: i32) -> *mut *mut Node {
        Int32NodeCache::Find(&raw mut (*this).tagged_index_constants_, value)
    }

    #[inline]
    pub unsafe fn FindFloat32Constant(this: *mut Self, value: f32) -> *mut *mut Node {
        // We canonicalize float constants at the bit representation level.
        Int32NodeCache::Find(&raw mut (*this).float32_constants_, bit_cast_i32_f32(&raw const value))
    }

    #[inline]
    pub unsafe fn FindFloat64Constant(this: *mut Self, value: Float64) -> *mut *mut Node {
        // We canonicalize double constants at the bit representation level.
        Int64NodeCache::Find(&raw mut (*this).float64_constants_, value.get_bits() as isize)
    }

    #[inline]
    pub unsafe fn FindPointerConstant(this: *mut Self, value: isize) -> *mut *mut Node {
        Int64NodeCache::Find(&raw mut (*this).pointer_constants_, value)
    }

    #[inline]
    pub unsafe fn FindNumberConstant(this: *mut Self, value: f64) -> *mut *mut Node {
        // We canonicalize double constants at the bit representation level.
        Int64NodeCache::Find(&raw mut (*this).number_constants_, bit_cast_isize_f64(&raw const value))
    }

    #[inline]
    pub unsafe fn FindRelocatableInt32Constant(this: *mut Self, value: i32, rmode: i8) -> *mut *mut Node {
        RelocInt32NodeCache::Find(&raw mut (*this).relocatable_int32_constants_, make_pair_i32_ref_i8_ref(value, rmode))
    }

    #[inline]
    pub unsafe fn FindRelocatableInt64Constant(this: *mut Self, value: isize, rmode: i8) -> *mut *mut Node {
        RelocInt64NodeCache::Find(
            &raw mut (*this).relocatable_int64_constants_,
            make_pair_isize_ref_i8_ref(value, rmode),
        )
    }
}
