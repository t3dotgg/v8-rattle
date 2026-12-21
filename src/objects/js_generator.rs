// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-generator-inl.h, src/objects/js-generator.h

use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::{JSAny, Union};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGeneratorObject {
    pub base: JSObject,
    pub function: TaggedMember<JSFunction>,
    pub context: TaggedMember<Context>,
    pub receiver: TaggedMember<JSAny>,
    pub input_or_debug_pos: TaggedMember<Object>,
    pub resume_mode: TaggedMember<Smi>,
    pub continuation: TaggedMember<Smi>,
    pub parameters_and_registers: TaggedMember<FixedArray>,
}

rt::derives!(JSGeneratorObject, base: JSObject);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResumeMode {
    Next,
    NextTrySkipAlloc,
    Return,
    Throw,
    Rethrow,
    NextAllocSkipped,
}

impl JSGeneratorObject {
    /// Magic sentinel values for the continuation.
    pub const GENERATOR_EXECUTING: i32 = -2;

    pub const GENERATOR_CLOSED: i32 = -1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncFunctionObject {
    pub base: JSGeneratorObject,
    pub promise: TaggedMember<JSPromise>,
    pub await_resolve_closure: TaggedMember<Union<JSFunction, Undefined>>,
    pub await_reject_closure: TaggedMember<Union<JSFunction, Undefined>>,
}

rt::derives!(JSAsyncFunctionObject, base: JSGeneratorObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncGeneratorObject {
    pub base: JSGeneratorObject,
    pub queue: TaggedMember<Union<AsyncGeneratorRequest, Undefined>>,
    pub is_awaiting: TaggedMember<Smi>,
}

rt::derives!(JSAsyncGeneratorObject, base: JSGeneratorObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorRequest {
    pub base: Struct,
    pub next: TaggedMember<Union<AsyncGeneratorRequest, Undefined>>,
    pub resume_mode: TaggedMember<Smi>,
    pub value: TaggedMember<Object>,
    pub promise: TaggedMember<JSPromise>,
}

rt::derives!(AsyncGeneratorRequest, base: Struct);

impl AsyncGeneratorRequest {
    #[inline]
    pub unsafe fn promise(&self) -> Tagged<JSPromise> { self.promise.load() }
}

impl JSGeneratorObject {
    #[inline]
    pub unsafe fn function(&self) -> Tagged<JSFunction> { self.function.load() }

    #[inline]
    pub unsafe fn set_function(&self, value: Tagged<JSFunction>, mode: WriteBarrierMode) {
        self.function.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn context(&self) -> Tagged<Context> { self.context.load() }

    #[inline]
    pub unsafe fn set_context(&self, value: Tagged<Context>, mode: WriteBarrierMode) {
        self.context.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn receiver(&self) -> TaggedUnion<JSAny, TaggedObject> { self.receiver.load_3() }

    #[inline]
    pub unsafe fn set_receiver(&self, value: TaggedUnion<JSAny, TaggedObject>, mode: WriteBarrierMode) {
        self.receiver.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn input_or_debug_pos(&self) -> TaggedObject { self.input_or_debug_pos.load_object() }

    #[inline]
    pub unsafe fn set_resume_mode(&self, value: i32) {
        self.resume_mode.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn continuation(&self) -> i32 { self.continuation.load_smi().value() }

    #[inline]
    pub unsafe fn set_continuation(&self, value: i32) {
        self.continuation.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn parameters_and_registers(&self) -> Tagged<FixedArray> { self.parameters_and_registers.load() }

    #[inline]
    pub unsafe fn set_parameters_and_registers(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.parameters_and_registers.store(self.base.base.base.p(), value, mode);
    }
}

impl JSAsyncFunctionObject {
    #[inline]
    pub unsafe fn promise(&self) -> Tagged<JSPromise> { self.promise.load() }

    #[inline]
    pub unsafe fn set_promise(&self, value: Tagged<JSPromise>, mode: WriteBarrierMode) {
        self.promise.store(self.base.base.base.base.p(), value, mode);
    }
}

impl JSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn queue(&self) -> TaggedUnion<Union<AsyncGeneratorRequest, Undefined>> { self.queue.load_2() }

    #[inline]
    pub unsafe fn set_is_awaiting(&self, value: i32) {
        self.is_awaiting.store_smi(
            self.base.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSGeneratorObject {
    #[inline]
    // DCHECK_LT(GENERATOR_EXECUTING, 0);
    // DCHECK_LT(GENERATOR_CLOSED, 0);
    pub unsafe fn is_suspended(&self) -> bool { self.continuation() >= 0 }

    #[inline]
    pub unsafe fn is_closed(&self) -> bool { self.continuation() == Self::GENERATOR_CLOSED }

    #[inline]
    pub unsafe fn is_executing(&self) -> bool { self.continuation() == Self::GENERATOR_EXECUTING }
}
