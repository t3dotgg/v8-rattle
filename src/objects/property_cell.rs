// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-cell-inl.h, src/objects/property-cell.h

use crate::src::base::flags::FlagsFooEnum;
use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::{AcquireLoadTag, RELEASE_STORE, ReleaseStoreTag};
use crate::src::copies::base::logging::cmp_eq_impl_property_cell_type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::allocation_site;
use crate::src::objects::casting::cast;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_details::{PropertyCellType, PropertyDetails};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedMember;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCell {
    pub base: HeapObject,
    pub name: TaggedMember<Name>,
    pub property_details_raw: TaggedMember<Smi>,
    pub value: TaggedMember<Object>,
    pub dependent_code: TaggedMember<DependentCode>,
}

impl PropertyCell {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [dependent_code]: code that depends on the type of the global property.
    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> Tagged<DependentCode> { (*this).dependent_code.load() }
}

impl allocation_site::DependentCode for PropertyCell {
    #[inline(always)]
    unsafe fn dependent_code(this: *const Self) -> Tagged<DependentCode> { PropertyCell::dependent_code(this) }
}

impl PropertyCell {
    #[inline]
    pub unsafe fn set_dependent_code(this: *mut Self, value: Tagged<DependentCode>, mode: WriteBarrierMode) {
        <TaggedMember<DependentCode>>::store(&raw mut (*this).dependent_code, this as *mut HeapObject, value, mode);
    }

    /// [name]: the name of the global property.
    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged<Name> { (*this).name.load() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: Tagged<Name>, mode: WriteBarrierMode) {
        <TaggedMember<Name>>::store(&raw mut (*this).name, this as *mut HeapObject, value, mode);
    }

    /// [property_details]: details of the global property.
    #[inline]
    pub unsafe fn property_details_raw(this: *const Self) -> TaggedSmi { (*this).property_details_raw.load_smi() }

    #[inline]
    pub unsafe fn set_property_details_raw(this: *mut Self, value: TaggedSmi, mode: WriteBarrierMode) {
        <TaggedMember<Smi>>::store_smi(&raw mut (*this).property_details_raw, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn property_details_raw_with_tag(this: *const Self, tag: AcquireLoadTag) -> TaggedSmi {
        <TaggedMember<Smi>>::acquire_load_smi(&raw const (*this).property_details_raw)
    }

    #[inline]
    pub unsafe fn set_property_details_raw_release_store_tag(
        this: *mut Self,
        value: TaggedSmi,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Smi>>::release_store_smi(
            &raw mut (*this).property_details_raw,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [value]: value of the global property.
    #[inline]
    pub unsafe fn value(this: *const Self) -> TaggedObject { (*this).value.load_object() }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).value, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn value_with_tag(this: *const Self, tag: AcquireLoadTag) -> TaggedObject {
        <TaggedMember<Object>>::acquire_load::<TaggedObject>(&raw const (*this).value)
    }

    #[inline]
    pub unsafe fn set_value_release_store_tag(
        this: *mut Self,
        value: TaggedObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Object>>::release_store::<TaggedObject>(
            &raw mut (*this).value,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn property_details(this: *const Self) -> PropertyDetails {
        PropertyDetails::from_smi(cast::<TaggedSmi, TaggedSmi, Smi, Smi>(Self::property_details_raw(this)))
    }

    #[inline]
    pub unsafe fn property_details_with_tag(this: *const Self, tag: AcquireLoadTag) -> PropertyDetails {
        PropertyDetails::from_smi(cast::<TaggedSmi, TaggedSmi, Smi, Smi>(Self::property_details_raw_with_tag(
            this, tag,
        )))
    }

    #[inline]
    pub unsafe fn update_property_details_except_cell_type(this: *mut Self, details: PropertyDetails) {
        let old_details = Self::property_details(this);
        let _cmp = cmp_eq_impl_property_cell_type(old_details.cell_type(), details.cell_type());
        rt::check!(_cmp, v8_fatal, c"old_details.cell_type() == details.cell_type()");
        Self::set_property_details_raw_release_store_tag(
            this,
            details.as_smi(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Deopt when making a writable property read-only. The reverse direction
        // is uninteresting because Turbofan does not currently rely on read-only
        // unless the property is also configurable, in which case it will stay
        // read-only forever.
        if !old_details.is_read_only() && details.is_read_only() {
            // TODO(11527): pass Isolate as an argument.
            let isolate = Isolate::Current();
            DependentCode::deoptimize_dependency_groups_tagged::<Self>(
                isolate,
                <Tagged<Self>>::from_ptr(this),
                FlagsFooEnum::from_flag(DependentCode::PROPERTY_CELL_CHANGED_GROUP),
            );
        }
    }

    /// Changes the value and/or property details.
    /// For global properties:
    #[inline]
    pub unsafe fn transition(this: *mut Self, new_details: PropertyDetails, new_value: DirectHandle<Object>) {
        // This code must be in sync with its counterpart in
        // PropertyCellData::Serialize.
        let mut transition_marker = new_details;
        transition_marker = transition_marker.set_cell_type(PropertyCellType::InTransition);
        Self::set_property_details_raw_release_store_tag(
            this,
            transition_marker.as_smi(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_value_release_store_tag(
            this,
            new_value.deref_object(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_property_details_raw_release_store_tag(
            this,
            new_details.as_smi(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}
