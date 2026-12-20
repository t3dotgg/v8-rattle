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
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedAsyncGeneratorRequest, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMemberAsyncGeneratorRequest, TaggedMemberJSFunctionUndefined};
use crate::src::objects::union::UnionHeapNumberBigInt;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGeneratorObject {
    pub base: JSObject,
    pub function: TaggedMember<JSFunction>,
    pub context: TaggedMember<Context>,
    pub receiver: TaggedMember<UnionHeapNumberBigInt>,
    pub input_or_debug_pos: TaggedMember<Object>,
    pub resume_mode: TaggedMember<Smi>,
    pub continuation: TaggedMember<Smi>,
    pub parameters_and_registers: TaggedMember<FixedArray>,
}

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
    pub await_resolve_closure: TaggedMemberJSFunctionUndefined,
    pub await_reject_closure: TaggedMemberJSFunctionUndefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncGeneratorObject {
    pub base: JSGeneratorObject,
    pub queue: TaggedMemberAsyncGeneratorRequest,
    pub is_awaiting: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorRequest {
    pub base: Struct,
    pub next: TaggedMemberAsyncGeneratorRequest,
    pub resume_mode: TaggedMember<Smi>,
    pub value: TaggedMember<Object>,
    pub promise: TaggedMember<JSPromise>,
}

impl AsyncGeneratorRequest {
    #[inline]
    pub unsafe fn promise(this: *const Self) -> Tagged<JSPromise> { (*this).promise.load() }
}

impl JSGeneratorObject {
    #[inline]
    pub unsafe fn function(this: *const Self) -> Tagged<JSFunction> { (*this).function.load() }

    #[inline]
    pub unsafe fn set_function(this: *mut Self, value: Tagged<JSFunction>, mode: WriteBarrierMode) {
        <TaggedMember<JSFunction>>::store(&raw mut (*this).function, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged<Context> { (*this).context.load() }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: Tagged<Context>, mode: WriteBarrierMode) {
        <TaggedMember<Context>>::store(&raw mut (*this).context, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TaggedUnion<UnionHeapNumberBigInt, TaggedObject> {
        (*this).receiver.load_3()
    }

    #[inline]
    pub unsafe fn set_receiver(
        this: *mut Self,
        value: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionHeapNumberBigInt>>::store_heap_object_ptr_2(
            &raw mut (*this).receiver,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn input_or_debug_pos(this: *const Self) -> TaggedObject { (*this).input_or_debug_pos.load_object() }

    #[inline]
    pub unsafe fn set_resume_mode(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).resume_mode,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn continuation(this: *const Self) -> i32 { (*this).continuation.load_smi().value() }

    #[inline]
    pub unsafe fn set_continuation(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).continuation,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn parameters_and_registers(this: *const Self) -> Tagged<FixedArray> {
        (*this).parameters_and_registers.load()
    }

    #[inline]
    pub unsafe fn set_parameters_and_registers(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(
            &raw mut (*this).parameters_and_registers,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSAsyncFunctionObject {
    #[inline]
    pub unsafe fn promise(this: *const Self) -> Tagged<JSPromise> { (*this).promise.load() }

    #[inline]
    pub unsafe fn set_promise(this: *mut Self, value: Tagged<JSPromise>, mode: WriteBarrierMode) {
        <TaggedMember<JSPromise>>::store(&raw mut (*this).promise, &raw mut (*this).base.base.base.base, value, mode);
    }
}

impl JSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn queue(this: *const Self) -> TaggedAsyncGeneratorRequest { (*this).queue.load_2() }

    #[inline]
    pub unsafe fn set_is_awaiting(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).is_awaiting,
            &raw mut (*this).base.base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSGeneratorObject {
    #[inline]
    pub unsafe fn is_suspended(this: *const Self) -> bool { Self::continuation(this) >= 0 }

    #[inline]
    pub unsafe fn is_closed(this: *const Self) -> bool { Self::continuation(this) == Self::GENERATOR_CLOSED }

    #[inline]
    pub unsafe fn is_executing(this: *const Self) -> bool { Self::continuation(this) == Self::GENERATOR_EXECUTING }
}
