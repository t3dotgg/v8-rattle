// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-function.cc

use crate::include::v8_callbacks::ModifyCodeGenerationFromStringsResult;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::src::api::api::Utils;
use crate::src::base::logging::unreachable;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::{Builtins, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{AllocationType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, SaveAndSwitchContext, assign_return_failure_on_exception, assign_return_on_exception,
    assign_return_on_exception_3, return_result_or_failure, throw_new_error, throw_new_error_return_failure,
};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, HandleScope, direct_handle_tagged, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{HeapObject, is_js_bound_function, is_js_function, is_js_receiver};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction};
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, is_callable};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::{JSAny, JSPrototype};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

#[cfg(not(feature = "libv8.so"))]
/// Returns an embedder-provided source string, if any, or converts {arg} to a
/// string. Throws if the embedder disallows code generation or ToString fails.
/// TODO: Split this into a dedicated GetCodeForEvalCallback to align
/// with HostGetCodeForEval, which only extracts code. CSP and permission
/// validation belong in HostEnsureCanCompileStrings.
pub unsafe fn get_dynamic_function_argument_string(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    arg: DirectHandle<Object>,
    is_code_like: bool,
    modify_callback: Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    v8_context: Local<Context>,
) -> MaybeDirectHandle<String> {
    if is_js_receiver(arg.deref_object()) && modify_callback.is_some() {
        let v8_arg = Utils::to_local_object(arg);
        let mut result: ModifyCodeGenerationFromStringsResult =
            rt::known(modify_callback)(rt::same_bytes(v8_context), rt::same_bytes(v8_arg), is_code_like);
        if Isolate::has_exception(isolate) {
            return MaybeDirectHandle::new();
        }
        if !result.codegen_allowed {
            let error_message = contexts::Context::error_message_for_code_generation_from_strings(
                JSFunction::native_context(target.arrow().arrow().arrow()).arrow() as *mut contexts::Context,
            );
            throw_new_error!(
                isolate,
                new_eval_error_with_args_object(MessageTemplate::CodeGenFromStrings, error_message)
            );
        }
        if !result.modified_source.is_empty() {
            return MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_string(Local::deref(
                &MaybeLocal::to_local_checked(&raw mut result.modified_source),
            )));
        }
    }
    Object::to_string::<_, MaybeDirectHandle<String>, DirectHandle<String>>(isolate, arg)
}

