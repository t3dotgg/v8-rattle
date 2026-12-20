// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-shadow-realm.cc

use crate::include::v8_callbacks::module_import_phase;
use crate::src::common::message_template::MessageTemplateFromInt;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_function::JSWrappedFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsTerminationException;
use crate::src::objects::script::Script;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_ShadowRealmWrappedFunctionCreate(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ShadowRealmWrappedFunctionCreate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShadowRealmWrappedFunctionCreate(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(args.at::<NativeContext>(0));
    let value = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(1));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !JSWrappedFunction::Create(isolate, native_context, value).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
pub unsafe fn Runtime_ShadowRealmImportValue(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ShadowRealmImportValue(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShadowRealmImportValue(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let specifier = args.at::<String_>(0);
    let mut inner_capability = DirectHandle::<JSPromise>::new();
    let import_options = MaybeDirectHandle::<Object>::new();
    let referrer = MaybeDirectHandle::<Script>::new();
    let isolate_2 = isolate;
    if !Isolate::RunHostImportModuleDynamicallyCallback(
        isolate,
        referrer,
        Handle::<Object>::new_T_172::<String_>(specifier),
        module_import_phase::kEvaluation,
        import_options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut inner_capability)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // Check that the promise is created in the eval_context.
    Tagged_Object::new_TaggedImpl_1_usize(inner_capability.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_ShadowRealmThrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ShadowRealmThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShadowRealmThrow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id_smi = args.smi_value_at(0);
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    if Isolate::is_execution_terminating(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if IsTerminationException(value.internal_op_deref_const_1a7e3()) {
        return Isolate::ReThrow(isolate, value.internal_op_deref_const_1a7e3());
    }
    let message_id = MessageTemplateFromInt(message_id_smi);
    let string = Object::NoSideEffectsToString(isolate, value);
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::ShadowRealmNewTypeErrorCopy_DirectHandle_String_(
                Isolate::factory(isolate_2),
                value,
                message_id,
                string,
            )
            .internal_op_deref_const_6bcd5()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}
