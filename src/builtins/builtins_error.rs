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
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_Object, HandleScope, Handle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_JSObject_Object_Handle, Cast_JSReceiver_Object_DirectHandle,
};
use crate::src::objects::heap_object::{HeapObject, IsJSFunction, IsJSObject};
use crate::src::objects::instance_type::{IsJSApiWrapperObjectMap, IsJSErrorMap};
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn ErrorConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ErrorConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ErrorConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !ErrorUtils::Construct(
        isolate,
        DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args)),
        DirectHandle_Object::new_HeapObject(BuiltinArguments::new_target(&raw const args)),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1)),
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ErrorCaptureStackTrace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ErrorCaptureStackTrace(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ErrorCaptureStackTrace(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kErrorCaptureStackTrace);
    if !IsJSObject(object_obj.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kInvalidArgument)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let object =
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_Object_Handle(object_obj, SourceLocation::CurrentIfDebug()));
    let caller = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let mode: FrameSkipMode = if IsJSFunction(caller.op_deref()) { SKIP_UNTIL_SEEN } else { SKIP_FIRST };
    let isolate___2 = isolate;
    if ErrorUtils::CaptureStackTrace(isolate, object, mode, caller).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ErrorPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ErrorPrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ErrorPrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result__ = Handle_String_::new();
    let isolate__ = isolate;
    if !ErrorUtils::ToString(
        isolate,
        DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args)),
        error_utils_to_string_message_source::kCurrentMessageProperty,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ErrorIsError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ErrorIsError(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ErrorIsError(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kErrorIsError);
    if IsHeapObject(obj.op_deref()) {
        let obj_map =
            HeapObject::map(Cast_HeapObject_Object_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow());
        // DOMExceptions should return true. See
        // https://github.com/whatwg/webidl/pull/1421
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::ToBoolean(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                IsJSErrorMap(obj_map)
                    || (IsJSApiWrapperObjectMap(obj_map)
                        && Isolate::IsJSApiWrapperNativeError(
                            isolate,
                            Cast_JSReceiver_Object_DirectHandle(obj, SourceLocation::CurrentIfDebug()),
                        )),
            )
            .op_deref()
            .base
            .base,
        )
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base)
    }
}
