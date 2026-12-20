// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-cell-inl.h, src/objects/property-cell.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_a50cb};
use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag, kReleaseStore};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::Cast_Smi_Smi_Tagged;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::property_details::{PropertyDetails, property_cell_type};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{
    TaggedMember_DependentCode, TaggedMember_Name, TaggedMember_Object, TaggedMember_Smi,
};

impl PropertyCell {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [dependent_code]: code that depends on the type of the global property.
    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> internal_Tagged_c3d49<DependentCode, Tagged_HeapObject> {
        (*this).dependent_code_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_dependent_code(
        this: *mut Self,
        value: internal_Tagged_c3d49<DependentCode, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_DependentCode::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).dependent_code_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [name]: the name of the global property.
    #[inline]
    pub unsafe fn name(this: *const Self) -> internal_Tagged_c3d49<Name, Tagged_HeapObject> {
        (*this).name_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_name(
        this: *mut Self,
        value: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Name::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).name_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [property_details]: details of the global property.
    #[inline]
    pub unsafe fn property_details_raw(this: *const Self) -> Tagged_Smi {
        (*this).property_details_raw_.internal_load_const_f32e3()
    }

    #[inline]
    pub unsafe fn set_property_details_raw(this: *mut Self, value: Tagged_Smi, mode: WriteBarrierMode) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).property_details_raw_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn property_details_raw_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> Tagged_Smi {
        TaggedMember_Smi::internal_Acquire_Load_const_11e33(&raw const (*this).property_details_raw_)
    }

    #[inline]
    pub unsafe fn set_property_details_raw_ReleaseStoreTag(
        this: *mut Self,
        value: Tagged_Smi,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Smi::Release_Store_Tagged_Smi(
            &raw mut (*this).property_details_raw_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [value]: value of the global property.
    #[inline]
    pub unsafe fn value(this: *const Self) -> Tagged_Object { (*this).value_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(&raw mut (*this).value_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn value_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> Tagged_Object {
        TaggedMember_Object::internal_Acquire_Load_const_917a3(&raw const (*this).value_)
    }

    #[inline]
    pub unsafe fn set_value_ReleaseStoreTag(
        this: *mut Self,
        value: Tagged_Object,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Object::Release_Store_Tagged_Object(&raw mut (*this).value_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn property_details(this: *const Self) -> PropertyDetails {
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Smi_Tagged(
            Self::property_details_raw(this),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn property_details_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> PropertyDetails {
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Smi_Tagged(
            Self::property_details_raw_AcquireLoadTag(this, tag),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn UpdatePropertyDetailsExceptCellType(this: *mut Self, details: PropertyDetails) {
        let old_details = Self::property_details(this);
        let _cmp = base_CmpEQImpl_T_T_424_a50cb(old_details.cell_type(), details.cell_type());
        rt::check!(_cmp, V8_Fatal, c"old_details.cell_type() == details.cell_type()");
        Self::set_property_details_raw_ReleaseStoreTag(this, details.AsSmi(), kReleaseStore, UPDATE_WRITE_BARRIER);
        // Deopt when making a writable property read-only. The reverse direction
        // is uninteresting because Turbofan does not currently rely on read-only
        // unless the property is also configurable, in which case it will stay
        // read-only forever.
        if !old_details.IsReadOnly() && details.IsReadOnly() {
            // TODO(11527): pass Isolate as an argument.
            let isolate = Isolate::Current();
            DependentCode::DeoptimizeDependencyGroups_PropertyCell(
                isolate,
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kPropertyCellChangedGroup),
            );
        }
    }

    /// Changes the value and/or property details.
    /// For global properties:
    #[inline]
    pub unsafe fn Transition(this: *mut Self, new_details: PropertyDetails, new_value: DirectHandle<Object>) {
        // This code must be in sync with its counterpart in
        // PropertyCellData::Serialize.
        let mut transition_marker = new_details;
        transition_marker = transition_marker.set_cell_type(property_cell_type::kInTransition);
        Self::set_property_details_raw_ReleaseStoreTag(
            this,
            transition_marker.AsSmi(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        Self::set_value_ReleaseStoreTag(
            this,
            new_value.internal_op_deref_const_1a7e3(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        Self::set_property_details_raw_ReleaseStoreTag(this, new_details.AsSmi(), kReleaseStore, UPDATE_WRITE_BARRIER);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCell {
    pub base: HeapObject,
    pub name_: TaggedMember_Name,
    pub property_details_raw_: TaggedMember_Smi,
    pub value_: TaggedMember_Object,
    pub dependent_code_: TaggedMember_DependentCode,
}
