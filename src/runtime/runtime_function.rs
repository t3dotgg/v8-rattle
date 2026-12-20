// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-function.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::vector::VectorOf_DirectHandleVector_Object_ref;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandle_JSReceiver, DirectHandle_Object, DirectHandle_SharedFunctionInfo,
    HandleScope, Handle_Object,
};
use crate::src::objects::casting::{Cast_JSFunction_Object_Tagged, Cast_JSFunction_d281, Cast_Script_Object_DirectHandle};
use crate::src::objects::heap_object::{IsJSFunction_Tagged_HeapObject, IsScript};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_FunctionGetScriptSource(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetScriptSource(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetScriptSource(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    if IsJSFunction_Tagged_HeapObject(function.op_deref().base) {
        let script = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::script(
                    JSFunction::shared(
                        Cast_JSFunction_d281(function, SourceLocation::CurrentIfDebug())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                    )
                    .op_arrow(),
                )
                .base,
            ),
            isolate,
        );
        if IsScript(script.op_deref()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Script::source(
                    Cast_Script_Object_DirectHandle(script, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                )
                .base
                .base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_FunctionGetScriptId(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetScriptId(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetScriptId(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    if IsJSFunction_Tagged_HeapObject(function.op_deref().base) {
        let script = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::script(
                    JSFunction::shared(
                        Cast_JSFunction_d281(function, SourceLocation::CurrentIfDebug())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                    )
                    .op_arrow(),
                )
                .base,
            ),
            isolate,
        );
        if IsScript(script.op_deref()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Smi::FromInt(Script::id(
                    Cast_Script_Object_DirectHandle(script, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                ))
                .base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base)
}

pub unsafe fn Runtime_FunctionGetSourceCode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetSourceCode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetSourceCode(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    if IsJSFunction_Tagged_HeapObject(function.op_deref().base) {
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(
                Cast_JSFunction_d281(function, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            ),
            isolate,
        );
        return SharedFunctionInfo::GetSourceCode(isolate, shared).op_deref();
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_FunctionGetScriptSourcePosition(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetScriptSourcePosition(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetScriptSourcePosition(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let fun =
        Cast_JSFunction_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let pos = SharedFunctionInfo::StartPosition(JSFunction::shared(fun.op_arrow()).op_arrow());
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(pos).base)
}

pub unsafe fn Runtime_FunctionIsAPIFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FunctionIsAPIFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionIsAPIFunction(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let f =
        Cast_JSFunction_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(SharedFunctionInfo::IsApiFunction(JSFunction::shared(f.op_arrow()).op_arrow()))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_Call(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_Call(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Call(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argc: i32 = args.length().wrapping_sub(2);
    let target = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let receiver = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let mut arguments = rt::room!(DirectHandleVector_Object);
    DirectHandleVector_Object::ctor_Isolate(&raw mut arguments, isolate, argc as usize);
    let _arguments = rt::guard(&raw mut arguments);
    for i in 0..argc {
        *DirectHandleVector_Object::op_index(&raw mut arguments, i as usize) =
            DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2i32.wrapping_add(i)));
    }
    let mut result__ = Handle_Object::new();
    let isolate__ = isolate;
    if !Execution::Call(
        isolate,
        target,
        receiver,
        VectorOf_DirectHandleVector_Object_ref(&raw mut arguments)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}
