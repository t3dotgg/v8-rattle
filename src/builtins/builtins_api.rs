// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-api.cc

use crate::include::v8_isolate;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_platform::PlatformVtable;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::api::api_arguments::FunctionCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::vector::{ConstVector, Vector, vector_of_with_size};
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::{AllowJavascriptExecution, DumpOnJavascriptExecution, ThrowOnJavascriptExecution};
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, return_exception_if_exception, return_failure_if_exception};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleObjectTemplateInfo, Handle, HandleScope, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{
    HeapObject, is_function_template_info, is_js_global_proxy_heap_object, is_js_object_heap_object, is_js_receiver,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, is_access_check_needed_heap_object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_null, is_undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedUndefinedUnionObjectTemplateInfo, TaggedUnion,
};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
use crate::src::objects::union::{Union, UnionHeapNumberBigInt};
use crate::src::roots::roots::ReadOnlyRoots;

/// Returns true if the function can legally be called with this receiver,
/// otherwise false.
/// TODO(ishell): CallOptimization duplicates this logic, merge.
pub unsafe fn is_compatible_receiver(
    isolate: *mut Isolate,
    info: Tagged<FunctionTemplateInfo>,
    receiver: Tagged<JSReceiver>,
) -> bool {
    let recv_type = TaggedObject::from_tagged_impl(FunctionTemplateInfo::signature(info.arrow()).base.base);
    // No signature, so function can be called with any receiver.
    if !is_function_template_info(recv_type) {
        return true;
    }
    // A Proxy or Wasm object cannot have been created from the signature
    // template.
    if !is_js_object_heap_object(receiver.base) {
        return false;
    }
    let js_obj_receiver = cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(receiver);
    let signature = cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(recv_type);
    // Check the receiver.
    if FunctionTemplateInfo::is_template_for(signature.arrow(), js_obj_receiver) {
        return true;
    }
    // The JSGlobalProxy might have a hidden prototype.
    if is_js_global_proxy_heap_object(js_obj_receiver.base) {
        let prototype = Map::prototype(HeapObject::map(js_obj_receiver.arrow() as *const HeapObject).arrow()).base;
        if !is_null(prototype) {
            let js_obj_prototype = cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(prototype);
            if FunctionTemplateInfo::is_template_for(signature.arrow(), js_obj_prototype) {
                return true;
            }
        }
    }
    false
}

