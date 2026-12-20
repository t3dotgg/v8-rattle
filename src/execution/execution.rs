// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/execution.cc, src/execution/execution.h

use crate::builtin_definitions::builtin;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_local_handle::Local_Value;
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_object::{SideEffectType, side_effect_type};
use crate::include::v8_platform::Platform_vtable;
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api::{ToCData_fn_79, Utils};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::assert_scope::{AllowJavascriptExecution, DumpOnJavascriptExecution, ThrowOnJavascriptExecution};
use crate::src::common::globals::{
    IsLexicalVariableMode, JSParameterCount, VariableMode, WasmCodePointer, allocation_type, kAcquireLoad,
    new_js_object_type,
};
use crate::src::common::message_template::message_template;
use crate::src::debug::debug::DisableBreak;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext, SaveContext};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::simulator::{
    GeneratedCode_usize_u32_usize_usize_usize, GeneratedCode_usize_usize_6ec8,
    GeneratedCode_usize_usize_MicrotaskQueue_ptr, internal_GeneratedCode_fn_1f2c0, internal_GeneratedCode_fn_3beab,
    internal_GeneratedCode_fn_4ca68,
};
use crate::src::execution::vm_state::VMState_0;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_Context, DirectHandle_FixedArray, DirectHandle_FunctionTemplateInfo,
    DirectHandle_JSFunction, DirectHandle_JSGlobalObject, DirectHandle_JSObject, DirectHandle_Name,
    DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_ScopeInfo, DirectHandle_ScriptContextTable,
    DirectHandle_String_, Handle_Object, Handle_Script, Handle_ScriptContextTable, Handle_String_,
    direct_handle_JSGlobalProxy,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_Context, MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Object, MaybeHandle_Object,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    Cast_FixedArray_Object_DirectHandle, Cast_HeapObject_Object_DirectHandle, Cast_HeapObject_Object_Tagged,
    Cast_JSFunction_Object_DirectHandle, Cast_JSGlobalObject_7838, Cast_JSReceiver_Object_MaybeHandle,
    Cast_NativeContext_Context_Tagged, Cast_Script_HeapObject_Tagged,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::heap_object::{
    HeapObject, IsCallbackTask, IsJSFunction, IsJSGlobalObject, IsNativeContext_Tagged_HeapObject,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalObject;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::{IsConstructor_Tagged_HeapObject, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsExceptionHole, IsUndefined};
use crate::src::objects::scope_info::{
    ScopeInfo, ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo,
    ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_, VariableLookupResult,
    internal_op_ne_Iterator__ref_Iterator__ref_0e936,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Map, Tagged_Object};
use crate::src::utils::utils::GetCurrentStackPosition;

pub unsafe fn NormalizeReceiver(isolate: *mut Isolate, receiver: DirectHandle_Object) -> DirectHandle_Object {
    // Convert calls on global objects to be calls on the global
    // receiver instead to avoid having a 'this' pointer which refers
    // directly to a global object.
    if IsJSGlobalObject(receiver.op_deref()) {
        return DirectHandle_Object::new_JSGlobalProxy_DirectHandle_JSGlobalProxy(direct_handle_JSGlobalProxy(
            JSGlobalObject::global_proxy(
                Cast_JSGlobalObject_7838(receiver, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            ),
            isolate,
        ));
    }
    receiver
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeParams {
    pub target: DirectHandle_Object,
    pub receiver: DirectHandle_Object,
    pub args: Vector_const_DirectHandle_Object,
    pub new_target: DirectHandle_Object,
    pub microtask_queue: *mut MicrotaskQueue,
    pub message_handling: Execution_MessageHandling,
    pub exception_out: *mut MaybeDirectHandle_Object,
    pub is_construct: bool,
    pub execution_target: Execution_Target,
    pub overrider_side_effect_type: SideEffectType,
}

impl InvokeParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            target: DirectHandle_Object::new(),
            receiver: DirectHandle_Object::new(),
            args: Vector_const_DirectHandle_Object::new(),
            new_target: DirectHandle_Object::new(),
            microtask_queue: std::ptr::null_mut::<MicrotaskQueue>(),
            message_handling: 0,
            exception_out: std::ptr::null_mut::<MaybeDirectHandle_Object>(),
            is_construct: false,
            execution_target: 0,
            overrider_side_effect_type: side_effect_type::kHasSideEffect,
        }
    }

    #[inline]
    pub unsafe fn GetAndResetHostDefinedOptions(this: *mut Self) -> DirectHandle_FixedArray {
        let options = Cast_FixedArray_Object_DirectHandle(*(*this).args.op_index(0), SourceLocation::CurrentIfDebug());
        (*this).args = Vector_const_DirectHandle_Object::new();
        options
    }

    // static
    pub unsafe fn SetUpForNew(
        isolate: *mut Isolate,
        constructor: DirectHandle_Object,
        new_target: DirectHandle_Object,
        args: Vector_const_DirectHandle_Object,
        overrider_side_effect_type: SideEffectType,
    ) -> Self {
        let mut params = Self::new();
        params.target = constructor;
        params.receiver = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        params.args = args;
        params.new_target = new_target;
        params.microtask_queue = std::ptr::null_mut::<MicrotaskQueue>();
        params.message_handling = execution_message_handling::kReport;
        params.exception_out = std::ptr::null_mut::<MaybeDirectHandle_Object>();
        params.is_construct = true;
        params.execution_target = execution_target::kCallable;
        params.overrider_side_effect_type = overrider_side_effect_type;
        params
    }

    // static
    pub unsafe fn SetUpForCall(
        isolate: *mut Isolate,
        callable: DirectHandle_Object,
        receiver: DirectHandle_Object,
        args: Vector_const_DirectHandle_Object,
    ) -> Self {
        let mut params = Self::new();
        params.target = callable;
        params.receiver = NormalizeReceiver(isolate, receiver);
        params.args = args;
        params.new_target = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        params.microtask_queue = std::ptr::null_mut::<MicrotaskQueue>();
        params.message_handling = execution_message_handling::kReport;
        params.exception_out = std::ptr::null_mut::<MaybeDirectHandle_Object>();
        params.is_construct = false;
        params.execution_target = execution_target::kCallable;
        params
    }

    // static
    pub unsafe fn SetUpForTryCall(
        isolate: *mut Isolate,
        callable: DirectHandle_Object,
        receiver: DirectHandle_Object,
        args: Vector_const_DirectHandle_Object,
        message_handling: Execution_MessageHandling,
        exception_out: *mut MaybeDirectHandle_Object,
    ) -> Self {
        let mut params = Self::new();
        params.target = callable;
        params.receiver = NormalizeReceiver(isolate, receiver);
        params.args = args;
        params.new_target = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        params.microtask_queue = std::ptr::null_mut::<MicrotaskQueue>();
        params.message_handling = message_handling;
        params.exception_out = exception_out;
        params.is_construct = false;
        params.execution_target = execution_target::kCallable;
        params
    }

    // static
    pub unsafe fn SetUpForRunMicrotasks(isolate: *mut Isolate, microtask_queue: *mut MicrotaskQueue) -> Self {
        let undefined = FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut params = Self::new();
        params.target = DirectHandle_Object::new_Undefined(undefined);
        params.receiver = DirectHandle_Object::new_Undefined(undefined);
        params.args = Vector_const_DirectHandle_Object::new();
        params.new_target = DirectHandle_Object::new_Undefined(undefined);
        params.microtask_queue = microtask_queue;
        params.message_handling = execution_message_handling::kReport;
        params.exception_out = std::ptr::null_mut::<MaybeDirectHandle_Object>();
        params.is_construct = false;
        params.execution_target = execution_target::kRunMicrotasks;
        params
    }
}

