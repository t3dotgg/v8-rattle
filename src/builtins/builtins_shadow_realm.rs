// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-shadow-realm.cc

use crate::lib::utility::pair;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{AllocationType, NO_SOURCE_POSITION, NewJSObjectType, ParseRestriction};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, SaveAndSwitchContext, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_5, throw_new_error, throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{HeapObject, is_js_receiver, is_js_shadow_realm, is_string};
use crate::src::objects::js_function::{JSFunction, JSWrappedFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

/// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm-constructor
pub unsafe fn builtin_impl_shadow_realm_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_internalized_string(
                MessageTemplate::ConstructorNotFunction,
                isolate.factory().shadow_realm_string()
            )
        );
    }
    // [[Construct]]
    let target = <DirectHandle<JSFunction>>::from_handle(args.target());
    let new_target = <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(
        args.new_target(),
    ));
    // 3. Let realmRec be CreateRealm().
    // 5. Let context be a new execution context.
    // 6. Set the Function of context to null.
    // 7. Set the Realm of context to realmRec.
    // 8. Set the ScriptOrModule of context to null.
    // 10. Perform ? SetRealmGlobalObject(realmRec, undefined, undefined).
    // 11. Perform ? SetDefaultGlobalBindings(O.[[ShadowRealm]]).
    // 12. Perform ? HostInitializeShadowRealm(O.[[ShadowRealm]]).
    // These steps are combined in
    // Isolate::run_host_create_shadow_realm_context_callback and Context::New.
    // The host operation is hoisted for not creating a half-initialized
    // ShadowRealm object, which can fail the heap verification.
    let mut native_context = <DirectHandle<NativeContext>>::new();
    assign_return_failure_on_exception!(
        isolate,
        native_context.p(),
        isolate.run_host_create_shadow_realm_context_callback()
    );
    // 2. Let O be ? OrdinaryCreateFromConstructor(NewTarget,
    // "%ShadowRealm.prototype%", « [[ShadowRealm]], [[ExecutionContext]] »).
    let mut result = <DirectHandle<JSObject>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        result.p(),
        JSObject::make(target, new_target, DirectHandle::new(), NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper)
    );
    let o = cast::<JSShadowRealm, JSObject, _, DirectHandle<JSShadowRealm>>(result);
    // 4. Set O.[[ShadowRealm]] to realmRec.
    // 9. Set O.[[ExecutionContext]] to context.
    o.set_native_context(native_context.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    // 13. Return O.
    TaggedObject::from_tagged_impl(o.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ShadowRealmConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm-constructor
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_shadow_realm_constructor(args, isolate).ptr()
    }
}

/// https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
pub unsafe fn get_wrapped_value(
    isolate: Ptr<Isolate>,
    creation_context: DirectHandle<NativeContext>,
    value: Handle<Object>,
) -> MaybeDirectHandle<Object> {
    // 1. If Type(value) is Object, then
    if !is_js_receiver(value.deref_object()) {
        // 2. Return value.
        return MaybeDirectHandle::from_handle::<Object, _>(value);
    }
    // 1a. If IsCallable(value) is false, throw a TypeError exception.
    if !is_callable(value.deref_object()) {
        // The type_error thrown is created with creation Realm's type_error
        // constructor instead of the executing Realm's.
        throw_new_error!(
            isolate,
            new_error_js_function_object(
                direct_handle_tagged::<JSFunction, _, Handle_2<JSFunction>>(
                    creation_context.type_error_function(),
                    isolate
                ),
                MessageTemplate::NotCallable,
                value
            )
        );
    }
    // 1b. Return ? WrappedFunctionCreate(callerRealm, value).
    JSWrappedFunction::create(
        isolate,
        creation_context,
        DirectHandle::from_handle(cast::<JSReceiver, Object, _, Handle_2<JSReceiver>>(value)),
    )
}

/// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.evaluate
pub unsafe fn builtin_impl_shadow_realm_prototype_evaluate(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source_text = args.at_or_undefined(isolate, 1);
    let factory = isolate.factory();
    // 1. Let O be this value.
    // 2. Perform ? ValidateShadowRealmObject(O).
    if !is_js_shadow_realm(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"ShadowRealm.prototype.evaluate".p(),
                            AllocationType::Young,
                        ),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let shadow_realm = cast::<JSShadowRealm, JSAny, _, Handle_2<JSShadowRealm>>(args.receiver());
    // 3. If Type(sourceText) is not String, throw a TypeError exception.
    if !is_string(source_text.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::InvalidShadowRealmEvaluateSourceText));
    }
    // 4. Let callerRealm be the current Realm Record.
    let caller_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    // 5. Let evalRealm be O.[[ShadowRealm]].
    let eval_context = <DirectHandle<NativeContext>>::with_object(shadow_realm.native_context(), isolate);
    // 6. Return ? PerformShadowRealmEval(sourceText, callerRealm, evalRealm).

    // PerformShadowRealmEval
    // https://tc39.es/proposal-shadowrealm/#sec-performshadowrealmeval
    // 1. Perform ? HostEnsureCanCompileStrings(callerRealm, evalRealm).
    // Run embedder pre-checks before executing the source code.
    let pair { first: validated_source, second: unhandled_object } =
        Compiler::validate_dynamic_compilation_source(isolate, eval_context, source_text, false);
    if unhandled_object {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::InvalidShadowRealmEvaluateSourceText));
    }
    let eval_global_proxy =
        <DirectHandle<JSObject>>::with_object(<Tagged<JSObject>>::from_tagged(eval_context.global_proxy()), isolate);
    let mut result = MaybeHandle::<Object>::new();
    let mut is_parse_failed = false;
    {
        // 8. If runningContext is not already suspended, suspend runningContext.
        // 9. Let evalContext be a new ECMAScript code execution context.
        // 10. Set evalContext's Function to null.
        // 11. Set evalContext's Realm to evalRealm.
        // 12. Set evalContext's ScriptOrModule to null.
        // 13. Set evalContext's VariableEnvironment to varEnv.
        // 14. Set evalContext's LexicalEnvironment to lexEnv.
        // 15. Set evalContext's PrivateEnvironment to null.
        // 16. Push evalContext onto the execution context stack; evalContext is now
        // the running execution context.
        rt::object!(save = SaveAndSwitchContext::construct(isolate, Tagged::from_tagged(eval_context.deref())));
        // 2. Perform the following substeps in an implementation-defined order,
        // possibly interleaving parsing and error detection:
        // 2a. Let script be ParseText(! StringToCodePoints(sourceText), Script).
        // 2b. If script is a List of errors, throw a SyntaxError exception.
        // 2c. If script Contains ScriptBody is false, return undefined.
        // 2d. Let body be the ScriptBody of script.
        // 2e. If body Contains NewTarget is true, throw a SyntaxError
        // exception.
        // 2f. If body Contains SuperProperty is true, throw a SyntaxError
        // exception.
        // 2g. If body Contains SuperCall is true, throw a SyntaxError exception.
        // 3. Let strictEval be IsStrict of script.
        // 4. Let runningContext be the running execution context.
        // 5. Let lexEnv be NewDeclarativeEnvironment(evalRealm.[[GlobalEnv]]).
        // 6. Let varEnv be evalRealm.[[GlobalEnv]].
        // 7. If strictEval is true, set varEnv to lexEnv.
        let mut function = <DirectHandle<JSFunction>>::new();
        let maybe_function = Compiler::get_function_from_validated_string(
            isolate,
            eval_context,
            validated_source,
            ParseRestriction::NO_PARSE_RESTRICTION,
            NO_SOURCE_POSITION,
        );
        if maybe_function.is_null() {
            is_parse_failed = true;
        } else {
            function = maybe_function.to_handle_checked();
            // 17. Let result be EvalDeclarationInstantiation(body, varEnv,
            // lexEnv, null, strictEval).
            // 18. If result.[[Type]] is normal, then
            // 18a. a. Set result to Completion(Evaluation of body).
            // 19. If result.[[Type]] is normal and result.[[Value]] is empty, then
            // 19a. Set result to NormalCompletion(undefined).
            result = Execution::call(
                isolate,
                DirectHandle::from_direct_handle_js_function(function),
                DirectHandle::from_direct_handle_js_object(eval_global_proxy),
                Vector::new(),
            );
            // 20. Suspend evalContext and remove it from the execution context stack.
            // 21. Resume the context that is now on the top of the execution context
            // stack as the running execution context. Done by the scope.
        }
    }
    if result.is_null() {
        rt::dcheck!(isolate.has_exception());
        if isolate.is_execution_terminating() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        let exception = Handle::<Object>::with_object_object(isolate.exception(), isolate);
        isolate.clear_internal_exception();
        if is_parse_failed {
            let error_object = cast::<JSObject, Object, _, Handle_2<JSObject>>(exception);
            let message = cast::<String, Object, _, Handle_2<String>>(JSReceiver::get_data_property_isolate(
                isolate,
                DirectHandle::from_handle_js_object(error_object),
                DirectHandle::from_handle_internalized_string(factory.message_string()),
                AllowAllocation::new(true),
            ));
            return isolate.re_throw(TaggedObject::from_tagged_impl(
                factory
                    .new_error_js_function_string(
                        DirectHandle::from_handle(isolate.syntax_error_function()),
                        DirectHandle::from_handle(message),
                        DirectHandle::new(),
                    )
                    .deref()
                    .base
                    .base,
            ));
        }
        // 22. If result.[[Type]] is not NORMAL, then
        // 22a. Let copiedError be CreateTypeErrorCopy(callerRealm,
        // result.[[Value]]). 22b. Return ThrowCompletion(copiedError).
        let string = Object::no_side_effects_to_string(isolate, DirectHandle::from_handle(exception));
        throw_new_error_return_failure!(
            isolate,
            shadow_realm_new_type_error_copy(
                DirectHandle::<Object, Handle<Object>>::from_handle(exception),
                MessageTemplate::CallShadowRealmEvaluateThrew,
                string
            )
        );
    }
    // 23. Return ? GetWrappedValue(callerRealm, result.[[Value]]).
    let mut wrapped_result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        wrapped_result.p(),
        get_wrapped_value(isolate, caller_context, result.to_handle_checked_2())
    );
    wrapped_result.deref_object()
}

impl CppBuiltin {
    pub unsafe fn ShadowRealmPrototypeEvaluate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.evaluate
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_shadow_realm_prototype_evaluate(args, isolate).ptr()
    }
}
