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
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject, TaggedReadOnly};
use crate::src::objects::tagged_field::TaggedMember;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Microtask {
    pub base: Struct,
    pub continuation_preserved_embedder_data: TaggedMember<Object>,
}

rt::derives!(Microtask, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackTask {
    pub base: Microtask,
    pub callback: TaggedMember<Foreign>,
    pub data: TaggedMember<Object>,
}

rt::derives!(CallbackTask, base: Microtask);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableTask {
    pub base: Microtask,
    pub callable: TaggedMember<JSReceiver>,
    pub context: TaggedMember<NativeContext>,
}

rt::derives!(CallableTask, base: Microtask);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncResumeTask {
    pub base: Microtask,
    pub generator: TaggedMember<JSGeneratorObject>,
    pub value: TaggedMember<Object>,
    pub kind: TaggedMember<Smi>,
}

rt::derives!(AsyncResumeTask, base: Microtask);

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
        &self,
        witness: Ptr<AllocationWitness>,
        map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        Struct::construct(self, map);
        self.continuation_preserved_embedder_data.construct_with_witness(witness, continuation_preserved_embedder_data);
    }
}

impl CallbackTask {
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        callback: Tagged<Foreign>,
        data: TaggedObject,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        Microtask::construct(self, witness, witness.roots().callback_task_map(), continuation_preserved_embedder_data);
        self.callback.construct_with_witness(witness, callback);
        self.data.construct_with_witness(witness, data);
    }
}

impl CallableTask {
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        callable: Tagged<JSReceiver>,
        context: Tagged<NativeContext>,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        Microtask::construct(self, witness, witness.roots().callable_task_map(), continuation_preserved_embedder_data);
        self.callable.construct_with_witness(witness, callable);
        self.context.construct_with_witness(witness, context);
    }

    #[inline]
    pub unsafe fn callable(&self) -> Tagged<JSReceiver> { self.callable.load() }
}

impl AsyncResumeTask {
    #[inline]
    pub unsafe fn generator(&self) -> Tagged<JSGeneratorObject> { self.generator.load() }

    #[inline]
    pub unsafe fn kind(&self) -> i32 { self.kind.load_smi().value() }
}
