//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::memory::{UniquePtrObjectProperty, allocator, allocator_traits};
use crate::lib::type_traits::integral_constant;
use crate::lib::vector::{
    VectorLayoutObjectPropertyUniquePtrAllocator, VectorObjectPropertyUniquePtrAllocator,
    VectorStructPropertyUniquePtrAllocator,
};

impl VectorObjectPropertyUniquePtrAllocator {
    #[inline]
    pub unsafe fn assign_move_object_property(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_object_property(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __vdeallocate_object_property(this: *mut Self) {
        if !VectorLayoutObjectPropertyUniquePtrAllocator::__begin_ptr(&raw mut (*this).__layout).is_null() {
            Self::clear_11(this);
            allocator_traits::<allocator<UniquePtrObjectProperty>>::deallocate::<UniquePtrObjectProperty>(
                VectorLayoutObjectPropertyUniquePtrAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutObjectPropertyUniquePtrAllocator::__begin_ptr(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            VectorLayoutObjectPropertyUniquePtrAllocator::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_object_property(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__vdeallocate_object_property(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        VectorLayoutObjectPropertyUniquePtrAllocator::__move_assign_without_allocator(
            &raw mut (*this).__layout,
            &raw mut (*__c).__layout,
        );
    }
}

impl rt::Destroy for VectorObjectPropertyUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectPropertyUniquePtrAllocator) {
        VectorObjectPropertyUniquePtrAllocator::destroy_12(this)
    }
}

impl rt::Destroy for VectorStructPropertyUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStructPropertyUniquePtrAllocator) {
        VectorStructPropertyUniquePtrAllocator::destroy_12(this)
    }
}
