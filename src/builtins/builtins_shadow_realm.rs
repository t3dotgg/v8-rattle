// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-shadow-realm.cc

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::tuple_1999;
use crate::opaque::AllowAllocationTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{NO_PARSE_RESTRICTION, allocation_type, kNoSourcePosition, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::tuple::tie_MaybeDirectHandle_String__bool;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::{HeapObject, IsJSReceiver, IsJSShadowRealm, IsString};
use crate::src::objects::js_function::{JSFunction, JSWrappedFunction};
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

/// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm-constructor
pub unsafe fn Builtin_Impl_ShadowRealmConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_ShadowRealm_string_2b354(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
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
    let mut native_context = DirectHandle::<NativeContext>::new();
    let isolate_3 = isolate;
    if !Isolate::RunHostCreateShadowRealmContextCallback(isolate).internal_To_T_const_289_0bbc7(&raw mut native_context)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 2. Let O be ? OrdinaryCreateFromConstructor(NewTarget,
    // "%ShadowRealm.prototype%", « [[ShadowRealm]], [[ExecutionContext]] »).
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_4 = isolate;
    if !JSObject::New(
        target,
        new_target,
        DirectHandle::<AllocationSite>::new(),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    )
    .internal_To_T_const_85_50569(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    let O =
        internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSShadowRealm>(result, SourceLocation::CurrentIfDebug());
    // 4. Set O.[[ShadowRealm]] to realmRec.
    // 9. Set O.[[ExecutionContext]] to context.
    JSShadowRealm::set_native_context(
        O.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        native_context.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    // 13. Return O.
    Tagged_Object::new_TaggedImpl_1_usize(O.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn ShadowRealmConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ShadowRealmConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
pub unsafe fn GetWrappedValue(
    isolate: *mut Isolate,
    creation_context: DirectHandle<NativeContext>,
    value: Handle<Object>,
) -> MaybeDirectHandle<Object> {
    // 1. If Type(value) is Object, then
    if !IsJSReceiver(value.internal_op_deref_const_2e33d()) {
        // 2. Return value.
        return MaybeDirectHandle::<Object>::new_T_263::<Object>(value);
    }
    // 1a. If IsCallable(value) is false, throw a TypeError exception.
    if !IsCallable(value.internal_op_deref_const_2e33d()) {
        // The TypeError thrown is created with creation Realm's TypeError
        // constructor instead of the executing Realm's.
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewError_Handle_Object_DirectHandle_JSFunction(
                    Isolate::factory(isolate_2),
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSFunction>(
                        Context::type_error_function(
                            creation_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                        ),
                        isolate,
                    ),
                    message_template::kNotCallable,
                    value,
                )
                .internal_op_deref_const_6bcd5()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    // 1b. Return ? WrappedFunctionCreate(callerRealm, value).
    JSWrappedFunction::Create(
        isolate,
        creation_context,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSReceiver,
        >(value, SourceLocation::CurrentIfDebug())),
    )
}

/// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.evaluate
pub unsafe fn Builtin_Impl_ShadowRealmPrototypeEvaluate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source_text = args.atOrUndefined(isolate, 1);
    let factory = Isolate::factory(isolate);
    // 1. Let O be this value.
    // 2. Perform ? ValidateShadowRealmObject(O).
    if !IsJSShadowRealm(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"ShadowRealm.prototype.evaluate".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let shadow_realm = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSShadowRealm>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If Type(sourceText) is not String, throw a TypeError exception.
    if !IsString(source_text.internal_op_deref_const_2e33d()) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(
                    Isolate::factory(isolate_3),
                    message_template::kInvalidShadowRealmEvaluateSourceText,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Let callerRealm be the current Realm Record.
    let caller_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    // 5. Let evalRealm be O.[[ShadowRealm]].
    let eval_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
        JSShadowRealm::native_context(shadow_realm.internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    // 6. Return ? PerformShadowRealmEval(sourceText, callerRealm, evalRealm).

    // PerformShadowRealmEval
    // https://tc39.es/proposal-shadowrealm/#sec-performshadowrealmeval
    // 1. Perform ? HostEnsureCanCompileStrings(callerRealm, evalRealm).
    // Run embedder pre-checks before executing the source code.
    let mut validated_source = MaybeDirectHandle::<String_>::new();
    let mut unhandled_object = false;
    let mut t_2 = Compiler::ValidateDynamicCompilationSource(isolate, eval_context, source_text, false);
    tuple_1999::op_assign_MaybeDirectHandle_String__bool_0(
        &mut tie_MaybeDirectHandle_String__bool(&raw mut validated_source, &raw mut unhandled_object),
        &raw mut t_2,
    );
    if unhandled_object {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(
                    Isolate::factory(isolate_4),
                    message_template::kInvalidShadowRealmEvaluateSourceText,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let eval_global_proxy = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalProxy>(
            NativeContext::global_proxy(eval_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        ),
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
        rt::local!(save, SaveAndSwitchContext);
        SaveAndSwitchContext::ctor(
            save,
            isolate,
            internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                eval_context.internal_op_deref_const_6bcd5(),
            ),
        );
        let _save = rt::guard(save);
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
                DirectHandle::<Object>::new_T_669::<JSFunction>(function),
                DirectHandle::<Object>::new_T_669::<JSObject>(eval_global_proxy),
                base_Vector_d161b::<DirectHandle<Object>>::new(),
            );
            // 20. Suspend evalContext and remove it from the execution context stack.
            // 21. Resume the context that is now on the top of the execution context
            // stack as the running execution context. Done by the scope.
        }
    }
    if result.base.is_null() {
        if Isolate::is_execution_terminating(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        let exception = Handle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
        Isolate::clear_internal_exception(isolate);
        if is_parse_failed {
            let error_object = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSObject>(
                exception,
                SourceLocation::CurrentIfDebug(),
            );
            let message = internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                JSReceiver::GetDataProperty_Isolate_ptr(
                    isolate,
                    DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(error_object),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_message_string_ed18c(factory as *mut FactoryBase<Factory>),
                    ),
                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                ),
                SourceLocation::CurrentIfDebug(),
            );
            return Isolate::ReThrow(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                        factory,
                        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::syntax_error_function(isolate)),
                        DirectHandle::<String_>::internal_new_T_674_f08ef(message),
                        DirectHandle::<Object>::new(),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
            );
        }
        // 22. If result.[[Type]] is not NORMAL, then
        // 22a. Let copiedError be CreateTypeErrorCopy(callerRealm,
        // result.[[Value]]). 22b. Return ThrowCompletion(copiedError).
        let string =
            Object::NoSideEffectsToString(isolate, DirectHandle::<Object>::internal_new_T_674_f08ef(exception));
        let isolate_5 = isolate;
        return Isolate::Throw(
            isolate_5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::ShadowRealmNewTypeErrorCopy_DirectHandle_String_(
                    Isolate::factory(isolate_5),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(exception),
                    message_template::kCallShadowRealmEvaluateThrew,
                    string,
                )
                .internal_op_deref_const_6bcd5()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 23. Return ? GetWrappedValue(callerRealm, result.[[Value]]).
    let mut wrapped_result = DirectHandle::<Object>::new();
    let isolate_6 = isolate;
    if !GetWrappedValue(isolate, caller_context, result.ToHandleChecked())
        .internal_To_T_const_289_0bbc7(&raw mut wrapped_result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
        );
    }
    wrapped_result.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn ShadowRealmPrototypeEvaluate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.evaluate
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ShadowRealmPrototypeEvaluate(args, isolate).base.ptr()
    }
}
