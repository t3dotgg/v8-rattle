// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-json.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ScriptDetails_1};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::allocation_type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::json::json_parser::JsonParser;
use crate::src::json::json_stringifier::JsonStringify;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::heap_object::IsJSRawJson;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

/// ES6 section 24.3.1 JSON.parse.
pub unsafe fn Builtin_Impl_JsonParse(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = args.atOrUndefined(isolate, 1);
    let reviver = args.atOrUndefined(isolate, 2);
    let mut string = Handle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, source).internal_To_T_const_80_722a3(&raw mut string) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    string = String_::Flatten_String__Handle(isolate, string, allocation_type::kYoung);
    let mut result = Handle::<Object>::new();
    let isolate_3 = isolate;
    if !(if String_::IsOneByteRepresentationUnderneath(string.internal_op_deref_const_a21ff()) {
        JsonParser::<u8>::internal_Parse_Isolate_ptr_Handle_String__Handle_Object_option_47921(
            isolate,
            string,
            reviver,
            __Cr_optional_695cf::<ScriptDetails, __optional_move_base_ScriptDetails_1>::__Cr_new_nullopt_t_5c5bd(
                nullopt,
            ),
        )
    } else {
        JsonParser::<u16>::internal_Parse_Isolate_ptr_Handle_String__Handle_Object_option_21c22(
            isolate,
            string,
            reviver,
            __Cr_optional_695cf::<ScriptDetails, __optional_move_base_ScriptDetails_1>::__Cr_new_nullopt_t_5c5bd(
                nullopt,
            ),
        )
    })
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_2e33d()
}

impl CppBuiltin {
    pub unsafe fn JsonParse(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 24.3.1 JSON.parse.
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_JsonParse(args, isolate).base.ptr()
    }
}

/// ES6 section 24.3.2 JSON.stringify.
pub unsafe fn Builtin_Impl_JsonStringify(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSAny>(
        args.atOrUndefined(isolate, 1),
        SourceLocation::CurrentIfDebug(),
    );
    let replacer = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSAny>(
        args.atOrUndefined(isolate, 2),
        SourceLocation::CurrentIfDebug(),
    );
    let indent = args.atOrUndefined(isolate, 3);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !JsonStringify(isolate, object, replacer, indent).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn JsonStringify(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 24.3.2 JSON.stringify.
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_JsonStringify(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-json-parse-with-source/#sec-json.rawjson
pub unsafe fn Builtin_Impl_JsonRawJson(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let text = args.atOrUndefined(isolate, 1);
    let mut result = DirectHandle::<JSRawJson>::new();
    let isolate_2 = isolate;
    if !JSRawJson::Create(isolate, text).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn JsonRawJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-json-parse-with-source/#sec-json.rawjson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_JsonRawJson(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-json-parse-with-source/#sec-json.israwjson
pub unsafe fn Builtin_Impl_JsonIsRawJson(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let text = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), IsJSRawJson(text.internal_op_deref_const_1a7e3())).base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn JsonIsRawJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-json-parse-with-source/#sec-json.israwjson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_JsonIsRawJson(args, isolate).base.ptr()
    }
}
