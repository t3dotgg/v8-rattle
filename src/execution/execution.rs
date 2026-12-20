// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/execution.cc, src/execution/execution.h

use crate::builtin_definitions::builtin;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{kApiAbortScriptExecutionCallbackTag, kNullAddress};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{SideEffectType, side_effect_type};
use crate::include::v8_platform::Platform_vtable;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::{Utils, v8_ToCData_Isolate_ptr_Tagged_Object_25_a85df};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::assert_scope::{AllowJavascriptExecution, DumpOnJavascriptExecution, ThrowOnJavascriptExecution};
use crate::src::common::globals::{
    IsLexicalVariableMode, JSParameterCount, VariableMode, WasmCodePointer, allocation_type, kAcquireLoad,
    new_js_object_type,
};
use crate::src::common::message_template::message_template;
use crate::src::debug::debug::DisableBreak;
use crate::src::execution::frames::StackHandlerConstants;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext, SaveContext};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::simulator::{
    GeneratedCode_usize_u32_usize_usize_usize, GeneratedCode_usize_usize_6ec8,
    GeneratedCode_usize_usize_MicrotaskQueue_ptr, internal_GeneratedCode_1d149,
};
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_bf315, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{
    HeapObject, IsCallbackTask, IsJSFunction, IsJSGlobalObject, IsNativeContext_Tagged_HeapObject,
};
use crate::src::objects::hole::TdzHole;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::{IsConstructor_Tagged_HeapObject, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsExceptionHole, IsUndefined};
use crate::src::objects::scope_info::{
    ScopeInfo, ScopeInfo_LocalNamesRange, ScopeInfo_LocalNamesRange_Iterator_, VariableLookupResult, op_ne,
};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::utils::utils::GetCurrentStackPosition;
use crate::src::wasm::wasm_constants::{kArgumentsBuffer, kCEntryFp, kCodeEntry, kObjectRef};
use rt::offset_of;

