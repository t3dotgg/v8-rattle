// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/foreign-inl.h, src/objects/foreign.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::objects::tagged_field::UnalignedValueMember;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::sandbox::external_pointer::internal_ExternalPointerMember_b9afb;
use crate::src::sandbox::isolate::{GetCurrentIsolateForSandbox, IsolateForSandbox};

impl Foreign {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [foreign_address]: field containing the address.
    #[inline]
    pub unsafe fn foreign_address_IsolateForSandbox<const N: u16>(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> usize {
        internal_ExternalPointerMember_b9afb::load::<N>(&raw const (*this).foreign_address_, isolate)
    }

    /// Deprecated. Prefer to use the variant above with an isolate parameter.
    #[inline]
    pub unsafe fn foreign_address<const N: u16>(this: *const Self) -> usize {
        let isolate = GetCurrentIsolateForSandbox();
        Self::foreign_address_IsolateForSandbox::<N>(this, isolate)
    }

    #[inline]
    pub unsafe fn init_foreign_address<const TAG: u16>(
        this: *mut Self,
        isolate: IsolateForSandbox,
        initial_value: usize,
    ) {
        internal_ExternalPointerMember_b9afb::Init_24::<TAG>(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }

    /// Get the tag of this foreign from the external pointer table.
    /// Non-pointer-compression builds will always return
    /// {kExternalPointerNullTag}.
    #[inline]
    pub unsafe fn GetTag(this: *const Self) -> ExternalPointerTag {
        let handle = internal_ExternalPointerMember_b9afb::load_encoded(&raw const (*this).foreign_address_);
        let mut isolate = GetCurrentIsolateForSandbox();
        IsolateForSandbox::GetExternalPointerTableTagFor(
            &raw mut isolate,
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            handle,
        )
    }
}

impl TrustedForeign {
    /// [foreign_address]: field containing the address of a C object.
    #[inline]
    pub unsafe fn foreign_address(this: *const Self) -> usize {
        UnalignedValueMember::<usize, 8>::internal_value_const_7f954(&raw const (*this).foreign_address_)
    }

    #[inline]
    pub unsafe fn set_foreign_address(this: *mut Self, value: usize) {
        UnalignedValueMember::<usize, 8>::set_value(&raw mut (*this).foreign_address_, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foreign {
    pub base: HeapObject,
    pub foreign_address_: internal_ExternalPointerMember_b9afb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedForeign {
    pub base: TrustedObject,
    pub foreign_address_: UnalignedValueMember<usize, 8>,
}
