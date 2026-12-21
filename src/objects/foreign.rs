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
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foreign {
    pub base: HeapObject,
    pub foreign_address: ExternalPointerMember,
}

rt::derives!(Foreign, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedForeign {
    pub base: TrustedObject,
    pub foreign_address: UnalignedValueMember<usize, 8>,
}

rt::derives!(TrustedForeign, base: TrustedObject);

impl Foreign {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [foreign_address]: field containing the address.
    #[inline]
    pub unsafe fn foreign_address_with_isolate<const TAG: u16>(&self, isolate: IsolateForSandbox) -> usize {
        self.foreign_address.load::<TAG>(isolate)
    }

    /// Deprecated. Prefer to use the variant above with an isolate parameter.
    #[inline]
    pub unsafe fn foreign_address<const TAG: u16>(&self) -> usize {
        let isolate = get_current_isolate_for_sandbox();
        self.foreign_address_with_isolate::<TAG>(isolate)
    }

    #[inline]
    pub unsafe fn init_foreign_address<const TAG: u16>(&self, isolate: IsolateForSandbox, initial_value: usize) {
        self.foreign_address.init_as::<TAG>(self.address(), isolate, initial_value);
    }

    /// Get the tag of this foreign from the external pointer table.
    /// Non-pointer-compression builds will always return
    /// {EXTERNAL_POINTER_NULL_TAG}.
    #[inline]
    pub unsafe fn get_tag(&self) -> ExternalPointerTag {
        let handle = self.foreign_address.load_encoded();
        let isolate = get_current_isolate_for_sandbox();
        isolate.get_external_pointer_table_tag_for(TaggedHeapObject::from_heap_object(self.p().cast()), handle)
    }
}

impl TrustedForeign {
    /// [foreign_address]: field containing the address of a C object.
    #[inline]
    pub unsafe fn foreign_address(&self) -> usize { self.foreign_address.value() }

    #[inline]
    pub unsafe fn set_foreign_address(&self, value: usize) { self.foreign_address.set_value(value); }
}
