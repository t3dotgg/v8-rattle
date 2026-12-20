// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-function.cc

use crate::include::v8_callbacks::ModifyCodeGenerationFromStringsResult;
use crate::include::v8_local_handle::{Local_Context, Local_String_, MaybeLocal_String_};
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{Vector_DirectHandle_Object, Vector_const_DirectHandle_Object};
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{allocation_type, kNoSourcePosition, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandleVector_String_, DirectHandle_800e, DirectHandle_Context, DirectHandle_JSAny,
    DirectHandle_JSBoundFunction, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSPrototype,
    DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_Script,
    DirectHandle_SharedFunctionInfo, DirectHandle_String_, HandleScope, Handle_Object, direct_handle_JSObject,
    direct_handle_NativeContext, indirect_handle_String__Isolate_ptr,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeDirectHandle_String_};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_JSBoundFunction_094a, Cast_JSFunction_Object_DirectHandle, Cast_JSFunction_Object_Tagged,
    Cast_JSReceiver_Object_DirectHandle, Cast_JSReceiver_Object_Tagged, Cast_Script_HeapObject_Tagged,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::{HeapObject, IsJSBoundFunction, IsJSFunction, IsJSReceiver};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction};
use crate::src::objects::js_objects::{JSGlobalObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{IsCallable, Object};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Context, Tagged_JSObject, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;

// Returns an embedder-provided source string, if any, or converts {arg} to a
// string. Throws if the embedder disallows code generation or ToString fails.
// TODO: Split this into a dedicated GetCodeForEvalCallback to align
// with HostGetCodeForEval, which only extracts code. CSP and permission
// validation belong in HostEnsureCanCompileStrings.
pub unsafe fn GetDynamicFunctionArgumentString(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    arg: DirectHandle_Object,
    is_code_like: bool,
    modify_callback: Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    v8_context: Local_Context,
) -> MaybeDirectHandle_String_ {
    if IsJSReceiver(arg.op_deref()) && modify_callback.is_some() {
        let v8_arg = Utils::ToLocal_DirectHandle_Object(arg);
        let mut result: ModifyCodeGenerationFromStringsResult =
            rt::known(modify_callback)(rt::same_bytes(v8_context), rt::same_bytes(v8_arg), is_code_like);
        if Isolate::has_exception(isolate) {
            return MaybeDirectHandle_String_::new();
        }
        if !result.codegen_allowed {
            let error_message = Context::ErrorMessageForCodeGenerationFromStrings(
                JSFunction::native_context(target.op_arrow().op_arrow().op_arrow()).op_arrow() as *mut Context,
            );
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewEvalError_Handle_Object(
                        Isolate::factory(isolate__),
                        message_template::kCodeGenFromStrings,
                        error_message,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if !result.modified_source.IsEmpty() {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(Utils::OpenDirectHandle_String__ptr(
                Local_String_::op_deref(&MaybeLocal_String_::ToLocalChecked(&raw mut result.modified_source)),
                false,
            ));
        }
    }
    Object::ToString_Object_DirectHandle(isolate, arg)
}

// ES6 section 19.2.1.1.1 CreateDynamicFunction
pub unsafe fn CreateDynamicFunction(
    isolate: *mut Isolate,
    args: BuiltinArguments,
    token: *const i8,
) -> MaybeDirectHandle_Object {
    let argc: i32 = args.length().wrapping_sub(1);
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let target_global_proxy = DirectHandle_JSObject::new_Tagged_JSObject(
        Tagged_JSObject::new_JSGlobalProxy(JSFunction::global_proxy(target.op_arrow().op_arrow().op_arrow())),
        isolate,
    );
    if !Builtins::AllowDynamicFunction(isolate, target, target_global_proxy) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kFunctionConstructorReturnedUndefined);
        // TODO(verwaest): We would like to throw using the calling context instead
        // of the entered context but we don't currently have access to that.
        let impl_ = Isolate::handle_scope_implementer(isolate);
        let mut save = rt::room!(SaveAndSwitchContext);
        SaveAndSwitchContext::ctor(
            &raw mut save,
            isolate,
            Tagged_Context::new_NativeContext(Context::native_context(
                HandleScopeImplementer::LastEnteredContext(impl_).op_arrow().op_arrow().op_arrow() as *const Context,
            )),
        );
        let _save = rt::guard(&raw mut save);
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kNoAccess).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    // Whether the overall constructed function should be treated as
    // code-like, for use by Compiler::GetFunctionFromString below.
    let modify_callback = Isolate::modify_code_gen_callback(isolate);
    let v8_context = Utils::ToLocal_DirectHandle_NativeContext(direct_handle_NativeContext(
        JSFunction::native_context(target.op_arrow().op_arrow().op_arrow()),
        isolate,
    ));
    // Use an embedder-provided source string when available; otherwise, fall
    // back to ToString().
    let mut parameter_strings = DirectHandleVector_String_::new_Isolate(isolate);
    let _parameter_strings = rt::guard(&raw mut parameter_strings);
    if argc > 1 {
        DirectHandleVector_String_::reserve(&raw mut parameter_strings, argc.wrapping_sub(1) as usize);
    }
    // A call with no arguments has nothing trustworthy to base "code-like"
    // on, so it starts false instead of true.
    let mut is_code_like: bool = argc > 0;
    let mut body_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
    ));
    let mut i: i32 = 1;
    while i <= argc {
        let arg = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, i));
        let argument_is_code_like = Object::IsCodeLike(arg.op_deref(), isolate);
        is_code_like &= argument_is_code_like;
        let mut argument_string = DirectHandle_String_::new();
        if !GetDynamicFunctionArgumentString(isolate, target, arg, argument_is_code_like, modify_callback, v8_context)
            .To_String_(&raw mut argument_string)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if i < argc {
            DirectHandleVector_String_::push_back(&raw mut parameter_strings, argument_string);
        } else {
            body_string = argument_string;
        }
        i = i.wrapping_add(1);
    }
    // Build the source string.
    let mut source = DirectHandle_String_::new();
    let mut parameters_end_pos: i32 = kNoSourcePosition;
    {
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'(');
        IncrementalStringBuilder::AppendCString_i8(&raw mut builder, token);
        IncrementalStringBuilder::AppendCStringLiteral_12(&raw mut builder, c" anonymous(".as_ptr() as *const [i8; 12]);
        let mut i: usize = 0;
        while i < DirectHandleVector_String_::size(&raw const parameter_strings) {
            if i > 0 {
                IncrementalStringBuilder::AppendCharacter(&raw mut builder, b',');
            }
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                &raw mut builder,
                *DirectHandleVector_String_::op_index(&raw mut parameter_strings, i),
            );
            i = i.wrapping_add(1);
        }
        IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'\n');
        parameters_end_pos = IncrementalStringBuilder::Length(&raw const builder);
        IncrementalStringBuilder::AppendCStringLiteral_5(&raw mut builder, c") {\n".as_ptr() as *const [i8; 5]);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, body_string);
        IncrementalStringBuilder::AppendCStringLiteral_4(&raw mut builder, c"\n})".as_ptr() as *const [i8; 4]);
        if !IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).To_String_(&raw mut source) {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
    }
    // Compile the string in the constructor and not a helper so that errors to
    // come from here.
    let mut function = DirectHandle_JSFunction::new();
    if !Compiler::GetFunctionFromString(
        isolate,
        direct_handle_NativeContext(JSFunction::native_context(target.op_arrow().op_arrow().op_arrow()), isolate),
        Handle_Object::new_String_(indirect_handle_String__Isolate_ptr(source, isolate)),
        parameters_end_pos,
        is_code_like,
    )
    .To_JSFunction(&raw mut function)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let mut result = DirectHandle_Object::new();
    if !Execution::Call(
        isolate,
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(target_global_proxy),
        Vector_const_DirectHandle_Object::new(),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut result)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    function = Cast_JSFunction_Object_DirectHandle(result, SourceLocation::CurrentIfDebug());
    SharedFunctionInfo::set_name_should_print_as_anonymous(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        true,
    );
    // If new.target is equal to target then the function created
    // is already correctly setup and nothing else should be done
    // here. But if new.target is not equal to target then we are
    // have a Function builtin subclassing case and therefore the
    // function has wrong initial map. To fix that we create a new
    // function object with correct initial map.
    let unchecked_new_target = DirectHandle_Object::new_HeapObject(BuiltinArguments::new_target(&raw const args));
    if !IsUndefined(unchecked_new_target.op_deref()) && !unchecked_new_target.is_identical_to_JSFunction(target) {
        let new_target = Cast_JSReceiver_Object_DirectHandle(unchecked_new_target, SourceLocation::CurrentIfDebug());
        let mut initial_map = DirectHandle_Map::new();
        if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut initial_map) {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let shared_info = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
            JSFunction::context(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(&raw mut t_1, isolate, shared_info, context);
            function = DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_allocation_type(
                    Factory_JSFunctionBuilder::set_map(&raw mut t_1, initial_map),
                    allocation_type::kYoung,
                ),
            ));
        }
    }
    MaybeDirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function)
}

