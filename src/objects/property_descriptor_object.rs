// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-descriptor-object-inl.h, src/objects/property-descriptor-object.h

use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5,
    BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BitField,
};
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::{UnionBigIntFunctionTemplateInfo, UnionStringTheHole};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorObject {
    pub base: Struct,
    pub flags: SmiBitFieldMember<PropertyDescriptorObjectFlags>,
    pub value: TaggedMember<UnionStringTheHole>,
    pub get: TaggedMember<UnionBigIntFunctionTemplateInfo>,
    pub set: TaggedMember<UnionBigIntFunctionTemplateInfo>,
}

rt::derives!(PropertyDescriptorObject, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorObjectFlags {
    pub base: BitFieldGroup<PropertyDescriptorObjectFlags, u32>,
}

rt::derives!(PropertyDescriptorObjectFlags, base: BitFieldGroup<PropertyDescriptorObjectFlags, u32>);

impl PropertyDescriptorObjectFlags {
    #[inline]
    pub unsafe fn with_is_enumerable(self, value: bool) -> Self {
        self.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_enumerable(self, value: bool) -> Self {
        self.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_configurable(self, value: bool) -> Self {
        self.with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_configurable(self, value: bool) -> Self {
        self.with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_writable(self, value: bool) -> Self {
        self.with::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_4 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_writable(self, value: bool) -> Self {
        self.with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_value(self, value: bool) -> Self {
        self.with::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_get(self, value: bool) -> Self {
        self.with::<bool, 7, 1, { <BitField<bool, 7, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_7 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_set(self, value: bool) -> Self {
        self.with::<bool, 8, 1, { <BitField<bool, 8, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_8 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl PropertyDescriptorObject {
    pub const REGULAR_ACCESSOR_PROPERTY_BITS: i32 = (<BitField<bool, 1, 1>>::MASK_BOOL
        | <BitField<bool, 3, 1>>::MASK_BOOL
        | <BitField<bool, 7, 1>>::MASK_BOOL
        | <BitField<bool, 8, 1>>::MASK_BOOL) as i32;

    pub const REGULAR_DATA_PROPERTY_BITS: i32 = (<BitField<bool, 1, 1>>::MASK_BOOL
        | <BitField<bool, 3, 1>>::MASK_BOOL
        | <BitField<bool, 5, 1>>::MASK_BOOL
        | <BitField<bool, 6, 1>>::MASK_BOOL) as i32;

    pub const HAS_MASK: i32 = (<BitField<bool, 1, 1>>::MASK_BOOL
        | <BitField<bool, 3, 1>>::MASK_BOOL
        | <BitField<bool, 5, 1>>::MASK_BOOL
        | <BitField<bool, 6, 1>>::MASK_BOOL
        | <BitField<bool, 7, 1>>::MASK_BOOL
        | <BitField<bool, 8, 1>>::MASK_BOOL) as i32;
}

rt::forward!(PropertyDescriptorObjectFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

impl PropertyDescriptorObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        Struct::construct(self, witness.roots().property_descriptor_object_map());
        self.flags.construct(PropertyDescriptorObjectFlags::new());
        self.value.construct_from_read_only::<_, TaggedUnion<UnionStringTheHole, TaggedObject>>(
            witness.roots().the_hole_value(),
        );
        self.get.construct_from_read_only::<_, TaggedUnion<UnionBigIntFunctionTemplateInfo, TaggedObject>>(
            witness.roots().the_hole_value(),
        );
        self.set.construct_from_read_only::<_, TaggedUnion<UnionBigIntFunctionTemplateInfo, TaggedObject>>(
            witness.roots().the_hole_value(),
        );
    }

    #[inline]
    pub unsafe fn set_flags(&self, value: PropertyDescriptorObjectFlags) { self.flags.store(value); }

    #[inline]
    pub unsafe fn set_value(&self, value: TaggedUnion<UnionStringTheHole, TaggedObject>, mode: WriteBarrierMode) {
        self.value.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_get(
        &self,
        value: TaggedUnion<UnionBigIntFunctionTemplateInfo, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        self.get.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_set(
        &self,
        value: TaggedUnion<UnionBigIntFunctionTemplateInfo, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        self.set.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }
}
