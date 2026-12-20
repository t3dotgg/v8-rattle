// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-generator-inl.h, src/objects/js-generator.h

use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_531d, Tagged_Context, Tagged_FixedArray, Tagged_JSAny, Tagged_JSFunction, Tagged_JSPromise, Tagged_Object,
};
use crate::src::objects::tagged_field::{
    TaggedMember_28cd, TaggedMember_Context, TaggedMember_FixedArray, TaggedMember_JSAny, TaggedMember_JSFunction,
    TaggedMember_JSPromise, TaggedMember_Object, TaggedMember_Smi, TaggedMember_Union_JSFunction_Undefined,
};

impl AsyncGeneratorRequest {
    #[inline]
    pub unsafe fn promise(this: *const Self) -> Tagged_JSPromise { (*this).promise_.load() }
}

impl JSGeneratorObject {
    #[inline]
    pub unsafe fn function(this: *const Self) -> Tagged_JSFunction { (*this).function_.load() }

    #[inline]
    pub unsafe fn set_function(this: *mut Self, value: Tagged_JSFunction, mode: WriteBarrierMode) {
        TaggedMember_JSFunction::store(&raw mut (*this).function_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged_Context { (*this).context_.load() }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: Tagged_Context, mode: WriteBarrierMode) {
        TaggedMember_Context::store(&raw mut (*this).context_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> Tagged_JSAny { (*this).receiver_.load() }

    #[inline]
    pub unsafe fn set_receiver(this: *mut Self, value: Tagged_JSAny, mode: WriteBarrierMode) {
        TaggedMember_JSAny::store(&raw mut (*this).receiver_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn input_or_debug_pos(this: *const Self) -> Tagged_Object { (*this).input_or_debug_pos_.load() }

    #[inline]
    pub unsafe fn set_resume_mode(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).resume_mode_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn continuation(this: *const Self) -> i32 { (*this).continuation_.load().value() }

    #[inline]
    pub unsafe fn set_continuation(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).continuation_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn parameters_and_registers(this: *const Self) -> Tagged_FixedArray {
        (*this).parameters_and_registers_.load()
    }

    #[inline]
    pub unsafe fn set_parameters_and_registers(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(
            &raw mut (*this).parameters_and_registers_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSAsyncFunctionObject {
    #[inline]
    pub unsafe fn promise(this: *const Self) -> Tagged_JSPromise { (*this).promise_.load() }

    #[inline]
    pub unsafe fn set_promise(this: *mut Self, value: Tagged_JSPromise, mode: WriteBarrierMode) {
        TaggedMember_JSPromise::store(&raw mut (*this).promise_, &raw mut (*this).base.base.base.base, value, mode);
    }
}

impl JSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn queue(this: *const Self) -> Tagged_531d { (*this).queue_.load() }

    #[inline]
    pub unsafe fn set_is_awaiting(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).is_awaiting_,
            &raw mut (*this).base.base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSGeneratorObject {
    #[inline]
    pub unsafe fn is_suspended(this: *const Self) -> bool { Self::continuation(this) >= 0 }

    #[inline]
    pub unsafe fn is_closed(this: *const Self) -> bool { Self::continuation(this) == Self::kGeneratorClosed }

    #[inline]
    pub unsafe fn is_executing(this: *const Self) -> bool { Self::continuation(this) == Self::kGeneratorExecuting }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGeneratorObject {
    pub base: JSObject,
    pub function_: TaggedMember_JSFunction,
    pub context_: TaggedMember_Context,
    pub receiver_: TaggedMember_JSAny,
    pub input_or_debug_pos_: TaggedMember_Object,
    pub resume_mode_: TaggedMember_Smi,
    pub continuation_: TaggedMember_Smi,
    pub parameters_and_registers_: TaggedMember_FixedArray,
}

pub type JSGeneratorObject_ResumeMode = u32;
impl JSGeneratorObject {
    pub const kNext: JSGeneratorObject_ResumeMode = 0;
    pub const kNextTrySkipAlloc: JSGeneratorObject_ResumeMode = 1;
    pub const kReturn: JSGeneratorObject_ResumeMode = 2;
    pub const kThrow: JSGeneratorObject_ResumeMode = 3;
    pub const kRethrow: JSGeneratorObject_ResumeMode = 4;
    pub const kNextAllocSkipped: JSGeneratorObject_ResumeMode = 5;

    // Magic sentinel values for the continuation.
    pub const kGeneratorExecuting: i32 = -2;

    pub const kGeneratorClosed: i32 = -1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncFunctionObject {
    pub base: JSGeneratorObject,
    pub promise_: TaggedMember_JSPromise,
    pub await_resolve_closure_: TaggedMember_Union_JSFunction_Undefined,
    pub await_reject_closure_: TaggedMember_Union_JSFunction_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncGeneratorObject {
    pub base: JSGeneratorObject,
    pub queue_: TaggedMember_28cd,
    pub is_awaiting_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorRequest {
    pub base: Struct,
    pub next_: TaggedMember_28cd,
    pub resume_mode_: TaggedMember_Smi,
    pub value_: TaggedMember_Object,
    pub promise_: TaggedMember_JSPromise,
}
