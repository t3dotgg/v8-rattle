// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-promise.cc

use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_promise::{kPromiseHandlerAddedAfterReject, kPromiseRejectWithNoHandler, promise_hook_type};
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api::{
    ToCData_void_ptr_84, Utils, v8_ToCData_fn_83_Isolate_ptr_Tagged_Object_25_7daf4,
    v8_ToCData_fn_83_Isolate_ptr_Tagged_Object_25_acbab,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::VectorOf_DirectHandle_Object_DirectHandle_Object_ptr;
use crate::src::debug::debug::Debug;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, MessageFormatter};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::handles::handles::{
    DirectHandle_Boolean, DirectHandle_JSFunction, DirectHandle_JSPromise, DirectHandle_JSReceiver,
    DirectHandle_Object, HandleScope, Handle_Object, direct_handle_NativeContext,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::Cast_JSPromise_422a;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{IsForeign, IsJSPromise_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged_Microtask, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_PromiseRejectEventFromStack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PromiseRejectEventFromStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseRejectEventFromStack(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle_JSPromise::new_JSPromise(RuntimeArguments::at_JSPromise(&raw const args, 0));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    Isolate::RunAllPromiseHooks(
        isolate,
        promise_hook_type::kResolve,
        promise,
        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    );
    if Isolate::CheckTerminationAfterCallback(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Debug::OnPromiseReject(
        Isolate::debug(isolate),
        DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(promise),
        value,
    );
    if Isolate::CheckTerminationAfterCallback(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // Report only if we don't actually have a handler.
    if !JSPromise::has_handler(promise.op_arrow().op_arrow().op_arrow()) {
        Isolate::ReportPromiseReject(isolate, promise, value, kPromiseRejectWithNoHandler);
        if Isolate::CheckTerminationAfterCallback(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_PromiseRevokeReject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PromiseRevokeReject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseRevokeReject(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle_JSPromise::new_JSPromise(RuntimeArguments::at_JSPromise(&raw const args, 0));
    rt::check!(!JSPromise::has_handler(promise.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!promise->has_handler()");
    Isolate::ReportPromiseReject(isolate, promise, DirectHandle_Object::new(), kPromiseHandlerAddedAfterReject);
    if Isolate::CheckTerminationAfterCallback(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_EnqueueMicrotask(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_EnqueueMicrotask(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_EnqueueMicrotask(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let microtask = Factory::NewCallableTask(
        Isolate::factory(isolate),
        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(function),
        direct_handle_NativeContext(JSFunction::native_context(function.op_arrow().op_arrow().op_arrow()), isolate),
    );
    let microtask_queue = NativeContext::microtask_queue(
        JSFunction::native_context(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    if !microtask_queue.is_null() {
        MicrotaskQueue::EnqueueMicrotask(microtask_queue, Tagged_Microtask::new_CallableTask(microtask.op_deref()));
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_PerformMicrotaskCheckpoint(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PerformMicrotaskCheckpoint(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PerformMicrotaskCheckpoint(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    MicrotasksScope::PerformCheckpoint(isolate as *mut crate::include::v8_isolate::Isolate);
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_RunMicrotaskCallback(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RunMicrotaskCallback(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RunMicrotaskCallback(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let microtask_callback = RuntimeArguments::op_index(&raw const args, 0);
    let microtask_data = RuntimeArguments::op_index(&raw const args, 1);
    let mut raw_callback: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
    let mut raw_data: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
    if IsForeign(microtask_data) {
        let callback = v8_ToCData_fn_83_Isolate_ptr_Tagged_Object_25_7daf4(isolate, microtask_callback);
        let data = ToCData_void_ptr_84(isolate, microtask_data);
        raw_callback = rt::fn_address(callback) as *mut rt::c_void;
        raw_data = data;
        rt::known(callback)(data);
    } else {
        let callback = v8_ToCData_fn_83_Isolate_ptr_Tagged_Object_25_acbab(isolate, microtask_callback);
        let local_data_cast =
            Utils::Convert_Object_Data(DirectHandle_Object::new_Tagged_Object_Isolate_ptr(microtask_data, isolate));
        raw_callback = rt::fn_address(callback) as *mut rt::c_void;
        raw_data = std::ptr::null_mut::<rt::c_void>();
        rt::known(callback)(rt::same_bytes(local_data_cast));
    }
    if Isolate::has_exception(isolate) {
        if Isolate::is_execution_terminating(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        if Isolate::exception(isolate)
            .base
            .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).illegal_access_string().base.base.base)
        {
            // This might be thrown by Isolate::ThrowIllegalOperation() when V8
            // tries to execute JS code while it's not allowed and embedder asked
            // to throw an exception in such a case. See
            // v8::Isolate::DisallowJavascriptExecutionScope::THROW_ON_FAILURE.
            // Suppress this exception for C++ microtask while recording a dump
            // at the caller of ThrowIllegalOperation().
            Isolate::clear_exception(isolate);
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        // C++ callbacks must catch exceptions thrown during execution, otherwise
        // it's not possible to figure out the context in which the uncaught
        // exception should be reported.
        // In case this happens, report a soft crash and swallow the exception.
        Isolate::PushParamsAndContinue(
            isolate,
            raw_callback,
            raw_data,
            Isolate::exception(isolate).base.ptr() as *mut rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
        );
        Isolate::clear_exception(isolate);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_PromiseHookInit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PromiseHookInit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseHookInit(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle_JSPromise::new_JSPromise(RuntimeArguments::at_JSPromise(&raw const args, 0));
    let parent = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    Isolate::RunPromiseHook(isolate, promise_hook_type::kInit, promise, parent);
    if Isolate::CheckTerminationAfterCallback(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_PromiseHookBefore(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PromiseHookBefore(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseHookBefore(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    if IsJSPromise_Tagged_HeapObject(promise.op_deref().base) {
        Isolate::OnPromiseBefore(isolate, Cast_JSPromise_422a(promise, SourceLocation::CurrentIfDebug()));
        if Isolate::CheckTerminationAfterCallback(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_PromiseHookAfter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PromiseHookAfter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseHookAfter(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    if IsJSPromise_Tagged_HeapObject(promise.op_deref().base) {
        Isolate::OnPromiseAfter(isolate, Cast_JSPromise_422a(promise, SourceLocation::CurrentIfDebug()));
        if Isolate::CheckTerminationAfterCallback(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_RejectPromise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RejectPromise(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RejectPromise(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle_JSPromise::new_JSPromise(RuntimeArguments::at_JSPromise(&raw const args, 0));
    let reason = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let debug_event = DirectHandle_Boolean::new_Boolean(RuntimeArguments::at_Boolean(&raw const args, 2));
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !JSPromise::Reject(
        promise,
        reason,
        Object::BooleanValue_Isolate(Tagged_Object::new_TaggedImpl_1_usize(debug_event.op_deref().base.base), isolate),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_ResolvePromise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ResolvePromise(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ResolvePromise(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle_JSPromise::new_JSPromise(RuntimeArguments::at_JSPromise(&raw const args, 0));
    let resolution = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !JSPromise::Resolve(promise, resolution).To_Object_DirectHandle_Object_ptr(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_ConstructAggregateErrorHelper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ConstructAggregateErrorHelper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructAggregateErrorHelper(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let new_target = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let message = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let options = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 3));
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !ErrorUtils::Construct(isolate, target, new_target, message, options).To_Object(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_ConstructInternalAggregateErrorHelper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ConstructInternalAggregateErrorHelper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructInternalAggregateErrorHelper(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_template_index = RuntimeArguments::smi_value_at(&raw const args, 0);
    let kMaxMessageArgs: i32 = 3;
    let mut message_args: [DirectHandle_Object; 3] = {
        let mut v_1 = rt::room!([DirectHandle_Object; 3]);
        rt::construct_array(&raw mut v_1 as *mut DirectHandle_Object, 3usize, |e_2| *e_2 = DirectHandle_Object::new());
        v_1
    };
    let num_message_args: i32 = 0;
    while num_message_args < kMaxMessageArgs && args.length() > num_message_args.wrapping_add(1) {
        *(&raw mut message_args as *mut DirectHandle_Object).offset(num_message_args as isize) =
            DirectHandle_Object::new_Object(RuntimeArguments::at_Object(
                &raw const args,
                num_message_args.wrapping_add(1),
            ));
    }
    let options = DirectHandle_Object::new_Object(if args.length() >= 5 {
        RuntimeArguments::at_Object(&raw const args, 4)
    } else {
        Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    });
    let message_string = DirectHandle_Object::new_String__DirectHandle_String_(MessageFormatter::Format(
        isolate,
        message_template_index,
        VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
            &raw mut message_args as *mut DirectHandle_Object,
            num_message_args as usize,
        )
        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    ));
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !ErrorUtils::Construct(
        isolate,
        DirectHandle_JSFunction::new_JSFunction(Isolate::aggregate_error_function(isolate)),
        DirectHandle_Object::new_JSFunction(Isolate::aggregate_error_function(isolate)),
        message_string,
        options,
    )
    .To_Object(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_ConstructSuppressedError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ConstructSuppressedError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructSuppressedError(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let new_target = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let message = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !ErrorUtils::Construct(
        isolate,
        target,
        new_target,
        message,
        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}
