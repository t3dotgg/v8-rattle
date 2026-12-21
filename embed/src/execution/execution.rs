// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/execution.cc, src/execution/execution.h
// What libv8.so has in another form than src/execution/execution.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

pub unsafe fn invoke(isolate: Ptr<Isolate>, params: Ptr<InvokeParams>) -> MaybeHandle<Object> {
    // Runtime code must be able to get the "current" isolate from TLS, and this
    // must equal the isolate we execute in.
    // If we have PKU support for Wasm, ensure that code is currently write
    // protected for this thread.
    // api callbacks can be called directly, unless we want to take the detour
    // through JS to set up a frame for break-at-entry.
    if is_js_function(params.target.deref_object()) {
        let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(params.target);
        if (!params.is_construct || is_constructor_heap_object(function.deref().base))
            && function.shared().is_api_function()
            && !function.shared().break_at_entry(isolate)
        {
            rt::object!(save = SaveAndSwitchContext::construct(isolate, function.context()));
            let receiver: DirectHandle<Object, Handle<Object>> = if params.is_construct {
                DirectHandle::<Object, Handle<Object>>::from_handle_tdz_hole(isolate.factory().tdz_hole_value())
            } else {
                params.receiver
            };
            let fun_data =
                <DirectHandle<FunctionTemplateInfo>>::with_object(function.shared().api_func_data(), isolate);
            let value = Builtins::invoke_api_function(
                isolate,
                params.is_construct,
                fun_data,
                receiver,
                params.args,
                cast::<HeapObject, Object, _, _>(params.new_target),
                params.overrider_side_effect_type,
            );
            let has_exception = value.is_null();
            if has_exception {
                isolate.report_pending_messages(matches!(params.message_handling, MessageHandling::Report));
                return MaybeHandle::new();
            } else {
                isolate.clear_pending_message();
            }
            return value;
        }
        // Set up a ScriptContext when running scripts that need it.
        if function.shared().needs_script_context() {
            let mut context = <DirectHandle<Context>>::new();
            let host_defined_options = params.get_and_reset_host_defined_options();
            if !new_script_context(isolate, function, host_defined_options).to_handle(context.p()) {
                isolate.report_pending_messages(matches!(params.message_handling, MessageHandling::Report));
                return MaybeHandle::new();
            }
            // We mutate the context if we allocate a script context. This is
            // guaranteed to only happen once in a native context since scripts will
            // always produce name clashes with themselves.
            function.set_context(context.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }
    // Entering JavaScript.
    let _state = rt::scoped(VMState::<{ StateTag::JS as u16 }>::new(isolate));
    if !AllowJavascriptExecution::is_allowed(isolate) {
        rt::fatal!(v8_fatal, c"Invoke in DisallowJavascriptExecutionScope");
    }
    if !ThrowOnJavascriptExecution::is_allowed(isolate) {
        isolate.throw_illegal_operation();
        isolate.report_pending_messages(matches!(params.message_handling, MessageHandling::Report));
        return MaybeHandle::new();
    }
    if !DumpOnJavascriptExecution::is_allowed(isolate) {
        let object = V8::get_current_platform();
        ((*object.cast::<Ptr<PlatformVtable>>()).dump_without_crashing)(object.raw());
        if params.is_construct {
            // TODO(crbug.com/576333024): Fix callers to handle empty return values
            // without a pending exception when DumpOnJavascriptExecution disallows
            // execution.
            return MaybeHandle::from_handle(isolate.factory().new_js_object(
                DirectHandle::from_handle(isolate.object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        return MaybeHandle::from_handle(isolate.factory().undefined_value());
    }
    isolate.increment_javascript_execution_counter();
    if matches!(params.execution_target, ExecutionTarget::Callable) {
        let mut context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
        if !is_undefined_object(context.script_execution_callback()) {
            let callback = to_c_data(isolate, context.script_execution_callback());
            let api_isolate = isolate.cast::<v8_isolate::Isolate>();
            let api_context = Utils::to_local_native_context(context);
            rt::known(callback)(api_isolate.raw(), rt::same_bytes(api_context));
            // TODO(http://crbug.com/486958027): temporary measure for figuring out
            // who tries to throw exceptions in C++ microtasks.
            let maybe_microtask =
                TaggedObject::from_tagged_impl(isolate.factory().current_microtask().deref_heap_object().base);
            if is_callback_task(maybe_microtask) {
                let mut maybe_microtask_map = <Tagged<Map>>::new();
                if is_heap_object(maybe_microtask) {
                    maybe_microtask_map = cast::<HeapObject, Object, _, TaggedHeapObject>(maybe_microtask).map();
                }
                isolate.push_stack_trace_and_continue(
                    Ptr::new(params.target.deref_object().ptr() as *mut rt::c_void),
                    Ptr::new(maybe_microtask.ptr() as *mut rt::c_void),
                    Ptr::new(maybe_microtask_map.base.base.ptr() as *mut rt::c_void),
                    Ptr::new(rt::fn_address(callback) as *mut rt::c_void),
                    Ptr::null(),
                    Ptr::null(),
                );
            }
            // Always throw an exception to abort execution, if callback exists.
            isolate.throw_illegal_operation();
            return MaybeHandle::new();
        }
    }
    // Placeholder for return value.
    let code = js_entry(isolate, params.execution_target, params.is_construct);
    let value: TaggedObject = {
        // Save and restore context around invocation.
        rt::object!(save = SaveContext::construct(isolate));
        if V8_FLAGS.clear_exceptions_on_js_entry.to_value() {
            isolate.clear_exception();
        }
        if matches!(params.execution_target, ExecutionTarget::Callable) {
            // clang-format off
            // {new_target}, {target}, {receiver}, return value: tagged pointers
            // {argv}: pointer to array of tagged pointers
            // clang-format on
            let mut stub_entry = GeneratedCodeFn_3::new(GeneratedCodeUsizeUsizeUsize::from_address_usize_usize_usize(
                isolate.raw(),
                code.instruction_start(),
            ));
            let orig_func = params.new_target.deref_object().ptr();
            let func = params.target.deref_object().ptr();
            let recv = params.receiver.deref_object().ptr();
            let argc = params.args.size() as i32;
            let argv = params.args.data().cast::<Ptr<usize>>();
            // Block the allocation of handles without explicit handle scopes.
            TaggedObject::with_usize(GeneratedCodeUsizeUsizeUsize::call_usize_usize_usize(
                stub_entry.base.p().raw(),
                isolate.isolate_data_mut().isolate_root(),
                orig_func,
                func,
                recv,
                js_parameter_count(argc) as isize,
                argv.raw() as *mut *mut usize,
            ))
        } else {
            // clang-format off
            // return value: tagged pointers
            // {microtask_queue}: pointer to a C++ object
            // clang-format on
            let mut stub_entry = GeneratedCodeFn::new(GeneratedCode::<unsafe fn(usize, *mut MicrotaskQueue) -> usize>::from_address_usize_usize_microtask_queue(isolate.raw(), code.instruction_start()));
            // Block the allocation of handles without explicit handle scopes.
            TaggedObject::with_usize(
                GeneratedCode::<unsafe fn(usize, *mut MicrotaskQueue) -> usize>::call_usize_microtask_queue(
                    stub_entry.base.p().raw(),
                    isolate.isolate_data_mut().isolate_root(),
                    params.microtask_queue.raw(),
                ),
            )
        }
    };
    // Update the pending exception flag and return the value.
    let has_exception = is_exception_hole_object(value);
    if has_exception {
        isolate.report_pending_messages(matches!(params.message_handling, MessageHandling::Report));
        return MaybeHandle::new();
    } else {
        isolate.clear_pending_message();
    }
    MaybeHandle::from_handle_2(Handle::<Object>::with_object_object(value, isolate))
}
