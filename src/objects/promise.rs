// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/promise-inl.h, src/objects/promise.h

use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::Microtask;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_Object, Tagged_Union_JSReceiver_Undefined, Tagged_Union_Smi_PromiseReaction, internal_Tagged_351e1,
    internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember, TaggedMember_Union_JSReceiver_Undefined, TaggedMember_Union_Smi_PromiseReaction,
};
use crate::src::objects::union::{JSAny, Union_JSBoundFunction_845e, Union_JSPromise_98dd, Union_Undefined_7b86};
use rt::offset_of;

impl PromiseReactionJobTask {
    #[inline]
    pub unsafe fn set_argument(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(
            &raw mut (*this).argument_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> internal_Tagged_c3d49<Context> {
        (*this).context_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: internal_Tagged_c3d49<Context>, mode: WriteBarrierMode) {
        <TaggedMember<Context>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).context_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn handler(this: *const Self) -> internal_Tagged_351e1<Union_Undefined_7b86> {
        (*this).handler_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_handler(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Undefined_7b86>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Undefined_7b86>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).handler_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn promise_or_capability(this: *const Self) -> internal_Tagged_351e1<Union_JSPromise_98dd> {
        (*this).promise_or_capability_.internal_load_const_f543d()
    }
}

impl PromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        promise_to_resolve: internal_Tagged_c3d49<JSPromise>,
        thenable: internal_Tagged_c3d49<JSReceiver>,
        then: internal_Tagged_c3d49<JSReceiver>,
        context: internal_Tagged_c3d49<Context>,
        continuation_preserved_embedder_data: Tagged_Object,
    ) {
        Microtask::ctor(
            this as *mut Microtask,
            witness,
            AllocationWitness::roots(witness).promise_resolve_thenable_job_task_map(),
            continuation_preserved_embedder_data,
        );
        <TaggedMember<Context>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).context_,
            witness,
            context,
        );
        <TaggedMember<JSPromise>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).promise_to_resolve_,
            witness,
            promise_to_resolve,
        );
        <TaggedMember<JSReceiver>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).thenable_,
            witness,
            thenable,
        );
        <TaggedMember<JSReceiver>>::internal_ctor_AllocationWitness_ref_T_b078b(&raw mut (*this).then_, witness, then);
    }

    #[inline]
    pub unsafe fn promise_to_resolve(this: *const Self) -> internal_Tagged_c3d49<JSPromise> {
        (*this).promise_to_resolve_.internal_load_const_2c95f()
    }
}

impl PromiseCapability {
    /// PromiseCapability
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        promise: Tagged_Union_JSReceiver_Undefined,
        resolve: internal_Tagged_351e1<JSAny, Tagged_Object>,
        reject: internal_Tagged_351e1<JSAny, Tagged_Object>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).promise_capability_map());
        TaggedMember_Union_JSReceiver_Undefined::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).promise_,
            witness,
            promise,
        );
        <TaggedMember<JSAny>>::internal_ctor_AllocationWitness_ref_T_f6ca3(&raw mut (*this).resolve_, witness, resolve);
        <TaggedMember<JSAny>>::internal_ctor_AllocationWitness_ref_T_f6ca3(&raw mut (*this).reject_, witness, reject);
    }

    #[inline]
    pub unsafe fn promise(this: *const Self) -> Tagged_Union_JSReceiver_Undefined {
        (*this).promise_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn resolve(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        (*this).resolve_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn reject(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        (*this).reject_.internal_load_const_8b84d()
    }
}

impl PromiseReaction {
    #[inline]
    pub unsafe fn next(this: *const Self) -> Tagged_Union_Smi_PromiseReaction {
        (*this).next_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, value: Tagged_Union_Smi_PromiseReaction, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_PromiseReaction::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).next_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn reject_handler(this: *const Self) -> internal_Tagged_351e1<Union_JSBoundFunction_845e> {
        <internal_Tagged_351e1<Union_JSBoundFunction_845e>>::internal_new_T_674_03053::<Union_Undefined_7b86>(
            (*this).reject_handler_.internal_load_const_f543d(),
        )
    }

    #[inline]
    pub unsafe fn fulfill_handler(this: *const Self) -> internal_Tagged_351e1<Union_JSBoundFunction_845e> {
        <internal_Tagged_351e1<Union_JSBoundFunction_845e>>::internal_new_T_674_03053::<Union_Undefined_7b86>(
            (*this).fulfill_handler_.internal_load_const_f543d(),
        )
    }

    #[inline]
    pub unsafe fn promise_or_capability(this: *const Self) -> internal_Tagged_351e1<Union_JSPromise_98dd> {
        (*this).promise_or_capability_.internal_load_const_f543d()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseReactionJobTask {
    pub base: Microtask,
    pub argument_: TaggedMember<Object>,
    pub context_: TaggedMember<Context>,
    pub handler_: TaggedMember<Union_Undefined_7b86>,
    pub promise_or_capability_: TaggedMember<Union_JSPromise_98dd>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseFulfillReactionJobTask {
    pub base: PromiseReactionJobTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseRejectReactionJobTask {
    pub base: PromiseReactionJobTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseResolveThenableJobTask {
    pub base: Microtask,
    pub context_: TaggedMember<Context>,
    pub promise_to_resolve_: TaggedMember<JSPromise>,
    pub thenable_: TaggedMember<JSReceiver>,
    pub then_: TaggedMember<JSReceiver>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseCapability {
    pub base: Struct,
    pub promise_: TaggedMember_Union_JSReceiver_Undefined,
    pub resolve_: TaggedMember<JSAny>,
    pub reject_: TaggedMember<JSAny>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseReaction {
    pub base: Struct,
    pub continuation_preserved_embedder_data_: TaggedMember<Object>,
    pub next_: TaggedMember_Union_Smi_PromiseReaction,
    pub reject_handler_: TaggedMember<Union_Undefined_7b86>,
    pub fulfill_handler_: TaggedMember<Union_Undefined_7b86>,
    pub promise_or_capability_: TaggedMember<Union_JSPromise_98dd>,
}

pub type PromiseReaction_Type = u32;
impl PromiseReaction {
    pub const kFulfill: PromiseReaction_Type = 0;
    pub const kReject: PromiseReaction_Type = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraits_PromiseReaction {
    pub _empty: u8,
}

impl ObjectTraits_PromiseReaction {
    pub const kFulfillHandlerOffset: i32 = offset_of!(PromiseReaction, fulfill_handler_) as i32;

    pub const kPromiseOrCapabilityOffset: i32 = offset_of!(PromiseReaction, promise_or_capability_) as i32;

    pub const kContinuationPreservedEmbedderDataOffset: i32 =
        offset_of!(PromiseReaction, continuation_preserved_embedder_data_) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraits_PromiseReactionJobTask {
    pub _empty: u8,
}

impl ObjectTraits_PromiseReactionJobTask {
    pub const kHandlerOffset: i32 = offset_of!(PromiseReactionJobTask, handler_) as i32;

    pub const kPromiseOrCapabilityOffset: i32 = offset_of!(PromiseReactionJobTask, promise_or_capability_) as i32;
}
