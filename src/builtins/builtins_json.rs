// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-json.cc

use crate::lib::optional::{NULLOPT, OptionalMoveBaseScriptDetails, optional_2};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::{Isolate, return_result_or_failure};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::json::json_parser::JsonParser;
use crate::src::json::json_stringifier::json_stringify;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_raw_json;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;

/// ES6 section 24.3.1 JSON.parse.
pub unsafe fn builtin_impl_json_parse(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = args.at_or_undefined(isolate, 1);
    let reviver = args.at_or_undefined(isolate, 2);
    let mut string = Handle::<String>::new();
    if !Object::to_string_object_handle(isolate, source).to(&raw mut string) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
    let mut result = Handle::<Object>::new();
    if !(if String::is_one_byte_representation_underneath(string.deref()) {
        JsonParser::<u8>::parse::<125, 0, 58, 0, 93, 0, 44, 0, 34, 0>(
            isolate,
            string,
            reviver,
            optional_2::<ScriptDetails, OptionalMoveBaseScriptDetails>::from_nullopt_t(NULLOPT),
        )
    } else {
        JsonParser::<u16>::parse::<0, 125, 0, 58, 0, 93, 0, 44, 0, 34>(
            isolate,
            string,
            reviver,
            optional_2::<ScriptDetails, OptionalMoveBaseScriptDetails>::from_nullopt_t(NULLOPT),
        )
    })
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return result.deref_object();
}

impl CppBuiltin {
    pub unsafe fn JsonParse(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 24.3.1 JSON.parse.
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_json_parse(args, isolate).base.ptr()
    }
}

/// ES6 section 24.3.2 JSON.stringify.
pub unsafe fn builtin_impl_json_stringify(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = cast::<Handle<Object>, Handle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
        args.at_or_undefined(isolate, 1),
    );
    let replacer = cast::<Handle<Object>, Handle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
        args.at_or_undefined(isolate, 2),
    );
    let indent = args.at_or_undefined(isolate, 3);
    return_result_or_failure!(json_stringify(isolate, object, replacer, indent), isolate);
}

impl CppBuiltin {
    pub unsafe fn JsonStringify(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 24.3.2 JSON.stringify.
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_json_stringify(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-json-parse-with-source/#sec-json.rawjson
pub unsafe fn builtin_impl_json_raw_json(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let text = args.at_or_undefined(isolate, 1);
    let mut result = DirectHandle::<JSRawJson>::new();
    if !JSRawJson::create(isolate, text).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn JsonRawJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-json-parse-with-source/#sec-json.rawjson
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_json_raw_json(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-json-parse-with-source/#sec-json.israwjson
pub unsafe fn builtin_impl_json_is_raw_json(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let text = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), is_js_raw_json(text.deref_object())).base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn JsonIsRawJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-json-parse-with-source/#sec-json.israwjson
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_json_is_raw_json(args, isolate).base.ptr()
    }
}
