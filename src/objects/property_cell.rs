// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-cell-inl.h, src/objects/property-cell.h

use crate::src::base::flags::Flags;
use crate::src::base::logging::check_eq;
use crate::src::common::globals::{AcquireLoadTag, RELEASE_STORE, ReleaseStoreTag};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::cast;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_details::{PropertyCellType, PropertyDetails};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedMember;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCell {
    pub base: HeapObject,
    pub name: TaggedMember<Name>,
    pub property_details_raw: TaggedMember<Smi>,
    pub value: TaggedMember<Object>,
    pub dependent_code: TaggedMember<DependentCode>,
}

rt::derives!(PropertyCell, base: HeapObject);

impl PropertyCell {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [dependent_code]: code that depends on the type of the global property.
    #[inline]
    pub unsafe fn dependent_code(&self) -> Tagged<DependentCode> { self.dependent_code.load() }

    #[inline]
    pub unsafe fn set_dependent_code(&self, value: Tagged<DependentCode>, mode: WriteBarrierMode) {
        self.dependent_code.store(self.p().cast(), value, mode);
    }

    /// [name]: the name of the global property.
    #[inline]
    pub unsafe fn name(&self) -> Tagged<Name> { self.name.load() }

    #[inline]
    pub unsafe fn set_name(&self, value: Tagged<Name>, mode: WriteBarrierMode) {
        self.name.store(self.p().cast(), value, mode);
    }

    /// [property_details]: details of the global property.
    #[inline]
    pub unsafe fn property_details_raw(&self) -> TaggedSmi { self.property_details_raw.load_smi() }

    #[inline]
    pub unsafe fn set_property_details_raw(&self, value: TaggedSmi, mode: WriteBarrierMode) {
        self.property_details_raw.store_smi(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn property_details_raw_with_tag(&self, tag: AcquireLoadTag) -> TaggedSmi {
        self.property_details_raw.acquire_load_smi()
    }

    #[inline]
    pub unsafe fn set_property_details_raw_release_store_tag(
        &self,
        value: TaggedSmi,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.property_details_raw.release_store_smi(self.p().cast(), value, mode);
    }

    /// [value]: value of the global property.
    #[inline]
    pub unsafe fn value(&self) -> TaggedObject { self.value.load_object() }

    #[inline]
    pub unsafe fn set_value(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.value.store_object(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn value_with_tag(&self, tag: AcquireLoadTag) -> TaggedObject {
        self.value.acquire_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_value_release_store_tag(
        &self,
        value: TaggedObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.value.release_store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn property_details(&self) -> PropertyDetails {
        PropertyDetails::from_smi(cast::<Smi, Smi, _, _>(self.property_details_raw()))
    }

    #[inline]
    pub unsafe fn property_details_with_tag(&self, tag: AcquireLoadTag) -> PropertyDetails {
        PropertyDetails::from_smi(cast::<Smi, Smi, _, _>(self.property_details_raw_with_tag(tag)))
    }

    #[inline]
    pub unsafe fn update_property_details_except_cell_type(&self, details: PropertyDetails) {
        rt::dcheck!(Self::check_data_is_compatible(details, self.value()));
        let old_details = self.property_details();
        check_eq!(old_details.cell_type(), details.cell_type(), c"old_details.cell_type() == details.cell_type()");
        self.set_property_details_raw_release_store_tag(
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
            DependentCode::deoptimize_dependency_groups_tagged_property_cell(
                isolate,
                Tagged::from_ptr(self.p()),
                Flags::from_flag(DependentCode::PROPERTY_CELL_CHANGED_GROUP),
            );
        }
    }

    /// Changes the value and/or property details.
    /// For global properties:
    #[inline]
    pub unsafe fn transition(&self, new_details: PropertyDetails, new_value: DirectHandle<Object, Handle<Object>>) {
        // DCHECK(CanTransitionTo(new_details, *new_value));
        // This code must be in sync with its counterpart in
        // PropertyCellData::Serialize.
        let mut transition_marker = new_details;
        transition_marker = transition_marker.set_cell_type(PropertyCellType::InTransition);
        self.set_property_details_raw_release_store_tag(
            transition_marker.as_smi(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.set_value_release_store_tag(
            new_value.deref_object(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.set_property_details_raw_release_store_tag(
            new_details.as_smi(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}
