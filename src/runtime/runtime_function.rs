// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-function.cc

use crate::src::base::vector::vector_of;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, return_result_or_failure_5};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, Handle_2};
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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

/// TODO(5530): Remove once uses in debug.js are gone.
pub unsafe fn runtime_function_get_script_source(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // TODO(5530): Remove once uses in debug.js are gone.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_get_script_source_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_script_source_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    if is_js_function_heap_object(function.deref().base) {
        let script = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(
                cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(function).shared().script().base,
            ),
            isolate,
        );
        if is_script(script.deref_object()) {
            return TaggedObject::from_tagged_impl(
                cast::<Script, Object, _, DirectHandle<Script>>(script).source().base.base,
            );
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_function_get_script_id(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_get_script_id_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_script_id_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    if is_js_function_heap_object(function.deref().base) {
        let script = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(
                cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(function).shared().script().base,
            ),
            isolate,
        );
        if is_script(script.deref_object()) {
            return TaggedObject::from_tagged_impl(
                Smi::from_int(cast::<Script, Object, _, DirectHandle<Script>>(script).id()).base,
            );
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_int(-1).base)
}

pub unsafe fn runtime_function_get_source_code(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_get_source_code_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_source_code_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    if is_js_function_heap_object(function.deref().base) {
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(
            cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(function).shared(),
            isolate,
        );
        return SharedFunctionInfo::get_source_code(isolate, shared).deref_object();
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_function_get_script_source_position(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_get_script_source_position_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_script_source_position_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let fun = cast::<JSFunction, Object, _, Tagged<JSFunction>>(args.index(0));
    let pos = fun.shared().start_position();
    TaggedObject::from_tagged_impl(Smi::from_int(pos).base)
}

pub unsafe fn runtime_function_is_api_function(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_is_api_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_is_api_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let f = cast::<JSFunction, Object, _, Tagged<JSFunction>>(args.index(0));
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(f.shared().is_api_function()).base.base.base,
    )
}

pub unsafe fn runtime_call(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_call_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_call_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_LE(2, args.length());
    let argc = args.length().wrapping_sub(2);
    let target = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    rt::scoped!(DirectHandleVector<Object, Handle<Object>>, arguments = DirectHandleVector::<Object, Handle<Object>>::new_isolate(isolate, argc as usize));
    for i in 0..argc {
        *arguments.index_mut(i as usize).m() =
            DirectHandle::from_handle(args.at::<Object, Handle<Object>>(2i32.wrapping_add(i)));
    }
    return_result_or_failure_5!(
        isolate,
        Execution::call(isolate, target, receiver, vector_of(arguments.p()).to_vector())
    );
}
