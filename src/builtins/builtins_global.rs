// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-global.cc

use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{NO_PARSE_RESTRICTION, kNoSourcePosition};
use crate::src::copies::lib::__utility::pair::pair_MaybeDirectHandle_String__bool;
use crate::src::copies::lib::tuple::{tie_MaybeDirectHandle_String__bool, tuple_1999};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_Object, DirectHandle_String_, HandleScope,
    Handle_Object, Handle_String_, direct_handle_NativeContext,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged_JSObject, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::uri::Uri;

impl CppBuiltin {
    pub unsafe fn GlobalDecodeURI(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalDecodeURI(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalDecodeURI(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut encoded_uri = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, BuiltinArguments::atOrUndefined(&raw const args, isolate, 1))
        .To_String__DirectHandle_String__ptr(&raw mut encoded_uri)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Uri::DecodeUri(isolate, encoded_uri).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn GlobalDecodeURIComponent(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalDecodeURIComponent(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalDecodeURIComponent(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut encoded_uri_component = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, BuiltinArguments::atOrUndefined(&raw const args, isolate, 1))
        .To_String__DirectHandle_String__ptr(&raw mut encoded_uri_component)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Uri::DecodeUriComponent(isolate, encoded_uri_component).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn GlobalEncodeURI(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalEncodeURI(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalEncodeURI(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut uri = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, BuiltinArguments::atOrUndefined(&raw const args, isolate, 1))
        .To_String__DirectHandle_String__ptr(&raw mut uri)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Uri::EncodeUri(isolate, uri).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn GlobalEncodeURIComponent(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalEncodeURIComponent(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalEncodeURIComponent(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut uri_component = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, BuiltinArguments::atOrUndefined(&raw const args, isolate, 1))
        .To_String__DirectHandle_String__ptr(&raw mut uri_component)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Uri::EncodeUriComponent(isolate, uri_component).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn GlobalEscape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalEscape(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalEscape(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = Handle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, BuiltinArguments::atOrUndefined(&raw const args, isolate, 1))
        .To_String_(&raw mut string)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Uri::Escape(isolate, string).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn GlobalUnescape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalUnescape(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalUnescape(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = Handle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, BuiltinArguments::atOrUndefined(&raw const args, isolate, 1))
        .To_String_(&raw mut string)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Uri::Unescape(isolate, string).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn GlobalEval(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalEval(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalEval(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let target_global_proxy = DirectHandle_JSObject::new_Tagged_JSObject(
        Tagged_JSObject::new_JSGlobalProxy(JSFunction::global_proxy(target.op_arrow().op_arrow().op_arrow())),
        isolate,
    );
    if !Builtins::AllowDynamicFunction(isolate, target, target_global_proxy) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kFunctionConstructorReturnedUndefined);
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Run embedder pre-checks before executing eval. If the argument is a
    // non-String (or other object the embedder doesn't know to handle), then
    // return it directly.
    let mut source = MaybeDirectHandle_String_::new();
    let mut unhandled_object = false;
    let mut t_2: pair_MaybeDirectHandle_String__bool = Compiler::ValidateDynamicCompilationSource(
        isolate,
        direct_handle_NativeContext(JSFunction::native_context(target.op_arrow().op_arrow().op_arrow()), isolate),
        x,
        false,
    );
    tuple_1999::op_assign_MaybeDirectHandle_String__bool_0(
        &mut tie_MaybeDirectHandle_String__bool(&raw mut source, &raw mut unhandled_object),
        &raw mut t_2,
    );
    if unhandled_object {
        return x.op_deref();
    }
    let mut function = DirectHandle_JSFunction::new();
    let isolate__ = isolate;
    if !Compiler::GetFunctionFromValidatedString(
        isolate,
        direct_handle_NativeContext(JSFunction::native_context(target.op_arrow().op_arrow().op_arrow()), isolate),
        source,
        NO_PARSE_RESTRICTION,
        kNoSourcePosition,
    )
    .To_JSFunction(&raw mut function)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = Handle_Object::new();
    let isolate___2 = isolate;
    if !Execution::Call(
        isolate,
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(target_global_proxy),
        Vector_const_DirectHandle_Object::new(),
    )
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.op_deref()
}
