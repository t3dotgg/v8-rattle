// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-function.cc

use crate::include::v8_callbacks::ModifyCodeGenerationFromStringsResult;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{allocation_type, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, DirectHandle_JSPrototype, Handle, HandleScope, indirect_handle_Isolate_ptr,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{HeapObject, IsJSBoundFunction, IsJSFunction, IsJSReceiver};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{IsCallable, Object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;

/// Returns an embedder-provided source string, if any, or converts {arg} to a
/// string. Throws if the embedder disallows code generation or ToString fails.
/// TODO: Split this into a dedicated GetCodeForEvalCallback to align
/// with HostGetCodeForEval, which only extracts code. CSP and permission
/// validation belong in HostEnsureCanCompileStrings.
pub unsafe fn GetDynamicFunctionArgumentString(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    arg: DirectHandle<Object>,
    is_code_like: bool,
    modify_callback: Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    v8_context: Local<Context>,
) -> MaybeDirectHandle<String_> {
    if IsJSReceiver(arg.internal_op_deref_const_1a7e3()) && modify_callback.is_some() {
        let v8_arg = Utils::ToLocal_DirectHandle_Object(arg);
        let mut result: ModifyCodeGenerationFromStringsResult =
            rt::known(modify_callback)(rt::same_bytes(v8_context), rt::same_bytes(v8_arg), is_code_like);
        if Isolate::has_exception(isolate) {
            return MaybeDirectHandle::<String_>::new();
        }
        if !result.codegen_allowed {
            let error_message = crate::src::objects::contexts::Context::ErrorMessageForCodeGenerationFromStrings(
                JSFunction::native_context(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *mut crate::src::objects::contexts::Context,
            );
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewEvalError_Handle_Object(
                        Isolate::factory(isolate_2),
                        message_template::kCodeGenFromStrings,
                        error_message,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        if !result.modified_source.IsEmpty() {
            return MaybeDirectHandle::<String_>::new_T_259::<String_>(Utils::OpenDirectHandle_String__ptr(
                Local::<crate::include::v8_primitive::String_>::op_deref(&MaybeLocal::<
                    crate::include::v8_primitive::String_,
                >::ToLocalChecked(
                    &raw mut result.modified_source
                )),
                false,
            ));
        }
    }
    Object::ToString_Object_DirectHandle(isolate, arg)
}

/// ES6 section 19.2.1.1.1 CreateDynamicFunction
pub unsafe fn CreateDynamicFunction(
    isolate: *mut Isolate,
    args: BuiltinArguments,
    token: *const i8,
) -> MaybeDirectHandle<Object> {
    // Compute number of arguments, ignoring the receiver.
    let argc = args.length().wrapping_sub(1);
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let target_global_proxy = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalProxy>(
            JSFunction::global_proxy(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        ),
        isolate,
    );
    if !Builtins::AllowDynamicFunction(isolate, target, target_global_proxy) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kFunctionConstructorReturnedUndefined);
        // TODO(verwaest): We would like to throw using the calling context instead
        // of the entered context but we don't currently have access to that.
        let impl_ = Isolate::handle_scope_implementer(isolate);
        rt::local!(save, SaveAndSwitchContext);
        SaveAndSwitchContext::ctor(save, isolate, internal_Tagged_c3d49::<crate::src::objects::contexts::Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(crate::src::objects::contexts::Context::native_context(HandleScopeImplementer::LastEnteredContext(impl_).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const crate::src::objects::contexts::Context)));
        let _save = rt::guard(save);
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kNoAccess)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    // Whether the overall constructed function should be treated as
    // code-like, for use by Compiler::GetFunctionFromString below.
    let modify_callback = Isolate::modify_code_gen_callback(isolate);
    let v8_context =
        Utils::ToLocal_DirectHandle_NativeContext(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            JSFunction::native_context(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ));
    // Use an embedder-provided source string when available; otherwise, fall
    // back to ToString().
    let mut parameter_strings = DirectHandleVector::<String_>::new_T::<Isolate>(isolate);
    let _parameter_strings = rt::guard(&raw mut parameter_strings);
    if argc > 1 {
        DirectHandleVector::<String_>::reserve(&raw mut parameter_strings, argc.wrapping_sub(1) as usize);
    }
    // A call with no arguments has nothing trustworthy to base "code-like"
    // on, so it starts false instead of true.
    let mut is_code_like = argc > 0;
    let mut body_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    let mut i: i32 = 1;
    while i <= argc {
        let arg = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(i));
        let argument_is_code_like = Object::IsCodeLike(arg.internal_op_deref_const_1a7e3(), isolate);
        is_code_like &= argument_is_code_like;
        let mut argument_string = DirectHandle::<String_>::new();
        if !GetDynamicFunctionArgumentString(isolate, target, arg, argument_is_code_like, modify_callback, v8_context)
            .internal_To_T_const_289_0bbc7(&raw mut argument_string)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if i < argc {
            DirectHandleVector::<String_>::push_back(&raw mut parameter_strings, argument_string);
        } else {
            body_string = argument_string;
        }
        i = i.wrapping_add(1);
    }
    // Build the source string.
    let mut source = DirectHandle::<String_>::new();
    let parameters_end_pos: i32;
    {
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        IncrementalStringBuilder::AppendCharacter(builder, b'(');
        IncrementalStringBuilder::AppendCString_i8(builder, token);
        IncrementalStringBuilder::AppendCStringLiteral::<12, 12>(builder, c" anonymous(".as_ptr() as *const [i8; 12]);
        let mut i: usize = 0;
        while i < DirectHandleVector::<String_>::size(&raw const parameter_strings) {
            if i > 0 {
                IncrementalStringBuilder::AppendCharacter(builder, b',');
            }
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                *DirectHandleVector::<String_>::op_index(&raw mut parameter_strings, i),
            );
            i = i.wrapping_add(1);
        }
        IncrementalStringBuilder::AppendCharacter(builder, b'\n');
        parameters_end_pos = IncrementalStringBuilder::Length(builder);
        IncrementalStringBuilder::AppendCStringLiteral::<5, 5>(builder, c") {\n".as_ptr() as *const [i8; 5]);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, body_string);
        IncrementalStringBuilder::AppendCStringLiteral::<4, 4>(builder, c"\n})".as_ptr() as *const [i8; 4]);
        if !IncrementalStringBuilder::Finish(builder, kThrowOnError).internal_To_T_const_289_0bbc7(&raw mut source) {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
    }
    // Compile the string in the constructor and not a helper so that errors to
    // come from here.
    let mut function = DirectHandle::<JSFunction>::new();
    if !Compiler::GetFunctionFromString(
        isolate,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            JSFunction::native_context(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
        Handle::<Object>::new_T_172::<String_>(indirect_handle_Isolate_ptr::<String_>(source, isolate)),
        parameters_end_pos,
        is_code_like,
    )
    .internal_To_T_const_289_0bbc7(&raw mut function)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    let mut result = DirectHandle::<Object>::new();
    if !Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DirectHandle::<Object>::new_T_669::<JSObject>(target_global_proxy),
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    )
    .internal_To_T_const_85_50569(&raw mut result)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    function = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(result, SourceLocation::CurrentIfDebug());
    SharedFunctionInfo::set_name_should_print_as_anonymous(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        true,
    );
    // If new.target is equal to target then the function created
    // is already correctly setup and nothing else should be done
    // here. But if new.target is not equal to target then we are
    // have a Function builtin subclassing case and therefore the
    // function has wrong initial map. To fix that we create a new
    // function object with correct initial map.
    let unchecked_new_target = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapObject>(args.new_target());
    if !IsUndefined(unchecked_new_target.internal_op_deref_const_1a7e3())
        && !unchecked_new_target.is_identical_to_711::<JSFunction>(target)
    {
        let new_target = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
            unchecked_new_target,
            SourceLocation::CurrentIfDebug(),
        );
        let mut initial_map = DirectHandle::<Map>::new();
        if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut initial_map) {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        let shared_info = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let context = DirectHandle::<crate::src::objects::contexts::Context>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_1, isolate, shared_info, context);
            function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_allocation_type(
                    Factory_JSFunctionBuilder::set_map(t_1, initial_map),
                    allocation_type::kYoung,
                ),
            ));
        }
    }
    MaybeDirectHandle::<Object>::new_T_259::<JSFunction>(function)
}