/// ES6 section 19.2.1.1.1 CreateDynamicFunction
pub unsafe fn create_dynamic_function(
    isolate: *mut Isolate,
    args: BuiltinArguments,
    token: *const i8,
) -> MaybeDirectHandle<Object> {
    // Compute number of arguments, ignoring the receiver.
    rt::dcheck!(1 <= args.length());
    let argc = args.length().wrapping_sub(1);
    let target = DirectHandle::from_handle(args.target());
    let target_global_proxy = DirectHandle::with_object(
        <Tagged<JSObject>>::from_tagged(JSFunction::global_proxy(target.arrow().arrow().arrow())),
        isolate,
    );
    if !Builtins::AllowDynamicFunction(isolate, target, target_global_proxy) {
        Isolate::count_usage(isolate, UseCounterFeature::FunctionConstructorReturnedUndefined);
        // TODO(verwaest): We would like to throw using the calling context instead
        // of the entered context but we don't currently have access to that.
        let impl_ = Isolate::handle_scope_implementer(isolate);
        rt::object!(
            save = SaveAndSwitchContext::construct(
                isolate,
                <Tagged<contexts::Context>>::from_tagged(contexts::Context::native_context(
                    HandleScopeImplementer::last_entered_context(impl_).arrow().arrow().arrow()
                        as *const contexts::Context
                ))
            )
        );
        throw_new_error!(isolate, new_type_error(MessageTemplate::NoAccess));
    }
    // Whether the overall constructed function should be treated as
    // code-like, for use by Compiler::get_function_from_string below.
    let modify_callback = Isolate::modify_code_gen_callback(isolate);
    let v8_context = Utils::to_local_native_context(direct_handle_tagged::<NativeContext, Tagged<NativeContext>>(
        JSFunction::native_context(target.arrow().arrow().arrow()),
        isolate,
    ));
    // Use an embedder-provided source string when available; otherwise, fall
    // back to ToString().
    rt::scoped!(DirectHandleVector<String>, parameter_strings = DirectHandleVector::<String>::new(isolate));
    if argc > 1 {
        DirectHandleVector::reserve(&raw mut parameter_strings, (argc - 1) as usize);
    }
    // A call with no arguments has nothing trustworthy to base "code-like"
    // on, so it starts false instead of true.
    let mut is_code_like = argc > 0;
    let mut body_string = DirectHandle::<String>::from_handle_internalized_string(
        FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    let mut i: i32 = 1;
    while i <= argc {
        let arg = DirectHandle::from_handle(args.at::<Object>(i));
        let argument_is_code_like = Object::is_code_like(arg.deref_object(), isolate);
        is_code_like &= argument_is_code_like;
        let mut argument_string = DirectHandle::<String>::new();
        assign_return_on_exception!(
            &raw mut argument_string,
            get_dynamic_function_argument_string(
                isolate,
                target,
                arg,
                argument_is_code_like,
                modify_callback,
                v8_context
            )
        );
        if i < argc {
            DirectHandleVector::push_back(&raw mut parameter_strings, argument_string);
        } else {
            body_string = argument_string;
        }
        i = i.wrapping_add(1);
    }
    // Build the source string.
    let mut source = DirectHandle::<String>::new();
    let parameters_end_pos: i32;
    {
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        IncrementalStringBuilder::append_character(builder, b'(');
        IncrementalStringBuilder::append_c_string(builder, token);
        IncrementalStringBuilder::append_c_string_literal::<12, _>(builder, rt::literal(b" anonymous(\0"));
        let mut i: usize = 0;
        while i < DirectHandleVector::size(&raw const parameter_strings) {
            if i > 0 {
                IncrementalStringBuilder::append_character(builder, b',');
            }
            IncrementalStringBuilder::append_string_string(
                builder,
                *DirectHandleVector::index_mut(&raw mut parameter_strings, i),
            );
            i += 1;
        }
        IncrementalStringBuilder::append_character(builder, b'\n');
        parameters_end_pos = IncrementalStringBuilder::length(builder);
        IncrementalStringBuilder::append_c_string_literal::<5, _>(builder, rt::literal(b") {\n\0"));
        IncrementalStringBuilder::append_string_string(builder, body_string);
        IncrementalStringBuilder::append_c_string_literal::<4, _>(builder, rt::literal(b"\n})\0"));
        assign_return_on_exception!(
            &raw mut source,
            IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError)
        );
    }
    // Compile the string in the constructor and not a helper so that errors to
    // come from here.
    let mut function = DirectHandle::<JSFunction>::new();
    assign_return_on_exception!(
        &raw mut function,
        Compiler::get_function_from_string(
            isolate,
            direct_handle_tagged::<NativeContext, Tagged<NativeContext>>(
                JSFunction::native_context(target.arrow().arrow().arrow()),
                isolate
            ),
            Handle::from_handle(indirect_handle_with_isolate(source, isolate)),
            parameters_end_pos,
            is_code_like
        )
    );
    let mut result = DirectHandle::<Object>::new();
    assign_return_on_exception_3!(
        &raw mut result,
        Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_function(function),
            DirectHandle::from_direct_handle_js_object(target_global_proxy),
            ConstVector::new()
        )
    );
    function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(result);
    SharedFunctionInfo::set_name_should_print_as_anonymous(
        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        true,
    );
    // If new.target is equal to target then the function created
    // is already correctly setup and nothing else should be done
    // here. But if new.target is not equal to target then we are
    // have a Function builtin subclassing case and therefore the
    // function has wrong initial map. To fix that we create a new
    // function object with correct initial map.
    let unchecked_new_target = DirectHandle::<Object>::from_handle_heap_object(args.new_target());
    if !is_undefined_object(unchecked_new_target.deref_object())
        && !unchecked_new_target.is_identical_to_direct_handle(target)
    {
        let new_target = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(unchecked_new_target);
        let mut initial_map = DirectHandle::<Map>::new();
        assign_return_on_exception_3!(&raw mut initial_map, JSFunction::get_derived_map(isolate, target, new_target));
        let shared_info = DirectHandle::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
        let context = DirectHandle::with_object(JSFunction::context(function.arrow().arrow().arrow()), isolate);
        {
            rt::local!(t = JSFunctionBuilder::construct(isolate, shared_info, context));
            function = DirectHandle::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_allocation_type(
                JSFunctionBuilder::set_map(t, initial_map),
                AllocationType::Young,
            )));
        }
    }
    MaybeDirectHandle::<Object>::from_direct_handle_js_function(function)
}