pub unsafe fn JSEntry(
    isolate: *mut Isolate,
    execution_target: Execution_Target,
    is_construct: bool,
) -> DirectHandle_Code {
    if is_construct {
        return DirectHandle_Code::new_Code(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::JSConstructEntry,
        ));
    } else if execution_target == execution_target::kCallable {
        return DirectHandle_Code::new_Code(Builtins::code_handle(Isolate::builtins(isolate), builtin::JSEntry));
    } else if execution_target == execution_target::kRunMicrotasks {
        return DirectHandle_Code::new_Code(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::JSRunMicrotasksEntry,
        ));
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn NewScriptContext(
    mut isolate: *mut Isolate,
    function: DirectHandle_JSFunction,
    host_defined_options: DirectHandle_FixedArray,
) -> MaybeDirectHandle_Context {
    // TODO(cbruni, 1244145): Use passed in host_defined_options.
    // Creating a script context is a side effect, so abort if that's not
    // allowed.
    if Isolate::should_check_side_effects(isolate) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewEvalError(Isolate::factory(isolate), message_template::kNoSideEffectDebugEvaluate)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Context::new();
    }
    let mut save = rt::room!(SaveAndSwitchContext);
    SaveAndSwitchContext::ctor(&raw mut save, isolate, JSFunction::context(function.op_arrow().op_arrow().op_arrow()));
    let _save = rt::guard(&raw mut save);
    let sfi = JSFunction::shared(function.op_arrow().op_arrow().op_arrow());
    let mut script = Handle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(SharedFunctionInfo::script(sfi.op_arrow()), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let mut scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
        SharedFunctionInfo::scope_info(sfi.op_arrow()),
        isolate,
    );
    rt::check!(
        IsNativeContext_Tagged_HeapObject(JSFunction::context(function.op_arrow().op_arrow().op_arrow()).base),
        V8_Fatal,
        c"IsNativeContext(function->context())"
    );
    let native_context = DirectHandle_NativeContext::new_Tagged_NativeContext(
        Cast_NativeContext_Context_Tagged(
            JSFunction::context(function.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let global_object = DirectHandle_JSGlobalObject::new(
        NativeContext::global_object(native_context.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let mut script_context = Handle_ScriptContextTable::new_Tagged_ScriptContextTable_Isolate_ptr(
        Context::script_context_table(native_context.op_arrow().op_arrow().op_arrow() as *const Context),
        isolate,
    );
    // Returns true, with a pending exception, if declaring `name` with `mode`
    // would be a disallowed redeclaration of a variable already present in
    // `script_context`. Reads `script_context`, so callers must keep it pointing
    // at the current table.
    let has_lexical_clash = NewScriptContext_Lambda {
        script_context: &raw mut script_context,
        isolate: &raw mut isolate,
        scope_info: &raw mut scope_info,
        script: &raw mut script,
    };
    // Find name clashes.
    let initial_length = *SafeHeapObjectSize::base_value_a903e(&mut ScriptContextTable::length(
        script_context.op_arrow().op_arrow(),
        kAcquireLoad,
    ));
    let range_1 = ScopeInfo::IterateLocalNames(scope_info);
    let mut begin_1 = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo::begin(&raw const range_1);
    let end_1 = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo::end(&raw const range_1);
    while internal_op_ne_Iterator__ref_Iterator__ref_0e936(begin_1, end_1) {
        let name_it = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::op_deref(&raw const begin_1);
        let name = Handle_String_::new_Tagged_String__Isolate_ptr(
            ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::name(name_it),
            isolate,
        );
        let mode = ScopeInfo::ContextLocalMode(
            scope_info.op_arrow().op_arrow().op_arrow(),
            ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::index(name_it),
        );
        if NewScriptContext_Lambda::call(&raw const has_lexical_clash, DirectHandle_String_::new_String_(name), mode) {
            return MaybeDirectHandle_Context::new();
        }
        if IsLexicalVariableMode(mode) {
            let has_restricted = JSGlobalObject::HasRestrictedGlobalProperty(
                isolate,
                global_object,
                DirectHandle_Name::new_String_(name),
            );
            if has_restricted.IsNothing() {
                return MaybeDirectHandle_Context::new();
            }
            if Maybe_bool::FromJust_const(&raw const has_restricted) {
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 3.a:
                // If envRec.HasVarDeclaration(name) is true, throw a SyntaxError
                // exception.
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 3.d:
                // If hasRestrictedGlobal is true, throw a SyntaxError exception.
                let mut location = rt::room!(MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32(&raw mut location, script, 0, 1);
                Isolate::ThrowAt(
                    isolate,
                    DirectHandle_JSObject::new_JSObject(Factory::NewSyntaxError_Handle_String_(
                        Isolate::factory(isolate),
                        message_template::kVarRedeclaration,
                        name,
                    )),
                    &raw mut location,
                );
                return MaybeDirectHandle_Context::new();
            }
            JSGlobalObject::InvalidatePropertyCell(global_object, DirectHandle_Name::new_String_(name));
            // HasRestrictedGlobalProperty can run user code via a global-object
            // property interceptor, which may re-entrantly add script contexts and
            // replace the table. Reload it so the clash checks above on later
            // iterations (and the extension below) observe those additions instead
            // of clobbering them. PatchValue reuses the handle rather than allocating
            // one per iteration.
            Handle_ScriptContextTable::PatchValue(
                &raw mut script_context,
                Context::script_context_table(native_context.op_arrow().op_arrow().op_arrow() as *const Context),
            );
        }
        ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::op_inc(&raw mut begin_1);
    }
    // The per-name check above runs before that name's interceptor, so a
    // re-entrant declaration clashing with the current or an already-checked
    // name goes unnoticed there and ScriptContextTable::Add below would silently
    // add a duplicate. If an interceptor grew the table, re-check every name
    // against the now-final table, which contains all re-entrant additions.
    if *SafeHeapObjectSize::base_value_a903e(&mut ScriptContextTable::length(
        script_context.op_arrow().op_arrow(),
        kAcquireLoad,
    )) != initial_length
    {
        let range_2 = ScopeInfo::IterateLocalNames(scope_info);
        let mut begin_2 = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo::begin(&raw const range_2);
        let end_2 = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo::end(&raw const range_2);
        while internal_op_ne_Iterator__ref_Iterator__ref_0e936(begin_2, end_2) {
            let name_it = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::op_deref(&raw const begin_2);
            let name = Handle_String_::new_Tagged_String__Isolate_ptr(
                ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::name(name_it),
                isolate,
            );
            let mode = ScopeInfo::ContextLocalMode(
                scope_info.op_arrow().op_arrow().op_arrow(),
                ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::index(name_it),
            );
            if NewScriptContext_Lambda::call(
                &raw const has_lexical_clash,
                DirectHandle_String_::new_String_(name),
                mode,
            ) {
                return MaybeDirectHandle_Context::new();
            }
            ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::op_inc(&raw mut begin_2);
        }
    }
    let result = Factory::NewScriptContext(Isolate::factory(isolate), native_context, scope_info);
    Context::Initialize(result.op_arrow().op_arrow().op_arrow(), isolate);
    // In REPL mode, we are allowed to add/modify let/const/using/await using
    // variables. We use the previous defined script context for those.
    let ignore_duplicates = ScopeInfo::IsReplModeScope(scope_info.op_arrow().op_arrow().op_arrow());
    let new_script_context_table = DirectHandle_ScriptContextTable::new_ScriptContextTable(ScriptContextTable::Add(
        isolate,
        script_context,
        result,
        ignore_duplicates,
    ));
    NativeContext::synchronized_set_script_context_table(
        native_context.op_arrow().op_arrow().op_arrow(),
        new_script_context_table.op_deref(),
    );
    MaybeDirectHandle_Context::new_Context(result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewScriptContext_Lambda {
    pub script_context: *mut Handle_ScriptContextTable,
    pub isolate: *mut *mut Isolate,
    pub scope_info: *mut DirectHandle_ScopeInfo,
    pub script: *mut Handle_Script,
}

impl NewScriptContext_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, name: DirectHandle_String_, mode: VariableMode) -> bool {
        let mut lookup = rt::room!(VariableLookupResult);
        if !ScriptContextTable::Lookup((*(*this).script_context).op_arrow().op_arrow(), name, &raw mut lookup) {
            return false;
        }
        if !IsLexicalVariableMode(mode) && !IsLexicalVariableMode(lookup.mode) {
            return false;
        }
        let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
            ScriptContextTable::get((*(*this).script_context).op_arrow().op_arrow(), lookup.context_index),
            *(*this).isolate,
        );
        // If we are trying to redeclare a REPL-mode let as a let, REPL-mode const
        // as a const, REPL-mode using as a using and REPL-mode await using as an
        // await using allow it.
        if mode == lookup.mode
            && IsLexicalVariableMode(mode)
            && ScopeInfo::IsReplModeScope((*(*this).scope_info).op_arrow().op_arrow().op_arrow())
            && ScopeInfo::IsReplModeScope(Context::scope_info(context.op_arrow().op_arrow().op_arrow()).op_arrow())
        {
            return false;
        }
        // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation:
        // If envRec.HasLexicalDeclaration(name) is true, throw a SyntaxError
        // exception.
        let mut location = rt::room!(MessageLocation);
        MessageLocation::ctor_Handle_Script_i32_i32(&raw mut location, *(*this).script, 0, 1);
        Isolate::ThrowAt(
            *(*this).isolate,
            DirectHandle_JSObject::new_JSObject(Factory::NewSyntaxError_DirectHandle_String_(
                Isolate::factory(*(*this).isolate),
                message_template::kVarRedeclaration,
                name,
            )),
            &raw mut location,
        );
        true
    }
}

pub unsafe fn Invoke(isolate: *mut Isolate, params: *const InvokeParams) -> MaybeHandle_Object {
    // api callbacks can be called directly, unless we want to take the detour
    // through JS to set up a frame for break-at-entry.
    if IsJSFunction((*params).target.op_deref()) {
        let function = Cast_JSFunction_Object_DirectHandle((*params).target, SourceLocation::CurrentIfDebug());
        if (!(*params).is_construct || IsConstructor_Tagged_HeapObject(function.op_deref().base))
            && SharedFunctionInfo::IsApiFunction(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )
            && !SharedFunctionInfo::BreakAtEntry(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                isolate,
            )
        {
            let mut save = rt::room!(SaveAndSwitchContext);
            SaveAndSwitchContext::ctor(
                &raw mut save,
                isolate,
                JSFunction::context(function.op_arrow().op_arrow().op_arrow()),
            );
            let _save = rt::guard(&raw mut save);
            let receiver: DirectHandle_Object = if (*params).is_construct {
                DirectHandle_Object::new_TdzHole(FactoryBase_Factory::tdz_hole_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ))
            } else {
                (*params).receiver
            };
            let fun_data = DirectHandle_FunctionTemplateInfo::new_Tagged_FunctionTemplateInfo(
                SharedFunctionInfo::api_func_data(
                    JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ),
                isolate,
            );
            let mut value = Builtins::InvokeApiFunction(
                isolate,
                (*params).is_construct,
                fun_data,
                receiver,
                (*params).args,
                Cast_HeapObject_Object_DirectHandle((*params).new_target, SourceLocation::CurrentIfDebug()),
                (*params).overrider_side_effect_type,
            );
            let has_exception: bool = value.base.is_null();
            if has_exception {
                Isolate::ReportPendingMessages(
                    isolate,
                    (*params).message_handling == execution_message_handling::kReport,
                );
                return MaybeHandle_Object::new();
            } else {
                Isolate::clear_pending_message(isolate);
            }
            return value;
        }
        // Set up a ScriptContext when running scripts that need it.
        if SharedFunctionInfo::needs_script_context(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        ) {
            let mut context = DirectHandle_Context::new();
            let host_defined_options = InvokeParams::GetAndResetHostDefinedOptions(params as *mut InvokeParams);
            if !NewScriptContext(isolate, function, host_defined_options).ToHandle_Context(&raw mut context) {
                Isolate::ReportPendingMessages(
                    isolate,
                    (*params).message_handling == execution_message_handling::kReport,
                );
                return MaybeHandle_Object::new();
            }
            // We mutate the context if we allocate a script context. This is
            // guaranteed to only happen once in a native context since scripts will
            // always produce name clashes with themselves.
            JSFunction::set_context(
                function.op_arrow().op_arrow().op_arrow(),
                context.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
    // Entering JavaScript.
    let _state = rt::scoped(VMState_0::new(isolate));
    if !AllowJavascriptExecution::IsAllowed(isolate) {
        rt::fatal!(V8_Fatal, c"Invoke in DisallowJavascriptExecutionScope");
    }
    if !ThrowOnJavascriptExecution::IsAllowed(isolate) {
        Isolate::ThrowIllegalOperation(isolate);
        Isolate::ReportPendingMessages(isolate, (*params).message_handling == execution_message_handling::kReport);
        return MaybeHandle_Object::new();
    }
    if !DumpOnJavascriptExecution::IsAllowed(isolate) {
        let this_1 = V8::GetCurrentPlatform();
        ((**(this_1 as *const *const Platform_vtable)).DumpWithoutCrashing)(this_1);
        if (*params).is_construct {
            // TODO(crbug.com/576333024): Fix callers to handle empty return values
            // without a pending exception when DumpOnJavascriptExecution disallows
            // execution.
            return MaybeHandle_Object::new_JSObject(Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        return MaybeHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
    }
    Isolate::IncrementJavascriptExecutionCounter(isolate);
    if (*params).execution_target == execution_target::kCallable {
        let mut context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
        if !IsUndefined(Context::script_execution_callback(context.op_arrow().op_arrow().op_arrow() as *const Context))
        {
            let callback = ToCData_fn_79(
                isolate,
                Context::script_execution_callback(context.op_arrow().op_arrow().op_arrow() as *const Context),
            );
            let api_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
            let api_context = Utils::ToLocal_DirectHandle_NativeContext(context);
            rt::known(callback)(api_isolate, rt::same_bytes(api_context));
            // TODO(http://crbug.com/486958027): temporary measure for figuring out
            // who tries to throw exceptions in C++ microtasks.
            let maybe_microtask = Tagged_Object::new_TaggedImpl_1_usize(
                Factory::current_microtask(Isolate::factory(isolate)).op_deref().base,
            );
            if IsCallbackTask(maybe_microtask) {
                let mut maybe_microtask_map = Tagged_Map::new();
                if IsHeapObject(maybe_microtask) {
                    maybe_microtask_map = HeapObject::map(
                        Cast_HeapObject_Object_Tagged(maybe_microtask, SourceLocation::CurrentIfDebug()).op_arrow(),
                    );
                }
                Isolate::PushStackTraceAndContinue(
                    isolate,
                    (*params).target.op_deref().base.ptr() as *mut rt::c_void,
                    maybe_microtask.base.ptr() as *mut rt::c_void,
                    maybe_microtask_map.base.base.ptr() as *mut rt::c_void,
                    rt::fn_address(callback) as *mut rt::c_void,
                    std::ptr::null_mut::<rt::c_void>(),
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
            // Always throw an exception to abort execution, if callback exists.
            Isolate::ThrowIllegalOperation(isolate);
            return MaybeHandle_Object::new();
        }
    }
    // Placeholder for return value.
    let mut value = Tagged_Object::new();
    let code = JSEntry(isolate, (*params).execution_target, (*params).is_construct);
    {
        // Save and restore context around invocation.
        let mut save = rt::room!(SaveContext);
        SaveContext::ctor(&raw mut save, isolate);
        let _save_2 = rt::guard(&raw mut save);
        if (*v8_flags.p()).clear_exceptions_on_js_entry.to_bool() {
            Isolate::clear_exception(isolate);
        }
        if (*params).execution_target == execution_target::kCallable {
            // clang-format off
            // {new_target}, {target}, {receiver}, return value: tagged pointers
            // {argv}: pointer to array of tagged pointers
            // clang-format on
            let mut stub_entry = internal_GeneratedCode_fn_3beab::new(GeneratedCode_usize_usize_6ec8::FromAddress(
                isolate,
                Code::instruction_start(code.op_arrow().op_arrow().op_arrow()),
            ));
            let orig_func: usize = (*params).new_target.op_deref().base.ptr();
            let func: usize = (*params).target.op_deref().base.ptr();
            let recv: usize = (*params).receiver.op_deref().base.ptr();
            let argc = (*params).args.size() as i32;
            let argv = (*params).args.data() as *mut *mut usize;
            // Block the allocation of handles without explicit handle scopes.
            value = Tagged_Object::new_usize(GeneratedCode_usize_usize_6ec8::Call(
                &raw mut stub_entry.base,
                IsolateData::isolate_root(Isolate::isolate_data(isolate)),
                orig_func,
                func,
                recv,
                JSParameterCount(argc) as isize,
                argv,
            ));
        } else {
            // clang-format off
            // return value: tagged pointers
            // {microtask_queue}: pointer to a C++ object
            // clang-format on
            let mut stub_entry =
                internal_GeneratedCode_fn_4ca68::new(GeneratedCode_usize_usize_MicrotaskQueue_ptr::FromAddress(
                    isolate,
                    Code::instruction_start(code.op_arrow().op_arrow().op_arrow()),
                ));
            // Block the allocation of handles without explicit handle scopes.
            value = Tagged_Object::new_usize(GeneratedCode_usize_usize_MicrotaskQueue_ptr::Call(
                &raw mut stub_entry.base,
                IsolateData::isolate_root(Isolate::isolate_data(isolate)),
                (*params).microtask_queue,
            ));
        }
    }
    // Update the pending exception flag and return the value.
    let has_exception = IsExceptionHole(value);
    if has_exception {
        Isolate::ReportPendingMessages(isolate, (*params).message_handling == execution_message_handling::kReport);
        return MaybeHandle_Object::new();
    } else {
        Isolate::clear_pending_message(isolate);
    }
    MaybeHandle_Object::new_Object(Handle_Object::new_Tagged_Object_Isolate_ptr(value, isolate))
}

pub unsafe fn InvokeWithTryCatch(isolate: *mut Isolate, params: *const InvokeParams) -> MaybeDirectHandle_Object {
    let mut maybe_result = MaybeDirectHandle_Object::new();
    if !(*params).exception_out.is_null() {
        *(*params).exception_out = MaybeDirectHandle_Object::new();
    }
    // Enter a try-block while executing the JavaScript code. To avoid
    // duplicate error printing it must be non-verbose.  Also, to avoid
    // creating message objects during stack overflow we shouldn't
    // capture messages.
    let mut catcher = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut catcher, isolate as *mut crate::include::v8_isolate::Isolate);
    let _catcher = rt::guard(&raw mut catcher);
    TryCatch::SetVerbose(&raw mut catcher, false);
    TryCatch::SetCaptureMessage(&raw mut catcher, false);
    Isolate::MarkTryCatchInternal(&raw mut catcher);
    maybe_result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Invoke(isolate, params));
    if !maybe_result.is_null() {
        return maybe_result;
    }
    if Isolate::is_execution_terminating(isolate) {
        return maybe_result;
    }
    if !(*params).exception_out.is_null() {
        *(*params).exception_out =
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(Utils::OpenDirectHandle_Data_ptr(
                Local_Value::op_deref(&TryCatch::Exception(&raw const catcher)) as *const Data,
                false,
            ));
    }
    maybe_result
}

impl Execution {
    // static
    pub unsafe fn Call(
        isolate: *mut Isolate,
        callable: DirectHandle_Object,
        receiver: DirectHandle_Object,
        args: Vector_const_DirectHandle_Object,
    ) -> MaybeHandle_Object {
        Invoke(isolate, &InvokeParams::SetUpForCall(isolate, callable, receiver, args))
    }

    // static
    pub unsafe fn CallScript(
        isolate: *mut Isolate,
        script_function: DirectHandle_JSFunction,
        receiver: DirectHandle_Object,
        host_defined_options: DirectHandle_Object,
    ) -> MaybeHandle_Object {
        Invoke(
            isolate,
            &InvokeParams::SetUpForCall(
                isolate,
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(script_function),
                receiver,
                Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(&raw const host_defined_options, 1),
            ),
        )
    }

    pub unsafe fn CallBuiltin(
        isolate: *mut Isolate,
        builtin: DirectHandle_JSFunction,
        receiver: DirectHandle_Object,
        args: Vector_const_DirectHandle_Object,
    ) -> MaybeHandle_Object {
        let _no_break = rt::scoped(DisableBreak::new(Isolate::debug(isolate), true));
        Invoke(
            isolate,
            &InvokeParams::SetUpForCall(
                isolate,
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(builtin),
                receiver,
                args,
            ),
        )
    }

    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        constructor: DirectHandle_Object,
        args: Vector_const_DirectHandle_Object,
    ) -> MaybeDirectHandle_JSReceiver {
        Self::New_DirectHandle_Object(isolate, constructor, constructor, args, side_effect_type::kHasSideEffect)
    }

    // static
    pub unsafe fn New_DirectHandle_Object(
        isolate: *mut Isolate,
        constructor: DirectHandle_Object,
        new_target: DirectHandle_Object,
        args: Vector_const_DirectHandle_Object,
        overrider_side_effect_type: SideEffectType,
    ) -> MaybeDirectHandle_JSReceiver {
        MaybeDirectHandle_JSReceiver::new_JSReceiver_MaybeHandle_JSReceiver(Cast_JSReceiver_Object_MaybeHandle(
            Invoke(
                isolate,
                &InvokeParams::SetUpForNew(isolate, constructor, new_target, args, overrider_side_effect_type),
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    // static
    pub unsafe fn TryCallScript(
        isolate: *mut Isolate,
        script_function: DirectHandle_JSFunction,
        receiver: DirectHandle_Object,
        host_defined_options: DirectHandle_FixedArray,
    ) -> MaybeDirectHandle_Object {
        let argument = DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(host_defined_options);
        InvokeWithTryCatch(
            isolate,
            &InvokeParams::SetUpForTryCall(
                isolate,
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(script_function),
                receiver,
                Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(&raw const argument, 1),
                execution_message_handling::kKeepPending,
                std::ptr::null_mut::<MaybeDirectHandle_Object>(),
            ),
        )
    }

    // static
    pub unsafe fn TryCall(
        isolate: *mut Isolate,
        callable: DirectHandle_Object,
        receiver: DirectHandle_Object,
        args: Vector_const_DirectHandle_Object,
        message_handling: Execution_MessageHandling,
        exception_out: *mut MaybeDirectHandle_Object,
    ) -> MaybeDirectHandle_Object {
        InvokeWithTryCatch(
            isolate,
            &InvokeParams::SetUpForTryCall(isolate, callable, receiver, args, message_handling, exception_out),
        )
    }

    // static
    pub unsafe fn TryRunMicrotasks(
        isolate: *mut Isolate,
        microtask_queue: *mut MicrotaskQueue,
    ) -> MaybeDirectHandle_Object {
        InvokeWithTryCatch(isolate, &InvokeParams::SetUpForRunMicrotasks(isolate, microtask_queue))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackHandlerMarker {
    pub next: usize,
    pub padding: usize,
}

impl Execution {
    pub unsafe fn CallWasm(
        isolate: *mut Isolate,
        wrapper_code: DirectHandle_Code,
        wasm_call_target: WasmCodePointer,
        object_ref: DirectHandle_Object,
        packed_args: usize,
    ) {
        let mut stub_entry =
            internal_GeneratedCode_fn_1f2c0::new(GeneratedCode_usize_u32_usize_usize_usize::FromAddress(
                isolate,
                Code::instruction_start(wrapper_code.op_arrow().op_arrow().op_arrow()),
            ));
        // Save and restore context around invocation and block the
        // allocation of handles without explicit handle scopes.
        let mut save = rt::room!(SaveContext);
        SaveContext::ctor(&raw mut save, isolate);
        let _save = rt::guard(&raw mut save);
        let saved_c_entry_fp = *Isolate::c_entry_fp_address(isolate);
        let saved_js_entry_sp = *Isolate::js_entry_sp_address(isolate);
        if saved_js_entry_sp == kNullAddress {
            *Isolate::js_entry_sp_address(isolate) = GetCurrentStackPosition();
        }
        let mut stack_handler = rt::room!(StackHandlerMarker);
        stack_handler.next = (*Isolate::thread_local_top(isolate)).handler_;
        stack_handler.padding = 0;
        (*Isolate::thread_local_top(isolate)).handler_ = &raw mut stack_handler as usize;
        let result = GeneratedCode_usize_u32_usize_usize_usize::CallSandboxed(
            &raw mut stub_entry.base,
            wasm_call_target.value(),
            object_ref.op_deref().base.ptr(),
            packed_args,
            saved_c_entry_fp,
        );
        if result != kNullAddress {
            Isolate::set_exception(isolate, Tagged_Object::new_usize(result));
        }
        (*Isolate::thread_local_top(isolate)).handler_ = stack_handler.next;
        if saved_js_entry_sp == kNullAddress {
            *Isolate::js_entry_sp_address(isolate) = saved_js_entry_sp;
        }
        *Isolate::c_entry_fp_address(isolate) = saved_c_entry_fp;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Execution {
    pub _empty: u8,
}

// Whether to report pending messages, or keep them pending on the isolate.
pub type Execution_MessageHandling = i32;
pub mod execution_message_handling {
    pub const kReport: i32 = 0;
    pub const kKeepPending: i32 = 1;
}

pub type Execution_Target = i32;
pub mod execution_target {
    pub const kCallable: i32 = 0;
    pub const kRunMicrotasks: i32 = 1;
}
