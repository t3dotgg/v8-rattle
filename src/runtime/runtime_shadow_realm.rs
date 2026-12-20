// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-shadow-realm.cc

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::src::common::globals::ArgumentsType;
use crate::src::common::message_template::message_template_from_int;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception, return_result_or_failure};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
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

pub unsafe fn runtime_shadow_realm_wrapped_function_create(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_shadow_realm_wrapped_function_create_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_shadow_realm_wrapped_function_create_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let native_context = DirectHandle::<NativeContext>::from_handle(args.at::<NativeContext>(0));
    let value = DirectHandle::<JSReceiver>::from_handle(args.at::<JSReceiver>(1));
    return_result_or_failure!(JSWrappedFunction::create(isolate, native_context, value), isolate);
}

/// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
pub unsafe fn runtime_shadow_realm_import_value(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_shadow_realm_import_value_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_shadow_realm_import_value_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let specifier = args.at::<String>(0);
    let mut inner_capability = DirectHandle::<JSPromise>::new();
    let import_options = MaybeDirectHandle::<Object>::new();
    let referrer = MaybeDirectHandle::<Script>::new();
    assign_return_failure_on_exception!(
        &raw mut inner_capability,
        Isolate::run_host_import_module_dynamically_callback(
            isolate,
            referrer,
            Handle::<Object>::from_handle::<String>(specifier),
            ModuleImportPhase::Evaluation,
            import_options
        ),
        isolate
    );
    // Check that the promise is created in the eval_context.
    TaggedObject::from_tagged_impl(inner_capability.deref().base.base)
}

pub unsafe fn runtime_shadow_realm_throw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_shadow_realm_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_shadow_realm_throw_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id_smi = args.smi_value_at(0);
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    if Isolate::is_execution_terminating(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if is_termination_exception_object(value.deref_object()) {
        return Isolate::re_throw(isolate, value.deref_object());
    }
    let message_id = message_template_from_int(message_id_smi);
    let string = Object::no_side_effects_to_string(isolate, value);
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::shadow_realm_new_type_error_copy(Isolate::factory(isolate), value, message_id, string)
                .deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}
