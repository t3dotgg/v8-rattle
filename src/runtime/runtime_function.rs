// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-function.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::vector::VectorOf_DirectHandleVector_Object_ref;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::{IsJSFunction_Tagged_HeapObject, IsScript};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

/// TODO(5530): Remove once uses in debug.js are gone.
pub unsafe fn Runtime_FunctionGetScriptSource(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(5530): Remove once uses in debug.js are gone.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetScriptSource(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetScriptSource(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    if IsJSFunction_Tagged_HeapObject(function.internal_op_deref_const_6bcd5().base) {
        let script = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::script(
                    JSFunction::shared(
                        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
                            function,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                    )
                    .op_arrow(),
                )
                .base,
            ),
            isolate,
        );
        if IsScript(script.internal_op_deref_const_1a7e3()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Script::source(
                    internal_Cast_T_SourceLocation_520_cef79::<Object, Script>(
                        script,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetScriptId(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetScriptId(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    if IsJSFunction_Tagged_HeapObject(function.internal_op_deref_const_6bcd5().base) {
        let script = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::script(
                    JSFunction::shared(
                        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
                            function,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                    )
                    .op_arrow(),
                )
                .base,
            ),
            isolate,
        );
        if IsScript(script.internal_op_deref_const_1a7e3()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Smi::FromInt(Script::id(
                    internal_Cast_T_SourceLocation_520_cef79::<Object, Script>(
                        script,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ))
                .base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base)
}

pub unsafe fn Runtime_FunctionGetSourceCode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetSourceCode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetSourceCode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    if IsJSFunction_Tagged_HeapObject(function.internal_op_deref_const_6bcd5().base) {
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(
                internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
                    function,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            ),
            isolate,
        );
        return SharedFunctionInfo::GetSourceCode(isolate, shared).internal_op_deref_const_1a7e3();
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_FunctionGetScriptSourcePosition(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetScriptSourcePosition(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetScriptSourcePosition(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let pos = SharedFunctionInfo::StartPosition(JSFunction::shared(fun.op_arrow()).op_arrow());
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(pos).base)
}

pub unsafe fn Runtime_FunctionIsAPIFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FunctionIsAPIFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionIsAPIFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let f = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(SharedFunctionInfo::IsApiFunction(JSFunction::shared(f.op_arrow()).op_arrow()))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_Call(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_Call(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Call(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argc = args.length().wrapping_sub(2);
    let target = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let receiver = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    rt::local!(arguments, DirectHandleVector<Object>);
    DirectHandleVector::<Object>::ctor_Isolate_ptr(arguments, isolate, argc as usize);
    let _arguments = rt::guard(arguments);
    for i in 0..argc {
        *DirectHandleVector::<Object>::op_index(arguments, i as usize) =
            DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2i32.wrapping_add(i)));
    }
    let mut result = Handle::<Object>::new();
    let isolate_2 = isolate;
    if !Execution::Call(
        isolate,
        target,
        receiver,
        VectorOf_DirectHandleVector_Object_ref(arguments).to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_2e33d()
}
