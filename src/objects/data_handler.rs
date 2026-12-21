// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/data-handler-inl.h, src/objects/data-handler.h

use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHandler {
    pub base: Struct,
    pub smi_handler: TaggedMember<Union<Smi, Code>>,
    pub validity_cell: TaggedMember<Union<Smi, Cell>>,
    pub flexible_array_member_data: [TaggedMember<MaybeObject>; 0],
}

rt::derives!(DataHandler, base: Struct);

impl DataHandler {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn offset_of(index: i32) -> i32 {
        Self::offset_of_data_start().wrapping_add(index.wrapping_mul(size_of::<TaggedMember<MaybeObject>>() as i32))
    }

    /// [smi_handler]: A Smi which encodes a handler or Code object
    /// (we still use code handlers for accessing lexical environment variables,
    /// but soon only smi handlers will remain). See LoadHandler and StoreHandler
    /// for details about encoding.
    #[inline]
    pub unsafe fn smi_handler(&self) -> TaggedUnion<Union<Smi, Code>, TaggedObject> { self.smi_handler.load_3() }

    #[inline]
    pub unsafe fn set_smi_handler(&self, value: TaggedSmi) {
        self.smi_handler.store_heap_object_ptr_2(
            self.base.base.p(),
            TaggedUnion::<Union<Smi, Code>, TaggedObject>::from_tagged_smi(value),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_smi_handler_code(&self, value: Tagged<Code>) {
        self.smi_handler.store_heap_object_ptr_2(
            self.base.base.p(),
            TaggedUnion::<Union<Smi, Code>, TaggedObject>::from_tagged(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [validity_cell]: A validity Cell that guards prototype chain modifications.
    #[inline]
    pub unsafe fn validity_cell(&self) -> TaggedUnion<Union<Smi, Cell>, TaggedObject> { self.validity_cell.load_3() }

    #[inline]
    pub unsafe fn set_validity_cell(&self, value: TaggedUnion<Union<Smi, Cell>, TaggedObject>, mode: WriteBarrierMode) {
        self.validity_cell.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    /// Returns number of optional data fields available in the object.
    #[inline]
    pub unsafe fn data_field_count(&self) -> i32 {
        (self.map().instance_size().wrapping_sub(Self::offset_of_data_start()) as usize
            / size_of::<TaggedMember<MaybeObject>>()) as i32
    }

    /// [data1-3]: These are optional general-purpose fields whose content and
    /// presence depends on the handler kind.
    /// Relaxed loads are used since background compilers may read these fields
    /// concurrently.
    #[inline]
    // DCHECK_GT(data_field_count(), 0);
    pub unsafe fn data1(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.data()
            .cast::<TaggedMember<MaybeObject>>()
            .add(0)
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_data1(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(self.data_field_count() > 0);
        self.data_mut().cast::<TaggedMember<MaybeObject>>().add(0).store_heap_object_ptr_3(
            self.base.base.p(),
            value,
            mode,
        );
    }

    #[inline]
    // DCHECK_GT(data_field_count(), 1);
    pub unsafe fn data2(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.data()
            .cast::<TaggedMember<MaybeObject>>()
            .add(1)
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_data2(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(self.data_field_count() > 1);
        self.data_mut().cast::<TaggedMember<MaybeObject>>().add(1).store_heap_object_ptr_3(
            self.base.base.p(),
            value,
            mode,
        );
    }

    #[inline]
    // DCHECK_GT(data_field_count(), 2);
    pub unsafe fn data3(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.data()
            .cast::<TaggedMember<MaybeObject>>()
            .add(2)
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_data3(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(self.data_field_count() > 2);
        self.data_mut().cast::<TaggedMember<MaybeObject>>().add(2).store_heap_object_ptr_3(
            self.base.base.p(),
            value,
            mode,
        );
    }

    #[inline]
    // DCHECK_GT(data_field_count(), 3);
    pub unsafe fn data4(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.data()
            .cast::<TaggedMember<MaybeObject>>()
            .add(3)
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_data4(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(self.data_field_count() > 3);
        self.data_mut().cast::<TaggedMember<MaybeObject>>().add(3).store_heap_object_ptr_3(
            self.base.base.p(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_data5(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(self.data_field_count() > 4);
        self.data_mut().cast::<TaggedMember<MaybeObject>>().add(4).store_heap_object_ptr_3(
            self.base.base.p(),
            value,
            mode,
        );
    }
}
