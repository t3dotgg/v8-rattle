// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-descriptor-object-inl.h, src/objects/property-descriptor-object.h

use crate::src::base::bit_field::{
    BitField_bool_1_1, BitField_bool_3_1, BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1,
};
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_7d759;
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_1e08, Tagged_2663};
use crate::src::objects::tagged_field::{TaggedMember_0861, TaggedMember_54d2, internal_SmiBitFieldMember_Flags_6365e};

impl PropertyDescriptorObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).property_descriptor_object_map());
        internal_SmiBitFieldMember_Flags_6365e::ctor(&raw mut (*this).flags_, PropertyDescriptorObject_Flags::new());
        TaggedMember_0861::ctor_TheHole(&raw mut (*this).value_, AllocationWitness::roots(witness).the_hole_value());
        TaggedMember_54d2::ctor_TheHole(&raw mut (*this).get_, AllocationWitness::roots(witness).the_hole_value());
        TaggedMember_54d2::ctor_TheHole(&raw mut (*this).set_, AllocationWitness::roots(witness).the_hole_value());
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: PropertyDescriptorObject_Flags) {
        internal_SmiBitFieldMember_Flags_6365e::store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Tagged_1e08, mode: WriteBarrierMode) {
        TaggedMember_0861::store(&raw mut (*this).value_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_get(this: *mut Self, value: Tagged_2663, mode: WriteBarrierMode) {
        TaggedMember_54d2::store(&raw mut (*this).get_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_set(this: *mut Self, value: Tagged_2663, mode: WriteBarrierMode) {
        TaggedMember_54d2::store(&raw mut (*this).set_, &raw mut (*this).base.base, value, mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorObject {
    pub base: Struct,
    pub flags_: internal_SmiBitFieldMember_Flags_6365e,
    pub value_: TaggedMember_0861,
    pub get_: TaggedMember_54d2,
    pub set_: TaggedMember_54d2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorObject_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_7d759,
}

impl PropertyDescriptorObject_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_7d759::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_7d759::new() } }

    #[inline]
    pub unsafe fn with_is_enumerable(self, value: bool) -> Self { self.base.with_BitField_bool_0_1(value) }

    #[inline]
    pub unsafe fn with_has_enumerable(self, value: bool) -> Self { self.base.with_BitField_bool_1_1(value) }

    #[inline]
    pub unsafe fn with_is_configurable(self, value: bool) -> Self { self.base.with_BitField_bool_2_1(value) }

    #[inline]
    pub unsafe fn with_has_configurable(self, value: bool) -> Self { self.base.with_BitField_bool_3_1(value) }

    #[inline]
    pub unsafe fn with_is_writable(self, value: bool) -> Self { self.base.with_BitField_bool_4_1(value) }

    #[inline]
    pub unsafe fn with_has_writable(self, value: bool) -> Self { self.base.with_BitField_bool_5_1(value) }

    #[inline]
    pub unsafe fn with_has_value(self, value: bool) -> Self { self.base.with_BitField_bool_6_1(value) }

    #[inline]
    pub unsafe fn with_has_get(self, value: bool) -> Self { self.base.with_BitField_bool_7_1(value) }

    #[inline]
    pub unsafe fn with_has_set(self, value: bool) -> Self { self.base.with_BitField_bool_8_1(value) }
}

impl PropertyDescriptorObject {
    pub const kRegularAccessorPropertyBits: i32 =
        (BitField_bool_1_1::kMask | BitField_bool_3_1::kMask | BitField_bool_7_1::kMask | BitField_bool_8_1::kMask)
            as i32;

    pub const kRegularDataPropertyBits: i32 =
        (BitField_bool_1_1::kMask | BitField_bool_3_1::kMask | BitField_bool_5_1::kMask | BitField_bool_6_1::kMask)
            as i32;

    pub const kHasMask: i32 = (BitField_bool_1_1::kMask
        | BitField_bool_3_1::kMask
        | BitField_bool_5_1::kMask
        | BitField_bool_6_1::kMask
        | BitField_bool_7_1::kMask
        | BitField_bool_8_1::kMask) as i32;
}
