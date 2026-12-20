// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-promise.cc
// What libv8.so has in another form than src/runtime/runtime_promise.rs, or alone.

use super::*;
use crate::src::api::api::to_c_data_microtask_callback_tag_2;

#[inline(always)]
pub unsafe fn runtime_run_microtask_callback_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let microtask_callback = args.index(0);
    let microtask_data = args.index(1);
    let raw_callback: *mut rt::c_void;
    let raw_data: *mut rt::c_void;
    if is_foreign(microtask_data) {
        let callback = to_c_data_microtask_callback_tag_2(isolate, microtask_callback);
        let data = to_c_data_microtask_callback_data_tag(isolate, microtask_data);
        raw_callback = rt::fn_address(callback) as *mut rt::c_void;
        raw_data = data;
        rt::known(callback)(data);
    } else {
        let callback = to_c_data_microtask_callback_tag(isolate, microtask_callback);
        let local_data_cast =
            Utils::convert::<Object, Data>(DirectHandle::<Object>::with_object_object(microtask_data, isolate));
        raw_callback = rt::fn_address(callback) as *mut rt::c_void;
        raw_data = std::ptr::null_mut::<rt::c_void>();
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
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
        );
        Isolate::clear_exception(isolate);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}
