// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-api.cc

use crate::include::v8_local_handle::Local_ObjectTemplate;
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_object::{SideEffectType, side_effect_type};
use crate::include::v8_platform::Platform_vtable;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::src::api::api::{ToApiHandle_FunctionTemplate, Utils};
use crate::src::api::api_arguments::FunctionCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{
    VectorOf_const_usize, VectorOf_usize_usize_ptr, Vector_const_DirectHandle_Object, Vector_const_usize,
};
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::{AllowJavascriptExecution, DumpOnJavascriptExecution, ThrowOnJavascriptExecution};
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_08df, DirectHandle_FunctionTemplateInfo, DirectHandle_HeapObject, DirectHandle_JSAny,
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_ObjectTemplateInfo, HandleScope, Handle_JSReceiver, Handle_Object, handle_JSAny,
    indirect_handle_JSReceiver_Isolate_ptr,
};
use crate::src::handles::maybe_handles::MaybeHandle_Object;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    Cast_0593, Cast_JSFunction_Object_Tagged, Cast_JSObject_HeapObject_Tagged, Cast_JSObject_JSAny_Tagged,
    Cast_JSObject_JSReceiver_Handle, Cast_JSObject_JSReceiver_Tagged, Cast_JSReceiver_1f51,
    Cast_JSReceiver_Object_DirectHandle, Cast_bb8f,
};
use crate::src::objects::heap_object::{
    HeapObject, IsFunctionTemplateInfo, IsJSGlobalProxy_Tagged_HeapObject, IsJSObject_Tagged_HeapObject, IsJSReceiver,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{IsAccessCheckNeeded_Tagged_HeapObject, Object};
use crate::src::objects::oddball_predicates::{IsNull_Tagged_HeapObject, IsUndefined_Tagged_HeapObject};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{
    Tagged_FunctionTemplateInfo, Tagged_HeapObject, Tagged_JSAny, Tagged_JSReceiver, Tagged_Object,
};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::ReadOnlyRoots;

// Returns true if the function can legally be called with this receiver,
// otherwise false.
// TODO(ishell): CallOptimization duplicates this logic, merge.
pub unsafe fn IsCompatibleReceiver(
    isolate: *mut Isolate,
    info: Tagged_FunctionTemplateInfo,
    receiver: Tagged_JSReceiver,
) -> bool {
    let recv_type = Tagged_Object::new_TaggedImpl_1_usize(FunctionTemplateInfo::signature(info.op_arrow()).base.base);
    // No signature, so function can be called with any receiver.
    if !IsFunctionTemplateInfo(recv_type) {
        return true;
    }
    // A Proxy or Wasm object cannot have been created from the signature
    // template.
    if !IsJSObject_Tagged_HeapObject(receiver.base) {
        return false;
    }
    let js_obj_receiver = Cast_JSObject_JSReceiver_Tagged(receiver, SourceLocation::CurrentIfDebug());
    let signature = Cast_0593(recv_type, SourceLocation::CurrentIfDebug());
    // Check the receiver.
    if FunctionTemplateInfo::IsTemplateFor_Tagged_JSObject(signature.op_arrow(), js_obj_receiver) {
        return true;
    }
    // The JSGlobalProxy might have a hidden prototype.
    if IsJSGlobalProxy_Tagged_HeapObject(js_obj_receiver.base) {
        let prototype =
            Map::prototype(HeapObject::map(&raw const (*js_obj_receiver.op_arrow()).base.base).op_arrow()).base;
        if !IsNull_Tagged_HeapObject(prototype) {
            let js_obj_prototype = Cast_JSObject_HeapObject_Tagged(prototype, SourceLocation::CurrentIfDebug());
            if FunctionTemplateInfo::IsTemplateFor_Tagged_JSObject(signature.op_arrow(), js_obj_prototype) {
                return true;
            }
        }
    }
    false
}

// argv and argc are the same as those passed to FunctionCallbackInfo:
// - argc is the number of arguments excluding the receiver
// - argv is the array arguments. The receiver is stored at argv[-1].
pub unsafe fn HandleApiCallHelper_0_DirectHandle_Object(
    isolate: *mut Isolate,
    new_target: DirectHandle_HeapObject,
    fun_data: DirectHandle_FunctionTemplateInfo,
    receiver: DirectHandle_Object,
    args: *const Vector_const_DirectHandle_Object,
    receiver_location_on_stack: *mut usize,
) -> MaybeHandle_Object {
    let mut js_receiver = Handle_JSReceiver::new();
    js_receiver = indirect_handle_JSReceiver_Isolate_ptr(
        Cast_JSReceiver_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
        isolate,
    );
    if !FunctionTemplateInfo::accept_any_receiver(fun_data.op_arrow().op_arrow().op_arrow())
        && IsAccessCheckNeeded_Tagged_HeapObject(js_receiver.op_deref().base)
    {
        let js_object = DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            js_receiver,
            SourceLocation::CurrentIfDebug(),
        ));
        if !Isolate::MayAccess(
            isolate,
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
            js_object,
        ) {
            if Isolate::ReportFailedAccessCheck(isolate, js_object).IsEmpty() {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    if !IsCompatibleReceiver(isolate, fun_data.op_deref(), js_receiver.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kIllegalInvocation)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    if FunctionTemplateInfo::has_callback_Isolate(fun_data.op_arrow().op_arrow().op_arrow(), isolate) {
        let mut raw_result = Tagged_JSAny::new();
        {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_DirectHandle_Object(
                custom,
                isolate,
                fun_data.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(js_receiver.op_deref().base.base),
                *args,
            );
            let _custom = rt::guard(custom);
            raw_result = FunctionCallbackArguments::CallOrConstruct(custom, isolate, fun_data.op_deref(), false);
        }
        let isolate___2 = isolate;
        if Isolate::has_exception(isolate___2) {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        return MaybeHandle_Object::new_JSAny(handle_JSAny(raw_result, isolate));
    }
    MaybeHandle_Object::new_JSReceiver(js_receiver)
}

pub unsafe fn HandleApiCallHelper_1_usize(
    isolate: *mut Isolate,
    new_target: DirectHandle_HeapObject,
    fun_data: DirectHandle_FunctionTemplateInfo,
    receiver: DirectHandle_Object,
    args: *const Vector_const_usize,
    receiver_location_on_stack: *mut usize,
) -> MaybeHandle_Object {
    let mut js_receiver = Handle_JSReceiver::new();
    if IsUndefined_Tagged_HeapObject(
        FunctionTemplateInfo::GetInstanceTemplate(fun_data.op_arrow().op_arrow().op_arrow()).base,
    ) {
        let templ = ObjectTemplate::New(
            isolate as *mut crate::include::v8_isolate::Isolate,
            ToApiHandle_FunctionTemplate(DirectHandle_Object::new_FunctionTemplateInfo(fun_data)),
        );
        FunctionTemplateInfo::SetInstanceTemplate(
            isolate,
            fun_data,
            DirectHandle_08df::new_ObjectTemplateInfo(Utils::OpenDirectHandle_ObjectTemplate_ptr(
                Local_ObjectTemplate::op_deref(&raw const templ),
                false,
            )),
        );
    }
    let instance_template = DirectHandle_ObjectTemplateInfo::new_Tagged_ObjectTemplateInfo(
        Cast_bb8f(
            FunctionTemplateInfo::GetInstanceTemplate(fun_data.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if !ApiNatives::InstantiateObject(
        isolate,
        instance_template,
        Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug()),
    )
    .To_JSReceiver(&raw mut js_receiver)
    {
        return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    // In case we get here via HandleApiConstruct, update receiver value
    // on the stack in order to make sure that the stack trace Api could
    // observe the actual value of the receiver.
    *receiver_location_on_stack = HeapObject::ptr(js_receiver.op_arrow().op_arrow() as *const HeapObject);
    if FunctionTemplateInfo::has_callback_Isolate(fun_data.op_arrow().op_arrow().op_arrow(), isolate) {
        let mut raw_result = Tagged_JSAny::new();
        {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_usize_Tagged_HeapObject(
                custom,
                isolate,
                fun_data.op_deref(),
                new_target.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(js_receiver.op_deref().base.base),
                *args,
            );
            let _custom = rt::guard(custom);
            raw_result = FunctionCallbackArguments::CallOrConstruct(custom, isolate, fun_data.op_deref(), true);
        }
        let isolate__ = isolate;
        if Isolate::has_exception(isolate__) {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if IsJSReceiver(raw_result.base) {
            return MaybeHandle_Object::new_JSAny(handle_JSAny(raw_result, isolate));
        }
    }
    MaybeHandle_Object::new_JSReceiver(js_receiver)
}

pub unsafe fn HandleApiCallHelper_1_DirectHandle_Object(
    isolate: *mut Isolate,
    new_target: DirectHandle_HeapObject,
    fun_data: DirectHandle_FunctionTemplateInfo,
    receiver: DirectHandle_Object,
    args: *const Vector_const_DirectHandle_Object,
    receiver_location_on_stack: *mut usize,
) -> MaybeHandle_Object {
    let mut js_receiver = Handle_JSReceiver::new();
    if IsUndefined_Tagged_HeapObject(
        FunctionTemplateInfo::GetInstanceTemplate(fun_data.op_arrow().op_arrow().op_arrow()).base,
    ) {
        let templ = ObjectTemplate::New(
            isolate as *mut crate::include::v8_isolate::Isolate,
            ToApiHandle_FunctionTemplate(DirectHandle_Object::new_FunctionTemplateInfo(fun_data)),
        );
        FunctionTemplateInfo::SetInstanceTemplate(
            isolate,
            fun_data,
            DirectHandle_08df::new_ObjectTemplateInfo(Utils::OpenDirectHandle_ObjectTemplate_ptr(
                Local_ObjectTemplate::op_deref(&raw const templ),
                false,
            )),
        );
    }
    let instance_template = DirectHandle_ObjectTemplateInfo::new_Tagged_ObjectTemplateInfo(
        Cast_bb8f(
            FunctionTemplateInfo::GetInstanceTemplate(fun_data.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if !ApiNatives::InstantiateObject(
        isolate,
        instance_template,
        Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug()),
    )
    .To_JSReceiver(&raw mut js_receiver)
    {
        return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    if FunctionTemplateInfo::has_callback_Isolate(fun_data.op_arrow().op_arrow().op_arrow(), isolate) {
        let mut raw_result = Tagged_JSAny::new();
        {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_DirectHandle_Object_Tagged_HeapObject(
                custom,
                isolate,
                fun_data.op_deref(),
                new_target.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(js_receiver.op_deref().base.base),
                *args,
            );
            let _custom = rt::guard(custom);
            raw_result = FunctionCallbackArguments::CallOrConstruct(custom, isolate, fun_data.op_deref(), true);
        }
        let isolate__ = isolate;
        if Isolate::has_exception(isolate__) {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if IsJSReceiver(raw_result.base) {
            return MaybeHandle_Object::new_JSAny(handle_JSAny(raw_result, isolate));
        }
    }
    MaybeHandle_Object::new_JSReceiver(js_receiver)
}

impl CppBuiltin {
    pub unsafe fn HandleApiConstruct(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_HandleApiConstruct(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_HandleApiConstruct(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    let new_target = DirectHandle_HeapObject::new_HeapObject(BuiltinArguments::new_target(&raw const args));
    let fun_data = DirectHandle_FunctionTemplateInfo::new_Tagged_FunctionTemplateInfo(
        SharedFunctionInfo::api_func_data(
            JSFunction::shared(BuiltinArguments::target(&raw const args).op_arrow().op_arrow()).op_arrow(),
        ),
        isolate,
    );
    let mut result__ = Handle_Object::new();
    let isolate__ = isolate;
    if !HandleApiCallHelper_1_usize(
        isolate,
        new_target,
        fun_data,
        receiver,
        &VectorOf_const_usize(
            BuiltinArguments::address_of_first_argument(&raw const args),
            args.argc_without_receiver() as usize,
        ),
        BuiltinArguments::address_of_receiver(&raw const args),
    )
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

impl Builtins {
    pub unsafe fn InvokeApiFunction(
        isolate: *mut Isolate,
        is_construct: bool,
        function: DirectHandle_FunctionTemplateInfo,
        mut receiver: DirectHandle_Object,
        args: Vector_const_DirectHandle_Object,
        new_target: DirectHandle_HeapObject,
        overrider_side_effect_type: SideEffectType,
    ) -> MaybeHandle_Object {
        if !is_construct
            || (FunctionTemplateInfo::has_callback_Isolate(function.op_arrow().op_arrow().op_arrow(), isolate)
                && FunctionTemplateInfo::has_side_effects(function.op_arrow().op_arrow().op_arrow())
                && overrider_side_effect_type != side_effect_type::kHasNoSideEffect)
        {
            if !AllowJavascriptExecution::IsAllowed(isolate) {
                rt::fatal!(V8_Fatal, c"Invoke in DisallowJavascriptExecutionScope");
            }
            if !ThrowOnJavascriptExecution::IsAllowed(isolate) {
                Isolate::ThrowIllegalOperation(isolate);
                return MaybeHandle_Object::new();
            }
            if !DumpOnJavascriptExecution::IsAllowed(isolate) {
                let this_1 = V8::GetCurrentPlatform();
                ((**(this_1 as *const *const Platform_vtable)).DumpWithoutCrashing)(this_1);
                if is_construct {
                    // TODO(crbug.com/576333024): Fix callers to handle empty return values
                    // without a pending exception when DumpOnJavascriptExecution disallows
                    // execution.
                    return MaybeHandle_Object::new_JSObject(Factory::NewJSObject(
                        Isolate::factory(isolate),
                        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
                        allocation_type::kYoung,
                        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                    ));
                }
                return MaybeHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
        }
        // Do proper receiver conversion for non-strict mode api functions.
        if !is_construct && !IsJSReceiver(receiver.op_deref()) {
            if !Object::ConvertReceiver(isolate, receiver).To_Object(&raw mut receiver) {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        }
        if is_construct {
            return HandleApiCallHelper_1_DirectHandle_Object(
                isolate,
                new_target,
                function,
                receiver,
                &raw const args,
                std::ptr::null_mut::<usize>(),
            );
        }
        HandleApiCallHelper_0_DirectHandle_Object(
            isolate,
            new_target,
            function,
            receiver,
            &raw const args,
            std::ptr::null_mut::<usize>(),
        )
    }
}

pub unsafe fn HandleApiCallAsFunctionOrConstructorDelegate(
    isolate: *mut Isolate,
    is_construct_call: bool,
    receiver: DirectHandle_JSAny,
    args: Vector_const_usize,
) -> Tagged_Object {
    // Get the object called.
    let obj = Cast_JSObject_JSAny_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug());
    // Set the new target.
    let mut new_target = Tagged_HeapObject::new();
    if is_construct_call {
        // TODO(adamk): This should be passed through in args instead of
        // being patched in here. We need to set a non-undefined value
        // for v8::FunctionCallbackInfo::IsConstructCall() to get the
        // right answer.
        new_target = obj.base;
    } else {
        new_target = ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base;
    }
    let constructor = Cast_JSFunction_Object_Tagged(
        Map::GetConstructor(HeapObject::map(&raw const (*obj.op_arrow()).base.base).op_arrow()),
        SourceLocation::CurrentIfDebug(),
    );
    let handler = Tagged_Object::new_TaggedImpl_1_usize(
        FunctionTemplateInfo::GetInstanceCallHandler(
            SharedFunctionInfo::api_func_data(JSFunction::shared(constructor.op_arrow()).op_arrow()).op_arrow(),
        )
        .base
        .base,
    );
    let templ = Cast_0593(handler, SourceLocation::CurrentIfDebug());
    // Get the data for the call and perform the callback.
    let mut result = Tagged_JSAny::new();
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if is_construct_call {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_usize_Tagged_HeapObject(
                custom,
                isolate,
                templ,
                new_target,
                receiver.op_deref().base,
                args,
            );
            let _custom = rt::guard(custom);
            result = FunctionCallbackArguments::CallOrConstruct(custom, isolate, templ, is_construct_call);
        } else {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_usize(custom, isolate, templ, receiver.op_deref().base, args);
            let _custom_2 = rt::guard(custom);
            result = FunctionCallbackArguments::CallOrConstruct(custom, isolate, templ, is_construct_call);
        }
        let isolate__ = isolate;
        if Isolate::has_exception(isolate__) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
    }
    result.base
}

impl CppBuiltin {
    pub unsafe fn HandleApiCallAsFunctionDelegate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_HandleApiCallAsFunctionDelegate(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_HandleApiCallAsFunctionDelegate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDocumentAllLegacyCall);
    HandleApiCallAsFunctionOrConstructorDelegate(
        isolate,
        false,
        DirectHandle_JSAny::new_JSAny(BuiltinArguments::receiver(&raw const args)),
        VectorOf_usize_usize_ptr(
            BuiltinArguments::address_of_first_argument(&raw const args),
            args.argc_without_receiver() as usize,
        )
        .to_Vector_const_usize_usize(),
    )
}

impl CppBuiltin {
    pub unsafe fn HandleApiCallAsConstructorDelegate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_HandleApiCallAsConstructorDelegate(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_HandleApiCallAsConstructorDelegate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDocumentAllLegacyConstruct);
    HandleApiCallAsFunctionOrConstructorDelegate(
        isolate,
        true,
        DirectHandle_JSAny::new_JSAny(BuiltinArguments::receiver(&raw const args)),
        VectorOf_usize_usize_ptr(
            BuiltinArguments::address_of_first_argument(&raw const args),
            args.argc_without_receiver() as usize,
        )
        .to_Vector_const_usize_usize(),
    )
}