pub unsafe fn NormalizeReceiver(isolate: *mut Isolate, receiver: DirectHandle<Object>) -> DirectHandle<Object> {
    // Convert calls on global objects to be calls on the global
    // receiver instead to avoid having a 'this' pointer which refers
    // directly to a global object.
    if IsJSGlobalObject(receiver.internal_op_deref_const_1a7e3()) {
        return DirectHandle::<Object>::new_T_669::<JSGlobalProxy>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
            JSGlobalProxy,
        >(
            JSGlobalObject::global_proxy(
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSGlobalObject>(
                    receiver,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            ),
            isolate,
        ));
    }
    receiver
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeParams {
    pub target: DirectHandle<Object>,
    pub receiver: DirectHandle<Object>,
    pub args: base_Vector_d161b<DirectHandle<Object>>,
    pub new_target: DirectHandle<Object>,
    pub microtask_queue: *mut MicrotaskQueue,
    pub message_handling: Execution_MessageHandling,
    pub exception_out: *mut MaybeDirectHandle<Object>,
    pub is_construct: bool,
    pub execution_target: Execution_Target,
    pub overrider_side_effect_type: SideEffectType,
}

impl InvokeParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            target: DirectHandle::<Object>::new(),
            receiver: DirectHandle::<Object>::new(),
            args: base_Vector_d161b::<DirectHandle<Object>>::new(),
            new_target: DirectHandle::<Object>::new(),
            microtask_queue: std::ptr::null_mut::<MicrotaskQueue>(),
            message_handling: 0,
            exception_out: std::ptr::null_mut::<MaybeDirectHandle<Object>>(),
            is_construct: false,
            execution_target: 0,
            overrider_side_effect_type: side_effect_type::kHasSideEffect,
        }
    }

    #[inline]
    pub unsafe fn GetAndResetHostDefinedOptions(this: *mut Self) -> DirectHandle<FixedArray> {
        let options = internal_Cast_T_SourceLocation_520_cef79::<Object, FixedArray>(
            *(*this).args.op_index(0),
            SourceLocation::CurrentIfDebug(),
        );
        (*this).args = base_Vector_d161b::<DirectHandle<Object>>::new();
        options
    }

    pub unsafe fn SetUpForNew(
        isolate: *mut Isolate,
        constructor: DirectHandle<Object>,
        new_target: DirectHandle<Object>,
        args: base_Vector_d161b<DirectHandle<Object>>,
        overrider_side_effect_type: SideEffectType,
    ) -> Self {
        let mut params = Self::new();
        params.target = constructor;
        params.receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        params.args = args;
        params.new_target = new_target;
        params.microtask_queue = std::ptr::null_mut::<MicrotaskQueue>();
        params.message_handling = execution_message_handling::kReport;
        params.exception_out = std::ptr::null_mut::<MaybeDirectHandle<Object>>();
        params.is_construct = true;
        params.execution_target = execution_target::kCallable;
        params.overrider_side_effect_type = overrider_side_effect_type;
        params
    }

    pub unsafe fn SetUpForCall(
        isolate: *mut Isolate,
        callable: DirectHandle<Object>,
        receiver: DirectHandle<Object>,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Self {
        let mut params = Self::new();
        params.target = callable;
        params.receiver = NormalizeReceiver(isolate, receiver);
        // Check for host-defined options argument for scripts.
        params.args = args;
        params.new_target = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        params.microtask_queue = std::ptr::null_mut::<MicrotaskQueue>();
        params.message_handling = execution_message_handling::kReport;
        params.exception_out = std::ptr::null_mut::<MaybeDirectHandle<Object>>();
        params.is_construct = false;
        params.execution_target = execution_target::kCallable;
        params
    }

    pub unsafe fn SetUpForTryCall(
        isolate: *mut Isolate,
        callable: DirectHandle<Object>,
        receiver: DirectHandle<Object>,
        args: base_Vector_d161b<DirectHandle<Object>>,
        message_handling: Execution_MessageHandling,
        exception_out: *mut MaybeDirectHandle<Object>,
    ) -> Self {
        let mut params = Self::new();
        params.target = callable;
        params.receiver = NormalizeReceiver(isolate, receiver);
        // Check for host-defined options argument for scripts.
        params.args = args;
        params.new_target = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        params.microtask_queue = std::ptr::null_mut::<MicrotaskQueue>();
        params.message_handling = message_handling;
        params.exception_out = exception_out;
        params.is_construct = false;
        params.execution_target = execution_target::kCallable;
        params
    }

    pub unsafe fn SetUpForRunMicrotasks(isolate: *mut Isolate, microtask_queue: *mut MicrotaskQueue) -> Self {
        let undefined = FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        );
        let mut params = Self::new();
        params.target = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(undefined);
        params.receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(undefined);
        params.args = base_Vector_d161b::<DirectHandle<Object>>::new();
        params.new_target = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(undefined);
        params.microtask_queue = microtask_queue;
        params.message_handling = execution_message_handling::kReport;
        params.exception_out = std::ptr::null_mut::<MaybeDirectHandle<Object>>();
        params.is_construct = false;
        params.execution_target = execution_target::kRunMicrotasks;
        params
    }
}

