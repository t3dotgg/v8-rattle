// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-api.cc

use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_object::{SideEffectType, side_effect_type};
use crate::include::v8_platform::Platform_vtable;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate};
use crate::src::api::api::{ToApiHandle, Utils};
use crate::src::api::api_arguments::FunctionCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{base_VectorOf_T_usize_249_128b5, base_VectorOf_T_usize_249_a1b3f, base_Vector_d161b};
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::{AllowJavascriptExecution, DumpOnJavascriptExecution, ThrowOnJavascriptExecution};
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_08df, Handle, HandleScope, indirect_handle_Isolate_ptr,
    internal_handle_T_Isolate_ptr_72_a2e4f,
};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{
    HeapObject, IsFunctionTemplateInfo, IsJSGlobalProxy_Tagged_HeapObject, IsJSObject_Tagged_HeapObject, IsJSReceiver,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{IsAccessCheckNeeded_Tagged_HeapObject, Object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsNull_Tagged_HeapObject, IsUndefined_Tagged_HeapObject};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;

/// Returns true if the function can legally be called with this receiver,
/// otherwise false.
/// TODO(ishell): CallOptimization duplicates this logic, merge.
pub unsafe fn IsCompatibleReceiver(
    isolate: *mut Isolate,
    info: internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject>,
    receiver: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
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
    let js_obj_receiver =
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(receiver, SourceLocation::CurrentIfDebug());
    let signature = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
        recv_type,
        SourceLocation::CurrentIfDebug(),
    );
    // Check the receiver.
    if FunctionTemplateInfo::IsTemplateFor_Tagged_JSObject(signature.op_arrow(), js_obj_receiver) {
        return true;
    }
    // The JSGlobalProxy might have a hidden prototype.
    if IsJSGlobalProxy_Tagged_HeapObject(js_obj_receiver.base) {
        let prototype =
            Map::prototype(HeapObject::map(js_obj_receiver.op_arrow() as *const HeapObject).op_arrow()).base;
        if !IsNull_Tagged_HeapObject(prototype) {
            let js_obj_prototype = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(
                prototype,
                SourceLocation::CurrentIfDebug(),
            );
            if FunctionTemplateInfo::IsTemplateFor_Tagged_JSObject(signature.op_arrow(), js_obj_prototype) {
                return true;
            }
        }
    }
    false
}

