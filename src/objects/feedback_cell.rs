// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/feedback-cell-inl.h, src/objects/feedback-cell.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag, kReleaseStore};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_667c0;
use crate::src::copies::lib::__optional::optional::__Cr_optional_function_fn_d5052;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::Cast_FeedbackVector_3d22;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsClosureFeedbackCellArray, IsFeedbackVector_Tagged_HeapObject,
};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_69f1, Tagged_ClosureFeedbackCellArray, Tagged_FeedbackCell, Tagged_Map, Tagged_ReadOnly_Map,
};
use crate::src::objects::tagged_field::{JSDispatchHandleMember, TaggedMember_a145};
use crate::src::roots::roots::ReadOnlyRoots;
use std::mem::offset_of;

impl FeedbackCell {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, map: Tagged_ReadOnly_Map) {
        Struct::ctor(this as *mut Struct, map);
        TaggedMember_a145::ctor_Undefined(&raw mut (*this).value_, AllocationWitness::roots(witness).undefined_value());
        (*this).dispatch_handle_ = JSDispatchHandleMember::new();
        (*this).interrupt_budget_ = 0;
    }

    #[inline]
    pub unsafe fn ctor_Tagged_ClosureFeedbackCellArray(
        this: *mut Self,
        witness: *const AllocationWitness,
        map: Tagged_ReadOnly_Map,
        value: Tagged_ClosureFeedbackCellArray,
    ) {
        Struct::ctor(this as *mut Struct, map);
        TaggedMember_a145::ctor(&raw mut (*this).value_, witness, Tagged_69f1::new_ClosureFeedbackCellArray(value));
        (*this).dispatch_handle_ = JSDispatchHandleMember::new();
        (*this).interrupt_budget_ = 0;
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> Tagged_69f1 { (*this).value_.load() }

    #[inline]
    pub unsafe fn value_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_69f1 {
        TaggedMember_a145::Acquire_Load(&raw const (*this).value_)
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Tagged_69f1, mode: WriteBarrierMode) {
        TaggedMember_a145::store(&raw mut (*this).value_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_value_ReleaseStoreTag(
        this: *mut Self,
        value: Tagged_69f1,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_a145::Release_Store(&raw mut (*this).value_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn interrupt_budget(this: *const Self) -> i32 { (*this).interrupt_budget_ }

    #[inline]
    pub unsafe fn set_interrupt_budget(this: *mut Self, value: i32) { (*this).interrupt_budget_ = value; }

    #[inline]
    pub unsafe fn dispatch_handle(this: *const Self) -> JSDispatchHandle {
        JSDispatchHandleMember::Relaxed_Load(&raw const (*this).dispatch_handle_)
    }

    #[inline]
    pub unsafe fn set_dispatch_handle(this: *mut Self, new_handle: JSDispatchHandle) {
        JSDispatchHandleMember::Release_Store(
            &raw mut (*this).dispatch_handle_,
            &raw mut (*this).base.base,
            new_handle,
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn reset_feedback_vector(this: *mut Self, gc_notify_updated_slot: *mut __Cr_optional_function_fn_d5052) {
        Self::clear_interrupt_budget(this);
        if IsUndefined_Tagged_HeapObject(Self::value(this).base) || IsClosureFeedbackCellArray(Self::value(this).base) {
            return;
        }
        rt::check!(IsFeedbackVector_Tagged_HeapObject(Self::value(this).base), V8_Fatal, c"IsFeedbackVector(value())");
        let closure_feedback_cell_array = FeedbackVector::closure_feedback_cell_array(
            Cast_FeedbackVector_3d22(Self::value(this), SourceLocation::CurrentIfDebug()).op_arrow(),
        );
        Self::set_value_ReleaseStoreTag(
            this,
            Tagged_69f1::new_ClosureFeedbackCellArray(closure_feedback_cell_array),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        if __Cr_optional_function_fn_d5052::to_bool(gc_notify_updated_slot) {
            __Cr_function_fn_667c0::call(
                __Cr_optional_function_fn_d5052::op_deref(gc_notify_updated_slot),
                Tagged_FeedbackCell::new_FeedbackCell_ptr(this).base,
                CompressedObjectSlot::new(
                    HeapObject::address(&raw const (*this).base.base).wrapping_add(offset_of!(Self, value_)),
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

    #[inline]
    pub unsafe fn IncrementClosureCount(this: *mut Self, isolate: *mut Isolate) -> FeedbackCell_ClosureCountTransition {
        let r = ReadOnlyRoots::new_Isolate_ptr(isolate);
        if HeapObject::map(&raw const (*this).base.base)
            .base
            .base
            .op_eq_1_usize(r.no_closures_cell_map().base.base.base)
        {
            HeapObject::set_map(
                &raw mut (*this).base.base,
                isolate,
                Tagged_Map::new_ReadOnly_Map(r.one_closure_cell_map()),
            );
            Self::kNoneToOne
        } else if HeapObject::map(&raw const (*this).base.base)
            .base
            .base
            .op_eq_1_usize(r.one_closure_cell_map().base.base.base)
        {
            HeapObject::set_map(
                &raw mut (*this).base.base,
                isolate,
                Tagged_Map::new_ReadOnly_Map(r.many_closures_cell_map()),
            );
            Self::kOneToMany
        } else {
            Self::kMany
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCell {
    pub base: Struct,
    pub value_: TaggedMember_a145,
    pub dispatch_handle_: JSDispatchHandleMember,
    pub interrupt_budget_: i32,
}

pub type FeedbackCell_ClosureCountTransition = u32;
impl FeedbackCell {
    pub const kNoneToOne: FeedbackCell_ClosureCountTransition = 0;
    pub const kOneToMany: FeedbackCell_ClosureCountTransition = 1;
    pub const kMany: FeedbackCell_ClosureCountTransition = 2;
}
