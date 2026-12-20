// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/execution.cc, src/execution/execution.h
// What libv8.so has in another form than src/execution/execution.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

pub unsafe fn invoke(isolate: *mut Isolate, params: *const InvokeParams) -> MaybeHandle<Object> {
    // Runtime code must be able to get the "current" isolate from TLS, and this
    // must equal the isolate we execute in.
    // If we have PKU support for Wasm, ensure that code is currently write
    // protected for this thread.
    // api callbacks can be called directly, unless we want to take the detour
    // through JS to set up a frame for break-at-entry.
    if is_js_function((*params).target.deref_object()) {
        let function = cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>((*params).target);
        if (!(*params).is_construct || is_constructor_heap_object(function.deref().base))
            && SharedFunctionInfo::is_api_function(JSFunction::shared(function.arrow().arrow().arrow()).arrow())
            && !SharedFunctionInfo::break_at_entry(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                isolate,
            )
        {
            rt::object!(
                save = SaveAndSwitchContext::construct(isolate, JSFunction::context(function.arrow().arrow().arrow()))
            );
            let receiver: DirectHandle<Object> = if (*params).is_construct {
                DirectHandle::<Object>::from_handle_tdz_hole(FactoryBase::<Factory>::tdz_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            } else {
                (*params).receiver
            };
            let fun_data = DirectHandle::<FunctionTemplateInfo>::with_object(
                SharedFunctionInfo::api_func_data(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
                isolate,
            );
            let value = Builtins::invoke_api_function(
                isolate,
                (*params).is_construct,
                fun_data,
                receiver,
                (*params).args,
                cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>((*params).new_target),
                (*params).overrider_side_effect_type,
            );
            let has_exception = value.base.is_null();
            if has_exception {
                Isolate::report_pending_messages(
                    isolate,
                    matches!((*params).message_handling, MessageHandling::Report),
                );
                return MaybeHandle::new();
            } else {
                Isolate::clear_pending_message(isolate);
            }
            return value;
        }
        // Set up a ScriptContext when running scripts that need it.
        if SharedFunctionInfo::needs_script_context(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
            let mut context = DirectHandle::<Context>::new();
            let host_defined_options = InvokeParams::get_and_reset_host_defined_options(params as *mut InvokeParams);
            if !new_script_context(isolate, function, host_defined_options).to_handle(&raw mut context) {
                Isolate::report_pending_messages(
                    isolate,
                    matches!((*params).message_handling, MessageHandling::Report),
                );
                return MaybeHandle::new();
            }
            // We mutate the context if we allocate a script context. This is
            // guaranteed to only happen once in a native context since scripts will
            // always produce name clashes with themselves.
            JSFunction::set_context(
                function.arrow().arrow().arrow(),
                context.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
    // Entering JavaScript.
    let _state = rt::scoped(VMState::<{ StateTag::JS as u16 }>::new(isolate));
    if !AllowJavascriptExecution::is_allowed(isolate) {
        rt::fatal!(v8_fatal, c"Invoke in DisallowJavascriptExecutionScope");
    }
    if !ThrowOnJavascriptExecution::is_allowed(isolate) {
        Isolate::throw_illegal_operation(isolate);
        Isolate::report_pending_messages(isolate, matches!((*params).message_handling, MessageHandling::Report));
        return MaybeHandle::new();
    }
    if !DumpOnJavascriptExecution::is_allowed(isolate) {
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).dump_without_crashing)(object);
        if (*params).is_construct {
            // TODO(crbug.com/576333024): Fix callers to handle empty return values
            // without a pending exception when DumpOnJavascriptExecution disallows
            // execution.
            return MaybeHandle::from_handle::<JSObject>(Factory::new_js_object(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        return MaybeHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    Isolate::increment_javascript_execution_counter(isolate);
    if matches!((*params).execution_target, ExecutionTarget::Callable) {
        let mut context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
        if !is_undefined_object(Context::script_execution_callback(context.arrow().arrow().arrow() as *const Context)) {
            let callback = to_c_data(
                isolate,
                Context::script_execution_callback(context.arrow().arrow().arrow() as *const Context),
            );
            let api_isolate = isolate as *mut v8_isolate::Isolate;
            let api_context = Utils::to_local_native_context(context);
            rt::known(callback)(api_isolate, rt::same_bytes(api_context));
            // TODO(http://crbug.com/486958027): temporary measure for figuring out
            // who tries to throw exceptions in C++ microtasks.
            let maybe_microtask = TaggedObject::from_tagged_impl(
                Factory::current_microtask(Isolate::factory(isolate)).deref_heap_object().base,
            );
            if is_callback_task(maybe_microtask) {
                let mut maybe_microtask_map = <Tagged<Map>>::new();
                if is_heap_object(maybe_microtask) {
                    maybe_microtask_map = HeapObject::map(
                        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(maybe_microtask).arrow(),
                    );
                }
                Isolate::push_stack_trace_and_continue(
                    isolate,
                    (*params).target.deref_object().base.ptr() as *mut rt::c_void,
                    maybe_microtask.base.ptr() as *mut rt::c_void,
                    maybe_microtask_map.base.base.ptr() as *mut rt::c_void,
                    rt::fn_address(callback) as *mut rt::c_void,
                    std::ptr::null_mut::<rt::c_void>(),
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
            // Always throw an exception to abort execution, if callback exists.
            Isolate::throw_illegal_operation(isolate);
            return MaybeHandle::new();
        }
    }
    // Placeholder for return value.
    let code = js_entry(isolate, (*params).execution_target, (*params).is_construct);
    let value: TaggedObject = {
        // Save and restore context around invocation.
        rt::object!(save = SaveContext::construct(isolate));
        if V8_FLAGS.clear_exceptions_on_js_entry.to_bool() {
            Isolate::clear_exception(isolate);
        }
        if matches!((*params).execution_target, ExecutionTarget::Callable) {
            // clang-format off
            // {new_target}, {target}, {receiver}, return value: tagged pointers
            // {argv}: pointer to array of tagged pointers
            // clang-format on
            let mut stub_entry = GeneratedCodeFn_3::new(GeneratedCodeUsizeUsizeUsize::from_address_usize_usize_usize(
                isolate,
                Code::instruction_start(code.arrow().arrow().arrow()),
            ));
            let orig_func = (*params).new_target.deref_object().base.ptr();
            let func = (*params).target.deref_object().base.ptr();
            let recv = (*params).receiver.deref_object().base.ptr();
            let argc = (*params).args.size() as i32;
            let argv = (*params).args.data() as *mut *mut usize;
            // Block the allocation of handles without explicit handle scopes.
            TaggedObject::with_o(GeneratedCodeUsizeUsizeUsize::call_usize_usize_usize(
                &raw mut stub_entry.base,
                IsolateData::isolate_root(Isolate::isolate_data_mut(isolate)),
                orig_func,
                func,
                recv,
                js_parameter_count(argc) as isize,
                argv,
            ))
        } else {
            // clang-format off
            // return value: tagged pointers
            // {microtask_queue}: pointer to a C++ object
            // clang-format on
            let mut stub_entry = GeneratedCodeFn::<unsafe fn(usize, *mut MicrotaskQueue) -> usize>::new(GeneratedCode::<unsafe fn(usize, *mut MicrotaskQueue) -> usize>::from_address_usize_usize_microtask_queue(isolate, Code::instruction_start(code.arrow().arrow().arrow())));
            // Block the allocation of handles without explicit handle scopes.
            TaggedObject::with_o(
                GeneratedCode::<unsafe fn(usize, *mut MicrotaskQueue) -> usize>::call_usize_microtask_queue(
                    &raw mut stub_entry.base,
                    IsolateData::isolate_root(Isolate::isolate_data_mut(isolate)),
                    (*params).microtask_queue,
                ),
            )
        }
    };
    // Update the pending exception flag and return the value.
    let has_exception = is_exception_hole_object(value);
    if has_exception {
        Isolate::report_pending_messages(isolate, matches!((*params).message_handling, MessageHandling::Report));
        return MaybeHandle::new();
    } else {
        Isolate::clear_pending_message(isolate);
    }
    MaybeHandle::from_handle::<Object>(Handle::<Object>::with_object_object(value, isolate))
}
