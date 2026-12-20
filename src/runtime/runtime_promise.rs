// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-promise.cc

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_data::Data;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_promise::{PromiseHookType, PromiseRejectEvent};
use crate::src::api::api::{Utils, to_c_data_microtask_callback_data_tag, to_c_data_microtask_callback_tag};
use crate::src::base::logging::check;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::common::message_template::MessageTemplate;
use crate::src::debug::debug::Debug;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_2, assign_return_failure_on_exception_3, return_failure_if_exception,
};
use crate::src::execution::messages::{ErrorUtils, MessageFormatter};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{is_foreign, is_js_promise_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_promise_reject_event_from_stack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_reject_event_from_stack_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_reject_event_from_stack_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::from_handle(args.at::<JSPromise>(0));
    let value = DirectHandle::from_handle(args.at::<Object>(1));
    Isolate::run_all_promise_hooks(
        isolate,
        PromiseHookType::Resolve,
        promise,
        DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
    );
    if Isolate::check_termination_after_callback(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    Debug::on_promise_reject(Isolate::debug(isolate), DirectHandle::from_direct_handle_js_promise(promise), value);
    if Isolate::check_termination_after_callback(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Report only if we don't actually have a handler.
    if !JSPromise::has_handler(promise.arrow().arrow().arrow()) {
        Isolate::report_promise_reject(isolate, promise, value, PromiseRejectEvent::PromiseRejectWithNoHandler);
        if Isolate::check_termination_after_callback(isolate) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_promise_revoke_reject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_revoke_reject_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_revoke_reject_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::from_handle(args.at::<JSPromise>(0));
    // At this point, no revocation has been issued before
    check!(!JSPromise::has_handler(promise.arrow().arrow().arrow()), c"!promise->has_handler()");
    Isolate::report_promise_reject(
        isolate,
        promise,
        DirectHandle::new(),
        PromiseRejectEvent::PromiseHandlerAddedAfterReject,
    );
    if Isolate::check_termination_after_callback(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_enqueue_microtask(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_enqueue_microtask_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_enqueue_microtask_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let microtask = Factory::new_callable_task(
        Isolate::factory(isolate),
        DirectHandle::from_direct_handle_js_function(function),
        direct_handle_tagged::<NativeContext, Tagged<NativeContext>>(
            JSFunction::native_context(function.arrow().arrow().arrow()),
            isolate,
        ),
    );
    let microtask_queue =
        NativeContext::microtask_queue(JSFunction::native_context(function.arrow().arrow().arrow()).arrow());
    if !microtask_queue.is_null() {
        MicrotaskQueue::enqueue_microtask(microtask_queue, Tagged::from_tagged(microtask.deref()));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_perform_microtask_checkpoint(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_perform_microtask_checkpoint_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_perform_microtask_checkpoint_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    MicrotasksScope::perform_checkpoint(isolate as *mut v8_isolate::Isolate);
    return_failure_if_exception!(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_run_microtask_callback(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_run_microtask_callback_impl(args, isolate).base.ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_run_microtask_callback_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let microtask_callback = args.index(0);
    let microtask_data = args.index(1);
    let raw_callback: *mut rt::c_void;
    let raw_data: *mut rt::c_void;
    if is_foreign(microtask_data) {
        let callback = to_c_data_microtask_callback_tag::<*mut rt::c_void>(isolate, microtask_callback);
        let data = to_c_data_microtask_callback_data_tag(isolate, microtask_data);
        raw_callback = rt::fn_address(callback) as *mut rt::c_void;
        raw_data = data;
        rt::known(callback)(data);
    } else {
        let callback = to_c_data_microtask_callback_tag::<usize>(isolate, microtask_callback);
        let local_data_cast =
            Utils::convert::<_, Data>(DirectHandle::<Object>::with_object_object(microtask_data, isolate));
        raw_callback = rt::fn_address(callback) as *mut rt::c_void;
        raw_data = ptr::null_mut();
        rt::known(callback)(rt::same_bytes(local_data_cast));
    }
    if Isolate::has_exception(isolate) {
        if Isolate::is_execution_terminating(isolate) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        if Isolate::exception(isolate).base.eq(ReadOnlyRoots::from_isolate(isolate)
            .illegal_access_string()
            .base
            .base
            .base)
        {
            // This might be thrown by Isolate::throw_illegal_operation() when V8
            // tries to execute JS code while it's not allowed and embedder asked
            // to throw an exception in such a case. See
            // v8::Isolate::DisallowJavascriptExecutionScope::THROW_ON_FAILURE.
            // Suppress this exception for C++ microtask while recording a dump
            // at the caller of throw_illegal_operation().
            Isolate::clear_exception(isolate);
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        // C++ callbacks must catch exceptions thrown during execution, otherwise
        // it's not possible to figure out the context in which the uncaught
        // exception should be reported.
        // In case this happens, report a soft crash and swallow the exception.
        Isolate::push_params_and_continue(
            isolate,
            raw_callback,
            raw_data,
            Isolate::exception(isolate).base.ptr() as *mut rt::c_void,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        Isolate::clear_exception(isolate);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_promise_hook_init(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_hook_init_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_hook_init_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let promise = DirectHandle::from_handle(args.at::<JSPromise>(0));
    let parent = DirectHandle::from_handle(args.at::<Object>(1));
    Isolate::run_promise_hook(isolate, PromiseHookType::Init, promise, parent);
    if Isolate::check_termination_after_callback(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_promise_hook_before(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_hook_before_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_hook_before_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let promise = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    if is_js_promise_heap_object(promise.deref().base) {
        Isolate::on_promise_before(isolate, cast::<JSPromise, JSReceiver, _, _>(promise));
        if Isolate::check_termination_after_callback(isolate) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_promise_hook_after(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_hook_after_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_hook_after_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let promise = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    if is_js_promise_heap_object(promise.deref().base) {
        Isolate::on_promise_after(isolate, cast::<JSPromise, JSReceiver, _, _>(promise));
        if Isolate::check_termination_after_callback(isolate) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_reject_promise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_reject_promise_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_reject_promise_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let promise = DirectHandle::from_handle(args.at::<JSPromise>(0));
    let reason = DirectHandle::from_handle(args.at::<Object>(1));
    let debug_event = DirectHandle::from_handle(args.at::<Boolean>(2));
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut result,
        JSPromise::reject(
            promise,
            reason,
            Object::boolean_value(TaggedObject::from_tagged_impl(debug_event.deref().base.base), isolate)
        )
    );
    result.deref_object()
}

pub unsafe fn runtime_resolve_promise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_resolve_promise_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_resolve_promise_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let promise = DirectHandle::from_handle(args.at::<JSPromise>(0));
    let resolution = DirectHandle::from_handle(args.at::<Object>(1));
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(isolate, &raw mut result, JSPromise::resolve(promise, resolution));
    result.deref_object()
}

/// A helper function to be called when constructing AggregateError objects. This
/// takes care of the Error-related construction, e.g., stack traces.
pub unsafe fn runtime_construct_aggregate_error_helper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // A helper function to be called when constructing AggregateError objects. This
    // takes care of the Error-related construction, e.g., stack traces.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_aggregate_error_helper_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_aggregate_error_helper_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let target = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let new_target = DirectHandle::from_handle(args.at::<Object>(1));
    let message = DirectHandle::from_handle(args.at::<Object>(2));
    let options = DirectHandle::from_handle(args.at::<Object>(3));
    // DCHECK_EQ(*target, *isolate->aggregate_error_function());
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut result,
        ErrorUtils::construct(isolate, target, new_target, message, options)
    );
    result.deref_object()
}

/// A helper function to be called when constructing AggregateError objects. This
/// takes care of the Error-related construction, e.g., stack traces.
pub unsafe fn runtime_construct_internal_aggregate_error_helper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // A helper function to be called when constructing AggregateError objects. This
    // takes care of the Error-related construction, e.g., stack traces.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_internal_aggregate_error_helper_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_internal_aggregate_error_helper_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_GE(args.length(), 1);
    let message_template_index = args.smi_value_at(0);
    let max_message_args: i32 = 3;
    let mut message_args = rt::room!([DirectHandle<Object>; 3]);
    rt::construct_array(&raw mut message_args as *mut DirectHandle<Object>, rt::len(&raw const message_args), |e_1| {
        *e_1 = DirectHandle::<Object>::new()
    });
    let num_message_args: i32 = 0;
    while num_message_args < max_message_args && args.length() > num_message_args + 1 {
        *(&raw mut message_args as *mut DirectHandle<Object>).offset(num_message_args as isize) =
            DirectHandle::from_handle(args.at::<Object>(num_message_args + 1));
    }
    let options = DirectHandle::<Object>::from_handle(if args.length() >= 5 {
        args.at::<Object>(4)
    } else {
        Handle::<Object>::from_handle(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    });
    let message_string = DirectHandle::<Object>::from_direct_handle(MessageFormatter::format(
        isolate,
        MessageTemplate::from_raw(message_template_index),
        vector_of_with_size::<_, Vector<DirectHandle<Object>>>(
            &raw mut message_args as *mut DirectHandle<Object>,
            num_message_args as usize,
        )
        .to_vector(),
    ));
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut result,
        ErrorUtils::construct(
            isolate,
            DirectHandle::from_handle(Isolate::aggregate_error_function(isolate)),
            DirectHandle::from_handle_js_function(Isolate::aggregate_error_function(isolate)),
            message_string,
            options
        )
    );
    result.deref_object()
}

pub unsafe fn runtime_construct_suppressed_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_suppressed_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_suppressed_error_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let target = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let new_target = DirectHandle::from_handle(args.at::<Object>(1));
    let message = DirectHandle::from_handle(args.at::<Object>(2));
    // DCHECK_EQ(*target, *isolate->suppressed_error_function());
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut result,
        ErrorUtils::construct(
            isolate,
            target,
            new_target,
            message,
            DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        )
    );
    result.deref_object()
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/runtime/runtime_promise.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
