// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-shadow-realm.cc

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{NO_PARSE_RESTRICTION, allocation_type, kNoSourcePosition, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__utility::pair::pair_MaybeDirectHandle_String__bool;
use crate::src::copies::lib::tuple::{tie_MaybeDirectHandle_String__bool, tuple_1999};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver,
    DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_String_, HandleScope,
    Handle_Object, direct_handle_JSFunction,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeDirectHandle_String_, MaybeHandle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_JSObject_Object_Handle, Cast_JSReceiver_HeapObject_Handle, Cast_JSReceiver_Object_Handle,
    Cast_JSShadowRealm_JSAny_Handle, Cast_JSShadowRealm_c858, Cast_String__Object_Handle,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::{IsJSReceiver, IsJSShadowRealm, IsString};
use crate::src::objects::js_function::JSWrappedFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::tagged::{Tagged_Context, Tagged_JSObject, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Builtin_Impl_ShadowRealmConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_InternalizedString(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::ShadowRealm_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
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
    // Isolate::RunHostCreateShadowRealmContextCallback and Context::New.
    // The host operation is hoisted for not creating a half-initialized
    // ShadowRealm object, which can fail the heap verification.
    let mut native_context = DirectHandle_NativeContext::new();
    let isolate___2 = isolate;
    if !Isolate::RunHostCreateShadowRealmContextCallback(isolate).To_NativeContext(&raw mut native_context) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // 2. Let O be ? OrdinaryCreateFromConstructor(NewTarget,
    // "%ShadowRealm.prototype%", « [[ShadowRealm]], [[ExecutionContext]] »).
    let mut result = DirectHandle_JSObject::new();
    let isolate___3 = isolate;
    if !JSObject::New(
        target,
        new_target,
        DirectHandle_AllocationSite::new(),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    )
    .To_JSObject_DirectHandle_JSObject_ptr(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    let O = Cast_JSShadowRealm_c858(result, SourceLocation::CurrentIfDebug());
    // 4. Set O.[[ShadowRealm]] to realmRec.
    // 9. Set O.[[ExecutionContext]] to context.
    JSShadowRealm::set_native_context(
        O.op_arrow().op_arrow().op_arrow(),
        native_context.op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    // 13. Return O.
    Tagged_Object::new_TaggedImpl_1_usize(O.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ShadowRealmConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ShadowRealmConstructor(args, isolate).base.ptr()
    }
}

// https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
pub unsafe fn GetWrappedValue(
    isolate: *mut Isolate,
    creation_context: DirectHandle_NativeContext,
    value: Handle_Object,
) -> MaybeDirectHandle_Object {
    // 1. If Type(value) is Object, then
    if !IsJSReceiver(value.op_deref()) {
        // 2. Return value.
        return MaybeDirectHandle_Object::new_Object(value);
    }
    // 1a. If IsCallable(value) is false, throw a TypeError exception.
    if !IsCallable(value.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewError_Handle_Object_DirectHandle_JSFunction(
                    Isolate::factory(isolate__),
                    direct_handle_JSFunction(
                        Context::type_error_function(
                            creation_context.op_arrow().op_arrow().op_arrow() as *const Context
                        ),
                        isolate,
                    ),
                    message_template::kNotCallable,
                    value,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    // 1b. Return ? WrappedFunctionCreate(callerRealm, value).
    JSWrappedFunction::Create(
        isolate,
        creation_context,
        DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_Object_Handle(value, SourceLocation::CurrentIfDebug())),
    )
}

pub unsafe fn Builtin_Impl_ShadowRealmPrototypeEvaluate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source_text = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let factory = Isolate::factory(isolate);
    if !IsJSShadowRealm(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"ShadowRealm.prototype.evaluate".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let shadow_realm =
        Cast_JSShadowRealm_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If Type(sourceText) is not String, throw a TypeError exception.
    if !IsString(source_text.op_deref()) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(
                    Isolate::factory(isolate___2),
                    message_template::kInvalidShadowRealmEvaluateSourceText,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Let callerRealm be the current Realm Record.
    let caller_context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
    // 5. Let evalRealm be O.[[ShadowRealm]].
    let eval_context = DirectHandle_NativeContext::new_Tagged_NativeContext(
        JSShadowRealm::native_context(shadow_realm.op_arrow().op_arrow()),
        isolate,
    );
    // PerformShadowRealmEval
    // https://tc39.es/proposal-shadowrealm/#sec-performshadowrealmeval
    // 1. Perform ? HostEnsureCanCompileStrings(callerRealm, evalRealm).
    // Run embedder pre-checks before executing the source code.
    let mut validated_source = MaybeDirectHandle_String_::new();
    let mut unhandled_object = false;
    let mut t_2: pair_MaybeDirectHandle_String__bool =
        Compiler::ValidateDynamicCompilationSource(isolate, eval_context, source_text, false);
    tuple_1999::op_assign_MaybeDirectHandle_String__bool_0(
        &mut tie_MaybeDirectHandle_String__bool(&raw mut validated_source, &raw mut unhandled_object),
        &raw mut t_2,
    );
    if unhandled_object {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(
                    Isolate::factory(isolate___3),
                    message_template::kInvalidShadowRealmEvaluateSourceText,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let eval_global_proxy = DirectHandle_JSObject::new_Tagged_JSObject(
        Tagged_JSObject::new_JSGlobalProxy(NativeContext::global_proxy(eval_context.op_arrow().op_arrow().op_arrow())),
        isolate,
    );
    let mut result = MaybeHandle_Object::new();
    let mut is_parse_failed: bool = false;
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
        let mut save = rt::room!(SaveAndSwitchContext);
        SaveAndSwitchContext::ctor(&raw mut save, isolate, Tagged_Context::new_NativeContext(eval_context.op_deref()));
        let _save = rt::guard(&raw mut save);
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
        let mut function = DirectHandle_JSFunction::new();
        let maybe_function = Compiler::GetFunctionFromValidatedString(
            isolate,
            eval_context,
            validated_source,
            NO_PARSE_RESTRICTION,
            kNoSourcePosition,
        );
        if maybe_function.is_null() {
            is_parse_failed = true;
        } else {
            function = maybe_function.ToHandleChecked();
            // 17. Let result be EvalDeclarationInstantiation(body, varEnv,
            // lexEnv, null, strictEval).
            // 18. If result.[[Type]] is normal, then
            // 18a. a. Set result to Completion(Evaluation of body).
            // 19. If result.[[Type]] is normal and result.[[Value]] is empty, then
            // 19a. Set result to NormalCompletion(undefined).
            result = Execution::Call(
                isolate,
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(eval_global_proxy),
                Vector_const_DirectHandle_Object::new(),
            );
        }
    }
    if result.base.is_null() {
        if Isolate::is_execution_terminating(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        let exception = Handle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
        Isolate::clear_internal_exception(isolate);
        if is_parse_failed {
            let error_object = Cast_JSObject_Object_Handle(exception, SourceLocation::CurrentIfDebug());
            let message = Cast_String__Object_Handle(
                JSReceiver::GetDataProperty_Isolate_ptr(
                    isolate,
                    DirectHandle_JSReceiver::new_JSObject(error_object),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::message_string(
                        factory as *mut FactoryBase_Factory,
                    )),
                    AllowAllocation::new(true),
                ),
                SourceLocation::CurrentIfDebug(),
            );
            return Isolate::ReThrow(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                        factory,
                        DirectHandle_JSFunction::new_JSFunction(Isolate::syntax_error_function(isolate)),
                        DirectHandle_String_::new_String_(message),
                        DirectHandle_Object::new(),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
            );
        }
        // 22. If result.[[Type]] is not NORMAL, then
        // 22a. Let copiedError be CreateTypeErrorCopy(callerRealm,
        // result.[[Value]]). 22b. Return ThrowCompletion(copiedError).
        let string = Object::NoSideEffectsToString(isolate, DirectHandle_Object::new_Object(exception));
        let isolate___4 = isolate;
        return Isolate::Throw(
            isolate___4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::ShadowRealmNewTypeErrorCopy_DirectHandle_String_(
                    Isolate::factory(isolate___4),
                    DirectHandle_Object::new_Object(exception),
                    message_template::kCallShadowRealmEvaluateThrew,
                    string,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 23. Return ? GetWrappedValue(callerRealm, result.[[Value]]).
    let mut wrapped_result = DirectHandle_Object::new();
    let isolate___5 = isolate;
    if !GetWrappedValue(isolate, caller_context, result.ToHandleChecked()).To_Object(&raw mut wrapped_result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    wrapped_result.op_deref()
}

impl CppBuiltin {
    pub unsafe fn ShadowRealmPrototypeEvaluate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ShadowRealmPrototypeEvaluate(args, isolate).base.ptr()
    }
}