impl CppBuiltin {
    /// ES6 section 19.2.1.1 Function ( p1, p2, ... , pn, body )
    pub unsafe fn FunctionConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.2.1.1 Function ( p1, p2, ... , pn, body )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_function_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_function_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut result,
        create_dynamic_function(isolate, args, c"function".as_ptr())
    );
    result.deref_object()
}

impl CppBuiltin {
    /// ES6 section 25.2.1.1 GeneratorFunction (p1, p2, ... , pn, body)
    pub unsafe fn GeneratorFunctionConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 25.2.1.1 GeneratorFunction (p1, p2, ... , pn, body)
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_generator_function_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_generator_function_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return_result_or_failure!(isolate, create_dynamic_function(isolate, args, c"function*".as_ptr()));
}

impl CppBuiltin {
    pub unsafe fn AsyncFunctionConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_async_function_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_function_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut maybe_func = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut maybe_func,
        create_dynamic_function(isolate, args, c"async function".as_ptr())
    );
    if !is_js_function(maybe_func.deref_object()) {
        return maybe_func.deref_object();
    }
    // Do not lazily compute eval position for AsyncFunction, as they may not be
    // determined after the function is resumed.
    let func = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(maybe_func);
    let script = DirectHandle::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(
            JSFunction::shared(func.arrow().arrow().arrow()).arrow(),
        )),
        isolate,
    );
    Script::get_eval_position(isolate, script);
    TaggedObject::from_tagged_impl(func.deref().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorfunction-constructor
    pub unsafe fn AsyncGeneratorFunctionConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorfunction-constructor
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_async_generator_function_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_generator_function_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut maybe_func = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut maybe_func,
        create_dynamic_function(isolate, args, c"async function*".as_ptr())
    );
    if !is_js_function(maybe_func.deref_object()) {
        return maybe_func.deref_object();
    }
    // Do not lazily compute eval position for AsyncFunction, as they may not be
    // determined after the function is resumed.
    let func = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(maybe_func);
    let script = DirectHandle::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(
            JSFunction::shared(func.arrow().arrow().arrow()).arrow(),
        )),
        isolate,
    );
    Script::get_eval_position(isolate, script);
    TaggedObject::from_tagged_impl(func.deref().base.base)
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProtoSource {
    NormalFunction,
    UseTargetPrototype,
}

