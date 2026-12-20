// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-api.cc
// What libv8.so has in another form than src/builtins/builtins_api.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

impl Builtins {
    pub unsafe fn invoke_api_function(
        isolate: *mut Isolate,
        is_construct: bool,
        function: DirectHandle<FunctionTemplateInfo>,
        mut receiver: DirectHandle<Object>,
        args: ConstVector<DirectHandle<Object>>,
        new_target: DirectHandle<HeapObject>,
        overrider_side_effect_type: SideEffectType,
    ) -> MaybeHandle<Object> {
        if !is_construct
            || (FunctionTemplateInfo::has_callback::<Isolate>(function.arrow().arrow().arrow(), isolate)
                && FunctionTemplateInfo::has_side_effects(function.arrow().arrow().arrow())
                && !matches!(overrider_side_effect_type, SideEffectType::HasNoSideEffect))
        {
            if !AllowJavascriptExecution::is_allowed(isolate) {
                rt::fatal!(v8_fatal, c"Invoke in DisallowJavascriptExecutionScope");
            }
            if !ThrowOnJavascriptExecution::is_allowed(isolate) {
                Isolate::throw_illegal_operation(isolate);
                return MaybeHandle::new();
            }
            if !DumpOnJavascriptExecution::is_allowed(isolate) {
                let object = V8::get_current_platform();
                ((**(object as *const *const PlatformVtable)).dump_without_crashing)(object);
                if is_construct {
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
        }
        // Do proper receiver conversion for non-strict mode api functions.
        if !is_construct && !is_js_receiver(receiver.deref_object()) {
            if !Object::convert_receiver(isolate, receiver).to_object(&raw mut receiver) {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // We assume that all lazy accessor pairs have been instantiated when setting
        // a break point on any API function.
        if is_construct {
            return handle_api_call_helper_is_construct_object(
                isolate,
                new_target,
                function,
                receiver,
                &raw const args,
            );
        }
        handle_api_call_helper_no_is_construct(isolate, new_target, function, receiver, &raw const args)
    }
}
