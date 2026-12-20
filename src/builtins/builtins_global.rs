// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-global.cc

use crate::lib::tuple::tuple_1999;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{NO_PARSE_RESTRICTION, kNoSourcePosition};
use crate::src::copies::lib::tuple::tie_MaybeDirectHandle_String__bool;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject};
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::uri::Uri;

impl CppBuiltin {
    /// ES6 section 18.2.6.2 decodeURI (encodedURI)
    pub unsafe fn GlobalDecodeURI(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.6.2 decodeURI (encodedURI)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalDecodeURI(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalDecodeURI(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut encoded_uri = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, args.atOrUndefined(isolate, 1))
        .internal_To_T_const_85_50569(&raw mut encoded_uri)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Uri::DecodeUri(isolate, encoded_uri).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// ES6 section 18.2.6.3 decodeURIComponent (encodedURIComponent)
    pub unsafe fn GlobalDecodeURIComponent(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.6.3 decodeURIComponent (encodedURIComponent)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalDecodeURIComponent(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalDecodeURIComponent(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut encoded_uri_component = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, args.atOrUndefined(isolate, 1))
        .internal_To_T_const_85_50569(&raw mut encoded_uri_component)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Uri::DecodeUriComponent(isolate, encoded_uri_component).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// ES6 section 18.2.6.4 encodeURI (uri)
    pub unsafe fn GlobalEncodeURI(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.6.4 encodeURI (uri)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalEncodeURI(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalEncodeURI(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut uri = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, args.atOrUndefined(isolate, 1))
        .internal_To_T_const_85_50569(&raw mut uri)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Uri::EncodeUri(isolate, uri).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// ES6 section 18.2.6.5 encodeURIComponent (uriComponent)
    pub unsafe fn GlobalEncodeURIComponent(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.6.5 encodeURIComponent (uriComponent)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalEncodeURIComponent(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalEncodeURIComponent(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut uri_component = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, args.atOrUndefined(isolate, 1))
        .internal_To_T_const_85_50569(&raw mut uri_component)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Uri::EncodeUriComponent(isolate, uri_component).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// ES6 section B.2.1.1 escape (string)
    pub unsafe fn GlobalEscape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.1.1 escape (string)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalEscape(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalEscape(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = Handle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, args.atOrUndefined(isolate, 1))
        .internal_To_T_const_80_722a3(&raw mut string)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Uri::Escape(isolate, string).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// ES6 section B.2.1.2 unescape (string)
    pub unsafe fn GlobalUnescape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.1.2 unescape (string)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalUnescape(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalUnescape(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = Handle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, args.atOrUndefined(isolate, 1))
        .internal_To_T_const_80_722a3(&raw mut string)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Uri::Unescape(isolate, string).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// ES6 section 18.2.1 eval (x)
    pub unsafe fn GlobalEval(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 18.2.1 eval (x)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GlobalEval(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GlobalEval(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = args.atOrUndefined(isolate, 1);
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let target_global_proxy = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalProxy>(
            JSFunction::global_proxy(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        ),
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
    let mut source = MaybeDirectHandle::<String_>::new();
    let mut unhandled_object = false;
    let mut t_2 = Compiler::ValidateDynamicCompilationSource(
        isolate,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            JSFunction::native_context(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
        x,
        false,
    );
    tuple_1999::op_assign_MaybeDirectHandle_String__bool_0(
        &mut tie_MaybeDirectHandle_String__bool(&raw mut source, &raw mut unhandled_object),
        &raw mut t_2,
    );
    if unhandled_object {
        return x.internal_op_deref_const_2e33d();
    }
    let mut function = DirectHandle::<JSFunction>::new();
    let isolate_2 = isolate;
    if !Compiler::GetFunctionFromValidatedString(
        isolate,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            JSFunction::native_context(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
        source,
        NO_PARSE_RESTRICTION,
        kNoSourcePosition,
    )
    .internal_To_T_const_289_0bbc7(&raw mut function)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = Handle::<Object>::new();
    let isolate_3 = isolate;
    if !Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DirectHandle::<Object>::new_T_669::<JSObject>(target_global_proxy),
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_2e33d()
}
