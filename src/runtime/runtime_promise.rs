// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-promise.cc

use crate::include::v8_data::Data;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_promise::{kPromiseHandlerAddedAfterReject, kPromiseRejectWithNoHandler, promise_hook_type};
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api::{ToCData_void_ptr_84, Utils, v8_ToCData_Isolate_ptr_Tagged_Object_25_813c1};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_VectorOf_T_usize_249_a1b3f;
use crate::src::debug::debug::Debug;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, MessageFormatter};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{IsForeign, IsJSPromise_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::{CallableTask, Microtask};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_PromiseRejectEventFromStack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PromiseRejectEventFromStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseRejectEventFromStack(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(args.at::<JSPromise>(0));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    Isolate::RunAllPromiseHooks(
        isolate,
        promise_hook_type::kResolve,
        promise,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    );
    if Isolate::CheckTerminationAfterCallback(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Debug::OnPromiseReject(Isolate::debug(isolate), DirectHandle::<Object>::new_T_669::<JSPromise>(promise), value);
    if Isolate::CheckTerminationAfterCallback(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // Report only if we don't actually have a handler.
    if !JSPromise::has_handler(promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PromiseRevokeReject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseRevokeReject(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(args.at::<JSPromise>(0));
    // At this point, no revocation has been issued before
    rt::check!(
        !JSPromise::has_handler(promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!promise->has_handler()"
    );
    Isolate::ReportPromiseReject(isolate, promise, DirectHandle::<Object>::new(), kPromiseHandlerAddedAfterReject);
    if Isolate::CheckTerminationAfterCallback(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_EnqueueMicrotask(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_EnqueueMicrotask(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_EnqueueMicrotask(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let microtask = Factory::NewCallableTask(
        Isolate::factory(isolate),
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(function),
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            JSFunction::native_context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
    );
    let microtask_queue = NativeContext::microtask_queue(
        JSFunction::native_context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    );
    if !microtask_queue.is_null() {
        MicrotaskQueue::EnqueueMicrotask(
            microtask_queue,
            internal_Tagged_c3d49::<Microtask, Tagged_HeapObject>::internal_new_T_768_2b277::<CallableTask>(
                microtask.internal_op_deref_const_6bcd5(),
            ),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_PerformMicrotaskCheckpoint(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PerformMicrotaskCheckpoint(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PerformMicrotaskCheckpoint(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    MicrotasksScope::PerformCheckpoint(isolate as *mut crate::include::v8_isolate::Isolate);
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_RunMicrotaskCallback(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RunMicrotaskCallback(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RunMicrotaskCallback(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let microtask_callback = args.op_index(0);
    let microtask_data = args.op_index(1);
    let raw_callback: *mut rt::c_void;
    let raw_data: *mut rt::c_void;
    if IsForeign(microtask_data) {
        let callback = v8_ToCData_Isolate_ptr_Tagged_Object_25_813c1::<*mut rt::c_void>(isolate, microtask_callback);
        let data = ToCData_void_ptr_84(isolate, microtask_data);
        raw_callback = rt::fn_address(callback) as *mut rt::c_void;
        raw_data = data;
        rt::known(callback)(data);
    } else {
        let callback = v8_ToCData_Isolate_ptr_Tagged_Object_25_813c1::<usize>(isolate, microtask_callback);
        let local_data_cast = Utils::Convert::<Object, Data>(DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            microtask_data,
            isolate,
        ));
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
            .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).illegal_access_string().base.base.base)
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PromiseHookInit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseHookInit(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(args.at::<JSPromise>(0));
    let parent = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    Isolate::RunPromiseHook(isolate, promise_hook_type::kInit, promise, parent);
    if Isolate::CheckTerminationAfterCallback(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_PromiseHookBefore(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PromiseHookBefore(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseHookBefore(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    if IsJSPromise_Tagged_HeapObject(promise.internal_op_deref_const_6bcd5().base) {
        Isolate::OnPromiseBefore(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSPromise>(
                promise,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        if Isolate::CheckTerminationAfterCallback(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_PromiseHookAfter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PromiseHookAfter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseHookAfter(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    if IsJSPromise_Tagged_HeapObject(promise.internal_op_deref_const_6bcd5().base) {
        Isolate::OnPromiseAfter(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSPromise>(
                promise,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        if Isolate::CheckTerminationAfterCallback(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_RejectPromise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RejectPromise(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RejectPromise(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(args.at::<JSPromise>(0));
    let reason = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let debug_event = DirectHandle::<Boolean>::internal_new_T_674_f08ef(args.at::<Boolean>(2));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !JSPromise::Reject(
        promise,
        reason,
        Object::BooleanValue::<Isolate>(
            Tagged_Object::new_TaggedImpl_1_usize(debug_event.internal_op_deref_const_6bcd5().base.base),
            isolate,
        ),
    )
    .internal_To_T_const_85_50569(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_ResolvePromise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ResolvePromise(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ResolvePromise(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(args.at::<JSPromise>(0));
    let resolution = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !JSPromise::Resolve(promise, resolution).internal_To_T_const_85_50569(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// A helper function to be called when constructing AggregateError objects. This
/// takes care of the Error-related construction, e.g., stack traces.
pub unsafe fn Runtime_ConstructAggregateErrorHelper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // A helper function to be called when constructing AggregateError objects. This
    // takes care of the Error-related construction, e.g., stack traces.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ConstructAggregateErrorHelper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructAggregateErrorHelper(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let new_target = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let message = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !ErrorUtils::Construct(isolate, target, new_target, message, options)
        .internal_To_T_const_289_76f8d::<Object>(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// A helper function to be called when constructing AggregateError objects. This
/// takes care of the Error-related construction, e.g., stack traces.
pub unsafe fn Runtime_ConstructInternalAggregateErrorHelper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // A helper function to be called when constructing AggregateError objects. This
    // takes care of the Error-related construction, e.g., stack traces.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ConstructInternalAggregateErrorHelper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructInternalAggregateErrorHelper(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_template_index = args.smi_value_at(0);
    let kMaxMessageArgs: i32 = 3;
    let mut message_args = rt::room!([DirectHandle<Object>; 3]);
    rt::construct_array(&raw mut message_args as *mut DirectHandle<Object>, rt::len(&raw const message_args), |e_1| {
        *e_1 = DirectHandle::<Object>::new()
    });
    let num_message_args: i32 = 0;
    while num_message_args < kMaxMessageArgs && args.length() > num_message_args.wrapping_add(1) {
        *(&raw mut message_args as *mut DirectHandle<Object>).offset(num_message_args as isize) =
            DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(num_message_args.wrapping_add(1)));
    }
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(if args.length() >= 5 {
        args.at::<Object>(4)
    } else {
        Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    });
    let message_string = DirectHandle::<Object>::new_T_669::<String_>(MessageFormatter::Format(
        isolate,
        message_template_index,
        base_VectorOf_T_usize_249_a1b3f::<DirectHandle<Object>>(
            &raw mut message_args as *mut DirectHandle<Object>,
            num_message_args as usize,
        )
        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    ));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !ErrorUtils::Construct(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::aggregate_error_function(isolate)),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(Isolate::aggregate_error_function(isolate)),
        message_string,
        options,
    )
    .internal_To_T_const_289_76f8d::<Object>(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_ConstructSuppressedError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ConstructSuppressedError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructSuppressedError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let new_target = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let message = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !ErrorUtils::Construct(
        isolate,
        target,
        new_target,
        message,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .internal_To_T_const_289_76f8d::<Object>(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}
