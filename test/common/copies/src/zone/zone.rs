// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.h

use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::RoundUp_usize;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder;
use crate::src::zone::zone::{Zone, ZoneObject};

impl Zone {
    // Allocate 'size' bytes of uninitialized memory in the Zone; expands the Zone
    // by allocating new segments of memory on demand using AccountingAllocator
    // (see AccountingAllocator::AllocateSegment()).
    //
    // When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    // associated with the provided TypeTag type.
    #[inline]
    pub unsafe fn Allocate_WasmFunctionCompilerBuffer(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_WasmModuleBuilder(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    // Allocates memory for T instance and constructs object by calling respective
    // Args... constructor.
    //
    // When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    // associated with the T type.
    #[inline]
    pub unsafe fn New_WasmModuleBuilder_Zone_ptr(this: *mut Self, args: *mut *mut Self) -> *mut WasmModuleBuilder {
        let memory = Self::Allocate_WasmModuleBuilder(this, size_of::<WasmModuleBuilder>());
        let p_1 = ZoneObject::op_new(size_of::<WasmModuleBuilder>(), memory) as *mut WasmModuleBuilder;
        WasmModuleBuilder::ctor(p_1, *args);
        p_1
    }

    // Allocates uninitialized memory for 'length' number of T instances.
    //
    // When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    // associated with the provided TypeTag type. It might be useful to tag
    // buffer allocations with meaningful names to make buffer allocation sites
    // distinguishable between each other.
    #[inline]
    pub unsafe fn AllocateArray_u8_WasmFunctionCompilerBuffer(this: *mut Self, length: usize) -> *mut u8 {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<u8>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_WasmFunctionCompilerBuffer(this, length.wrapping_mul(size_of::<u8>())) as *mut u8
    }
}
