// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-api.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_template::ObjectTemplate;
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::api::api_arguments::FunctionCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::{AllowJavascriptExecution, DumpOnJavascriptExecution, ThrowOnJavascriptExecution};
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_on_exception, return_exception_if_exception, return_failure_if_exception,
    return_on_exception_2, return_result_or_failure_5, throw_new_error_2,
};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleUndefinedUnionObjectTemplateInfo, Handle, HandleScope, Handle_2, handle,
    indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::init::v8::V8;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    HeapObject, is_function_template_info, is_js_global_proxy_heap_object, is_js_object_heap_object, is_js_receiver,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::{Object, is_access_check_needed_heap_object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_null, is_undefined};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
use crate::src::objects::union::{JSAny, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object, src::objects::oddball_predicates::is_undefined_object};

/// Returns true if the function can legally be called with this receiver,
/// otherwise false.
/// TODO(ishell): CallOptimization duplicates this logic, merge.
pub unsafe fn is_compatible_receiver(
    isolate: Ptr<Isolate>,
    info: Tagged<FunctionTemplateInfo>,
    receiver: Tagged<JSReceiver>,
) -> bool {
    let recv_type = TaggedObject::from_tagged_impl(info.signature().base.base);
    // No signature, so function can be called with any receiver.
    if !is_function_template_info(recv_type) {
        return true;
    }
    // A Proxy or Wasm object cannot have been created from the signature
    // template.
    if !is_js_object_heap_object(receiver.base) {
        return false;
    }
    let js_obj_receiver = cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(receiver);
    let signature = cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(recv_type);
    // Check the receiver.
    if signature.is_template_for(js_obj_receiver) {
        return true;
    }
    // The JSGlobalProxy might have a hidden prototype.
    if is_js_global_proxy_heap_object(js_obj_receiver.base) {
        let prototype = js_obj_receiver.map().prototype().base;
        if !is_null(prototype) {
            let js_obj_prototype = cast::<JSObject, HeapObject, _, Tagged<JSObject>>(prototype);
            if signature.is_template_for(js_obj_prototype) {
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
    isolate: Ptr<Isolate>,
    new_target: DirectHandle<HeapObject>,
    fun_data: DirectHandle<FunctionTemplateInfo>,
    receiver: DirectHandle<Object, Handle<Object>>,
    args: Ptr<Vector<DirectHandle<Object, Handle<Object>>>>,
) -> MaybeHandle<Object> {
    // DCHECK(is_js_receiver(*receiver));
    let js_receiver =
        indirect_handle_with_isolate(cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(receiver), isolate);
    if !fun_data.accept_any_receiver() && is_access_check_needed_heap_object(js_receiver.deref().base) {
        // Proxies and Wasm objects never need access checks.
        // DCHECK(is_js_object(*js_receiver));
        let js_object =
            <DirectHandle<JSObject>>::from_handle(cast::<JSObject, JSReceiver, _, Handle_2<JSObject>>(js_receiver));
        if !isolate.may_access(DirectHandle::from_handle(isolate.native_context()), js_object) {
            return_on_exception_2!(isolate.report_failed_access_check(js_object));
            unreachable!();
        }
    }
    if !is_compatible_receiver(isolate, fun_data.deref(), js_receiver.deref()) {
        // This function cannot be called with the given receiver.  Abort!
        throw_new_error_2!(isolate, new_type_error(MessageTemplate::IllegalInvocation));
    }
    if fun_data.has_callback(isolate) {
        let raw_result: TaggedUnion<JSAny, TaggedObject> = {
            rt::object!(
                FunctionCallbackArguments,
                custom = FunctionCallbackArguments::construct::<DirectHandle<Object, Handle<Object>>>(
                    isolate,
                    fun_data.deref(),
                    TaggedObject::from_tagged_impl(js_receiver.deref().base.base),
                    *args
                )
            );
            custom.call_or_construct(isolate, fun_data.deref(), false)
        };
        return_exception_if_exception!(isolate);
        return MaybeHandle::<Object>::from_handle_js_any(handle(raw_result, isolate));
    }
    MaybeHandle::from_handle(js_receiver)
}

pub unsafe fn handle_api_call_helper_is_construct_usize(
    isolate: Ptr<Isolate>,
    new_target: DirectHandle<HeapObject>,
    fun_data: DirectHandle<FunctionTemplateInfo>,
    receiver: DirectHandle<Object, Handle<Object>>,
    args: Ptr<Vector<usize>>,
    receiver_location_on_stack: Ptr<usize>,
) -> MaybeHandle<Object> {
    let mut js_receiver = Handle_2::<JSReceiver>::new();
    // DCHECK(is_tdz_hole(*receiver));
    if is_undefined(fun_data.get_instance_template().base) {
        let templ = ObjectTemplate::make(
            isolate.cast(),
            to_api_handle(DirectHandle::from_direct_handle_function_template_info(fun_data)),
        );
        FunctionTemplateInfo::set_instance_template(
            isolate,
            fun_data,
            DirectHandleUndefinedUnionObjectTemplateInfo::from_direct_handle_object_template_info(
                Utils::open_direct_handle_object_template(templ.deref()),
            ),
        );
    }
    let instance_template = <DirectHandle<ObjectTemplateInfo>>::with_object(
        cast::<ObjectTemplateInfo, Union<Undefined, ObjectTemplateInfo>, _, Tagged<ObjectTemplateInfo>>(
            fun_data.get_instance_template(),
        ),
        isolate,
    );
    assign_return_on_exception!(
        js_receiver.p(),
        ApiNatives::instantiate_object(isolate, instance_template, cast::<JSReceiver, HeapObject, _, _>(new_target)),
        Handle_2<JSObject>
    );
    // In case we get here via HandleApiConstruct, update receiver value
    // on the stack in order to make sure that the stack trace Api could
    // observe the actual value of the receiver.
    *receiver_location_on_stack.m() = js_receiver.ptr();
    if fun_data.has_callback(isolate) {
        let raw_result: TaggedUnion<JSAny, TaggedObject> = {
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
            custom.call_or_construct(isolate, fun_data.deref(), true)
        };
        return_exception_if_exception!(isolate);
        if is_js_receiver(raw_result.base) {
            return MaybeHandle::<Object>::from_handle_js_any(handle(raw_result, isolate));
        }
    }
    MaybeHandle::from_handle(js_receiver)
}

pub unsafe fn handle_api_call_helper_is_construct_object(
    isolate: Ptr<Isolate>,
    new_target: DirectHandle<HeapObject>,
    fun_data: DirectHandle<FunctionTemplateInfo>,
    receiver: DirectHandle<Object, Handle<Object>>,
    args: Ptr<Vector<DirectHandle<Object, Handle<Object>>>>,
) -> MaybeHandle<Object> {
    let mut js_receiver = Handle_2::<JSReceiver>::new();
    // DCHECK(is_tdz_hole(*receiver));
    if is_undefined(fun_data.get_instance_template().base) {
        let templ = ObjectTemplate::make(
            isolate.cast(),
            to_api_handle(DirectHandle::from_direct_handle_function_template_info(fun_data)),
        );
        FunctionTemplateInfo::set_instance_template(
            isolate,
            fun_data,
            DirectHandleUndefinedUnionObjectTemplateInfo::from_direct_handle_object_template_info(
                Utils::open_direct_handle_object_template(templ.deref()),
            ),
        );
    }
    let instance_template = <DirectHandle<ObjectTemplateInfo>>::with_object(
        cast::<ObjectTemplateInfo, Union<Undefined, ObjectTemplateInfo>, _, Tagged<ObjectTemplateInfo>>(
            fun_data.get_instance_template(),
        ),
        isolate,
    );
    assign_return_on_exception!(
        js_receiver.p(),
        ApiNatives::instantiate_object(isolate, instance_template, cast::<JSReceiver, HeapObject, _, _>(new_target)),
        Handle_2<JSObject>
    );
    if fun_data.has_callback(isolate) {
        let raw_result: TaggedUnion<JSAny, TaggedObject> = {
            rt::object!(
                FunctionCallbackArguments,
                custom = FunctionCallbackArguments::construct_with_new_target::<DirectHandle<Object, Handle<Object>>>(
                    isolate,
                    fun_data.deref(),
                    new_target.deref_heap_object(),
                    TaggedObject::from_tagged_impl(js_receiver.deref().base.base),
                    *args
                )
            );
            custom.call_or_construct(isolate, fun_data.deref(), true)
        };
        return_exception_if_exception!(isolate);
        if is_js_receiver(raw_result.base) {
            return MaybeHandle::<Object>::from_handle_js_any(handle(raw_result, isolate));
        }
    }
    MaybeHandle::from_handle(js_receiver)
}

impl CppBuiltin {
    pub unsafe fn HandleApiConstruct(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_handle_api_construct(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_handle_api_construct(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(args.receiver());
    let new_target = <DirectHandle<HeapObject>>::from_handle(args.new_target());
    rt::dcheck!(!is_undefined(new_target.deref_heap_object()));
    let fun_data = <DirectHandle<FunctionTemplateInfo>>::with_object(args.target().shared().api_func_data(), isolate);
    // TODO(ishell, http://crbug.com/326505377): avoid double-copying of the
    // arguments on this path by porting this builtin to assembly and letting
    // it create the required frame structure.

    return_result_or_failure_5!(
        isolate,
        handle_api_call_helper_is_construct_usize(
            isolate,
            new_target,
            fun_data,
            receiver,
            Ptr::to(&mut vector_of_with_size(args.address_of_first_argument(), args.argc_without_receiver() as usize)),
            args.address_of_receiver()
        )
    );
}

#[cfg(not(feature = "libv8.so"))]
impl Builtins {
    pub unsafe fn invoke_api_function(
        isolate: Ptr<Isolate>,
        is_construct: bool,
        function: DirectHandle<FunctionTemplateInfo>,
        mut receiver: DirectHandle<Object, Handle<Object>>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
        new_target: DirectHandle<HeapObject>,
        overrider_side_effect_type: SideEffectType,
    ) -> MaybeHandle<Object> {
        if !is_construct
            || (function.has_callback(isolate)
                && function.has_side_effects()
                && !matches!(overrider_side_effect_type, SideEffectType::HasNoSideEffect))
        {
            if !AllowJavascriptExecution::is_allowed(isolate) {
                rt::fatal!(v8_fatal, c"Invoke in DisallowJavascriptExecutionScope");
            }
            if !ThrowOnJavascriptExecution::is_allowed(isolate) {
                isolate.throw_illegal_operation();
                return MaybeHandle::new();
            }
            if !DumpOnJavascriptExecution::is_allowed(isolate) {
                V8::get_current_platform().dyn_dump_without_crashing();
                if is_construct {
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
        }
        // Do proper receiver conversion for non-strict mode api functions.
        if !is_construct && !is_js_receiver(receiver.deref_object()) {
            if !Object::convert_receiver(isolate, receiver).to_js_receiver_object(receiver.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // We assume that all lazy accessor pairs have been instantiated when setting
        // a break point on any API function.
        // DCHECK(!Cast<FunctionTemplateInfo>(function)->break_at_entry(isolate));
        if is_construct {
            return handle_api_call_helper_is_construct_object(isolate, new_target, function, receiver, args.p());
        }
        handle_api_call_helper_no_is_construct(isolate, new_target, function, receiver, args.p())
    }
}

/// Helper function to handle calls to non-function objects created through the
/// API. The object can be called as either a constructor (using new) or just as
/// a function (without new).
pub unsafe fn handle_api_call_as_function_or_constructor_delegate(
    isolate: Ptr<Isolate>,
    is_construct_call: bool,
    receiver: DirectHandle<JSAny, Handle<JSAny>>,
    args: Vector<usize>,
) -> TaggedObject {
    // Get the object called.
    let obj = cast::<JSObject, JSAny, _, Tagged<JSObject>>(receiver.deref());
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
    // DCHECK(obj->map()->is_callable());
    let constructor = cast::<JSFunction, Object, _, Tagged<JSFunction>>(obj.map().get_constructor());
    // DCHECK(constructor->shared()->is_api_function());
    let handler =
        TaggedObject::from_tagged_impl(constructor.shared().api_func_data().get_instance_call_handler().base.base);
    rt::dcheck!(!is_undefined_object(handler));
    let templ = cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(handler);
    // DCHECK(templ->is_object_template_call_handler());
    // DCHECK(templ->has_callback(isolate));
    // Get the data for the call and perform the callback.
    let result: TaggedUnion<JSAny, TaggedObject>;
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if is_construct_call {
            rt::object!(
                FunctionCallbackArguments,
                custom = FunctionCallbackArguments::construct_with_new_target::<usize>(
                    isolate,
                    templ,
                    new_target,
                    receiver.deref().base,
                    args
                )
            );
            result = custom.call_or_construct(isolate, templ, is_construct_call);
        } else {
            rt::object!(
                FunctionCallbackArguments,
                custom = FunctionCallbackArguments::construct::<usize>(isolate, templ, receiver.deref().base, args)
            );
            result = custom.call_or_construct(isolate, templ, is_construct_call);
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // Handle calls to non-function objects created through the API. This delegate
        // function is used when the call is a normal function call.
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_handle_api_call_as_function_delegate(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_handle_api_call_as_function_delegate(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    isolate.count_usage(UseCounterFeature::DocumentAllLegacyCall);
    handle_api_call_as_function_or_constructor_delegate(
        isolate,
        false,
        DirectHandle::from_handle(args.receiver()),
        vector_of_with_size(args.address_of_first_argument(), args.argc_without_receiver() as usize).to_vector(),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // Handle calls to non-function objects created through the API. This delegate
        // function is used when the call is a construct call.
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_handle_api_call_as_constructor_delegate(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_handle_api_call_as_constructor_delegate(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    isolate.count_usage(UseCounterFeature::DocumentAllLegacyConstruct);
    handle_api_call_as_function_or_constructor_delegate(
        isolate,
        true,
        DirectHandle::from_handle(args.receiver()),
        vector_of_with_size(args.address_of_first_argument(), args.argc_without_receiver() as usize).to_vector(),
    )
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/builtins/builtins_api.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
