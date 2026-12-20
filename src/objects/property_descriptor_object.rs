// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-descriptor-object-inl.h, src/objects/property-descriptor-object.h

use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1,
    BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1, base_kShift_0b8df, base_kShift_148a0, base_kShift_185f4,
    base_kShift_1b599, base_kShift_20d63, base_kShift_26d4c, base_kShift_41d33, base_kShift_aba77, base_kShift_e82a8,
};
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::hole::TheHole;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_351e1};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::{Union_Smi_57b0, Union_Smi_HeapNumber_912c};

impl PropertyDescriptorObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).property_descriptor_object_map());
        SmiBitFieldMember::<PropertyDescriptorObject_Flags>::internal_ctor_Flags_ff639(
            &raw mut (*this).flags_,
            PropertyDescriptorObject_Flags::new(),
        );
        <TaggedMember<Union_Smi_HeapNumber_912c>>::internal_ctor_T_77_4f343::<TheHole>(
            &raw mut (*this).value_,
            AllocationWitness::roots(witness).the_hole_value(),
        );
        <TaggedMember<Union_Smi_57b0>>::internal_ctor_T_77_4f343::<TheHole>(
            &raw mut (*this).get_,
            AllocationWitness::roots(witness).the_hole_value(),
        );
        <TaggedMember<Union_Smi_57b0>>::internal_ctor_T_77_4f343::<TheHole>(
            &raw mut (*this).set_,
            AllocationWitness::roots(witness).the_hole_value(),
        );
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: PropertyDescriptorObject_Flags) {
        SmiBitFieldMember::<PropertyDescriptorObject_Flags>::internal_store_Flags_1699f(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_value(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_HeapNumber_912c, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Smi_HeapNumber_912c>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).value_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_get(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_57b0, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Smi_57b0>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).get_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_set(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_57b0, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Smi_57b0>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).set_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorObject {
    pub base: Struct,
    pub flags_: SmiBitFieldMember<PropertyDescriptorObject_Flags>,
    pub value_: TaggedMember<Union_Smi_HeapNumber_912c>,
    pub get_: TaggedMember<Union_Smi_57b0>,
    pub set_: TaggedMember<Union_Smi_57b0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorObject_Flags {
    pub base: BitFieldGroup<PropertyDescriptorObject_Flags, u32>,
}

impl PropertyDescriptorObject_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn with_is_enumerable(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_86ff1::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_has_enumerable(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_86ff1::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_is_configurable(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_86ff1::<2, { BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_has_configurable(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_86ff1::<3, { BitField_bool_3_1::base_kMask_5ca20 }, { base_kShift_26d4c }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_is_writable(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_86ff1::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_has_writable(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_86ff1::<5, { BitField_bool_5_1::base_kMask_1b288 }, { base_kShift_aba77 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_has_value(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_86ff1::<6, { BitField_bool_6_1::base_kMask_f0941 }, { base_kShift_1b599 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_has_get(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_86ff1::<7, { BitField_bool_7_1::base_kMask_b92b5 }, { base_kShift_0b8df }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_has_set(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_86ff1::<8, { BitField_bool_8_1::base_kMask_60a10 }, { base_kShift_20d63 }>(
                value,
            )
    }
}

impl PropertyDescriptorObject {
    pub const kRegularAccessorPropertyBits: i32 = (BitField_bool_1_1::base_kMask_abb4b
        | BitField_bool_3_1::base_kMask_5ca20
        | BitField_bool_7_1::base_kMask_b92b5
        | BitField_bool_8_1::base_kMask_60a10) as i32;

    pub const kRegularDataPropertyBits: i32 = (BitField_bool_1_1::base_kMask_abb4b
        | BitField_bool_3_1::base_kMask_5ca20
        | BitField_bool_5_1::base_kMask_1b288
        | BitField_bool_6_1::base_kMask_f0941) as i32;

    pub const kHasMask: i32 = (BitField_bool_1_1::base_kMask_abb4b
        | BitField_bool_3_1::base_kMask_5ca20
        | BitField_bool_5_1::base_kMask_1b288
        | BitField_bool_6_1::base_kMask_f0941
        | BitField_bool_7_1::base_kMask_b92b5
        | BitField_bool_8_1::base_kMask_60a10) as i32;
}
