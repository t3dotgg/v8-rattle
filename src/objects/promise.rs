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
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::{JSAny, Union, Union3, UnionJSFunction, UnionJSProxyJSGeneratorObject};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseReactionJobTask {
    pub base: Microtask,
    pub argument: TaggedMember<Object>,
    pub context: TaggedMember<Context>,
    pub handler: TaggedMember<UnionJSFunction>,
    pub promise_or_capability: TaggedMember<Union3<JSPromise, PromiseCapability, Undefined>>,
}

rt::derives!(PromiseReactionJobTask, base: Microtask);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseFulfillReactionJobTask {
    pub base: PromiseReactionJobTask,
}

rt::derives!(PromiseFulfillReactionJobTask, base: PromiseReactionJobTask);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseRejectReactionJobTask {
    pub base: PromiseReactionJobTask,
}

rt::derives!(PromiseRejectReactionJobTask, base: PromiseReactionJobTask);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseResolveThenableJobTask {
    pub base: Microtask,
    pub context: TaggedMember<Context>,
    pub promise_to_resolve: TaggedMember<JSPromise>,
    pub thenable: TaggedMember<JSReceiver>,
    pub then: TaggedMember<JSReceiver>,
}

rt::derives!(PromiseResolveThenableJobTask, base: Microtask);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseCapability {
    pub base: Struct,
    pub promise: TaggedMember<Union<JSReceiver, Undefined>>,
    pub resolve: TaggedMember<JSAny>,
    pub reject: TaggedMember<JSAny>,
}

rt::derives!(PromiseCapability, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseReaction {
    pub base: Struct,
    pub continuation_preserved_embedder_data: TaggedMember<Object>,
    pub next: TaggedMember<Union<Smi, PromiseReaction>>,
    pub reject_handler: TaggedMember<UnionJSFunction>,
    pub fulfill_handler: TaggedMember<UnionJSFunction>,
    pub promise_or_capability: TaggedMember<Union3<JSPromise, PromiseCapability, Undefined>>,
}

rt::derives!(PromiseReaction, base: Struct);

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
    pub const ARGUMENT_OFFSET: i32 = offset_of!(PromiseReactionJobTask, argument) as i32;

    pub const CONTEXT_OFFSET: i32 = offset_of!(PromiseReactionJobTask, context) as i32;

    pub const HANDLER_OFFSET: i32 = offset_of!(PromiseReactionJobTask, handler) as i32;

    pub const PROMISE_OR_CAPABILITY_OFFSET: i32 = offset_of!(PromiseReactionJobTask, promise_or_capability) as i32;
}

impl PromiseReactionJobTask {
    #[inline]
    pub unsafe fn set_argument(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.argument.store_object(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn context(&self) -> Tagged<Context> { self.context.load() }

    #[inline]
    pub unsafe fn set_context(&self, value: Tagged<Context>, mode: WriteBarrierMode) {
        self.context.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn handler(&self) -> TaggedUnion<UnionJSFunction> { self.handler.load_2() }

    #[inline]
    pub unsafe fn set_handler(&self, value: TaggedUnion<UnionJSFunction>, mode: WriteBarrierMode) {
        self.handler.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn promise_or_capability(&self) -> TaggedUnion<Union3<JSPromise, PromiseCapability, Undefined>> {
        self.promise_or_capability.load_2()
    }
}

impl PromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        promise_to_resolve: Tagged<JSPromise>,
        thenable: Tagged<JSReceiver>,
        then: Tagged<JSReceiver>,
        context: Tagged<Context>,
        continuation_preserved_embedder_data: TaggedObject,
    ) {
        Microtask::construct(
            self,
            witness,
            witness.roots().promise_resolve_thenable_job_task_map(),
            continuation_preserved_embedder_data,
        );
        self.context.construct_with_witness(witness, context);
        self.promise_to_resolve.construct_with_witness(witness, promise_to_resolve);
        self.thenable.construct_with_witness(witness, thenable);
        self.then.construct_with_witness(witness, then);
    }

    #[inline]
    pub unsafe fn promise_to_resolve(&self) -> Tagged<JSPromise> { self.promise_to_resolve.load() }
}

impl PromiseCapability {
    /// PromiseCapability
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        promise: TaggedUnion<Union<JSReceiver, Undefined>>,
        resolve: TaggedUnion<JSAny, TaggedObject>,
        reject: TaggedUnion<JSAny, TaggedObject>,
    ) {
        Struct::construct(self, witness.roots().promise_capability_map());
        self.promise.construct_with_witness(witness, promise);
        self.resolve.construct_with_witness(witness, resolve);
        self.reject.construct_with_witness(witness, reject);
    }

    #[inline]
    pub unsafe fn promise(&self) -> TaggedUnion<Union<JSReceiver, Undefined>> { self.promise.load_2() }

    #[inline]
    pub unsafe fn resolve(&self) -> TaggedUnion<JSAny, TaggedObject> { self.resolve.load_3() }

    #[inline]
    pub unsafe fn reject(&self) -> TaggedUnion<JSAny, TaggedObject> { self.reject.load_3() }
}

impl PromiseReaction {
    #[inline]
    pub unsafe fn next(&self) -> TaggedUnion<Union<Smi, Self>, TaggedObject> { self.next.load_3() }

    #[inline]
    pub unsafe fn set_next(&self, value: TaggedUnion<Union<Smi, Self>, TaggedObject>, mode: WriteBarrierMode) {
        self.next.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn reject_handler(&self) -> TaggedUnion<UnionJSProxyJSGeneratorObject> {
        TaggedUnion::from_tagged_union(self.reject_handler.load_2())
    }

    #[inline]
    pub unsafe fn fulfill_handler(&self) -> TaggedUnion<UnionJSProxyJSGeneratorObject> {
        TaggedUnion::from_tagged_union(self.fulfill_handler.load_2())
    }

    #[inline]
    pub unsafe fn promise_or_capability(&self) -> TaggedUnion<Union3<JSPromise, PromiseCapability, Undefined>> {
        self.promise_or_capability.load_2()
    }
}