impl CppBuiltin {
    pub unsafe fn FunctionConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !CreateDynamicFunction(isolate, args, c"function".as_ptr()).To_Object(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}

impl CppBuiltin {
    pub unsafe fn GeneratorFunctionConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GeneratorFunctionConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GeneratorFunctionConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !CreateDynamicFunction(isolate, args, c"function*".as_ptr()).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

impl CppBuiltin {
    pub unsafe fn AsyncFunctionConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncFunctionConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncFunctionConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut maybe_func = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !CreateDynamicFunction(isolate, args, c"async function".as_ptr()).To_Object(&raw mut maybe_func) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    if !IsJSFunction(maybe_func.op_deref()) {
        return maybe_func.op_deref();
    }
    // Do not lazily compute eval position for AsyncFunction, as they may not be
    // determined after the function is resumed.
    let func = Cast_JSFunction_Object_DirectHandle(maybe_func, SourceLocation::CurrentIfDebug());
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(JSFunction::shared(func.op_arrow().op_arrow().op_arrow()).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let position = Script::GetEvalPosition(isolate, script);
    Tagged_Object::new_TaggedImpl_1_usize(func.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn AsyncGeneratorFunctionConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncGeneratorFunctionConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncGeneratorFunctionConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut maybe_func = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !CreateDynamicFunction(isolate, args, c"async function*".as_ptr()).To_Object(&raw mut maybe_func) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    if !IsJSFunction(maybe_func.op_deref()) {
        return maybe_func.op_deref();
    }
    // Do not lazily compute eval position for AsyncFunction, as they may not be
    // determined after the function is resumed.
    let func = Cast_JSFunction_Object_DirectHandle(maybe_func, SourceLocation::CurrentIfDebug());
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(JSFunction::shared(func.op_arrow().op_arrow().op_arrow()).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let position = Script::GetEvalPosition(isolate, script);
    Tagged_Object::new_TaggedImpl_1_usize(func.op_deref().base.base)
}

pub type ProtoSource = i32;
pub mod proto_source {
    pub const kNormalFunction: i32 = 0;
    pub const kUseTargetPrototype: i32 = 1;
}

pub unsafe fn DoFunctionBind(
    isolate: *mut Isolate,
    args: BuiltinArguments,
    proto_source: ProtoSource,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsCallable(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kFunctionBind)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // Allocate the bound function with the given {this_arg} and {args}.
    let target = DirectHandle_JSReceiver::new_JSReceiver(BuiltinArguments::at_JSReceiver(&raw const args, 0));
    let mut this_arg = DirectHandle_JSAny::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
    ));
    let mut argv = rt::room!(DirectHandleVector_Object);
    DirectHandleVector_Object::ctor_Isolate(&raw mut argv, isolate, args.length().wrapping_sub(2).max(0) as usize);
    let _argv = rt::guard(&raw mut argv);
    if args.length() > 1 {
        this_arg = DirectHandle_JSAny::new_JSAny(BuiltinArguments::at_JSAny(&raw const args, 1));
        let mut i: i32 = 2;
        while i < args.length() {
            *DirectHandleVector_Object::op_index(&raw mut argv, i.wrapping_sub(2) as usize) =
                DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, i));
            i = i.wrapping_add(1);
        }
    }
    let mut proto = DirectHandle_JSPrototype::new();
    if proto_source == proto_source::kUseTargetPrototype {
        let isolate___2 = isolate;
        if !JSReceiver::GetPrototype(isolate, target).To_JSPrototype(&raw mut proto) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    } else if proto_source == proto_source::kNormalFunction {
        let native_context = DirectHandle_NativeContext::new_Tagged_NativeContext(
            JSGlobalObject::native_context(Isolate::global_object(isolate).op_arrow().op_arrow()),
            isolate,
        );
        let function_proto =
            Context::function_prototype(native_context.op_arrow().op_arrow().op_arrow() as *const Context);
        proto = DirectHandle_JSPrototype::new_JSObject_DirectHandle_JSObject(direct_handle_JSObject(
            function_proto,
            isolate,
        ));
    } else {
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    let mut function = DirectHandle_JSBoundFunction::new();
    let isolate___3 = isolate;
    if !Factory::NewJSBoundFunction(
        Isolate::factory(isolate),
        target,
        this_arg,
        Vector_DirectHandle_Object::new_DirectHandle_Object_ptr(
            DirectHandleVector_Object::data(&raw mut argv),
            DirectHandleVector_Object::size(&raw const argv),
        ),
        proto,
    )
    .To_JSBoundFunction(&raw mut function)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    let result = JSFunctionOrBoundFunctionOrWrappedFunction::CopyNameAndLength(
        isolate,
        DirectHandle_800e::new_JSBoundFunction(function),
        target,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::bound__string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandleVector_Object::size(&raw const argv) as i32,
    );
    if result.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(function.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeBind(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionPrototypeBind(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionPrototypeBind(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    DoFunctionBind(isolate, args, proto_source::kUseTargetPrototype)
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionPrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionPrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    if IsJSBoundFunction(receiver.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            JSBoundFunction::ToString(isolate, Cast_JSBoundFunction_094a(receiver, SourceLocation::CurrentIfDebug()))
                .op_deref()
                .base
                .base,
        );
    }
    if IsJSFunction(receiver.op_deref()) {
        let mut result__ = DirectHandle_String_::new();
        let isolate__ = isolate;
        if !JSFunction::ToString(
            isolate,
            Cast_JSFunction_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
            kThrowOnError,
        )
        .To_String_(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base);
    }
    // With the revised toString behavior, all callable objects are valid
    // receivers for this method.
    if IsJSReceiver(receiver.op_deref())
        && Map::is_callable(
            HeapObject::map(
                Cast_JSReceiver_Object_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const HeapObject,
            )
            .op_arrow(),
        )
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).function_native_code_string().base.base.base,
        );
    }
    let isolate___2 = isolate;
    Isolate::Throw(
        isolate___2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_String__6550(
                Isolate::factory(isolate___2),
                message_template::kNotGeneric,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"Function.prototype.toString".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase_Factory::Function_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn IsSloppyNormalJSFunction(receiver: Tagged_Object) -> bool {
    if !IsJSFunction(receiver) {
        return false;
    }
    let function = Cast_JSFunction_Object_Tagged(receiver, SourceLocation::CurrentIfDebug());
    SharedFunctionInfo::IsSloppyNormalJSFunction(JSFunction::shared(function.op_arrow()).op_arrow())
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeLegacyArgumentsGetter(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionPrototypeLegacyArgumentsGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionPrototypeLegacyArgumentsGetter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    if !IsSloppyNormalJSFunction(receiver.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kStrictPoisonPill)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // Only count if we hit the non-throwing, compat behavior.
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kFunctionPrototypeArguments);
    Accessors::GetLegacyFunctionArguments(
        isolate,
        Cast_JSFunction_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
    )
    .op_deref()
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeLegacyArgumentsSetter(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionPrototypeLegacyArgumentsSetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionPrototypeLegacyArgumentsSetter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsSloppyNormalJSFunction(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kStrictPoisonPill)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // Only count if we hit the non-throwing, compat behavior.
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kFunctionPrototypeArguments);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeLegacyCallerGetter(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionPrototypeLegacyCallerGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionPrototypeLegacyCallerGetter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    if !IsSloppyNormalJSFunction(receiver.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kStrictPoisonPill)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // Only count if we hit the non-throwing, compat behavior.
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kFunctionPrototypeCaller);
    Accessors::GetLegacyFunctionCaller(
        isolate,
        Cast_JSFunction_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
    )
    .op_deref()
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeLegacyCallerSetter(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionPrototypeLegacyCallerSetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionPrototypeLegacyCallerSetter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsSloppyNormalJSFunction(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kStrictPoisonPill)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // Only count if we hit the non-throwing, compat behavior.
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kFunctionPrototypeCaller);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}
