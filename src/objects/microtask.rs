// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/microtask-inl.h, src/objects/microtask.h

use crate::src::objects::contexts::NativeContext;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::literal_objects::Construct;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedMapReadOnly, TaggedObject};
use crate::src::objects::tagged_field::TaggedMember;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Microtask {
    pub base: Struct,
    pub continuation_preserved_embedder_data: TaggedMember<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackTask {
    pub base: Microtask,
    pub callback: TaggedMember<Foreign>,
    pub data: TaggedMember<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableTask {
    pub base: Microtask,
    pub callable: TaggedMember<JSReceiver>,
    pub context: TaggedMember<NativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncResumeTask {
    pub base: Microtask,
    pub generator: TaggedMember<JSGeneratorObject>,
    pub value: TaggedMember<Object>,
    pub kind: TaggedMember<Smi>,
}

/// Determines which resume logic the microtask handler executes.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AsyncResumeTaskKind {
    /// Async generator yield: resolve iterator result with done=false.
    Yield = 0,
    /// Async function await: resume the generator with kNext.
    AsyncFunctionAwait = 1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraitsMicrotask {
    pub _empty: u8,
}

impl ObjectTraitsMicrotask {
    pub const CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET: i32 =
        offset_of!(Microtask, continuation_preserved_embedder_data) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraitsAsyncResumeTask {
    pub _empty: u8,
}

impl ObjectTraitsAsyncResumeTask {
    pub const GENERATOR_OFFSET: i32 = offset_of!(AsyncResumeTask, generator) as i32;

    pub const VALUE_OFFSET: i32 = offset_of!(AsyncResumeTask, value) as i32;

    pub const KIND_OFFSET: i32 = offset_of!(AsyncResumeTask, kind) as i32;
}

impl Microtask {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        map: TaggedMapReadOnly,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        Struct::construct(this as *mut Struct, map);
        <TaggedMember<Object>>::construct_with_witness::<TaggedObject>(
            &raw mut (*this).continuation_preserved_embedder_data,
            witness,
            continuation_preserved_embedder_data,
        );
    }
}

impl CallbackTask {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        callback: Tagged<Foreign>,
        data: TaggedObject,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        Microtask::construct(
            this as *mut Microtask,
            witness,
            AllocationWitness::roots(witness).callback_task_map(),
            continuation_preserved_embedder_data,
        );
        <TaggedMember<Foreign>>::construct_with_witness::<Tagged<Foreign>>(
            &raw mut (*this).callback,
            witness,
            callback,
        );
        <TaggedMember<Object>>::construct_with_witness::<TaggedObject>(&raw mut (*this).data, witness, data);
    }
}

impl Construct<Foreign, TaggedObject, TaggedObject> for CallbackTask {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        callback: Tagged<Foreign>,
        data: TaggedObject,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        CallbackTask::construct(this, witness, callback, data, continuation_preserved_embedder_data)
    }
}

impl CallableTask {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        callable: Tagged<JSReceiver>,
        context: Tagged<NativeContext>,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        Microtask::construct(
            this as *mut Microtask,
            witness,
            AllocationWitness::roots(witness).callable_task_map(),
            continuation_preserved_embedder_data,
        );
        <TaggedMember<JSReceiver>>::construct_with_witness::<Tagged<JSReceiver>>(
            &raw mut (*this).callable,
            witness,
            callable,
        );
        <TaggedMember<NativeContext>>::construct_with_witness::<Tagged<NativeContext>>(
            &raw mut (*this).context,
            witness,
            context,
        );
    }
}

impl Construct<JSReceiver, Tagged<NativeContext>, TaggedObject> for CallableTask {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        callable: Tagged<JSReceiver>,
        context: Tagged<NativeContext>,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        CallableTask::construct(this, witness, callable, context, continuation_preserved_embedder_data)
    }
}

impl CallableTask {
    #[inline]
    pub unsafe fn callable(this: *const Self) -> Tagged<JSReceiver> { (*this).callable.load() }
}

impl AsyncResumeTask {
    #[inline]
    pub unsafe fn generator(this: *const Self) -> Tagged<JSGeneratorObject> { (*this).generator.load() }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> i32 { (*this).kind.load_smi().value() }
}
