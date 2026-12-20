// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-global.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::utility::PairStringMaybeDirectHandle;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{NO_SOURCE_POSITION, ParseRestriction};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, return_result_or_failure_2,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject};
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::uri::Uri;

impl CppBuiltin {
    /// ES6 section 18.2.6.2 decodeURI (encodedURI)
    pub unsafe fn GlobalDecodeURI(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.6.2 decodeURI (encodedURI)
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_global_decode_uri(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_global_decode_uri(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut encoded_uri = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        &raw mut encoded_uri,
        Object::to_string_object_handle(isolate, args.at_or_undefined(isolate, 1)),
        isolate
    );
    return_result_or_failure_2!(Uri::decode_uri(isolate, encoded_uri), isolate);
}

impl CppBuiltin {
    /// ES6 section 18.2.6.3 decodeURIComponent (encodedURIComponent)
    pub unsafe fn GlobalDecodeURIComponent(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.6.3 decodeURIComponent (encodedURIComponent)
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_global_decode_uri_component(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_global_decode_uri_component(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut encoded_uri_component = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        &raw mut encoded_uri_component,
        Object::to_string_object_handle(isolate, args.at_or_undefined(isolate, 1)),
        isolate
    );
    return_result_or_failure_2!(Uri::decode_uri_component(isolate, encoded_uri_component), isolate);
}

impl CppBuiltin {
    /// ES6 section 18.2.6.4 encodeURI (uri)
    pub unsafe fn GlobalEncodeURI(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.6.4 encodeURI (uri)
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_global_encode_uri(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_global_encode_uri(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut uri = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        &raw mut uri,
        Object::to_string_object_handle(isolate, args.at_or_undefined(isolate, 1)),
        isolate
    );
    return_result_or_failure_2!(Uri::encode_uri(isolate, uri), isolate);
}

impl CppBuiltin {
    /// ES6 section 18.2.6.5 encodeURIComponent (uriComponent)
    pub unsafe fn GlobalEncodeURIComponent(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.6.5 encodeURIComponent (uriComponent)
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_global_encode_uri_component(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_global_encode_uri_component(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut uri_component = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        &raw mut uri_component,
        Object::to_string_object_handle(isolate, args.at_or_undefined(isolate, 1)),
        isolate
    );
    return_result_or_failure_2!(Uri::encode_uri_component(isolate, uri_component), isolate);
}

impl CppBuiltin {
    /// ES6 section B.2.1.1 escape (string)
    pub unsafe fn GlobalEscape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.1.1 escape (string)
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_global_escape(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_global_escape(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = Handle::<String>::new();
    if !Object::to_string_object_handle(isolate, args.at_or_undefined(isolate, 1)).to(&raw mut string) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return_result_or_failure_2!(Uri::escape(isolate, string), isolate);
}

impl CppBuiltin {
    /// ES6 section B.2.1.2 unescape (string)
    pub unsafe fn GlobalUnescape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.1.2 unescape (string)
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_global_unescape(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_global_unescape(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = Handle::<String>::new();
    if !Object::to_string_object_handle(isolate, args.at_or_undefined(isolate, 1)).to(&raw mut string) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return_result_or_failure_2!(Uri::unescape(isolate, string), isolate);
}

impl CppBuiltin {
    /// ES6 section 18.2.1 eval (x)
    pub unsafe fn GlobalEval(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.1 eval (x)
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_global_eval(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_global_eval(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = args.at_or_undefined(isolate, 1);
    let target = DirectHandle::<JSFunction>::from_handle(args.target());
    let target_global_proxy = DirectHandle::<JSObject>::with_object(
        <Tagged<JSObject>>::from_tagged::<JSGlobalProxy>(JSFunction::global_proxy(target.arrow().arrow().arrow())),
        isolate,
    );
    if !Builtins::AllowDynamicFunction(isolate, target, target_global_proxy) {
        Isolate::count_usage(isolate, UseCounterFeature::FunctionConstructorReturnedUndefined);
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Run embedder pre-checks before executing eval. If the argument is a
    // non-String (or other object the embedder doesn't know to handle), then
    // return it directly.
    let PairStringMaybeDirectHandle { first: source, second: unhandled_object } =
        Compiler::validate_dynamic_compilation_source(
            isolate,
            direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
                JSFunction::native_context(target.arrow().arrow().arrow()),
                isolate,
            ),
            x,
            false,
        );
    if unhandled_object {
        return x.deref_object();
    }
    let mut function = DirectHandle::<JSFunction>::new();
    assign_return_failure_on_exception!(
        &raw mut function,
        Compiler::get_function_from_validated_string(
            isolate,
            direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
                JSFunction::native_context(target.arrow().arrow().arrow()),
                isolate
            ),
            source,
            ParseRestriction::NO_PARSE_RESTRICTION,
            NO_SOURCE_POSITION
        ),
        isolate
    );
    let mut result = Handle::<Object>::new();
    if !Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        DirectHandle::<Object>::from_direct_handle_js_object(target_global_proxy),
        ConstVector::<DirectHandle<Object>>::new(),
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return result.deref_object();
}
