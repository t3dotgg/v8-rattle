// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-error.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{
    ErrorUtils, FrameSkipMode, MessageLocation, SKIP_FIRST, SKIP_UNTIL_SEEN, error_utils_to_string_message_source,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
};
use crate::src::objects::heap_object::{HeapObject, IsJSFunction, IsJSObject};
use crate::src::objects::instance_type::{IsJSApiWrapperObjectMap, IsJSErrorMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    /// ES6 section 19.5.1.1 Error ( message )
    pub unsafe fn ErrorConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.5.1.1 Error ( message )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ErrorConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ErrorConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !ErrorUtils::Construct(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapObject>(args.new_target()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn ErrorCaptureStackTrace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // static
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ErrorCaptureStackTrace(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ErrorCaptureStackTrace(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object_obj = args.atOrUndefined(isolate, 1);
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kErrorCaptureStackTrace);
    if !IsJSObject(object_obj.internal_op_deref_const_2e33d()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kInvalidArgument)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        Object,
        JSObject,
    >(object_obj, SourceLocation::CurrentIfDebug()));
    let caller = args.atOrUndefined(isolate, 2);
    let mode: FrameSkipMode =
        if IsJSFunction(caller.internal_op_deref_const_2e33d()) { SKIP_UNTIL_SEEN } else { SKIP_FIRST };
    // Collect the stack trace and install the stack accessors.
    let isolate_3 = isolate;
    if ErrorUtils::CaptureStackTrace(isolate, object, mode, caller).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    /// ES6 section 19.5.3.4 Error.prototype.toString ( )
    pub unsafe fn ErrorPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.5.3.4 Error.prototype.toString ( )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ErrorPrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ErrorPrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = Handle::<String_>::new();
    let isolate_2 = isolate;
    if !ErrorUtils::ToString(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        error_utils_to_string_message_source::kCurrentMessageProperty,
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/proposal-is-error/
    pub unsafe fn ErrorIsError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-is-error/
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ErrorIsError(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ErrorIsError(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kErrorIsError);
    // 1. If argument is not an Object, return false.
    // 2. If argument has an [[ErrorData]] internal slot, return true.
    // 3. Return false.

    if IsHeapObject(obj.internal_op_deref_const_1a7e3()) {
        let obj_map = HeapObject::map(
            Cast_HeapObject_Object_Tagged(obj.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        );
        // DOMExceptions should return true. See
        // https://github.com/whatwg/webidl/pull/1421
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                IsJSErrorMap(obj_map)
                    || (IsJSApiWrapperObjectMap(obj_map)
                        && Isolate::IsJSApiWrapperNativeError(
                            isolate,
                            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                                obj,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        )),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base)
    }
}
