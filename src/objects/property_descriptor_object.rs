// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-descriptor-object-inl.h, src/objects/property-descriptor-object.h

use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5,
    BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BitFieldBool0U32, BitFieldBool1U32, BitFieldBool2U32,
    BitFieldBool3U32, BitFieldBool4U32, BitFieldBool5U32, BitFieldBool6U32, BitFieldBool7U32, BitFieldBool8U32,
};
use crate::src::objects::api_callbacks::{Construct, New};
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::hole::TheHole;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::{UnionFunctionTemplateInfo, UnionHeapNumberTheHole};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorObject {
    pub base: Struct,
    pub flags: SmiBitFieldMember<PropertyDescriptorObjectFlags>,
    pub value: TaggedMember<UnionHeapNumberTheHole>,
    pub get: TaggedMember<UnionFunctionTemplateInfo>,
    pub set: TaggedMember<UnionFunctionTemplateInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorObjectFlags {
    pub base: BitFieldGroup<PropertyDescriptorObjectFlags, u32>,
}

impl PropertyDescriptorObjectFlags {
    #[inline]
    pub unsafe fn with_is_enumerable(self, value: bool) -> Self {
        self.base.with::<bool, 0, 1, { BitFieldBool0U32::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_enumerable(self, value: bool) -> Self {
        self.base.with::<bool, 1, 1, { BitFieldBool1U32::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_configurable(self, value: bool) -> Self {
        self.base.with::<bool, 2, 1, { BitFieldBool2U32::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_configurable(self, value: bool) -> Self {
        self.base.with::<bool, 3, 1, { BitFieldBool3U32::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_writable(self, value: bool) -> Self {
        self.base.with::<bool, 4, 1, { BitFieldBool4U32::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_writable(self, value: bool) -> Self {
        self.base.with::<bool, 5, 1, { BitFieldBool5U32::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_value(self, value: bool) -> Self {
        self.base.with::<bool, 6, 1, { BitFieldBool6U32::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_get(self, value: bool) -> Self {
        self.base.with::<bool, 7, 1, { BitFieldBool7U32::MASK_BOOL }, { BIT_FIELD_SHIFT_7 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_has_set(self, value: bool) -> Self {
        self.base.with::<bool, 8, 1, { BitFieldBool8U32::MASK_BOOL }, { BIT_FIELD_SHIFT_8 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl PropertyDescriptorObject {
    pub const REGULAR_ACCESSOR_PROPERTY_BITS: i32 = (BitFieldBool1U32::MASK_BOOL
        | BitFieldBool3U32::MASK_BOOL
        | BitFieldBool7U32::MASK_BOOL
        | BitFieldBool8U32::MASK_BOOL) as i32;

    pub const REGULAR_DATA_PROPERTY_BITS: i32 = (BitFieldBool1U32::MASK_BOOL
        | BitFieldBool3U32::MASK_BOOL
        | BitFieldBool5U32::MASK_BOOL
        | BitFieldBool6U32::MASK_BOOL) as i32;

    pub const HAS_MASK: i32 = (BitFieldBool1U32::MASK_BOOL
        | BitFieldBool3U32::MASK_BOOL
        | BitFieldBool5U32::MASK_BOOL
        | BitFieldBool6U32::MASK_BOOL
        | BitFieldBool7U32::MASK_BOOL
        | BitFieldBool8U32::MASK_BOOL) as i32;
}

impl New<u32> for PropertyDescriptorObjectFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { PropertyDescriptorObjectFlags::from_u32(p1) }
}

impl PropertyDescriptorObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).property_descriptor_object_map());
        SmiBitFieldMember::<PropertyDescriptorObjectFlags>::construct(
            &raw mut (*this).flags,
            PropertyDescriptorObjectFlags::new(),
        );
        <TaggedMember<UnionHeapNumberTheHole>>::construct_from_read_only::<
            TheHole,
            TaggedUnion<UnionHeapNumberTheHole, TaggedObject>,
        >(&raw mut (*this).value, AllocationWitness::roots(witness).the_hole_value());
        <TaggedMember<UnionFunctionTemplateInfo>>::construct_from_read_only::<
            TheHole,
            TaggedUnion<UnionFunctionTemplateInfo, TaggedObject>,
        >(&raw mut (*this).get, AllocationWitness::roots(witness).the_hole_value());
        <TaggedMember<UnionFunctionTemplateInfo>>::construct_from_read_only::<
            TheHole,
            TaggedUnion<UnionFunctionTemplateInfo, TaggedObject>,
        >(&raw mut (*this).set, AllocationWitness::roots(witness).the_hole_value());
    }
}

impl Construct for PropertyDescriptorObject {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        PropertyDescriptorObject::construct(this, witness)
    }
}

impl PropertyDescriptorObject {
    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: PropertyDescriptorObjectFlags) {
        SmiBitFieldMember::<PropertyDescriptorObjectFlags>::store(&raw mut (*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_value(
        this: *mut Self,
        value: TaggedUnion<UnionHeapNumberTheHole, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionHeapNumberTheHole>>::store_heap_object_ptr_2(
            &raw mut (*this).value,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_get(
        this: *mut Self,
        value: TaggedUnion<UnionFunctionTemplateInfo, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionFunctionTemplateInfo>>::store_heap_object_ptr_2(
            &raw mut (*this).get,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_set(
        this: *mut Self,
        value: TaggedUnion<UnionFunctionTemplateInfo, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionFunctionTemplateInfo>>::store_heap_object_ptr_2(
            &raw mut (*this).set,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}
