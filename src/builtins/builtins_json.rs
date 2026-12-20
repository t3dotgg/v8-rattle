// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-json.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::allocation_type;
use crate::src::copies::lib::__optional::optional::optional_ScriptDetails;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_JSRawJson, DirectHandle_Object, HandleScope, Handle_Object, Handle_String_,
};
use crate::src::heap::heap::Heap;
use crate::src::json::json_parser::{JsonParser_u16, JsonParser_u8};
use crate::src::json::json_stringifier::JsonStringify;
use crate::src::objects::casting::Cast_JSAny_Object_Handle;
use crate::src::objects::heap_object::IsJSRawJson;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Builtin_Impl_JsonParse(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let reviver = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let mut string = Handle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, source).To_String_(&raw mut string) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    string = String_::Flatten_String__Handle(isolate, string, allocation_type::kYoung);
    let mut result__ = Handle_Object::new();
    let isolate___2 = isolate;
    if !(if String_::IsOneByteRepresentationUnderneath(string.op_deref()) {
        JsonParser_u8::Parse(isolate, string, reviver, optional_ScriptDetails::new_nullopt_t(nullopt))
    } else {
        JsonParser_u16::Parse(isolate, string, reviver, optional_ScriptDetails::new_nullopt_t(nullopt))
    })
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.op_deref()
}

impl CppBuiltin {
    pub unsafe fn JsonParse(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_JsonParse(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_JsonStringify(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Cast_JSAny_Object_Handle(
        BuiltinArguments::atOrUndefined(&raw const args, isolate, 1),
        SourceLocation::CurrentIfDebug(),
    );
    let replacer = Cast_JSAny_Object_Handle(
        BuiltinArguments::atOrUndefined(&raw const args, isolate, 2),
        SourceLocation::CurrentIfDebug(),
    );
    let indent = BuiltinArguments::atOrUndefined(&raw const args, isolate, 3);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !JsonStringify(isolate, object, replacer, indent).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

impl CppBuiltin {
    pub unsafe fn JsonStringify(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_JsonStringify(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_JsonRawJson(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let text = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let mut result__ = DirectHandle_JSRawJson::new();
    let isolate__ = isolate;
    if !JSRawJson::Create(isolate, text).To_JSRawJson(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn JsonRawJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_JsonRawJson(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_JsonIsRawJson(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let text = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), IsJSRawJson(text.op_deref())).base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn JsonIsRawJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_JsonIsRawJson(args, isolate).base.ptr()
    }
}