/// argv and argc are the same as those passed to FunctionCallbackInfo:
/// - argc is the number of arguments excluding the receiver
/// - argv is the array arguments. The receiver is stored at argv[-1].
pub unsafe fn handle_api_call_helper_no_is_construct(
    isolate: *mut Isolate,
    new_target: DirectHandle<HeapObject>,
    fun_data: DirectHandle<FunctionTemplateInfo>,
    receiver: DirectHandle<Object>,
    args: *const ConstVector<DirectHandle<Object>>,
) -> MaybeHandle<Object> {
    let js_receiver = indirect_handle_with_isolate::<JSReceiver>(
        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(receiver),
        isolate,
    );
    if !FunctionTemplateInfo::accept_any_receiver(fun_data.arrow().arrow().arrow())
        && is_access_check_needed_heap_object(js_receiver.deref().base)
    {
        // Proxies and Wasm objects never need access checks.
        let js_object =
            DirectHandle::<JSObject>::from_handle(cast::<Handle<JSReceiver>, Handle<JSObject>, JSObject, JSReceiver>(
                js_receiver,
            ));
        if !Isolate::may_access(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
            js_object,
        ) {
            if Isolate::report_failed_access_check(isolate, js_object).is_empty() {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            unreachable!();
        }
    }
    if !is_compatible_receiver(isolate, fun_data.deref(), js_receiver.deref()) {
        // This function cannot be called with the given receiver.  Abort!
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IllegalInvocation)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    if FunctionTemplateInfo::has_callback::<Isolate>(fun_data.arrow().arrow().arrow(), isolate) {
        let raw_result: TaggedUnion<UnionHeapNumberBigInt, TaggedObject> = {
            rt::object!(
                FunctionCallbackArguments,
                custom = FunctionCallbackArguments::construct::<DirectHandle<Object>>(
                    isolate,
                    fun_data.deref(),
                    TaggedObject::from_tagged_impl(js_receiver.deref().base.base),
                    *args
                )
            );
            FunctionCallbackArguments::call_or_construct(custom, isolate, fun_data.deref(), false)
        };
        return_exception_if_exception!(isolate);
        return MaybeHandle::from_handle::<UnionHeapNumberBigInt>(handle::<
            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
            UnionHeapNumberBigInt,
        >(raw_result, isolate));
    }
    MaybeHandle::from_handle::<JSReceiver>(js_receiver)
}

pub unsafe fn handle_api_call_helper_is_construct_usize(
    isolate: *mut Isolate,
    new_target: DirectHandle<HeapObject>,
    fun_data: DirectHandle<FunctionTemplateInfo>,
    receiver: DirectHandle<Object>,
    args: *const ConstVector<usize>,
    receiver_location_on_stack: *mut usize,
) -> MaybeHandle<Object> {
    let mut js_receiver = Handle::<JSReceiver>::new();
    if is_undefined(FunctionTemplateInfo::get_instance_template(fun_data.arrow().arrow().arrow()).base) {
        let templ = ObjectTemplate::make(
            isolate as *mut v8_isolate::Isolate,
            to_api_handle::<FunctionTemplate>(DirectHandle::<Object>::from_direct_handle_function_template_info(
                fun_data,
            )),
        );
        FunctionTemplateInfo::set_instance_template(
            isolate,
            fun_data,
            DirectHandleObjectTemplateInfo::from_direct_handle_object_template_info(
                Utils::open_direct_handle_object_template(Local::<ObjectTemplate>::deref(&raw const templ)),
            ),
        );
    }
    let instance_template = DirectHandle::<ObjectTemplateInfo>::with_object(
        cast::<
            TaggedUndefinedUnionObjectTemplateInfo,
            Tagged<ObjectTemplateInfo>,
            ObjectTemplateInfo,
            Union<Undefined, ObjectTemplateInfo>,
        >(FunctionTemplateInfo::get_instance_template(fun_data.arrow().arrow().arrow())),
        isolate,
    );
    if !ApiNatives::instantiate_object(
        isolate,
        instance_template,
        cast::<DirectHandle<HeapObject>, DirectHandle<JSReceiver>, JSReceiver, HeapObject>(new_target),
    )
    .to_js_receiver(&raw mut js_receiver)
    {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // In case we get here via HandleApiConstruct, update receiver value
    // on the stack in order to make sure that the stack trace Api could
    // observe the actual value of the receiver.
    *receiver_location_on_stack = HeapObject::ptr(js_receiver.arrow().arrow() as *const HeapObject);
    if FunctionTemplateInfo::has_callback::<Isolate>(fun_data.arrow().arrow().arrow(), isolate) {
        let raw_result: TaggedUnion<UnionHeapNumberBigInt, TaggedObject> = {
            rt::object!(
                FunctionCallbackArguments,
                custom = FunctionCallbackArguments::construct_with_new_target::<usize>(
                    isolate,
                    fun_data.deref(),
                    new_target.deref_heap_object(),
                    TaggedObject::from_tagged_impl(js_receiver.deref().base.base),
                    *args
                )
            );
            FunctionCallbackArguments::call_or_construct(custom, isolate, fun_data.deref(), true)
        };
        return_exception_if_exception!(isolate);
        if is_js_receiver(raw_result.base) {
            return MaybeHandle::from_handle::<UnionHeapNumberBigInt>(handle::<
                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                UnionHeapNumberBigInt,
            >(raw_result, isolate));
        }
    }
    MaybeHandle::from_handle::<JSReceiver>(js_receiver)
}

pub unsafe fn handle_api_call_helper_is_construct_object(
    isolate: *mut Isolate,
    new_target: DirectHandle<HeapObject>,
    fun_data: DirectHandle<FunctionTemplateInfo>,
    receiver: DirectHandle<Object>,
    args: *const ConstVector<DirectHandle<Object>>,
) -> MaybeHandle<Object> {
    let mut js_receiver = Handle::<JSReceiver>::new();
    if is_undefined(FunctionTemplateInfo::get_instance_template(fun_data.arrow().arrow().arrow()).base) {
        let templ = ObjectTemplate::make(
            isolate as *mut v8_isolate::Isolate,
            to_api_handle::<FunctionTemplate>(DirectHandle::<Object>::from_direct_handle_function_template_info(
                fun_data,
            )),
        );
        FunctionTemplateInfo::set_instance_template(
            isolate,
            fun_data,
            DirectHandleObjectTemplateInfo::from_direct_handle_object_template_info(
                Utils::open_direct_handle_object_template(Local::<ObjectTemplate>::deref(&raw const templ)),
            ),
        );
    }
    let instance_template = DirectHandle::<ObjectTemplateInfo>::with_object(
        cast::<
            TaggedUndefinedUnionObjectTemplateInfo,
            Tagged<ObjectTemplateInfo>,
            ObjectTemplateInfo,
            Union<Undefined, ObjectTemplateInfo>,
        >(FunctionTemplateInfo::get_instance_template(fun_data.arrow().arrow().arrow())),
        isolate,
    );
    if !ApiNatives::instantiate_object(
        isolate,
        instance_template,
        cast::<DirectHandle<HeapObject>, DirectHandle<JSReceiver>, JSReceiver, HeapObject>(new_target),
    )
    .to_js_receiver(&raw mut js_receiver)
    {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    if FunctionTemplateInfo::has_callback::<Isolate>(fun_data.arrow().arrow().arrow(), isolate) {
        let raw_result: TaggedUnion<UnionHeapNumberBigInt, TaggedObject> = {
            rt::object!(
                FunctionCallbackArguments,
                custom = FunctionCallbackArguments::construct_with_new_target::<DirectHandle<Object>>(
                    isolate,
                    fun_data.deref(),
                    new_target.deref_heap_object(),
                    TaggedObject::from_tagged_impl(js_receiver.deref().base.base),
                    *args
                )
            );
            FunctionCallbackArguments::call_or_construct(custom, isolate, fun_data.deref(), true)
        };
        return_exception_if_exception!(isolate);
        if is_js_receiver(raw_result.base) {
            return MaybeHandle::from_handle::<UnionHeapNumberBigInt>(handle::<
                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                UnionHeapNumberBigInt,
            >(raw_result, isolate));
        }
    }
    MaybeHandle::from_handle::<JSReceiver>(js_receiver)
}

impl CppBuiltin {
    pub unsafe fn HandleApiConstruct(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_handle_api_construct(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_handle_api_construct(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    let new_target = DirectHandle::<HeapObject>::from_handle(args.new_target());
    let fun_data = DirectHandle::<FunctionTemplateInfo>::with_object(
        SharedFunctionInfo::api_func_data(JSFunction::shared(args.target().arrow().arrow()).arrow()),
        isolate,
    );
    // TODO(ishell, http://crbug.com/326505377): avoid double-copying of the
    // arguments on this path by porting this builtin to assembly and letting
    // it create the required frame structure.

    let mut result = Handle::<Object>::new();
    if !handle_api_call_helper_is_construct_usize(
        isolate,
        new_target,
        fun_data,
        receiver,
        &vector_of_with_size::<*const usize, ConstVector<usize>>(
            args.address_of_first_argument(),
            args.argc_without_receiver() as usize,
        ),
        args.address_of_receiver(),
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return result.deref_object();
}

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

/// Helper function to handle calls to non-function objects created through the
/// API. The object can be called as either a constructor (using new) or just as
/// a function (without new).
pub unsafe fn handle_api_call_as_function_or_constructor_delegate(
    isolate: *mut Isolate,
    is_construct_call: bool,
    receiver: DirectHandle<UnionHeapNumberBigInt>,
    args: ConstVector<usize>,
) -> TaggedObject {
    // Get the object called.
    let obj = cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, Tagged<JSObject>, JSObject, UnionHeapNumberBigInt>(
        receiver.deref_3(),
    );
    // Set the new target.
    let new_target: TaggedHeapObject = if is_construct_call {
        // TODO(adamk): This should be passed through in args instead of
        // being patched in here. We need to set a non-undefined value
        // for v8::FunctionCallbackInfo::is_construct_call() to get the
        // right answer.
        obj.base
    } else {
        ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base
    };
    // Get the invocation callback from the function descriptor that was
    // used to create the called object.
    let constructor = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(Map::get_constructor(
        HeapObject::map(obj.arrow() as *const HeapObject).arrow(),
    ));
    let handler = TaggedObject::from_tagged_impl(
        FunctionTemplateInfo::get_instance_call_handler(
            SharedFunctionInfo::api_func_data(JSFunction::shared(constructor.arrow()).arrow()).arrow(),
        )
        .base
        .base,
    );
    let templ = cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(handler);
    // Get the data for the call and perform the callback.
    let result: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>;
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if is_construct_call {
            rt::object!(
                FunctionCallbackArguments,
                custom = FunctionCallbackArguments::construct_with_new_target::<usize>(
                    isolate,
                    templ,
                    new_target,
                    receiver.deref_3().base,
                    args
                )
            );
            result = FunctionCallbackArguments::call_or_construct(custom, isolate, templ, is_construct_call);
        } else {
            rt::object!(
                FunctionCallbackArguments,
                custom = FunctionCallbackArguments::construct::<usize>(isolate, templ, receiver.deref_3().base, args)
            );
            result = FunctionCallbackArguments::call_or_construct(custom, isolate, templ, is_construct_call);
        }
        // Check for exceptions and return result.
        return_failure_if_exception!(isolate);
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
        builtin_impl_handle_api_call_as_function_delegate(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_handle_api_call_as_function_delegate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    Isolate::count_usage(isolate, UseCounterFeature::DocumentAllLegacyCall);
    handle_api_call_as_function_or_constructor_delegate(
        isolate,
        false,
        DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.receiver()),
        vector_of_with_size::<*mut usize, Vector<usize>>(
            args.address_of_first_argument(),
            args.argc_without_receiver() as usize,
        )
        .to_usize_vector(),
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
        builtin_impl_handle_api_call_as_constructor_delegate(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_handle_api_call_as_constructor_delegate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    Isolate::count_usage(isolate, UseCounterFeature::DocumentAllLegacyConstruct);
    handle_api_call_as_function_or_constructor_delegate(
        isolate,
        true,
        DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.receiver()),
        vector_of_with_size::<*mut usize, Vector<usize>>(
            args.address_of_first_argument(),
            args.argc_without_receiver() as usize,
        )
        .to_usize_vector(),
    )
}
