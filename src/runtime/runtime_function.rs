// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-function.cc

use crate::src::base::vector::vector_of;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, return_result_or_failure_2};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, HandleScope};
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
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

/// TODO(5530): Remove once uses in debug.js are gone.
pub unsafe fn runtime_function_get_script_source(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(5530): Remove once uses in debug.js are gone.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_get_script_source_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_script_source_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    if is_js_function_heap_object(function.deref().base) {
        let script = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                SharedFunctionInfo::script(
                    JSFunction::shared(
                        cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(function).arrow().arrow().arrow(),
                    )
                    .arrow(),
                )
                .base,
            ),
            isolate,
        );
        if is_script(script.deref_object()) {
            return TaggedObject::from_tagged_impl(
                Script::source(cast::<Script, Object, _, DirectHandle<Script>>(script).arrow().arrow().arrow())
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
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_get_script_id_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_script_id_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    if is_js_function_heap_object(function.deref().base) {
        let script = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                SharedFunctionInfo::script(
                    JSFunction::shared(
                        cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(function).arrow().arrow().arrow(),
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
                    cast::<Script, Object, _, DirectHandle<Script>>(script).arrow().arrow().arrow(),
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
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_get_source_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_source_code_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    if is_js_function_heap_object(function.deref().base) {
        let shared = DirectHandle::with_object(
            JSFunction::shared(
                cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(function).arrow().arrow().arrow(),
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
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_get_script_source_position_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_script_source_position_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let fun = cast::<JSFunction, Object, _, Tagged<JSFunction>>(args.index(0));
    let pos = SharedFunctionInfo::start_position(JSFunction::shared(fun.arrow()).arrow());
    TaggedObject::from_tagged_impl(Smi::from_int(pos).base)
}

pub unsafe fn runtime_function_is_api_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_is_api_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_is_api_function_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let f = cast::<JSFunction, Object, _, Tagged<JSFunction>>(args.index(0));
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value(SharedFunctionInfo::is_api_function(JSFunction::shared(f.arrow()).arrow()))
            .base
            .base
            .base,
    )
}

pub unsafe fn runtime_call(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_call_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_call_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_LE(2, args.length());
    let argc = args.length().wrapping_sub(2);
    let target = DirectHandle::from_handle(args.at::<Object>(0));
    let receiver = DirectHandle::from_handle(args.at::<Object>(1));
    rt::scoped!(
        DirectHandleVector<Object>,
        arguments = DirectHandleVector::<Object>::new_isolate(isolate, argc as usize)
    );
    for i in 0..argc {
        *DirectHandleVector::index_mut(&raw mut arguments, i as usize) =
            DirectHandle::from_handle(args.at::<Object>(2i32.wrapping_add(i)));
    }
    return_result_or_failure_2!(
        isolate,
        Execution::call(isolate, target, receiver, vector_of(&raw mut arguments).to_vector())
    );
}
