// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-error.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, return_result_or_failure_3};
use crate::src::execution::messages::{ErrorUtils, FrameSkipMode, MessageLocation, ToStringMessageSource};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_function, is_js_object};
use crate::src::objects::instance_type::{is_js_api_wrapper_object_map, is_js_error_map};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    /// ES6 section 19.5.1.1 Error ( message )
    pub unsafe fn ErrorConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.5.1.1 Error ( message )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_error_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_error_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        ErrorUtils::construct(
            isolate,
            DirectHandle::<JSFunction>::from_handle(args.target()),
            DirectHandle::<Object>::from_handle_heap_object(args.new_target()),
            DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1)),
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn ErrorCaptureStackTrace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // static
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_error_capture_stack_trace(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_error_capture_stack_trace(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object_obj = args.at_or_undefined(isolate, 1);
    Isolate::count_usage(isolate, UseCounterFeature::ErrorCaptureStackTrace);
    if !is_js_object(object_obj.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::InvalidArgument).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let object =
        DirectHandle::<JSObject>::from_handle(cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(object_obj));
    let caller = args.at_or_undefined(isolate, 2);
    let mode: FrameSkipMode =
        if is_js_function(caller.deref_object()) { FrameSkipMode::SKIP_UNTIL_SEEN } else { FrameSkipMode::SKIP_FIRST };
    // Collect the stack trace and install the stack accessors.
    if ErrorUtils::capture_stack_trace(isolate, object, mode, caller).is_empty() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    /// ES6 section 19.5.3.4 Error.prototype.toString ( )
    pub unsafe fn ErrorPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.5.3.4 Error.prototype.toString ( )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_error_prototype_to_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_error_prototype_to_string(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = Handle::<String>::new();
    if !ErrorUtils::to_string(
        isolate,
        DirectHandle::<Object>::from_handle_js_any(args.receiver()),
        ToStringMessageSource::CurrentMessageProperty,
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    /// https://tc39.es/proposal-is-error/
    pub unsafe fn ErrorIsError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-is-error/
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_error_is_error(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_error_is_error(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    Isolate::count_usage(isolate, UseCounterFeature::ErrorIsError);
    // 1. If argument is not an Object, return false.
    // 2. If argument has an [[ErrorData]] internal slot, return true.
    // 3. Return false.

    if is_heap_object(obj.deref_object()) {
        let obj_map =
            HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj.deref_object()).arrow());
        // DOMExceptions should return true. See
        // https://github.com/whatwg/webidl/pull/1421
        TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::to_boolean(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                is_js_error_map(obj_map)
                    || (is_js_api_wrapper_object_map(obj_map)
                        && Isolate::is_js_api_wrapper_native_error(
                            isolate,
                            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(obj),
                        )),
            )
            .deref()
            .base
            .base,
        )
    } else {
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base)
    }
}
