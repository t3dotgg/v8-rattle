// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-function.cc

use crate::src::base::vector::vector_of;
use crate::src::common::globals::ArgumentsType;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_js_function_heap_object, is_script};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;

/// TODO(5530): Remove once uses in debug.js are gone.
pub unsafe fn runtime_function_get_script_source(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(5530): Remove once uses in debug.js are gone.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_function_get_script_source_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_script_source_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSReceiver>::from_handle(args.at::<JSReceiver>(0));
    if is_js_function_heap_object(function.deref().base) {
        let script = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                SharedFunctionInfo::script(
                    JSFunction::shared(
                        cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(function)
                            .arrow()
                            .arrow()
                            .arrow(),
                    )
                    .arrow(),
                )
                .base,
            ),
            isolate,
        );
        if is_script(script.deref_object()) {
            return TaggedObject::from_tagged_impl(
                Script::source(
                    cast::<DirectHandle<Object>, DirectHandle<Script>, Script, Object>(script).arrow().arrow().arrow(),
                )
                .base
                .base,
            );
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_function_get_script_id(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_function_get_script_id_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_script_id_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSReceiver>::from_handle(args.at::<JSReceiver>(0));
    if is_js_function_heap_object(function.deref().base) {
        let script = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                SharedFunctionInfo::script(
                    JSFunction::shared(
                        cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(function)
                            .arrow()
                            .arrow()
                            .arrow(),
                    )
                    .arrow(),
                )
                .base,
            ),
            isolate,
        );
        if is_script(script.deref_object()) {
            return TaggedObject::from_tagged_impl(
                Smi::from_int(Script::id(
                    cast::<DirectHandle<Object>, DirectHandle<Script>, Script, Object>(script).arrow().arrow().arrow(),
                ))
                .base,
            );
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_int(-1).base)
}

pub unsafe fn runtime_function_get_source_code(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_function_get_source_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_source_code_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSReceiver>::from_handle(args.at::<JSReceiver>(0));
    if is_js_function_heap_object(function.deref().base) {
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(function)
                    .arrow()
                    .arrow()
                    .arrow(),
            ),
            isolate,
        );
        return SharedFunctionInfo::get_source_code(isolate, shared).deref_object();
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_function_get_script_source_position(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_function_get_script_source_position_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_script_source_position_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let fun = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(args.index(0));
    let pos = SharedFunctionInfo::start_position(JSFunction::shared(fun.arrow()).arrow());
    TaggedObject::from_tagged_impl(Smi::from_int(pos).base)
}

pub unsafe fn runtime_function_is_api_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_function_is_api_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_is_api_function_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let f = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(args.index(0));
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value(SharedFunctionInfo::is_api_function(JSFunction::shared(f.arrow()).arrow()))
            .base
            .base
            .base,
    )
}

pub unsafe fn runtime_call(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_call_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_call_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argc = args.length().wrapping_sub(2);
    let target = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let receiver = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    rt::object!(arguments = DirectHandleVector::<Object>::construct(isolate, argc as usize));
    for i in 0..argc {
        *DirectHandleVector::<Object>::index(arguments, i as usize) =
            DirectHandle::<Object>::from_handle(args.at::<Object>(2i32.wrapping_add(i)));
    }
    let mut result = Handle::<Object>::new();
    if !Execution::call(
        isolate,
        target,
        receiver,
        vector_of::<DirectHandleVector<Object>, DirectHandle<Object>>(arguments).to_object_direct_handle_vector(),
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return result.deref_object();
}
