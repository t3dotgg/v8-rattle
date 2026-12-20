// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-shadow-realm.cc

use crate::include::v8_callbacks::module_import_phase;
use crate::src::common::message_template::MessageTemplateFromInt;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSPromise, DirectHandle_JSReceiver, DirectHandle_NativeContext, DirectHandle_Object, HandleScope,
    Handle_Object,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeDirectHandle_Script};
use crate::src::heap::factory::Factory;
use crate::src::objects::js_function::JSWrappedFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsTerminationException;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_ShadowRealmWrappedFunctionCreate(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ShadowRealmWrappedFunctionCreate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShadowRealmWrappedFunctionCreate(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let native_context =
        DirectHandle_NativeContext::new_NativeContext(RuntimeArguments::at_NativeContext(&raw const args, 0));
    let value = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 1));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !JSWrappedFunction::Create(isolate, native_context, value).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_ShadowRealmImportValue(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ShadowRealmImportValue(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShadowRealmImportValue(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let specifier = RuntimeArguments::at_String_(&raw const args, 0);
    let mut inner_capability = DirectHandle_JSPromise::new();
    let import_options = MaybeDirectHandle_Object::new();
    let referrer = MaybeDirectHandle_Script::new();
    let isolate__ = isolate;
    if !Isolate::RunHostImportModuleDynamicallyCallback(
        isolate,
        referrer,
        Handle_Object::new_String_(specifier),
        module_import_phase::kEvaluation,
        import_options,
    )
    .To_JSPromise(&raw mut inner_capability)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(inner_capability.op_deref().base.base)
}

pub unsafe fn Runtime_ShadowRealmThrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ShadowRealmThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShadowRealmThrow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id_smi = RuntimeArguments::smi_value_at(&raw const args, 0);
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    if Isolate::is_execution_terminating(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if IsTerminationException(value.op_deref()) {
        return Isolate::ReThrow(isolate, value.op_deref());
    }
    let message_id = MessageTemplateFromInt(message_id_smi);
    let string = Object::NoSideEffectsToString(isolate, value);
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::ShadowRealmNewTypeErrorCopy_DirectHandle_String_(
                Isolate::factory(isolate__),
                value,
                message_id,
                string,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}
