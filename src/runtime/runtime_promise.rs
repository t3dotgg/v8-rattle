// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-promise.cc

use crate::include::v8_data::Data;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_promise::{PromiseHookType, PromiseRejectEvent};
use crate::src::api::api::{Utils, to_c_data_microtask_callback_data_tag, to_c_data_microtask_callback_tag};
use crate::src::base::logging::check;
use crate::src::base::vector::vector_of_with_size;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception_4, return_failure_if_exception};
use crate::src::execution::messages::{ErrorUtils, MessageFormatter};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_foreign, is_js_promise_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_promise_reject_event_from_stack(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_reject_event_from_stack_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_reject_event_from_stack_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = <DirectHandle<JSPromise>>::from_handle(args.at::<JSPromise, Handle_2<JSPromise>>(0));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    isolate.run_all_promise_hooks(
        PromiseHookType::Resolve,
        promise,
        DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
    );
    if isolate.check_termination_after_callback() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    isolate.debug().on_promise_reject(DirectHandle::from_direct_handle_js_promise(promise), value);
    if isolate.check_termination_after_callback() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Report only if we don't actually have a handler.
    if !promise.has_handler() {
        isolate.report_promise_reject(promise, value, PromiseRejectEvent::PromiseRejectWithNoHandler);
        if isolate.check_termination_after_callback() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_promise_revoke_reject(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_revoke_reject_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_revoke_reject_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = <DirectHandle<JSPromise>>::from_handle(args.at::<JSPromise, Handle_2<JSPromise>>(0));
    // At this point, no revocation has been issued before
    check!(!promise.has_handler(), c"!promise->has_handler()");
    isolate.report_promise_reject(promise, DirectHandle::new(), PromiseRejectEvent::PromiseHandlerAddedAfterReject);
    if isolate.check_termination_after_callback() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_enqueue_microtask(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_enqueue_microtask_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_enqueue_microtask_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let microtask = isolate.factory().new_callable_task(
        DirectHandle::from_direct_handle_js_function(function),
        direct_handle_tagged(function.native_context(), isolate),
    );
    let microtask_queue = function.native_context().microtask_queue();
    if !microtask_queue.is_null() {
        microtask_queue.enqueue_microtask(Tagged::from_tagged(microtask.deref()));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_perform_microtask_checkpoint(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_perform_microtask_checkpoint_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_perform_microtask_checkpoint_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    MicrotasksScope::perform_checkpoint(isolate.cast());
    return_failure_if_exception!(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_run_microtask_callback(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_run_microtask_callback_impl(args, isolate).ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_run_microtask_callback_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let microtask_callback = args.index(0);
    let microtask_data = args.index(1);
    let raw_callback: Ptr<rt::c_void>;
    let raw_data: Ptr<rt::c_void>;
    if is_foreign(microtask_data) {
        let callback = to_c_data_microtask_callback_tag::<*mut rt::c_void>(isolate, microtask_callback);
        let data = to_c_data_microtask_callback_data_tag(isolate, microtask_data);
        raw_callback = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        raw_data = data;
        rt::known(callback)(data.raw());
    } else {
        let callback = to_c_data_microtask_callback_tag::<usize>(isolate, microtask_callback);
        let local_data_cast = Utils::convert_object::<Data>(
            DirectHandle::<Object, Handle<Object>>::with_object_object(microtask_data, isolate),
        );
        raw_callback = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        raw_data = Ptr::null();
        rt::known(callback)(rt::same_bytes(local_data_cast));
    }
    if isolate.has_exception() {
        if isolate.is_execution_terminating() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        if isolate.exception().eq(ReadOnlyRoots::from_isolate(isolate).illegal_access_string().base.base.base) {
            // This might be thrown by Isolate::throw_illegal_operation() when V8
            // tries to execute JS code while it's not allowed and embedder asked
            // to throw an exception in such a case. See
            // v8::Isolate::DisallowJavascriptExecutionScope::THROW_ON_FAILURE.
            // Suppress this exception for C++ microtask while recording a dump
            // at the caller of throw_illegal_operation().
            isolate.clear_exception();
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        // C++ callbacks must catch exceptions thrown during execution, otherwise
        // it's not possible to figure out the context in which the uncaught
        // exception should be reported.
        // In case this happens, report a soft crash and swallow the exception.
        isolate.push_params_and_continue(
            raw_callback,
            raw_data,
            Ptr::new(isolate.exception().ptr() as *mut rt::c_void),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
        );
        isolate.clear_exception();
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_promise_hook_init(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_hook_init_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_hook_init_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let promise = <DirectHandle<JSPromise>>::from_handle(args.at::<JSPromise, Handle_2<JSPromise>>(0));
    let parent = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    isolate.run_promise_hook(PromiseHookType::Init, promise, parent);
    if isolate.check_termination_after_callback() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_promise_hook_before(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_hook_before_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_hook_before_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let promise = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    if is_js_promise_heap_object(promise.deref().base) {
        isolate.on_promise_before(cast::<JSPromise, JSReceiver, _, _>(promise));
        if isolate.check_termination_after_callback() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_promise_hook_after(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_promise_hook_after_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_promise_hook_after_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let promise = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    if is_js_promise_heap_object(promise.deref().base) {
        isolate.on_promise_after(cast::<JSPromise, JSReceiver, _, _>(promise));
        if isolate.check_termination_after_callback() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_reject_promise(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_reject_promise_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_reject_promise_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let promise = <DirectHandle<JSPromise>>::from_handle(args.at::<JSPromise, Handle_2<JSPromise>>(0));
    let reason = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let debug_event = <DirectHandle<Boolean>>::from_handle(args.at::<Boolean, Handle_2<Boolean>>(2));
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        result.p(),
        JSPromise::reject(
            promise,
            reason,
            Object::boolean_value(TaggedObject::from_tagged_impl(debug_event.deref().base.base), isolate)
        )
    );
    result.deref_object()
}

pub unsafe fn runtime_resolve_promise(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_resolve_promise_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_resolve_promise_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let promise = <DirectHandle<JSPromise>>::from_handle(args.at::<JSPromise, Handle_2<JSPromise>>(0));
    let resolution = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_4!(isolate, result.p(), JSPromise::resolve(promise, resolution));
    result.deref_object()
}

/// A helper function to be called when constructing AggregateError objects. This
/// takes care of the Error-related construction, e.g., stack traces.
pub unsafe fn runtime_construct_aggregate_error_helper(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // A helper function to be called when constructing AggregateError objects. This
    // takes care of the Error-related construction, e.g., stack traces.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_aggregate_error_helper_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_aggregate_error_helper_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let target = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let new_target = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let message = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(3));
    // DCHECK_EQ(*target, *isolate->aggregate_error_function());
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    if !ErrorUtils::construct(isolate, target, new_target, message, options).to_js_object(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    result.deref_object()
}

/// A helper function to be called when constructing AggregateError objects. This
/// takes care of the Error-related construction, e.g., stack traces.
pub unsafe fn runtime_construct_internal_aggregate_error_helper(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // A helper function to be called when constructing AggregateError objects. This
    // takes care of the Error-related construction, e.g., stack traces.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_internal_aggregate_error_helper_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_internal_aggregate_error_helper_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_GE(args.length(), 1);
    let message_template_index = args.smi_value_at(0);
    let max_message_args: i32 = 3;
    let mut message_args = rt::room!([DirectHandle<Object, Handle<Object>>; 3]);
    rt::construct_array(
        message_args.p().cast::<DirectHandle<Object, Handle<Object>>>(),
        rt::len(message_args.p()),
        |e_1| *e_1.m() = DirectHandle::<Object, Handle<Object>>::new(),
    );
    let num_message_args: i32 = 0;
    while num_message_args < max_message_args && args.length() > num_message_args + 1 {
        *message_args.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(num_message_args as isize).m() =
            DirectHandle::from_handle(args.at::<Object, Handle<Object>>(num_message_args + 1));
    }
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(if args.length() >= 5 {
        args.at::<Object, Handle<Object>>(4)
    } else {
        Handle::<Object>::from_handle(isolate.factory().undefined_value())
    });
    let message_string = DirectHandle::<Object, Handle<Object>>::from_direct_handle(MessageFormatter::format(
        isolate,
        MessageTemplate::from_raw(message_template_index),
        vector_of_with_size::<DirectHandle<Object, Handle<Object>>>(message_args.p().cast(), num_message_args as usize)
            .to_vector(),
    ));
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    if !ErrorUtils::construct(
        isolate,
        DirectHandle::from_handle(isolate.aggregate_error_function()),
        DirectHandle::from_handle_js_function(isolate.aggregate_error_function()),
        message_string,
        options,
    )
    .to_js_object(result.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    result.deref_object()
}

pub unsafe fn runtime_construct_suppressed_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_construct_suppressed_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_construct_suppressed_error_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let target = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let new_target = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let message = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    // DCHECK_EQ(*target, *isolate->suppressed_error_function());
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    if !ErrorUtils::construct(
        isolate,
        target,
        new_target,
        message,
        DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
    )
    .to_js_object(result.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    result.deref_object()
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/runtime/runtime_promise.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