/// argv and argc are the same as those passed to FunctionCallbackInfo:
/// - argc is the number of arguments excluding the receiver
/// - argv is the array arguments. The receiver is stored at argv[-1].
pub unsafe fn HandleApiCallHelper_0_DirectHandle_Object(
    isolate: *mut Isolate,
    new_target: DirectHandle<HeapObject>,
    fun_data: DirectHandle<FunctionTemplateInfo>,
    receiver: DirectHandle<Object>,
    args: *const base_Vector_d161b<DirectHandle<Object>>,
    receiver_location_on_stack: *mut usize,
) -> MaybeHandle<Object> {
    let js_receiver = indirect_handle_Isolate_ptr::<JSReceiver>(
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(receiver, SourceLocation::CurrentIfDebug()),
        isolate,
    );
    if !FunctionTemplateInfo::accept_any_receiver(fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        && IsAccessCheckNeeded_Tagged_HeapObject(js_receiver.internal_op_deref_const_a21ff().base)
    {
        // Proxies and Wasm objects never need access checks.
        let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSReceiver,
            JSObject,
        >(
            js_receiver,
            SourceLocation::CurrentIfDebug(),
        ));
        if !Isolate::MayAccess(
            isolate,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
            js_object,
        ) {
            if Isolate::ReportFailedAccessCheck(isolate, js_object).IsEmpty() {
                return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    if !IsCompatibleReceiver(
        isolate,
        fun_data.internal_op_deref_const_6bcd5(),
        js_receiver.internal_op_deref_const_a21ff(),
    ) {
        // This function cannot be called with the given receiver.  Abort!
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kIllegalInvocation)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    if FunctionTemplateInfo::has_callback::<Isolate>(
        fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
    ) {
        let raw_result: internal_Tagged_351e1<JSAny, Tagged_Object> = {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_DirectHandle_Object(
                custom,
                isolate,
                fun_data.internal_op_deref_const_6bcd5(),
                Tagged_Object::new_TaggedImpl_1_usize(js_receiver.internal_op_deref_const_a21ff().base.base),
                *args,
            );
            let _custom = rt::guard(custom);
            FunctionCallbackArguments::CallOrConstruct(custom, isolate, fun_data.internal_op_deref_const_6bcd5(), false)
        };
        let isolate_3 = isolate;
        if Isolate::has_exception(isolate_3) {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        return MaybeHandle::<Object>::new_T_39::<JSAny>(internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
            raw_result, isolate,
        ));
    }
    MaybeHandle::<Object>::new_T_39::<JSReceiver>(js_receiver)
}

pub unsafe fn HandleApiCallHelper_1_usize(
    isolate: *mut Isolate,
    new_target: DirectHandle<HeapObject>,
    fun_data: DirectHandle<FunctionTemplateInfo>,
    receiver: DirectHandle<Object>,
    args: *const base_Vector_d161b<usize>,
    receiver_location_on_stack: *mut usize,
) -> MaybeHandle<Object> {
    let mut js_receiver = Handle::<JSReceiver>::new();
    if IsUndefined_Tagged_HeapObject(
        FunctionTemplateInfo::GetInstanceTemplate(fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
    ) {
        let templ = ObjectTemplate::New(
            isolate as *mut crate::include::v8_isolate::Isolate,
            ToApiHandle::<FunctionTemplate>(DirectHandle::<Object>::new_T_669::<FunctionTemplateInfo>(fun_data)),
        );
        FunctionTemplateInfo::SetInstanceTemplate(
            isolate,
            fun_data,
            DirectHandle_08df::new_T_669::<ObjectTemplateInfo>(Utils::OpenDirectHandle_ObjectTemplate_ptr(
                Local::<ObjectTemplate>::op_deref(&raw const templ),
                false,
            )),
        );
    }
    let instance_template = DirectHandle::<ObjectTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_31341::<
            internal_Union_e13b5<Undefined, ObjectTemplateInfo>,
            ObjectTemplateInfo,
        >(
            FunctionTemplateInfo::GetInstanceTemplate(fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if !ApiNatives::InstantiateObject(
        isolate,
        instance_template,
        internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
            new_target,
            SourceLocation::CurrentIfDebug(),
        ),
    )
    .internal_To_T_const_80_6436d::<JSReceiver>(&raw mut js_receiver)
    {
        return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    // In case we get here via HandleApiConstruct, update receiver value
    // on the stack in order to make sure that the stack trace Api could
    // observe the actual value of the receiver.
    *receiver_location_on_stack =
        HeapObject::ptr(js_receiver.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
    if FunctionTemplateInfo::has_callback::<Isolate>(
        fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
    ) {
        let raw_result: internal_Tagged_351e1<JSAny, Tagged_Object> = {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_usize_Tagged_HeapObject(
                custom,
                isolate,
                fun_data.internal_op_deref_const_6bcd5(),
                new_target.internal_op_deref_const_e170f(),
                Tagged_Object::new_TaggedImpl_1_usize(js_receiver.internal_op_deref_const_a21ff().base.base),
                *args,
            );
            let _custom = rt::guard(custom);
            FunctionCallbackArguments::CallOrConstruct(custom, isolate, fun_data.internal_op_deref_const_6bcd5(), true)
        };
        let isolate_2 = isolate;
        if Isolate::has_exception(isolate_2) {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if IsJSReceiver(raw_result.base) {
            return MaybeHandle::<Object>::new_T_39::<JSAny>(internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
                raw_result, isolate,
            ));
        }
    }
    MaybeHandle::<Object>::new_T_39::<JSReceiver>(js_receiver)
}

pub unsafe fn HandleApiCallHelper_1_DirectHandle_Object(
    isolate: *mut Isolate,
    new_target: DirectHandle<HeapObject>,
    fun_data: DirectHandle<FunctionTemplateInfo>,
    receiver: DirectHandle<Object>,
    args: *const base_Vector_d161b<DirectHandle<Object>>,
    receiver_location_on_stack: *mut usize,
) -> MaybeHandle<Object> {
    let mut js_receiver = Handle::<JSReceiver>::new();
    if IsUndefined_Tagged_HeapObject(
        FunctionTemplateInfo::GetInstanceTemplate(fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
    ) {
        let templ = ObjectTemplate::New(
            isolate as *mut crate::include::v8_isolate::Isolate,
            ToApiHandle::<FunctionTemplate>(DirectHandle::<Object>::new_T_669::<FunctionTemplateInfo>(fun_data)),
        );
        FunctionTemplateInfo::SetInstanceTemplate(
            isolate,
            fun_data,
            DirectHandle_08df::new_T_669::<ObjectTemplateInfo>(Utils::OpenDirectHandle_ObjectTemplate_ptr(
                Local::<ObjectTemplate>::op_deref(&raw const templ),
                false,
            )),
        );
    }
    let instance_template = DirectHandle::<ObjectTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_31341::<
            internal_Union_e13b5<Undefined, ObjectTemplateInfo>,
            ObjectTemplateInfo,
        >(
            FunctionTemplateInfo::GetInstanceTemplate(fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if !ApiNatives::InstantiateObject(
        isolate,
        instance_template,
        internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
            new_target,
            SourceLocation::CurrentIfDebug(),
        ),
    )
    .internal_To_T_const_80_6436d::<JSReceiver>(&raw mut js_receiver)
    {
        return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    if FunctionTemplateInfo::has_callback::<Isolate>(
        fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
    ) {
        let raw_result: internal_Tagged_351e1<JSAny, Tagged_Object> = {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_DirectHandle_Object_Tagged_HeapObject(
                custom,
                isolate,
                fun_data.internal_op_deref_const_6bcd5(),
                new_target.internal_op_deref_const_e170f(),
                Tagged_Object::new_TaggedImpl_1_usize(js_receiver.internal_op_deref_const_a21ff().base.base),
                *args,
            );
            let _custom = rt::guard(custom);
            FunctionCallbackArguments::CallOrConstruct(custom, isolate, fun_data.internal_op_deref_const_6bcd5(), true)
        };
        let isolate_2 = isolate;
        if Isolate::has_exception(isolate_2) {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if IsJSReceiver(raw_result.base) {
            return MaybeHandle::<Object>::new_T_39::<JSAny>(internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
                raw_result, isolate,
            ));
        }
    }
    MaybeHandle::<Object>::new_T_39::<JSReceiver>(js_receiver)
}

impl CppBuiltin {
    pub unsafe fn HandleApiConstruct(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_HandleApiConstruct(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_HandleApiConstruct(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    let new_target = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.new_target());
    let fun_data = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
        SharedFunctionInfo::api_func_data(
            JSFunction::shared(args.target().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ),
        isolate,
    );
    // TODO(ishell, http://crbug.com/326505377): avoid double-copying of the
    // arguments on this path by porting this builtin to assembly and letting
    // it create the required frame structure.

    let mut result = Handle::<Object>::new();
    let isolate_2 = isolate;
    if !HandleApiCallHelper_1_usize(
        isolate,
        new_target,
        fun_data,
        receiver,
        &base_VectorOf_T_usize_249_128b5::<usize>(
            args.address_of_first_argument(),
            args.argc_without_receiver() as usize,
        ),
        args.address_of_receiver(),
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_2e33d()
}

impl Builtins {
    pub unsafe fn InvokeApiFunction(
        isolate: *mut Isolate,
        is_construct: bool,
        function: DirectHandle<FunctionTemplateInfo>,
        mut receiver: DirectHandle<Object>,
        args: base_Vector_d161b<DirectHandle<Object>>,
        new_target: DirectHandle<HeapObject>,
        overrider_side_effect_type: SideEffectType,
    ) -> MaybeHandle<Object> {
        if !is_construct
            || (FunctionTemplateInfo::has_callback::<Isolate>(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
            ) && FunctionTemplateInfo::has_side_effects(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ) && overrider_side_effect_type != side_effect_type::kHasNoSideEffect)
        {
            if !AllowJavascriptExecution::IsAllowed(isolate) {
                rt::fatal!(V8_Fatal, c"Invoke in DisallowJavascriptExecutionScope");
            }
            if !ThrowOnJavascriptExecution::IsAllowed(isolate) {
                Isolate::ThrowIllegalOperation(isolate);
                return MaybeHandle::<Object>::new();
            }
            if !DumpOnJavascriptExecution::IsAllowed(isolate) {
                let this_1 = V8::GetCurrentPlatform();
                ((**(this_1 as *const *const Platform_vtable)).DumpWithoutCrashing)(this_1);
                if is_construct {
                    // TODO(crbug.com/576333024): Fix callers to handle empty return values
                    // without a pending exception when DumpOnJavascriptExecution disallows
                    // execution.
                    return MaybeHandle::<Object>::new_T_39::<JSObject>(Factory::NewJSObject(
                        Isolate::factory(isolate),
                        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
                        allocation_type::kYoung,
                        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                    ));
                }
                return MaybeHandle::<Object>::new_T_39::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
        }
        // Do proper receiver conversion for non-strict mode api functions.
        if !is_construct && !IsJSReceiver(receiver.internal_op_deref_const_1a7e3()) {
            if !Object::ConvertReceiver(isolate, receiver).internal_To_T_const_289_76f8d::<Object>(&raw mut receiver) {
                return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        }
        // We assume that all lazy accessor pairs have been instantiated when setting
        // a break point on any API function.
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

/// Helper function to handle calls to non-function objects created through the
/// API. The object can be called as either a constructor (using new) or just as
/// a function (without new).
pub unsafe fn HandleApiCallAsFunctionOrConstructorDelegate(
    isolate: *mut Isolate,
    is_construct_call: bool,
    receiver: DirectHandle<JSAny>,
    args: base_Vector_d161b<usize>,
) -> Tagged_Object {
    // Get the object called.
    let obj = internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
        receiver.internal_op_deref_const_8c205(),
        SourceLocation::CurrentIfDebug(),
    );
    // Set the new target.
    let new_target: Tagged_HeapObject = if is_construct_call {
        // TODO(adamk): This should be passed through in args instead of
        // being patched in here. We need to set a non-undefined value
        // for v8::FunctionCallbackInfo::IsConstructCall() to get the
        // right answer.
        obj.base
    } else {
        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base
    };
    // Get the invocation callback from the function descriptor that was
    // used to create the called object.
    let constructor = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
        Map::GetConstructor(HeapObject::map(obj.op_arrow() as *const HeapObject).op_arrow()),
        SourceLocation::CurrentIfDebug(),
    );
    let handler = Tagged_Object::new_TaggedImpl_1_usize(
        FunctionTemplateInfo::GetInstanceCallHandler(
            SharedFunctionInfo::api_func_data(JSFunction::shared(constructor.op_arrow()).op_arrow()).op_arrow(),
        )
        .base
        .base,
    );
    let templ = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
        handler,
        SourceLocation::CurrentIfDebug(),
    );
    // Get the data for the call and perform the callback.
    let result: internal_Tagged_351e1<JSAny, Tagged_Object>;
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if is_construct_call {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_usize_Tagged_HeapObject(
                custom,
                isolate,
                templ,
                new_target,
                receiver.internal_op_deref_const_8c205().base,
                args,
            );
            let _custom = rt::guard(custom);
            result = FunctionCallbackArguments::CallOrConstruct(custom, isolate, templ, is_construct_call);
        } else {
            rt::local!(custom, FunctionCallbackArguments);
            FunctionCallbackArguments::ctor_usize(
                custom,
                isolate,
                templ,
                receiver.internal_op_deref_const_8c205().base,
                args,
            );
            let _custom_2 = rt::guard(custom);
            result = FunctionCallbackArguments::CallOrConstruct(custom, isolate, templ, is_construct_call);
        }
        // Check for exceptions and return result.
        let isolate_2 = isolate;
        if Isolate::has_exception(isolate_2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
    }
    result.base
}

impl CppBuiltin {
    /// Handle calls to non-function objects created through the API. This delegate
    /// function is used when the call is a normal function call.
    pub unsafe fn HandleApiCallAsFunctionDelegate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // Handle calls to non-function objects created through the API. This delegate
        // function is used when the call is a normal function call.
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
        DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.receiver()),
        base_VectorOf_T_usize_249_a1b3f::<usize>(
            args.address_of_first_argument(),
            args.argc_without_receiver() as usize,
        )
        .to_Vector_const_usize_usize(),
    )
}

impl CppBuiltin {
    /// Handle calls to non-function objects created through the API. This delegate
    /// function is used when the call is a construct call.
    pub unsafe fn HandleApiCallAsConstructorDelegate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // Handle calls to non-function objects created through the API. This delegate
        // function is used when the call is a construct call.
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
        DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.receiver()),
        base_VectorOf_T_usize_249_a1b3f::<usize>(
            args.address_of_first_argument(),
            args.argc_without_receiver() as usize,
        )
        .to_Vector_const_usize_usize(),
    )
}
