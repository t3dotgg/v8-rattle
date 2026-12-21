// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-json.cc

use crate::lib::optional::{NULLOPT, OptionalScriptDetails};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, return_result_or_failure, return_result_or_failure_5,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::json::json_parser::JsonParser;
use crate::src::json::json_stringifier::json_stringify;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_raw_json;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

/// ES6 section 24.3.1 JSON.parse.
pub unsafe fn builtin_impl_json_parse(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = args.at_or_undefined(isolate, 1);
    let reviver = args.at_or_undefined(isolate, 2);
    let mut string = Handle_2::<String>::new();
    assign_return_failure_on_exception!(isolate, string.p(), Object::to_string_object_handle(isolate, source));
    string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
    return_result_or_failure_5!(
        isolate,
        (if String::is_one_byte_representation_underneath(string.deref()) {
            JsonParser::<u8>::parse::<125, 0, 58, 0, 93, 0, 44, 0, 34, 0>(
                isolate,
                string,
                reviver,
                OptionalScriptDetails::from_nullopt_t(NULLOPT),
            )
        } else {
            JsonParser::<u16>::parse::<0, 125, 0, 58, 0, 93, 0, 44, 0, 34>(
                isolate,
                string,
                reviver,
                OptionalScriptDetails::from_nullopt_t(NULLOPT),
            )
        })
    );
}

impl CppBuiltin {
    pub unsafe fn JsonParse(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 24.3.1 JSON.parse.
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_json_parse(args, isolate).ptr()
    }
}

/// ES6 section 24.3.2 JSON.stringify.
pub unsafe fn builtin_impl_json_stringify(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = cast::<JSAny, Object, _, Handle<JSAny>>(args.at_or_undefined(isolate, 1));
    let replacer = cast::<JSAny, Object, _, Handle<JSAny>>(args.at_or_undefined(isolate, 2));
    let indent = args.at_or_undefined(isolate, 3);
    return_result_or_failure!(isolate, json_stringify(isolate, object, replacer, indent));
}

impl CppBuiltin {
    pub unsafe fn JsonStringify(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 24.3.2 JSON.stringify.
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_json_stringify(args, isolate).ptr()
    }
}

/// https://tc39.es/proposal-json-parse-with-source/#sec-json.rawjson
pub unsafe fn builtin_impl_json_raw_json(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let text = args.at_or_undefined(isolate, 1);
    let mut result = <DirectHandle<JSRawJson>>::new();
    if !JSRawJson::create(isolate, text).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn JsonRawJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-json-parse-with-source/#sec-json.rawjson
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_json_raw_json(args, isolate).ptr()
    }
}

/// https://tc39.es/proposal-json-parse-with-source/#sec-json.israwjson
pub unsafe fn builtin_impl_json_is_raw_json(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let text = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(is_js_raw_json(text.deref_object())).base.base)
}

impl CppBuiltin {
    pub unsafe fn JsonIsRawJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-json-parse-with-source/#sec-json.israwjson
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_json_is_raw_json(args, isolate).ptr()
    }
}
