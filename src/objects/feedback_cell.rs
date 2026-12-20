// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/feedback-cell-inl.h, src/objects/feedback-cell.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_667c0;
use crate::lib::__optional::optional::{__Cr___optional_move_base_function_fn_0_1039c, __Cr_optional_695cf};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag, kReleaseStore};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_31341;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsClosureFeedbackCellArray, IsFeedbackVector_Tagged_HeapObject,
};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_ReadOnly_Map, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{JSDispatchHandleMember, TaggedMember_a145};
use crate::src::objects::union::Union_Undefined_b0bf;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;

impl FeedbackCell {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, map: Tagged_ReadOnly_Map) {
        Struct::ctor(this as *mut Struct, map);
        TaggedMember_a145::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).value_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        (*this).dispatch_handle_ = JSDispatchHandleMember::new();
        (*this).interrupt_budget_ = 0;
    }

    #[inline]
    pub unsafe fn ctor_Tagged_ClosureFeedbackCellArray(
        this: *mut Self,
        witness: *const AllocationWitness,
        map: Tagged_ReadOnly_Map,
        value: internal_Tagged_c3d49<ClosureFeedbackCellArray, Tagged_HeapObject>,
    ) {
        Struct::ctor(this as *mut Struct, map);
        TaggedMember_a145::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).value_,
            witness,
            internal_Tagged_351e1::<Union_Undefined_b0bf, Tagged_HeapObject>::internal_new_T_674_418ab::<
                ClosureFeedbackCellArray,
            >(value),
        );
        (*this).dispatch_handle_ = JSDispatchHandleMember::new();
        (*this).interrupt_budget_ = 0;
    }

    /// Accessors
    #[inline]
    pub unsafe fn value(this: *const Self) -> internal_Tagged_351e1<Union_Undefined_b0bf, Tagged_HeapObject> {
        (*this).value_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn value_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_351e1<Union_Undefined_b0bf, Tagged_HeapObject> {
        TaggedMember_a145::internal_Acquire_Load_const_f16c1(&raw const (*this).value_)
    }

    #[inline]
    pub unsafe fn set_value(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Undefined_b0bf, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_a145::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).value_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_value_ReleaseStoreTag(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Undefined_b0bf, Tagged_HeapObject>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_a145::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_3a5b3(
            &raw mut (*this).value_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn interrupt_budget(this: *const Self) -> i32 { (*this).interrupt_budget_ }

    #[inline]
    pub unsafe fn set_interrupt_budget(this: *mut Self, value: i32) { (*this).interrupt_budget_ = value; }

    #[inline]
    pub unsafe fn dispatch_handle(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        JSDispatchHandleMember::Relaxed_Load(&raw const (*this).dispatch_handle_)
    }

    #[inline]
    pub unsafe fn set_dispatch_handle(this: *mut Self, new_handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        JSDispatchHandleMember::Release_Store(
            &raw mut (*this).dispatch_handle_,
            &raw mut (*this).base.base,
            new_handle,
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn reset_feedback_vector(
        this: *mut Self,
        gc_notify_updated_slot: *mut __Cr_optional_695cf<
            __Cr_function_fn_667c0,
            __Cr___optional_move_base_function_fn_0_1039c,
        >,
    ) {
        Self::clear_interrupt_budget(this);
        if IsUndefined_Tagged_HeapObject(Self::value(this).base) || IsClosureFeedbackCellArray(Self::value(this).base) {
            return;
        }
        rt::check!(IsFeedbackVector_Tagged_HeapObject(Self::value(this).base), V8_Fatal, c"IsFeedbackVector(value())");
        let closure_feedback_cell_array = FeedbackVector::closure_feedback_cell_array(
            internal_Cast_T_SourceLocation_520_31341::<Union_Undefined_b0bf, FeedbackVector>(
                Self::value(this),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        Self::set_value_ReleaseStoreTag(
            this,
            internal_Tagged_351e1::<Union_Undefined_b0bf, Tagged_HeapObject>::internal_new_T_674_418ab::<
                ClosureFeedbackCellArray,
            >(closure_feedback_cell_array),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        if __Cr_optional_695cf::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_to_bool_const_a5a8d(gc_notify_updated_slot) {
            __Cr_function_fn_667c0::__Cr_call_T_T_T_const_7be6d(__Cr_optional_695cf::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_op_deref_6c06b(gc_notify_updated_slot), internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base, CompressedObjectSlot::new(HeapObject::address(&raw const (*this).base.base).wrapping_add(offset_of!(Self, value_))), closure_feedback_cell_array.base);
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
    pub unsafe fn IncrementClosureCount(this: *mut Self, isolate: *mut Isolate) -> FeedbackCell_ClosureCountTransition {
        let r = ReadOnlyRoots::new_Isolate_ptr(isolate);
        if HeapObject::map(&raw const (*this).base.base).base.base.op_eq::<1>(r.no_closures_cell_map().base.base.base) {
            HeapObject::set_map(
                &raw mut (*this).base.base,
                isolate,
                internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                    r.one_closure_cell_map(),
                ),
            );
            Self::kNoneToOne
        } else if HeapObject::map(&raw const (*this).base.base)
            .base
            .base
            .op_eq::<1>(r.one_closure_cell_map().base.base.base)
        {
            HeapObject::set_map(
                &raw mut (*this).base.base,
                isolate,
                internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                    r.many_closures_cell_map(),
                ),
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
