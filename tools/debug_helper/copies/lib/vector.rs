//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::memory::{AllocatorTraitsObjectProperty, default_delete, unique_ptr};
use crate::lib::type_traits::false_type;
use crate::lib::vector::{VectorLayoutObjectProperty, VectorObjectProperty, VectorStructProperty};
use crate::tools::debug_helper::debug_helper_internal::ObjectProperty;

impl VectorObjectProperty {
    #[inline]
    pub unsafe fn assign_move_object_property(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_object_property(this, __x, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn __vdeallocate_object_property(this: *mut Self) {
        if !VectorLayoutObjectProperty::__begin_ptr_mut(&raw mut (*this).__layout).is_null() {
            Self::clear_3(this);
            AllocatorTraitsObjectProperty::deallocate::<unique_ptr<ObjectProperty, default_delete<ObjectProperty>>>(
                VectorLayoutObjectProperty::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutObjectProperty::__begin_ptr_mut(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            VectorLayoutObjectProperty::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_object_property(this: *mut Self, __c: *mut Self, p2: false_type) {
        Self::__vdeallocate_object_property(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        VectorLayoutObjectProperty::__move_assign_without_allocator(
            &raw mut (*this).__layout,
            &raw mut (*__c).__layout,
        );
    }
}

impl rt::Destroy for VectorObjectProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectProperty) { VectorObjectProperty::destroy_5(this) }
}

impl rt::Destroy for VectorStructProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStructProperty) { VectorStructProperty::destroy_5(this) }
}