pub unsafe fn JSEntry(
    isolate: *mut Isolate,
    execution_target: Execution_Target,
    is_construct: bool,
) -> DirectHandle<Code> {
    if is_construct {
        return DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::JSConstructEntry,
        ));
    } else if execution_target == execution_target::kCallable {
        return DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::JSEntry,
        ));
    } else if execution_target == execution_target::kRunMicrotasks {
        return DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::JSRunMicrotasksEntry,
        ));
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn NewScriptContext(
    mut isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    host_defined_options: DirectHandle<FixedArray>,
) -> MaybeDirectHandle<Context> {
    // TODO(cbruni, 1244145): Use passed in host_defined_options.
    // Creating a script context is a side effect, so abort if that's not
    // allowed.
    if Isolate::should_check_side_effects(isolate) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewEvalError(Isolate::factory(isolate), message_template::kNoSideEffectDebugEvaluate)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Context>::new();
    }
    rt::local!(save, SaveAndSwitchContext);
    SaveAndSwitchContext::ctor(
        save,
        isolate,
        JSFunction::context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    let _save = rt::guard(save);
    let sfi = JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut script = Handle::<Script>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(sfi.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
        SharedFunctionInfo::scope_info(sfi.op_arrow()),
        isolate,
    );
    // Make sure this is the first time we're running this function.
    rt::check!(
        IsNativeContext_Tagged_HeapObject(
            JSFunction::context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
        ),
        V8_Fatal,
        c"IsNativeContext(function->context())"
    );
    let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<Context, NativeContext>(
            JSFunction::context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let global_object = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
        NativeContext::global_object(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let mut script_context = Handle::<ScriptContextTable>::internal_new_T_Isolate_ptr_8d6f3(
        Context::script_context_table(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
        ),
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
    let initial_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ScriptContextTable::length(
        script_context.internal_op_arrow_const_e867b().op_arrow(),
        kAcquireLoad,
    ));
    let range_1 = ScopeInfo::IterateLocalNames(scope_info);
    let mut begin_1 =
        ScopeInfo_LocalNamesRange::<DirectHandle<ScopeInfo>>::internal_begin_const_61a4a(&raw const range_1);
    let end_1 = ScopeInfo_LocalNamesRange::<DirectHandle<ScopeInfo>>::internal_end_const_7bf7f(&raw const range_1);
    while op_ne::<DirectHandle<ScopeInfo>>(begin_1, end_1) {
        let name_it = ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::op_deref(&raw const begin_1);
        let name = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
            ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_name_const_f27d8(name_it),
            isolate,
        );
        let mode = ScopeInfo::ContextLocalMode(
            scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_index_const_911ea(name_it),
        );
        if NewScriptContext_Lambda::call(
            &raw const has_lexical_clash,
            DirectHandle::<String_>::internal_new_T_674_f08ef(name),
            mode,
        ) {
            return MaybeDirectHandle::<Context>::new();
        }
        if IsLexicalVariableMode(mode) {
            let has_restricted = JSGlobalObject::HasRestrictedGlobalProperty(
                isolate,
                global_object,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
            );
            if has_restricted.v8_IsNothing_const_179c1() {
                return MaybeDirectHandle::<Context>::new();
            }
            if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const has_restricted) {
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 3.a:
                // If envRec.HasVarDeclaration(name) is true, throw a SyntaxError
                // exception.
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 3.d:
                // If hasRestrictedGlobal is true, throw a SyntaxError exception.
                rt::local!(location, MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32(location, script, 0, 1);
                Isolate::ThrowAt(
                    isolate,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewSyntaxError_Handle_String_(
                        Isolate::factory(isolate),
                        message_template::kVarRedeclaration,
                        name,
                    )),
                    location,
                );
                return MaybeDirectHandle::<Context>::new();
            }
            JSGlobalObject::InvalidatePropertyCell(
                global_object,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
            );
            // HasRestrictedGlobalProperty can run user code via a global-object
            // property interceptor, which may re-entrantly add script contexts and
            // replace the table. Reload it so the clash checks above on later
            // iterations (and the extension below) observe those additions instead
            // of clobbering them. PatchValue reuses the handle rather than allocating
            // one per iteration.
            Handle::<ScriptContextTable>::PatchValue(
                &raw mut script_context,
                Context::script_context_table(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                ),
            );
        }
        ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_op_inc_96c5c(&raw mut begin_1);
    }
    // The per-name check above runs before that name's interceptor, so a
    // re-entrant declaration clashing with the current or an already-checked
    // name goes unnoticed there and ScriptContextTable::Add below would silently
    // add a duplicate. If an interceptor grew the table, re-check every name
    // against the now-final table, which contains all re-entrant additions.
    if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ScriptContextTable::length(
        script_context.internal_op_arrow_const_e867b().op_arrow(),
        kAcquireLoad,
    )) != initial_length
    {
        let range_2 = ScopeInfo::IterateLocalNames(scope_info);
        let mut begin_2 =
            ScopeInfo_LocalNamesRange::<DirectHandle<ScopeInfo>>::internal_begin_const_61a4a(&raw const range_2);
        let end_2 = ScopeInfo_LocalNamesRange::<DirectHandle<ScopeInfo>>::internal_end_const_7bf7f(&raw const range_2);
        while op_ne::<DirectHandle<ScopeInfo>>(begin_2, end_2) {
            let name_it = ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::op_deref(&raw const begin_2);
            let name = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
                ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_name_const_f27d8(name_it),
                isolate,
            );
            let mode = ScopeInfo::ContextLocalMode(
                scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_index_const_911ea(name_it),
            );
            if NewScriptContext_Lambda::call(
                &raw const has_lexical_clash,
                DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                mode,
            ) {
                return MaybeDirectHandle::<Context>::new();
            }
            ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_op_inc_96c5c(&raw mut begin_2);
        }
    }
    let result = Factory::NewScriptContext(Isolate::factory(isolate), native_context, scope_info);
    Context::Initialize(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
    // In REPL mode, we are allowed to add/modify let/const/using/await using
    // variables. We use the previous defined script context for those.
    let ignore_duplicates =
        ScopeInfo::IsReplModeScope(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let new_script_context_table = DirectHandle::<ScriptContextTable>::internal_new_T_674_f08ef(
        ScriptContextTable::Add(isolate, script_context, result, ignore_duplicates),
    );
    NativeContext::synchronized_set_script_context_table(
        native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        new_script_context_table.internal_op_deref_const_6bcd5(),
    );
    MaybeDirectHandle::<Context>::new_T_259::<Context>(result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewScriptContext_Lambda {
    pub script_context: *mut Handle<ScriptContextTable>,
    pub isolate: *mut *mut Isolate,
    pub scope_info: *mut DirectHandle<ScopeInfo>,
    pub script: *mut Handle<Script>,
}

impl NewScriptContext_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, name: DirectHandle<String_>, mode: VariableMode) -> bool {
        let mut lookup = rt::room!(VariableLookupResult);
        if !ScriptContextTable::Lookup(
            (*(*this).script_context).internal_op_arrow_const_e867b().op_arrow(),
            name,
            &raw mut lookup,
        ) {
            return false;
        }
        if !IsLexicalVariableMode(mode) && !IsLexicalVariableMode(lookup.mode) {
            return false;
        }
        let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
            ScriptContextTable::get(
                (*(*this).script_context).internal_op_arrow_const_e867b().op_arrow(),
                lookup.context_index,
            ),
            *(*this).isolate,
        );
        // If we are trying to redeclare a REPL-mode let as a let, REPL-mode const
        // as a const, REPL-mode using as a using and REPL-mode await using as an
        // await using allow it.
        if mode == lookup.mode
            && IsLexicalVariableMode(mode)
            && ScopeInfo::IsReplModeScope((*(*this).scope_info).op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && ScopeInfo::IsReplModeScope(
                Context::scope_info(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )
        {
            return false;
        }
        // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation:
        // If envRec.HasLexicalDeclaration(name) is true, throw a SyntaxError
        // exception.
        rt::local!(location, MessageLocation);
        MessageLocation::ctor_Handle_Script_i32_i32(location, *(*this).script, 0, 1);
        Isolate::ThrowAt(
            *(*this).isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewSyntaxError_DirectHandle_String_(
                Isolate::factory(*(*this).isolate),
                message_template::kVarRedeclaration,
                name,
            )),
            location,
        );
        true
    }
}

pub unsafe fn Invoke(isolate: *mut Isolate, params: *const InvokeParams) -> MaybeHandle<Object> {
    // Runtime code must be able to get the "current" isolate from TLS, and this
    // must equal the isolate we execute in.
    // If we have PKU support for Wasm, ensure that code is currently write
    // protected for this thread.
    // api callbacks can be called directly, unless we want to take the detour
    // through JS to set up a frame for break-at-entry.
    if IsJSFunction((*params).target.internal_op_deref_const_1a7e3()) {
        let function = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
            (*params).target,
            SourceLocation::CurrentIfDebug(),
        );
        if (!(*params).is_construct || IsConstructor_Tagged_HeapObject(function.internal_op_deref_const_6bcd5().base))
            && SharedFunctionInfo::IsApiFunction(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )
            && !SharedFunctionInfo::BreakAtEntry(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                isolate,
            )
        {
            rt::local!(save, SaveAndSwitchContext);
            SaveAndSwitchContext::ctor(
                save,
                isolate,
                JSFunction::context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            let _save = rt::guard(save);
            let receiver: DirectHandle<Object> = if (*params).is_construct {
                DirectHandle::<Object>::internal_new_T_674_84c5b::<TdzHole>(
                    FactoryBase::<Factory>::internal_tdz_hole_value_5b974(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            } else {
                (*params).receiver
            };
            let fun_data = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
                SharedFunctionInfo::api_func_data(
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                isolate,
            );
            let value = Builtins::InvokeApiFunction(
                isolate,
                (*params).is_construct,
                fun_data,
                receiver,
                (*params).args,
                internal_Cast_T_SourceLocation_520_cef79::<Object, HeapObject>(
                    (*params).new_target,
                    SourceLocation::CurrentIfDebug(),
                ),
                (*params).overrider_side_effect_type,
            );
            let has_exception = value.base.is_null();
            if has_exception {
                Isolate::ReportPendingMessages(
                    isolate,
                    (*params).message_handling == execution_message_handling::kReport,
                );
                return MaybeHandle::<Object>::new();
            } else {
                Isolate::clear_pending_message(isolate);
            }
            return value;
        }
        // Set up a ScriptContext when running scripts that need it.
        if SharedFunctionInfo::needs_script_context(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ) {
            let mut context = DirectHandle::<Context>::new();
            let host_defined_options = InvokeParams::GetAndResetHostDefinedOptions(params as *mut InvokeParams);
            if !NewScriptContext(isolate, function, host_defined_options)
                .internal_ToHandle_T_const_282_87837(&raw mut context)
            {
                Isolate::ReportPendingMessages(
                    isolate,
                    (*params).message_handling == execution_message_handling::kReport,
                );
                return MaybeHandle::<Object>::new();
            }
            // We mutate the context if we allocate a script context. This is
            // guaranteed to only happen once in a native context since scripts will
            // always produce name clashes with themselves.
            JSFunction::set_context(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                context.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
    // Entering JavaScript.
    let _state = rt::scoped(VMState::<0>::new(isolate));
    if !AllowJavascriptExecution::IsAllowed(isolate) {
        rt::fatal!(V8_Fatal, c"Invoke in DisallowJavascriptExecutionScope");
    }
    if !ThrowOnJavascriptExecution::IsAllowed(isolate) {
        Isolate::ThrowIllegalOperation(isolate);
        Isolate::ReportPendingMessages(isolate, (*params).message_handling == execution_message_handling::kReport);
        return MaybeHandle::<Object>::new();
    }
    if !DumpOnJavascriptExecution::IsAllowed(isolate) {
        let this_1 = V8::GetCurrentPlatform();
        ((**(this_1 as *const *const Platform_vtable)).DumpWithoutCrashing)(this_1);
        if (*params).is_construct {
            // TODO(crbug.com/576333024): Fix callers to handle empty return values
            // without a pending exception when DumpOnJavascriptExecution disallows
            // execution.
            return MaybeHandle::<Object>::new_T_39::<JSObject>(Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        return MaybeHandle::<Object>::new_T_39::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    Isolate::IncrementJavascriptExecutionCounter(isolate);
    if (*params).execution_target == execution_target::kCallable {
        let mut context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
        if !IsUndefined(Context::script_execution_callback(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
        )) {
            let callback = v8_ToCData_Isolate_ptr_Tagged_Object_25_a85df::<
                *mut crate::include::v8_isolate::Isolate,
                { kApiAbortScriptExecutionCallbackTag },
            >(
                isolate,
                Context::script_execution_callback(
                    context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                ),
            );
            let api_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
            let api_context = Utils::ToLocal_DirectHandle_NativeContext(context);
            rt::known(callback)(api_isolate, rt::same_bytes(api_context));
            // TODO(http://crbug.com/486958027): temporary measure for figuring out
            // who tries to throw exceptions in C++ microtasks.
            let maybe_microtask = Tagged_Object::new_TaggedImpl_1_usize(
                Factory::current_microtask(Isolate::factory(isolate)).internal_op_deref_const_34859().base,
            );
            if IsCallbackTask(maybe_microtask) {
                let mut maybe_microtask_map = <internal_Tagged_c3d49<Map>>::new();
                if IsHeapObject(maybe_microtask) {
                    maybe_microtask_map = HeapObject::map(
                        Cast_HeapObject_Object_Tagged(maybe_microtask, SourceLocation::CurrentIfDebug()).op_arrow(),
                    );
                }
                Isolate::PushStackTraceAndContinue(
                    isolate,
                    (*params).target.internal_op_deref_const_1a7e3().base.ptr() as *mut rt::c_void,
                    maybe_microtask.base.ptr() as *mut rt::c_void,
                    maybe_microtask_map.base.base.ptr() as *mut rt::c_void,
                    rt::fn_address(callback) as *mut rt::c_void,
                    std::ptr::null_mut::<rt::c_void>(),
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
            // Always throw an exception to abort execution, if callback exists.
            Isolate::ThrowIllegalOperation(isolate);
            return MaybeHandle::<Object>::new();
        }
    }
    // Placeholder for return value.
    let code = JSEntry(isolate, (*params).execution_target, (*params).is_construct);
    let value: Tagged_Object = {
        // Save and restore context around invocation.
        rt::local!(save, SaveContext);
        SaveContext::ctor(save, isolate);
        let _save_2 = rt::guard(save);
        if (*v8_flags.p()).clear_exceptions_on_js_entry.to_bool() {
            Isolate::clear_exception(isolate);
        }
        if (*params).execution_target == execution_target::kCallable {
            // clang-format off
            // {new_target}, {target}, {receiver}, return value: tagged pointers
            // {argv}: pointer to array of tagged pointers
            // clang-format on
            let mut stub_entry = internal_GeneratedCode_1d149::<GeneratedCode_usize_usize_6ec8>::new(
                GeneratedCode_usize_usize_6ec8::FromAddress(
                    isolate,
                    Code::instruction_start(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                ),
            );
            let orig_func = (*params).new_target.internal_op_deref_const_1a7e3().base.ptr();
            let func = (*params).target.internal_op_deref_const_1a7e3().base.ptr();
            let recv = (*params).receiver.internal_op_deref_const_1a7e3().base.ptr();
            let argc = (*params).args.size() as i32;
            let argv = (*params).args.data() as *mut *mut usize;
            // Block the allocation of handles without explicit handle scopes.
            Tagged_Object::new_usize(GeneratedCode_usize_usize_6ec8::Call(
                &raw mut stub_entry.base,
                IsolateData::isolate_root(Isolate::isolate_data(isolate)),
                orig_func,
                func,
                recv,
                JSParameterCount(argc) as isize,
                argv,
            ))
        } else {
            // clang-format off
            // return value: tagged pointers
            // {microtask_queue}: pointer to a C++ object
            // clang-format on
            let mut stub_entry = internal_GeneratedCode_1d149::<GeneratedCode_usize_usize_MicrotaskQueue_ptr>::new_GeneratedCode_usize_usize_MicrotaskQueue_ptr(GeneratedCode_usize_usize_MicrotaskQueue_ptr::internal_FromAddress_Isolate_ptr_usize_edf49(isolate, Code::instruction_start(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())));
            // Block the allocation of handles without explicit handle scopes.
            Tagged_Object::new_usize(GeneratedCode_usize_usize_MicrotaskQueue_ptr::Call_usize(
                &raw mut stub_entry.base,
                IsolateData::isolate_root(Isolate::isolate_data(isolate)),
                (*params).microtask_queue,
            ))
        }
    };
    // Update the pending exception flag and return the value.
    let has_exception = IsExceptionHole(value);
    if has_exception {
        Isolate::ReportPendingMessages(isolate, (*params).message_handling == execution_message_handling::kReport);
        return MaybeHandle::<Object>::new();
    } else {
        Isolate::clear_pending_message(isolate);
    }
    MaybeHandle::<Object>::new_T_39::<Object>(Handle::<Object>::new_Tagged_Object_Isolate_ptr(value, isolate))
}

pub unsafe fn InvokeWithTryCatch(isolate: *mut Isolate, params: *const InvokeParams) -> MaybeDirectHandle<Object> {
    if !(*params).exception_out.is_null() {
        *(*params).exception_out = MaybeDirectHandle::<Object>::new();
    }
    // Enter a try-block while executing the JavaScript code. To avoid
    // duplicate error printing it must be non-verbose.  Also, to avoid
    // creating message objects during stack overflow we shouldn't
    // capture messages.
    rt::local!(catcher, TryCatch);
    TryCatch::ctor(catcher, isolate as *mut crate::include::v8_isolate::Isolate);
    let _catcher = rt::guard(catcher);
    TryCatch::SetVerbose(catcher, false);
    TryCatch::SetCaptureMessage(catcher, false);
    Isolate::MarkTryCatchInternal(catcher);
    let maybe_result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Invoke(isolate, params));
    if !maybe_result.is_null() {
        return maybe_result;
    }
    if Isolate::is_execution_terminating(isolate) {
        return maybe_result;
    }
    if !(*params).exception_out.is_null() {
        *(*params).exception_out = MaybeDirectHandle::<Object>::new_T_259::<Object>(Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&TryCatch::Exception(catcher)) as *const Data,
            false,
        ));
    }
    maybe_result
}

impl Execution {
    pub unsafe fn Call(
        isolate: *mut Isolate,
        callable: DirectHandle<Object>,
        receiver: DirectHandle<Object>,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> MaybeHandle<Object> {
        // Use Execution::CallScript instead for scripts:
        Invoke(isolate, &InvokeParams::SetUpForCall(isolate, callable, receiver, args))
    }

    pub unsafe fn CallScript(
        isolate: *mut Isolate,
        script_function: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object>,
        host_defined_options: DirectHandle<Object>,
    ) -> MaybeHandle<Object> {
        Invoke(
            isolate,
            &InvokeParams::SetUpForCall(
                isolate,
                DirectHandle::<Object>::new_T_669::<JSFunction>(script_function),
                receiver,
                base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw const host_defined_options, 1),
            ),
        )
    }

    pub unsafe fn CallBuiltin(
        isolate: *mut Isolate,
        builtin: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object>,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> MaybeHandle<Object> {
        let _no_break = rt::scoped(DisableBreak::new(Isolate::debug(isolate), true));
        Invoke(
            isolate,
            &InvokeParams::SetUpForCall(
                isolate,
                DirectHandle::<Object>::new_T_669::<JSFunction>(builtin),
                receiver,
                args,
            ),
        )
    }

    /// Construct object from function, the caller supplies an array of
    /// arguments.
    pub unsafe fn New(
        isolate: *mut Isolate,
        constructor: DirectHandle<Object>,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> MaybeDirectHandle<JSReceiver> {
        Self::New_DirectHandle_Object(isolate, constructor, constructor, args, side_effect_type::kHasSideEffect)
    }

    pub unsafe fn New_DirectHandle_Object(
        isolate: *mut Isolate,
        constructor: DirectHandle<Object>,
        new_target: DirectHandle<Object>,
        args: base_Vector_d161b<DirectHandle<Object>>,
        overrider_side_effect_type: SideEffectType,
    ) -> MaybeDirectHandle<JSReceiver> {
        MaybeDirectHandle::<JSReceiver>::internal_new_T_271_1b3f5(internal_Cast_T_SourceLocation_520_bf315::<
            Object,
            JSReceiver,
        >(
            Invoke(
                isolate,
                &InvokeParams::SetUpForNew(isolate, constructor, new_target, args, overrider_side_effect_type),
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn TryCallScript(
        isolate: *mut Isolate,
        script_function: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object>,
        host_defined_options: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<Object> {
        let argument = DirectHandle::<Object>::new_T_669::<FixedArray>(host_defined_options);
        InvokeWithTryCatch(
            isolate,
            &InvokeParams::SetUpForTryCall(
                isolate,
                DirectHandle::<Object>::new_T_669::<JSFunction>(script_function),
                receiver,
                base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw const argument, 1),
                execution_message_handling::kKeepPending,
                std::ptr::null_mut::<MaybeDirectHandle<Object>>(),
            ),
        )
    }

    pub unsafe fn TryCall(
        isolate: *mut Isolate,
        callable: DirectHandle<Object>,
        receiver: DirectHandle<Object>,
        args: base_Vector_d161b<DirectHandle<Object>>,
        message_handling: Execution_MessageHandling,
        exception_out: *mut MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        // Use Execution::TryCallScript instead for scripts:
        InvokeWithTryCatch(
            isolate,
            &InvokeParams::SetUpForTryCall(isolate, callable, receiver, args, message_handling, exception_out),
        )
    }

    /// Convenience method for performing RunMicrotasks
    pub unsafe fn TryRunMicrotasks(
        isolate: *mut Isolate,
        microtask_queue: *mut MicrotaskQueue,
    ) -> MaybeDirectHandle<Object> {
        InvokeWithTryCatch(isolate, &InvokeParams::SetUpForRunMicrotasks(isolate, microtask_queue))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackHandlerMarker {
    pub next: usize,
    pub padding: usize,
}

const _: () = assert!(offset_of!(StackHandlerMarker, next) == StackHandlerConstants::kNextOffset as usize);

const _: () = assert!(offset_of!(StackHandlerMarker, padding) == StackHandlerConstants::kPaddingOffset as usize);

const _: () = assert!(size_of::<StackHandlerMarker>() == StackHandlerConstants::kSize as usize);

impl Execution {
    pub unsafe fn CallWasm(
        isolate: *mut Isolate,
        wrapper_code: DirectHandle<Code>,
        wasm_call_target: WasmCodePointer,
        object_ref: DirectHandle<Object>,
        packed_args: usize,
    ) {
        // Runtime code must be able to get the "current" isolate from TLS, and this
        // must equal the isolate we execute in.
        let mut stub_entry = internal_GeneratedCode_1d149::<GeneratedCode_usize_u32_usize_usize_usize>::new_GeneratedCode_usize_u32_usize_usize_usize(GeneratedCode_usize_u32_usize_usize_usize::internal_FromAddress_Isolate_ptr_usize_37f2c(isolate, Code::instruction_start(wrapper_code.op_arrow().internal_op_arrow_const_e867b().op_arrow())));
        // Save and restore context around invocation and block the
        // allocation of handles without explicit handle scopes.
        rt::local!(save, SaveContext);
        SaveContext::ctor(save, isolate);
        let _save = rt::guard(save);
        let saved_c_entry_fp = *Isolate::c_entry_fp_address(isolate);
        let saved_js_entry_sp = *Isolate::js_entry_sp_address(isolate);
        if saved_js_entry_sp == kNullAddress {
            *Isolate::js_entry_sp_address(isolate) = GetCurrentStackPosition();
        }
        let mut stack_handler = rt::room!(StackHandlerMarker);
        stack_handler.next = (*Isolate::thread_local_top(isolate)).handler_;
        stack_handler.padding = 0;
        (*Isolate::thread_local_top(isolate)).handler_ = &raw mut stack_handler as usize;
        const { assert!(kCodeEntry as i32 == 0) };
        const { assert!(kObjectRef as i32 == 1) };
        const { assert!(kArgumentsBuffer as i32 == 2) };
        const { assert!(kCEntryFp as i32 == 3) };
        let result = GeneratedCode_usize_u32_usize_usize_usize::CallSandboxed_u32_usize_usize_usize(
            &raw mut stub_entry.base,
            wasm_call_target.value(),
            object_ref.internal_op_deref_const_1a7e3().base.ptr(),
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

/// Whether to report pending messages, or keep them pending on the isolate.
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
