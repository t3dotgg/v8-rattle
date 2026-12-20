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
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_531d, Tagged_HeapObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember_28cd, TaggedMember_Context, TaggedMember_FixedArray, TaggedMember_JSAny, TaggedMember_JSFunction,
    TaggedMember_JSPromise, TaggedMember_Object, TaggedMember_Smi, TaggedMember_Union_JSFunction_Undefined,
};
use crate::src::objects::union::JSAny;

impl AsyncGeneratorRequest {
    #[inline]
    pub unsafe fn promise(this: *const Self) -> internal_Tagged_c3d49<JSPromise, Tagged_HeapObject> {
        (*this).promise_.internal_load_const_2c95f()
    }
}

impl JSGeneratorObject {
    #[inline]
    pub unsafe fn function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        (*this).function_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSFunction::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).function_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> internal_Tagged_c3d49<Context, Tagged_HeapObject> {
        (*this).context_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_context(
        this: *mut Self,
        value: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Context::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).context_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        (*this).receiver_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_receiver(
        this: *mut Self,
        value: internal_Tagged_351e1<JSAny, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSAny::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).receiver_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn input_or_debug_pos(this: *const Self) -> Tagged_Object {
        (*this).input_or_debug_pos_.internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn set_resume_mode(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).resume_mode_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn continuation(this: *const Self) -> i32 { (*this).continuation_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_continuation(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).continuation_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn parameters_and_registers(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).parameters_and_registers_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_parameters_and_registers(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).parameters_and_registers_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSAsyncFunctionObject {
    #[inline]
    pub unsafe fn promise(this: *const Self) -> internal_Tagged_c3d49<JSPromise, Tagged_HeapObject> {
        (*this).promise_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_promise(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSPromise, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSPromise::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).promise_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn queue(this: *const Self) -> Tagged_531d { (*this).queue_.internal_load_const_f543d() }

    #[inline]
    pub unsafe fn set_is_awaiting(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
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

    /// Magic sentinel values for the continuation.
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
