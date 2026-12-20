// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/foreign-inl.h, src/objects/foreign.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::objects::tagged_field::UnalignedValueMember;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::sandbox::external_pointer::ExternalPointerMember;
use crate::src::sandbox::isolate::{IsolateForSandbox, get_current_isolate_for_sandbox};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foreign {
    pub base: HeapObject,
    pub foreign_address: ExternalPointerMember,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedForeign {
    pub base: TrustedObject,
    pub foreign_address: UnalignedValueMember<usize, 8>,
}

impl Foreign {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [foreign_address]: field containing the address.
    #[inline]
    pub unsafe fn foreign_address_with_isolate<const TAG: u16>(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember::load::<TAG>(&raw const (*this).foreign_address, isolate)
    }

    /// Deprecated. Prefer to use the variant above with an isolate parameter.
    #[inline]
    pub unsafe fn foreign_address<const TAG: u16>(this: *const Self) -> usize {
        let isolate = get_current_isolate_for_sandbox();
        Self::foreign_address_with_isolate::<TAG>(this, isolate)
    }

    #[inline]
    pub unsafe fn init_foreign_address<const TAG: u16>(
        this: *mut Self,
        isolate: IsolateForSandbox,
        initial_value: usize,
    ) {
        ExternalPointerMember::init_as::<TAG>(
            &raw mut (*this).foreign_address,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    /// Get the tag of this foreign from the external pointer table.
    /// Non-pointer-compression builds will always return
    /// {EXTERNAL_POINTER_NULL_TAG}.
    #[inline]
    pub unsafe fn get_tag(this: *const Self) -> ExternalPointerTag {
        let handle = ExternalPointerMember::load_encoded(&raw const (*this).foreign_address);
        let mut isolate = get_current_isolate_for_sandbox();
        IsolateForSandbox::get_external_pointer_table_tag_for(
            &raw mut isolate,
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
            handle,
        )
    }
}

impl TrustedForeign {
    /// [foreign_address]: field containing the address of a C object.
    #[inline]
    pub unsafe fn foreign_address(this: *const Self) -> usize {
        UnalignedValueMember::<usize, 8>::value(&raw const (*this).foreign_address)
    }

    #[inline]
    pub unsafe fn set_foreign_address(this: *mut Self, value: usize) {
        UnalignedValueMember::<usize, 8>::set_value(&raw mut (*this).foreign_address, value);
    }
}
