// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-shadow-realm.cc

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::src::common::message_template::message_template_from_int;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, return_result_or_failure, throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_function::JSWrappedFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_termination_exception_object;
use crate::src::objects::script::Script;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_shadow_realm_wrapped_function_create(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_shadow_realm_wrapped_function_create_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_shadow_realm_wrapped_function_create_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let native_context =
        <DirectHandle<NativeContext>>::from_handle(args.at::<NativeContext, Handle_2<NativeContext>>(0));
    let value = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(1));
    return_result_or_failure!(isolate, JSWrappedFunction::create(isolate, native_context, value));
}

/// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
pub unsafe fn runtime_shadow_realm_import_value(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_shadow_realm_import_value_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_shadow_realm_import_value_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let specifier = args.at::<String, Handle_2<String>>(0);
    let mut inner_capability = <DirectHandle<JSPromise>>::new();
    let import_options = MaybeDirectHandle::<Object>::new();
    let referrer = MaybeDirectHandle::<Script>::new();
    assign_return_failure_on_exception!(
        isolate,
        inner_capability.p(),
        isolate.run_host_import_module_dynamically_callback(
            referrer,
            Handle::from_handle(specifier),
            ModuleImportPhase::Evaluation,
            import_options
        )
    );
    // Check that the promise is created in the eval_context.
    // DCHECK_EQ(inner_capability->get_creation_context().value(), isolate->raw_native_context());
    TaggedObject::from_tagged_impl(inner_capability.deref().base.base)
}

pub unsafe fn runtime_shadow_realm_throw(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_shadow_realm_throw_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_shadow_realm_throw_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id_smi = args.smi_value_at(0);
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    if isolate.is_execution_terminating() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if is_termination_exception_object(value.deref_object()) {
        return isolate.re_throw(value.deref_object());
    }
    let message_id = message_template_from_int(message_id_smi);
    let string = Object::no_side_effects_to_string(isolate, value);
    throw_new_error_return_failure!(isolate, shadow_realm_new_type_error_copy(value, message_id, string));
}
