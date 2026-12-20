// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/feedback-cell-inl.h, src/objects/feedback-cell.h

use crate::lib::functional::function_7;
use crate::lib::optional::OptionalFnFunction_4;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::common::globals::{AcquireLoadTag, INT32_SIZE, RELEASE_STORE, ReleaseStoreTag, TAGGED_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory_base::{ConstructWithId, ConstructWithIndex};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_closure_feedback_cell_array, is_feedback_vector_heap_object,
};
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedReadOnly, TaggedUnion};
use crate::src::objects::tagged_field::{JSDispatchHandleMember, TaggedMember};
use crate::src::objects::union::Union3;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCell {
    pub base: Struct,
    pub value: TaggedMember<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
    pub dispatch_handle: JSDispatchHandleMember,
    pub interrupt_budget: i32,
}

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
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
    ) {
        Struct::construct(this as *mut Struct, map);
        <TaggedMember<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
        >(&raw mut (*this).value, AllocationWitness::roots(witness).undefined_value());
        (*this).dispatch_handle = JSDispatchHandleMember::new();
        (*this).interrupt_budget = 0;
    }
}

rt::forward!(FeedbackCell as ConstructWithIndex<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>: construct(this: *mut Self, witness: *const AllocationWitness, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) = Self::construct);

impl FeedbackCell {
    #[inline]
    pub unsafe fn construct_with_value(
        this: *mut Self,
        witness: *const AllocationWitness,
        map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
        value: Tagged<ClosureFeedbackCellArray>,
    ) {
        Struct::construct(this as *mut Struct, map);
        <TaggedMember<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>::construct_with_witness::<
            TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
        >(
            &raw mut (*this).value,
            witness,
            <TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>::from_tagged::<
                ClosureFeedbackCellArray,
            >(value),
        );
        (*this).dispatch_handle = JSDispatchHandleMember::new();
        (*this).interrupt_budget = 0;
    }
}

rt::forward!(FeedbackCell as ConstructWithId<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>, ClosureFeedbackCellArray>: construct(this: *mut Self, witness: *const AllocationWitness, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>, value: Tagged<ClosureFeedbackCellArray>) = Self::construct_with_value);

impl FeedbackCell {
    /// Accessors
    #[inline]
    pub unsafe fn value(this: *const Self) -> TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>> {
        (*this).value.load_2()
    }

    #[inline]
    pub unsafe fn value_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>> {
        <TaggedMember<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>::acquire_load::<
            TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
        >(&raw const (*this).value)
    }

    #[inline]
    pub unsafe fn set_value(
        this: *mut Self,
        value: TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>::store_heap_object_ptr(
            &raw mut (*this).value,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_value_release_store_tag(
        this: *mut Self,
        value: TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>::release_store::<
            TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
        >(&raw mut (*this).value, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn interrupt_budget(this: *const Self) -> i32 { (*this).interrupt_budget }

    #[inline]
    pub unsafe fn set_interrupt_budget(this: *mut Self, value: i32) { (*this).interrupt_budget = value; }

    #[inline]
    pub unsafe fn dispatch_handle(this: *const Self) -> JSDispatchHandle {
        JSDispatchHandleMember::relaxed_load(&raw const (*this).dispatch_handle)
    }

    #[inline]
    pub unsafe fn set_dispatch_handle(this: *mut Self, new_handle: JSDispatchHandle) {
        JSDispatchHandleMember::release_store(
            &raw mut (*this).dispatch_handle,
            &raw mut (*this).base.base,
            new_handle,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn reset_feedback_vector(this: *mut Self, gc_notify_updated_slot: *mut OptionalFnFunction_4) {
        Self::clear_interrupt_budget(this);
        if is_undefined(Self::value(this).base) || is_closure_feedback_cell_array(Self::value(this).base) {
            return;
        }
        check!(is_feedback_vector_heap_object(Self::value(this).base), c"IsFeedbackVector(value())");
        let closure_feedback_cell_array = FeedbackVector::closure_feedback_cell_array(
            cast::<
                TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
                Tagged<FeedbackVector>,
                FeedbackVector,
                Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>,
            >(Self::value(this))
            .arrow(),
        );
        Self::set_value_release_store_tag(
            this,
            <TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>::from_tagged::<
                ClosureFeedbackCellArray,
            >(closure_feedback_cell_array),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if OptionalFnFunction_4::to_bool(gc_notify_updated_slot) {
            function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::call_2(
                OptionalFnFunction_4::deref_mut(gc_notify_updated_slot),
                <Tagged<Self>>::from_ptr(this).base,
                CompressedObjectSlot::new(
                    HeapObject::address(&raw const (*this).base.base).wrapping_add(offset_of!(Self, value)),
                ),
                closure_feedback_cell_array.base,
            );
        }
    }

    #[inline]
    pub unsafe fn clear_interrupt_budget(this: *mut Self) {
        // This value is always reset to a proper budget before it's used.
        Self::set_interrupt_budget(this, 0);
    }

    /// The closure count is encoded in the cell's map, which distinguishes
    /// between zero, one, or many closures. This function records a new closure
    /// creation by updating the map.
    #[inline]
    pub unsafe fn increment_closure_count(this: *mut Self, isolate: *mut Isolate) -> ClosureCountTransition {
        let r = ReadOnlyRoots::from_isolate(isolate);
        if HeapObject::map(&raw const (*this).base.base).base.base.eq(r.no_closures_cell_map().base.base.base) {
            HeapObject::set_map(
                &raw mut (*this).base.base,
                isolate,
                <Tagged<Map>>::from_tagged_read_only(r.one_closure_cell_map()),
            );
            ClosureCountTransition::NoneToOne
        } else if HeapObject::map(&raw const (*this).base.base).base.base.eq(r.one_closure_cell_map().base.base.base) {
            HeapObject::set_map(
                &raw mut (*this).base.base,
                isolate,
                <Tagged<Map>>::from_tagged_read_only(r.many_closures_cell_map()),
            );
            ClosureCountTransition::OneToMany
        } else {
            ClosureCountTransition::Many
        }
    }
}
