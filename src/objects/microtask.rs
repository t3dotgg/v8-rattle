// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/microtask-inl.h, src/objects/microtask.h

use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_Foreign, Tagged_JSGeneratorObject, Tagged_JSReceiver, Tagged_NativeContext, Tagged_Object,
    Tagged_ReadOnly_Map,
};
use crate::src::objects::tagged_field::{
    TaggedMember_Foreign, TaggedMember_JSGeneratorObject, TaggedMember_JSReceiver, TaggedMember_NativeContext,
    TaggedMember_Object, TaggedMember_Smi,
};
use std::mem::offset_of;

impl Microtask {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        map: Tagged_ReadOnly_Map,
        continuation_preserved_embedder_data: Tagged_Object,
    ) {
        Struct::ctor(this as *mut Struct, map);
        TaggedMember_Object::ctor_AllocationWitness_ref_Tagged_Object(
            &raw mut (*this).continuation_preserved_embedder_data_,
            witness,
            continuation_preserved_embedder_data,
        );
    }
}

impl CallbackTask {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        callback: Tagged_Foreign,
        data: Tagged_Object,
        continuation_preserved_embedder_data: Tagged_Object,
    ) {
        Microtask::ctor(
            this as *mut Microtask,
            witness,
            AllocationWitness::roots(witness).callback_task_map(),
            continuation_preserved_embedder_data,
        );
        TaggedMember_Foreign::ctor(&raw mut (*this).callback_, witness, callback);
        TaggedMember_Object::ctor_AllocationWitness_ref_Tagged_Object(&raw mut (*this).data_, witness, data);
    }
}

impl CallableTask {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        callable: Tagged_JSReceiver,
        context: Tagged_NativeContext,
        continuation_preserved_embedder_data: Tagged_Object,
    ) {
        Microtask::ctor(
            this as *mut Microtask,
            witness,
            AllocationWitness::roots(witness).callable_task_map(),
            continuation_preserved_embedder_data,
        );
        TaggedMember_JSReceiver::ctor(&raw mut (*this).callable_, witness, callable);
        TaggedMember_NativeContext::ctor(&raw mut (*this).context_, witness, context);
    }

    #[inline]
    pub unsafe fn callable(this: *const Self) -> Tagged_JSReceiver { (*this).callable_.load() }
}

impl AsyncResumeTask {
    #[inline]
    pub unsafe fn generator(this: *const Self) -> Tagged_JSGeneratorObject { (*this).generator_.load() }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> i32 { (*this).kind_.load().value() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Microtask {
    pub base: Struct,
    pub continuation_preserved_embedder_data_: TaggedMember_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackTask {
    pub base: Microtask,
    pub callback_: TaggedMember_Foreign,
    pub data_: TaggedMember_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableTask {
    pub base: Microtask,
    pub callable_: TaggedMember_JSReceiver,
    pub context_: TaggedMember_NativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncResumeTask {
    pub base: Microtask,
    pub generator_: TaggedMember_JSGeneratorObject,
    pub value_: TaggedMember_Object,
    pub kind_: TaggedMember_Smi,
}

// Determines which resume logic the microtask handler executes.
pub type AsyncResumeTask_Kind = u32;
impl AsyncResumeTask {
    pub const kYield: AsyncResumeTask_Kind = 0;
    pub const kAsyncFunctionAwait: AsyncResumeTask_Kind = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraits_Microtask {
    pub _empty: u8,
}

impl ObjectTraits_Microtask {
    pub const kContinuationPreservedEmbedderDataOffset: i32 =
        offset_of!(Microtask, continuation_preserved_embedder_data_) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraits_AsyncResumeTask {
    pub _empty: u8,
}

impl ObjectTraits_AsyncResumeTask {
    pub const kGeneratorOffset: i32 = offset_of!(AsyncResumeTask, generator_) as i32;

    pub const kValueOffset: i32 = offset_of!(AsyncResumeTask, value_) as i32;

    pub const kKindOffset: i32 = offset_of!(AsyncResumeTask, kind_) as i32;
}
