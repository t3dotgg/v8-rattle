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
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_ReadOnly_Map, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{
    TaggedMember_Foreign, TaggedMember_JSGeneratorObject, TaggedMember_JSReceiver, TaggedMember_NativeContext,
    TaggedMember_Object, TaggedMember_Smi,
};
use rt::offset_of;

impl Microtask {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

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
        callback: internal_Tagged_c3d49<Foreign, Tagged_HeapObject>,
        data: Tagged_Object,
        continuation_preserved_embedder_data: Tagged_Object,
    ) {
        Microtask::ctor(
            this as *mut Microtask,
            witness,
            AllocationWitness::roots(witness).callback_task_map(),
            continuation_preserved_embedder_data,
        );
        TaggedMember_Foreign::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).callback_,
            witness,
            callback,
        );
        TaggedMember_Object::ctor_AllocationWitness_ref_Tagged_Object(&raw mut (*this).data_, witness, data);
    }
}

impl CallableTask {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        callable: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
        context: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
        continuation_preserved_embedder_data: Tagged_Object,
    ) {
        Microtask::ctor(
            this as *mut Microtask,
            witness,
            AllocationWitness::roots(witness).callable_task_map(),
            continuation_preserved_embedder_data,
        );
        TaggedMember_JSReceiver::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).callable_,
            witness,
            callable,
        );
        TaggedMember_NativeContext::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).context_,
            witness,
            context,
        );
    }

    #[inline]
    pub unsafe fn callable(this: *const Self) -> internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject> {
        (*this).callable_.internal_load_const_2c95f()
    }
}

impl AsyncResumeTask {
    #[inline]
    pub unsafe fn generator(this: *const Self) -> internal_Tagged_c3d49<JSGeneratorObject, Tagged_HeapObject> {
        (*this).generator_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> i32 { (*this).kind_.internal_load_const_f32e3().value() }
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

/// Determines which resume logic the microtask handler executes.
pub type AsyncResumeTask_Kind = u32;
impl AsyncResumeTask {
    /// Async generator yield: resolve iterator result with done=false.
    pub const kYield: AsyncResumeTask_Kind = 0;
    /// Async function await: resume the generator with kNext.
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
