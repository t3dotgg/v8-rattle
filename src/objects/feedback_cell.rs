// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/feedback-cell-inl.h, src/objects/feedback-cell.h

use crate::lib::optional::OptionalFnFunction_4;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::common::globals::{AcquireLoadTag, INT32_SIZE, RELEASE_STORE, ReleaseStoreTag, TAGGED_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::heap_object::{AllocationWitness, is_closure_feedback_cell_array, is_feedback_vector_heap_object};
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedReadOnly, TaggedUnion};
use crate::src::objects::tagged_field::{JSDispatchHandleMember, TaggedMember};
use crate::src::objects::union::Union3;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCell {
    pub base: Struct,
    pub value: TaggedMember<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
    pub dispatch_handle: JSDispatchHandleMember,
    pub interrupt_budget: i32,
}

rt::derives!(FeedbackCell, base: Struct);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClosureCountTransition {
    NoneToOne,
    OneToMany,
    Many,
}

const _: () =
    assert!(size_of::<FeedbackCell>() == size_of::<Struct>() + TAGGED_SIZE as usize + (2 * INT32_SIZE) as usize);

impl FeedbackCell {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        Struct::construct(self, map);
        self.value
            .construct_from_read_only::<_, TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>(
                witness.roots().undefined_value(),
            );
        self.m().dispatch_handle = JSDispatchHandleMember::new();
        self.m().interrupt_budget = 0;
    }

    #[inline]
    pub unsafe fn construct_with_value(
        &self,
        witness: Ptr<AllocationWitness>,
        map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
        value: Tagged<ClosureFeedbackCellArray>,
    ) {
        Struct::construct(self, map);
        self.value.construct_with_witness(
            witness,
            <TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>::from_tagged(value),
        );
        self.m().dispatch_handle = JSDispatchHandleMember::new();
        self.m().interrupt_budget = 0;
    }

    /// Accessors
    #[inline]
    pub unsafe fn value(&self) -> TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>> {
        self.value.load_2()
    }

    #[inline]
    pub unsafe fn value_with_acquire_load_tag(
        &self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>> {
        self.value.acquire_load::<TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>()
    }

    #[inline]
    pub unsafe fn set_value(
        &self,
        value: TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
        mode: WriteBarrierMode,
    ) {
        self.value.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_value_release_store_tag(
        &self,
        value: TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.value.release_store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn interrupt_budget(&self) -> i32 { self.interrupt_budget }

    #[inline]
    pub unsafe fn set_interrupt_budget(&self, value: i32) { self.m().interrupt_budget = value; }

    #[inline]
    pub unsafe fn dispatch_handle(&self) -> JSDispatchHandle { self.dispatch_handle.relaxed_load() }

    #[inline]
    pub unsafe fn set_dispatch_handle(&self, new_handle: JSDispatchHandle) {
        // DCHECK_EQ(dispatch_handle(), NULL_JS_DISPATCH_HANDLE);
        self.dispatch_handle.release_store(self.base.base.p(), new_handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn reset_feedback_vector(&self, gc_notify_updated_slot: Ptr<OptionalFnFunction_4>) {
        self.clear_interrupt_budget();
        if is_undefined(self.value().base) || is_closure_feedback_cell_array(self.value().base) {
            return;
        }
        check!(is_feedback_vector_heap_object(self.value().base), c"IsFeedbackVector(value())");
        let closure_feedback_cell_array = cast::<
            FeedbackVector,
            Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>,
            _,
            Tagged<FeedbackVector>,
        >(self.value())
        .closure_feedback_cell_array();
        self.set_value_release_store_tag(
            TaggedUnion::from_tagged(closure_feedback_cell_array),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if gc_notify_updated_slot.to_bool() {
            (*gc_notify_updated_slot).deref_mut().call_2(
                Tagged::from_ptr(self.p()).base,
                CompressedObjectSlot::new(self.address().wrapping_add(offset_of!(Self, value))),
                closure_feedback_cell_array.base,
            );
        }
    }

    #[inline]
    pub unsafe fn clear_interrupt_budget(&self) {
        // This value is always reset to a proper budget before it's used.
        self.set_interrupt_budget(0);
    }

    /// The closure count is encoded in the cell's map, which distinguishes
    /// between zero, one, or many closures. This function records a new closure
    /// creation by updating the map.
    #[inline]
    pub unsafe fn increment_closure_count(&self, isolate: Ptr<Isolate>) -> ClosureCountTransition {
        let r = ReadOnlyRoots::from_isolate(isolate);
        if self.map().base.base.eq(r.no_closures_cell_map().base.base.base) {
            self.set_map(isolate, Tagged::from_tagged_read_only(r.one_closure_cell_map()));
            ClosureCountTransition::NoneToOne
        } else if self.map().base.base.eq(r.one_closure_cell_map().base.base.base) {
            self.set_map(isolate, Tagged::from_tagged_read_only(r.many_closures_cell_map()));
            ClosureCountTransition::OneToMany
        } else {
            ClosureCountTransition::Many
        }
    }
}
