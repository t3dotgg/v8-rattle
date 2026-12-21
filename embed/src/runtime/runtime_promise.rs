// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-promise.cc
// What libv8.so has in another form than src/runtime/runtime_promise.rs, or alone.

use super::*;
use crate::src::api::api::to_c_data_microtask_callback_tag_2;

#[inline(always)]
pub unsafe fn runtime_run_microtask_callback_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let microtask_callback = args.index(0);
    let microtask_data = args.index(1);
    let raw_callback: Ptr<rt::c_void>;
    let raw_data: Ptr<rt::c_void>;
    if is_foreign(microtask_data) {
        let callback = to_c_data_microtask_callback_tag_2(isolate, microtask_callback);
        let data = to_c_data_microtask_callback_data_tag(isolate, microtask_data);
        raw_callback = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        raw_data = data;
        rt::known(callback)(data.raw());
    } else {
        let callback = to_c_data_microtask_callback_tag(isolate, microtask_callback);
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