pub unsafe fn do_function_bind(
    isolate: *mut Isolate,
    args: BuiltinArguments,
    proto_source: ProtoSource,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::dcheck!(1 <= args.length());
    if !is_callable(args.receiver().deref_2().base) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::FunctionBind));
    }
    // Allocate the bound function with the given {this_arg} and {args}.
    let target = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let mut this_arg = DirectHandle::<JSAny>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    rt::scoped!(
        DirectHandleVector<Object>,
        argv = DirectHandleVector::<Object>::new_isolate(isolate, args.length().wrapping_sub(2).max(0) as usize)
    );
    if args.length() > 1 {
        this_arg = DirectHandle::from_handle(args.at::<JSAny>(1));
        for i in 2..args.length() {
            *DirectHandleVector::index_mut(&raw mut argv, (i - 2) as usize) =
                DirectHandle::from_handle(args.at::<Object>(i));
        }
    }
    let mut proto = DirectHandle::<JSPrototype>::new();
    if matches!(proto_source, ProtoSource::UseTargetPrototype) {
        // Determine the prototype of the {target_function}.
        assign_return_failure_on_exception!(isolate, &raw mut proto, JSReceiver::get_prototype(isolate, target));
    } else if matches!(proto_source, ProtoSource::NormalFunction) {
        let native_context = DirectHandle::with_object(
            JSGlobalObject::native_context(Isolate::global_object(isolate).arrow().arrow()),
            isolate,
        );
        let function_proto =
            contexts::Context::function_prototype(native_context.arrow().arrow().arrow() as *const contexts::Context);
        proto = DirectHandle::<JSPrototype>::from_direct_handle_js_object(direct_handle_tagged::<
            JSObject,
            Tagged<JSObject>,
        >(function_proto, isolate));
    } else {
        unreachable!();
    }
    let mut function = DirectHandle::<JSBoundFunction>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut function,
        Factory::new_js_bound_function(
            Isolate::factory(isolate),
            target,
            this_arg,
            Vector::with_data(DirectHandleVector::data_mut(&raw mut argv), DirectHandleVector::size(&raw const argv)),
            proto
        )
    );
    let result = JSFunctionOrBoundFunctionOrWrappedFunction::copy_name_and_length(
        isolate,
        DirectHandle::from_direct_handle_js_bound_function(function),
        target,
        DirectHandle::from_handle_internalized_string(FactoryBase::bound__string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        DirectHandleVector::size(&raw const argv) as i32,
    );
    if result.is_nothing() {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(function.deref().base.base)
}

impl CppBuiltin {
    /// ES6 section 19.2.3.2 Function.prototype.bind ( thisArg, ...args )
    pub unsafe fn FunctionPrototypeBind(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.2.3.2 Function.prototype.bind ( thisArg, ...args )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_function_prototype_bind(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_function_prototype_bind(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    do_function_bind(isolate, args, ProtoSource::UseTargetPrototype)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-function.prototype.tostring
    pub unsafe fn FunctionPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-function.prototype.tostring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_function_prototype_to_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_function_prototype_to_string(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    if is_js_bound_function(receiver.deref_object()) {
        return TaggedObject::from_tagged_impl(
            JSBoundFunction::to_string(isolate, cast::<JSBoundFunction, Object, _, _>(receiver)).deref().base.base,
        );
    }
    if is_js_function(receiver.deref_object()) {
        return_result_or_failure!(
            isolate,
            JSFunction::to_string(isolate, cast::<JSFunction, Object, _, _>(receiver), ShouldThrow::ThrowOnError),
            String
        );
    }
    // With the revised toString behavior, all callable objects are valid
    // receivers for this method.
    if is_js_receiver(receiver.deref_object())
        && Map::is_callable(
            HeapObject::map(
                cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(receiver.deref_object()).arrow() as *const HeapObject
            )
            .arrow(),
        )
    {
        return TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).function_native_code_string().base.base.base,
        );
    }
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_2_args_internalized_string_string(
            MessageTemplate::NotGeneric,
            FactoryBase::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"Function.prototype.toString".as_ptr(),
                AllocationType::Young
            ),
            FactoryBase::function_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
        )
    );
}

pub unsafe fn is_sloppy_normal_js_function(receiver: TaggedObject) -> bool {
    if !is_js_function(receiver) {
        return false;
    }
    let function = cast::<JSFunction, Object, _, Tagged<JSFunction>>(receiver);
    SharedFunctionInfo::is_sloppy_normal_js_function(JSFunction::shared(function.arrow()).arrow())
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeLegacyArgumentsGetter(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_function_prototype_legacy_arguments_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_function_prototype_legacy_arguments_getter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    if !is_sloppy_normal_js_function(receiver.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::StrictPoisonPill));
    }
    // Only count if we hit the non-throwing, compat behavior.
    Isolate::count_usage(isolate, UseCounterFeature::FunctionPrototypeArguments);
    Accessors::get_legacy_function_arguments(isolate, cast::<JSFunction, Object, _, _>(receiver)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeLegacyArgumentsSetter(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_function_prototype_legacy_arguments_setter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_function_prototype_legacy_arguments_setter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_sloppy_normal_js_function(args.receiver().deref_2().base) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::StrictPoisonPill));
    }
    // Only count if we hit the non-throwing, compat behavior.
    Isolate::count_usage(isolate, UseCounterFeature::FunctionPrototypeArguments);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeLegacyCallerGetter(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_function_prototype_legacy_caller_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_function_prototype_legacy_caller_getter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    if !is_sloppy_normal_js_function(receiver.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::StrictPoisonPill));
    }
    // Only count if we hit the non-throwing, compat behavior.
    Isolate::count_usage(isolate, UseCounterFeature::FunctionPrototypeCaller);
    Accessors::get_legacy_function_caller(isolate, cast::<JSFunction, Object, _, _>(receiver)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn FunctionPrototypeLegacyCallerSetter(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_function_prototype_legacy_caller_setter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_function_prototype_legacy_caller_setter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_sloppy_normal_js_function(args.receiver().deref_2().base) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::StrictPoisonPill));
    }
    // Only count if we hit the non-throwing, compat behavior.
    Isolate::count_usage(isolate, UseCounterFeature::FunctionPrototypeCaller);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/builtins/builtins_function.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
