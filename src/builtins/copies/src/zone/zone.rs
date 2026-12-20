// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.h

use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::RoundUp_usize;
use crate::src::compiler::code_assembler::CodeAssemblerVariable;
use crate::src::zone::zone::Zone;

impl Zone {
    // Allocate 'size' bytes of uninitialized memory in the Zone; expands the Zone
    // by allocating new segments of memory on demand using AccountingAllocator
    // (see AccountingAllocator::AllocateSegment()).
    //
    // When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    // associated with the provided TypeTag type.
    #[inline]
    pub unsafe fn Allocate_CodeAssemblerVariable_ptr_array(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    // Allocates uninitialized memory for 'length' number of T instances.
    //
    // When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    // associated with the provided TypeTag type. It might be useful to tag
    // buffer allocations with meaningful names to make buffer allocation sites
    // distinguishable between each other.
    #[inline]
    pub unsafe fn AllocateArray_115d(this: *mut Self, length: usize) -> *mut *mut CodeAssemblerVariable {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<*mut CodeAssemblerVariable>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_CodeAssemblerVariable_ptr_array(
            this,
            length.wrapping_mul(size_of::<*mut CodeAssemblerVariable>()),
        ) as *mut *mut CodeAssemblerVariable
    }
}
