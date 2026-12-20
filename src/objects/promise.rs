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
use crate::src::objects::tagged::{Tagged, TaggedJSReceiver, TaggedObject, TaggedSmiUnionPromiseReaction, TaggedUnion};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMemberJSReceiver, TaggedMemberSmiPromiseReaction};
use crate::src::objects::union::{
    UnionHeapNumberBigInt, UnionJSFunctionJSGeneratorObject, UnionJSGeneratorObjectUndefined, UnionPromiseCapability,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseReactionJobTask {
    pub base: Microtask,
    pub argument: TaggedMember<Object>,
    pub context: TaggedMember<Context>,
    pub handler: TaggedMember<UnionJSGeneratorObjectUndefined>,
    pub promise_or_capability: TaggedMember<UnionPromiseCapability>,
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
    pub context: TaggedMember<Context>,
    pub promise_to_resolve: TaggedMember<JSPromise>,
    pub thenable: TaggedMember<JSReceiver>,
    pub then: TaggedMember<JSReceiver>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseCapability {
    pub base: Struct,
    pub promise: TaggedMemberJSReceiver,
    pub resolve: TaggedMember<UnionHeapNumberBigInt>,
    pub reject: TaggedMember<UnionHeapNumberBigInt>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseReaction {
    pub base: Struct,
    pub continuation_preserved_embedder_data: TaggedMember<Object>,
    pub next: TaggedMemberSmiPromiseReaction,
    pub reject_handler: TaggedMember<UnionJSGeneratorObjectUndefined>,
    pub fulfill_handler: TaggedMember<UnionJSGeneratorObjectUndefined>,
    pub promise_or_capability: TaggedMember<UnionPromiseCapability>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PromiseReactionType {
    Fulfill,
    Reject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraitsPromiseReaction {
    pub _empty: u8,
}

impl ObjectTraitsPromiseReaction {
    pub const FULFILL_HANDLER_OFFSET: i32 = offset_of!(PromiseReaction, fulfill_handler) as i32;

    pub const PROMISE_OR_CAPABILITY_OFFSET: i32 = offset_of!(PromiseReaction, promise_or_capability) as i32;

    pub const CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET: i32 =
        offset_of!(PromiseReaction, continuation_preserved_embedder_data) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraitsPromiseReactionJobTask {
    pub _empty: u8,
}

impl ObjectTraitsPromiseReactionJobTask {
    pub const HANDLER_OFFSET: i32 = offset_of!(PromiseReactionJobTask, handler) as i32;

    pub const PROMISE_OR_CAPABILITY_OFFSET: i32 = offset_of!(PromiseReactionJobTask, promise_or_capability) as i32;
}

impl PromiseReactionJobTask {
    #[inline]
    pub unsafe fn set_argument(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).argument, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged<Context> { (*this).context.load() }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: Tagged<Context>, mode: WriteBarrierMode) {
        <TaggedMember<Context>>::store(&raw mut (*this).context, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn handler(this: *const Self) -> TaggedUnion<UnionJSGeneratorObjectUndefined> {
        (*this).handler.load_2()
    }

    #[inline]
    pub unsafe fn set_handler(
        this: *mut Self,
        value: TaggedUnion<UnionJSGeneratorObjectUndefined>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionJSGeneratorObjectUndefined>>::store_heap_object_ptr(
            &raw mut (*this).handler,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn promise_or_capability(this: *const Self) -> TaggedUnion<UnionPromiseCapability> {
        (*this).promise_or_capability.load_2()
    }
}

impl PromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        promise_to_resolve: Tagged<JSPromise>,
        thenable: Tagged<JSReceiver>,
        then: Tagged<JSReceiver>,
        context: Tagged<Context>,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        Microtask::construct(
            this as *mut Microtask,
            witness,
            AllocationWitness::roots(witness).promise_resolve_thenable_job_task_map(),
            continuation_preserved_embedder_data,
        );
        <TaggedMember<Context>>::construct_with_witness::<Tagged<Context>>(&raw mut (*this).context, witness, context);
        <TaggedMember<JSPromise>>::construct_with_witness::<Tagged<JSPromise>>(
            &raw mut (*this).promise_to_resolve,
            witness,
            promise_to_resolve,
        );
        <TaggedMember<JSReceiver>>::construct_with_witness::<Tagged<JSReceiver>>(
            &raw mut (*this).thenable,
            witness,
            thenable,
        );
        <TaggedMember<JSReceiver>>::construct_with_witness::<Tagged<JSReceiver>>(&raw mut (*this).then, witness, then);
    }

    #[inline]
    pub unsafe fn promise_to_resolve(this: *const Self) -> Tagged<JSPromise> { (*this).promise_to_resolve.load() }
}

impl PromiseCapability {
    /// PromiseCapability
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        promise: TaggedJSReceiver,
        resolve: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
        reject: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).promise_capability_map());
        TaggedMemberJSReceiver::construct_with_witness::<TaggedJSReceiver>(&raw mut (*this).promise, witness, promise);
        <TaggedMember<UnionHeapNumberBigInt>>::construct_with_witness::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>>(
            &raw mut (*this).resolve,
            witness,
            resolve,
        );
        <TaggedMember<UnionHeapNumberBigInt>>::construct_with_witness::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>>(
            &raw mut (*this).reject,
            witness,
            reject,
        );
    }

    #[inline]
    pub unsafe fn promise(this: *const Self) -> TaggedJSReceiver { (*this).promise.load_2() }

    #[inline]
    pub unsafe fn resolve(this: *const Self) -> TaggedUnion<UnionHeapNumberBigInt, TaggedObject> {
        (*this).resolve.load_3()
    }

    #[inline]
    pub unsafe fn reject(this: *const Self) -> TaggedUnion<UnionHeapNumberBigInt, TaggedObject> {
        (*this).reject.load_3()
    }
}

impl PromiseReaction {
    #[inline]
    pub unsafe fn next(this: *const Self) -> TaggedSmiUnionPromiseReaction { (*this).next.load_3() }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, value: TaggedSmiUnionPromiseReaction, mode: WriteBarrierMode) {
        TaggedMemberSmiPromiseReaction::store_heap_object_ptr_2(
            &raw mut (*this).next,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn reject_handler(this: *const Self) -> TaggedUnion<UnionJSFunctionJSGeneratorObject> {
        <TaggedUnion<UnionJSFunctionJSGeneratorObject>>::from_tagged_union::<UnionJSGeneratorObjectUndefined>(
            (*this).reject_handler.load_2(),
        )
    }

    #[inline]
    pub unsafe fn fulfill_handler(this: *const Self) -> TaggedUnion<UnionJSFunctionJSGeneratorObject> {
        <TaggedUnion<UnionJSFunctionJSGeneratorObject>>::from_tagged_union::<UnionJSGeneratorObjectUndefined>(
            (*this).fulfill_handler.load_2(),
        )
    }

    #[inline]
    pub unsafe fn promise_or_capability(this: *const Self) -> TaggedUnion<UnionPromiseCapability> {
        (*this).promise_or_capability.load_2()
    }
}