impl CppBuiltin {
    /// ES6 section 19.2.1.1 Function ( p1, p2, ... , pn, body )
    pub unsafe fn FunctionConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.2.1.1 Function ( p1, p2, ... , pn, body )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !CreateDynamicFunction(isolate, args, c"function".as_ptr()).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    /// ES6 section 25.2.1.1 GeneratorFunction (p1, p2, ... , pn, body)
    pub unsafe fn GeneratorFunctionConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 25.2.1.1 GeneratorFunction (p1, p2, ... , pn, body)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_GeneratorFunctionConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_GeneratorFunctionConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !CreateDynamicFunction(isolate, args, c"function*".as_ptr()).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn AsyncFunctionConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncFunctionConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncFunctionConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut maybe_func = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !CreateDynamicFunction(isolate, args, c"async function".as_ptr())
        .internal_To_T_const_289_0bbc7(&raw mut maybe_func)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    if !IsJSFunction(maybe_func.internal_op_deref_const_1a7e3()) {
        return maybe_func.internal_op_deref_const_1a7e3();
    }
    // Do not lazily compute eval position for AsyncFunction, as they may not be
    // determined after the function is resumed.
    let func =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(maybe_func, SourceLocation::CurrentIfDebug());
    let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(
                JSFunction::shared(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    Script::GetEvalPosition(isolate, script);
    Tagged_Object::new_TaggedImpl_1_usize(func.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorfunction-constructor
    pub unsafe fn AsyncGeneratorFunctionConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorfunction-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncGeneratorFunctionConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncGeneratorFunctionConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut maybe_func = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !CreateDynamicFunction(isolate, args, c"async function*".as_ptr())
        .internal_To_T_const_289_0bbc7(&raw mut maybe_func)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    if !IsJSFunction(maybe_func.internal_op_deref_const_1a7e3()) {
        return maybe_func.internal_op_deref_const_1a7e3();
    }
    // Do not lazily compute eval position for AsyncFunction, as they may not be
    // determined after the function is resumed.
    let func =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(maybe_func, SourceLocation::CurrentIfDebug());
    let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(
                JSFunction::shared(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    Script::GetEvalPosition(isolate, script);
    Tagged_Object::new_TaggedImpl_1_usize(func.internal_op_deref_const_6bcd5().base.base)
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
    if !IsCallable(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kFunctionBind)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // Allocate the bound function with the given {this_arg} and {args}.
    let target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let mut this_arg = DirectHandle::<JSAny>::internal_new_T_674_84c5b::<Undefined>(
        FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    rt::local!(argv, DirectHandleVector<Object>);
    DirectHandleVector::<Object>::ctor_Isolate_ptr(argv, isolate, args.length().wrapping_sub(2).max(0) as usize);
    let _argv = rt::guard(argv);
    if args.length() > 1 {
        this_arg = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
        for i in 2..args.length() {
            *DirectHandleVector::<Object>::op_index(argv, i.wrapping_sub(2) as usize) =
                DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(i));
        }
    }
    let mut proto = DirectHandle_JSPrototype::new();
    if proto_source == proto_source::kUseTargetPrototype {
        // Determine the prototype of the {target_function}.
        let isolate_3 = isolate;
        if !JSReceiver::GetPrototype(isolate, target).internal_To_T_const_289_0bbc7(&raw mut proto) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    } else if proto_source == proto_source::kNormalFunction {
        let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            JSGlobalObject::native_context(Isolate::global_object(isolate).internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let function_proto = crate::src::objects::contexts::Context::function_prototype(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const crate::src::objects::contexts::Context,
        );
        proto = DirectHandle_JSPrototype::new_T_669::<JSObject>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
            JSObject,
        >(function_proto, isolate));
    } else {
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    let mut function = DirectHandle::<JSBoundFunction>::new();
    let isolate_4 = isolate;
    if !Factory::NewJSBoundFunction(
        Isolate::factory(isolate),
        target,
        this_arg,
        base_Vector_02473::<DirectHandle<Object>>::new_T_usize(
            DirectHandleVector::<Object>::data(argv),
            DirectHandleVector::<Object>::size(argv),
        ),
        proto,
    )
    .internal_To_T_const_289_0bbc7(&raw mut function)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    let result = JSFunctionOrBoundFunctionOrWrappedFunction::CopyNameAndLength(
        isolate,
        DirectHandle::<JSFunctionOrBoundFunctionOrWrappedFunction>::new_T_669::<JSBoundFunction>(function),
        target,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_bound__string_5dccb(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        DirectHandleVector::<Object>::size(argv) as i32,
    );
    if result.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(function.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// ES6 section 19.2.3.2 Function.prototype.bind ( thisArg, ...args )
    pub unsafe fn FunctionPrototypeBind(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.2.3.2 Function.prototype.bind ( thisArg, ...args )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionPrototypeBind(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionPrototypeBind(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    DoFunctionBind(isolate, args, proto_source::kUseTargetPrototype)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-function.prototype.tostring
    pub unsafe fn FunctionPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-function.prototype.tostring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FunctionPrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FunctionPrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    if IsJSBoundFunction(receiver.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            JSBoundFunction::ToString(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSBoundFunction>(
                    receiver,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
            .internal_op_deref_const_6bcd5()
            .base
            .base,
        );
    }
    if IsJSFunction(receiver.internal_op_deref_const_1a7e3()) {
        let mut result = DirectHandle::<String_>::new();
        let isolate_2 = isolate;
        if !JSFunction::ToString(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(receiver, SourceLocation::CurrentIfDebug()),
            kThrowOnError,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base);
    }
    // With the revised toString behavior, all callable objects are valid
    // receivers for this method.
    if IsJSReceiver(receiver.internal_op_deref_const_1a7e3())
        && Map::is_callable(
            HeapObject::map(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
                    receiver.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HeapObject,
            )
            .op_arrow(),
        )
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).function_native_code_string().base.base.base,
        );
    }
    let isolate_3 = isolate;
    Isolate::Throw(
        isolate_3,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                Isolate::factory(isolate_3),
                message_template::kNotGeneric,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Function.prototype.toString".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_Function_string_4b453(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
            .internal_op_deref_const_a21ff()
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
    let function =
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(receiver, SourceLocation::CurrentIfDebug());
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
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    if !IsSloppyNormalJSFunction(receiver.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kStrictPoisonPill)
                    .internal_op_deref_const_a21ff()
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
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(receiver, SourceLocation::CurrentIfDebug()),
    )
    .internal_op_deref_const_1a7e3()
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
    if !IsSloppyNormalJSFunction(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kStrictPoisonPill)
                    .internal_op_deref_const_a21ff()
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
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    if !IsSloppyNormalJSFunction(receiver.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kStrictPoisonPill)
                    .internal_op_deref_const_a21ff()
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
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(receiver, SourceLocation::CurrentIfDebug()),
    )
    .internal_op_deref_const_1a7e3()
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
    if !IsSloppyNormalJSFunction(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kStrictPoisonPill)
                    .internal_op_deref_const_a21ff()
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
