// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-shadow-realm.cc

use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::utility::PairStringMaybeDirectHandle;
use crate::opaque::AllowAllocationTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{AllocationType, NO_SOURCE_POSITION, NewJSObjectType, ParseRestriction};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, SaveAndSwitchContext, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::{HeapObject, is_js_receiver, is_js_shadow_realm, is_string};
use crate::src::objects::js_function::{JSFunction, JSWrappedFunction};
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;

/// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm-constructor
pub unsafe fn builtin_impl_shadow_realm_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_internalized_string(
                    Isolate::factory(isolate),
                    MessageTemplate::ConstructorNotFunction,
                    FactoryBase::<Factory>::shadow_realm_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::from_handle(args.target());
    let new_target =
        DirectHandle::<JSReceiver>::from_handle(
            cast::<Handle<HeapObject>, Handle<JSReceiver>, JSReceiver, HeapObject>(args.new_target()),
        );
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
    let mut native_context = DirectHandle::<NativeContext>::new();
    assign_return_failure_on_exception!(
        &raw mut native_context,
        Isolate::run_host_create_shadow_realm_context_callback(isolate),
        isolate
    );
    // 2. Let O be ? OrdinaryCreateFromConstructor(NewTarget,
    // "%ShadowRealm.prototype%", « [[ShadowRealm]], [[ExecutionContext]] »).
    let mut result = DirectHandle::<JSObject>::new();
    assign_return_failure_on_exception_2!(
        &raw mut result,
        JSObject::make(
            target,
            new_target,
            DirectHandle::<AllocationSite>::new(),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper
        ),
        isolate
    );
    let o = cast::<DirectHandle<JSObject>, DirectHandle<JSShadowRealm>, JSShadowRealm, JSObject>(result);
    // 4. Set O.[[ShadowRealm]] to realmRec.
    // 9. Set O.[[ExecutionContext]] to context.
    JSShadowRealm::set_native_context(
        o.arrow().arrow().arrow(),
        native_context.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 13. Return O.
    TaggedObject::from_tagged_impl(o.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ShadowRealmConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_shadow_realm_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
pub unsafe fn get_wrapped_value(
    isolate: *mut Isolate,
    creation_context: DirectHandle<NativeContext>,
    value: Handle<Object>,
) -> MaybeDirectHandle<Object> {
    // 1. If Type(value) is Object, then
    if !is_js_receiver(value.deref_object()) {
        // 2. Return value.
        return MaybeDirectHandle::from_handle::<Object>(value);
    }
    // 1a. If IsCallable(value) is false, throw a TypeError exception.
    if !is_callable(value.deref_object()) {
        // The type_error thrown is created with creation Realm's type_error
        // constructor instead of the executing Realm's.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_error_js_function::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
                        Context::type_error_function(creation_context.arrow().arrow().arrow() as *const Context),
                        isolate,
                    ),
                    MessageTemplate::NotCallable,
                    value,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 1b. Return ? WrappedFunctionCreate(callerRealm, value).
    JSWrappedFunction::create(
        isolate,
        creation_context,
        DirectHandle::<JSReceiver>::from_handle(cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(value)),
    )
}

/// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.evaluate
pub unsafe fn builtin_impl_shadow_realm_prototype_evaluate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source_text = args.at_or_undefined(isolate, 1);
    let factory = Isolate::factory(isolate);
    // 1. Let O be this value.
    // 2. Perform ? ValidateShadowRealmObject(O).
    if !is_js_shadow_realm(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"ShadowRealm.prototype.evaluate".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let shadow_realm = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSShadowRealm>, JSShadowRealm, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    // 3. If Type(sourceText) is not String, throw a TypeError exception.
    if !is_string(source_text.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidShadowRealmEvaluateSourceText,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Let callerRealm be the current Realm Record.
    let caller_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    // 5. Let evalRealm be O.[[ShadowRealm]].
    let eval_context = DirectHandle::<NativeContext>::with_object(
        JSShadowRealm::native_context(shadow_realm.arrow().arrow()),
        isolate,
    );
    // 6. Return ? PerformShadowRealmEval(sourceText, callerRealm, evalRealm).

    // PerformShadowRealmEval
    // https://tc39.es/proposal-shadowrealm/#sec-performshadowrealmeval
    // 1. Perform ? HostEnsureCanCompileStrings(callerRealm, evalRealm).
    // Run embedder pre-checks before executing the source code.
    let PairStringMaybeDirectHandle { first: validated_source, second: unhandled_object } =
        Compiler::validate_dynamic_compilation_source(isolate, eval_context, source_text, false);
    if unhandled_object {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidShadowRealmEvaluateSourceText,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let eval_global_proxy = DirectHandle::<JSObject>::with_object(
        <Tagged<JSObject>>::from_tagged::<JSGlobalProxy>(NativeContext::global_proxy(
            eval_context.arrow().arrow().arrow(),
        )),
        isolate,
    );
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
        rt::object!(
            save = SaveAndSwitchContext::construct(
                isolate,
                <Tagged<Context>>::from_tagged::<NativeContext>(eval_context.deref())
            )
        );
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
        let mut function = DirectHandle::<JSFunction>::new();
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
                DirectHandle::<Object>::from_direct_handle_js_function(function),
                DirectHandle::<Object>::from_direct_handle_js_object(eval_global_proxy),
                ConstVector::<DirectHandle<Object>>::new(),
            );
            // 20. Suspend evalContext and remove it from the execution context stack.
            // 21. Resume the context that is now on the top of the execution context
            // stack as the running execution context. Done by the scope.
        }
    }
    if result.base.is_null() {
        if Isolate::is_execution_terminating(isolate) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        let exception = Handle::<Object>::with_object_object(Isolate::exception(isolate), isolate);
        Isolate::clear_internal_exception(isolate);
        if is_parse_failed {
            let error_object = cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(exception);
            let message =
                cast::<Handle<Object>, Handle<String>, String, Object>(JSReceiver::get_data_property_isolate(
                    isolate,
                    DirectHandle::<JSReceiver>::from_handle_js_object(error_object),
                    DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::message_string::<
                        Isolate,
                    >(
                        factory as *mut FactoryBase<Factory>
                    )),
                    StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                ));
            return Isolate::re_throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error_js_function_string_2(
                        factory,
                        DirectHandle::<JSFunction>::from_handle(Isolate::syntax_error_function(isolate)),
                        DirectHandle::<String>::from_handle(message),
                        DirectHandle::<Object>::new(),
                    )
                    .deref()
                    .base
                    .base,
                ),
            );
        }
        // 22. If result.[[Type]] is not NORMAL, then
        // 22a. Let copiedError be CreateTypeErrorCopy(callerRealm,
        // result.[[Value]]). 22b. Return ThrowCompletion(copiedError).
        let string = Object::no_side_effects_to_string(isolate, DirectHandle::<Object>::from_handle(exception));
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::shadow_realm_new_type_error_copy(
                    Isolate::factory(isolate),
                    DirectHandle::<Object>::from_handle(exception),
                    MessageTemplate::CallShadowRealmEvaluateThrew,
                    string,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 23. Return ? GetWrappedValue(callerRealm, result.[[Value]]).
    let mut wrapped_result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut wrapped_result,
        get_wrapped_value(isolate, caller_context, result.to_handle_checked()),
        isolate
    );
    wrapped_result.deref_object()
}

impl CppBuiltin {
    pub unsafe fn ShadowRealmPrototypeEvaluate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.evaluate
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_shadow_realm_prototype_evaluate(args, isolate).base.ptr()
    }
}
