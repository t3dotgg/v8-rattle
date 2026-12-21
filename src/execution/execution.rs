// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/execution.cc, src/execution/execution.h

use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_unwinder::StateTag;
use crate::src::api::api::{Utils, to_c_data};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::assert_scope::{AllowJavascriptExecution, DumpOnJavascriptExecution, ThrowOnJavascriptExecution};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, NewJSObjectType, VariableMode, WasmCodePointer, is_lexical_variable_mode,
    js_parameter_count,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::debug::debug::DisableBreak;
use crate::src::execution::frames::StackHandlerConstants;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext, SaveContext};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::simulator::{
    GeneratedCode, GeneratedCodeFn, GeneratedCodeFn_2, GeneratedCodeFn_3, GeneratedCodeUsizeUsizeU32,
    GeneratedCodeUsizeUsizeUsize,
};
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::init::v8::V8;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{
    HeapObject, is_callback_task, is_js_function, is_js_global_object, is_native_context_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_constructor_heap_object};
use crate::src::objects::oddball_predicates::{is_exception_hole_object, is_undefined_object};
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult, ne};
use crate::src::objects::script::Script;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::utils::utils::get_current_stack_position;
use crate::src::wasm::wasm_constants::CWasmEntryParameters;
use rt::{Place as _, Ptr, Text as _, offset_of};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG;
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_js_global_proxy, src::wasm::wasm_code_manager::WasmCodeManager,
    src::wasm::wasm_engine::get_wasm_code_manager,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Execution {
    pub _empty: u8,
}

/// Whether to report pending messages, or keep them pending on the isolate.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MessageHandling {
    Report,
    KeepPending,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExecutionTarget {
    Callable,
    RunMicrotasks,
}

pub unsafe fn normalize_receiver(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<Object, Handle<Object>>,
) -> DirectHandle<Object, Handle<Object>> {
    // Convert calls on global objects to be calls on the global
    // receiver instead to avoid having a 'this' pointer which refers
    // directly to a global object.
    if is_js_global_object(receiver.deref_object()) {
        return DirectHandle::from_direct_handle_js_global_proxy(direct_handle_tagged(
            cast::<JSGlobalObject, Object, _, DirectHandle<JSGlobalObject>>(receiver).global_proxy(),
            isolate,
        ));
    }
    receiver
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeParams {
    pub target: DirectHandle<Object, Handle<Object>>,
    pub receiver: DirectHandle<Object, Handle<Object>>,
    pub args: Vector<DirectHandle<Object, Handle<Object>>>,
    pub new_target: DirectHandle<Object, Handle<Object>>,
    pub microtask_queue: Ptr<MicrotaskQueue>,
    pub message_handling: MessageHandling,
    pub exception_out: Ptr<MaybeDirectHandle<Object>>,
    pub is_construct: bool,
    pub execution_target: ExecutionTarget,
    pub overrider_side_effect_type: SideEffectType,
}

impl InvokeParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            target: DirectHandle::new(),
            receiver: DirectHandle::new(),
            args: Vector::new(),
            new_target: DirectHandle::new(),
            microtask_queue: Ptr::null(),
            message_handling: MessageHandling::Report,
            exception_out: Ptr::null(),
            is_construct: false,
            execution_target: ExecutionTarget::Callable,
            overrider_side_effect_type: SideEffectType::HasSideEffect,
        }
    }

    #[inline]
    pub unsafe fn get_and_reset_host_defined_options(&self) -> DirectHandle<FixedArray> {
        // DCHECK(is_script());
        // DCHECK_EQ(args.size(), 1);
        let options = cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(*self.args.index(0));
        self.m().args = Vector::<DirectHandle<Object, Handle<Object>>>::new();
        options
    }

    pub unsafe fn set_up_for_new(
        isolate: Ptr<Isolate>,
        constructor: DirectHandle<Object, Handle<Object>>,
        new_target: DirectHandle<Object, Handle<Object>>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
        overrider_side_effect_type: SideEffectType,
    ) -> Self {
        let mut params = Self::new();
        params.target = constructor;
        params.receiver =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
        // DCHECK(!params.is_script());
        params.args = args;
        params.new_target = new_target;
        params.microtask_queue = Ptr::null();
        params.message_handling = MessageHandling::Report;
        params.exception_out = Ptr::null();
        params.is_construct = true;
        params.execution_target = ExecutionTarget::Callable;
        params.overrider_side_effect_type = overrider_side_effect_type;
        params
    }

    pub unsafe fn set_up_for_call(
        isolate: Ptr<Isolate>,
        callable: DirectHandle<Object, Handle<Object>>,
        receiver: DirectHandle<Object, Handle<Object>>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Self {
        let mut params = Self::new();
        params.target = callable;
        params.receiver = normalize_receiver(isolate, receiver);
        // Check for host-defined options argument for scripts.
        // DCHECK_IMPLIES(params.is_script(), args.size() == 1);
        // DCHECK_IMPLIES(params.is_script(), is_fixed_array(*args[0]));
        params.args = args;
        params.new_target =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
        params.microtask_queue = Ptr::null();
        params.message_handling = MessageHandling::Report;
        params.exception_out = Ptr::null();
        params.is_construct = false;
        params.execution_target = ExecutionTarget::Callable;
        params
    }

    pub unsafe fn set_up_for_try_call(
        isolate: Ptr<Isolate>,
        callable: DirectHandle<Object, Handle<Object>>,
        receiver: DirectHandle<Object, Handle<Object>>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
        message_handling: MessageHandling,
        exception_out: Ptr<MaybeDirectHandle<Object>>,
    ) -> Self {
        let mut params = Self::new();
        params.target = callable;
        params.receiver = normalize_receiver(isolate, receiver);
        // Check for host-defined options argument for scripts.
        // DCHECK_IMPLIES(params.is_script(), args.size() == 1);
        // DCHECK_IMPLIES(params.is_script(), is_fixed_array(*args[0]));
        params.args = args;
        params.new_target =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
        params.microtask_queue = Ptr::null();
        params.message_handling = message_handling;
        params.exception_out = exception_out;
        params.is_construct = false;
        params.execution_target = ExecutionTarget::Callable;
        params
    }

    pub unsafe fn set_up_for_run_microtasks(isolate: Ptr<Isolate>, microtask_queue: Ptr<MicrotaskQueue>) -> Self {
        let undefined = isolate.factory().undefined_value();
        let mut params = Self::new();
        params.target = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(undefined);
        params.receiver = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(undefined);
        params.args = Vector::<DirectHandle<Object, Handle<Object>>>::new();
        params.new_target = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(undefined);
        params.microtask_queue = microtask_queue;
        params.message_handling = MessageHandling::Report;
        params.exception_out = Ptr::null();
        params.is_construct = false;
        params.execution_target = ExecutionTarget::RunMicrotasks;
        params
    }
}

pub unsafe fn js_entry(
    isolate: Ptr<Isolate>,
    execution_target: ExecutionTarget,
    is_construct: bool,
) -> DirectHandle<Code> {
    if is_construct {
        rt::dcheck!(matches!(execution_target, ExecutionTarget::Callable));
        return <DirectHandle<Code>>::from_handle(isolate.builtins().code_handle(builtin::JSConstructEntry));
    } else if matches!(execution_target, ExecutionTarget::Callable) {
        rt::dcheck!(!is_construct);
        return <DirectHandle<Code>>::from_handle(isolate.builtins().code_handle(builtin::JSEntry));
    } else if matches!(execution_target, ExecutionTarget::RunMicrotasks) {
        rt::dcheck!(!is_construct);
        return <DirectHandle<Code>>::from_handle(isolate.builtins().code_handle(builtin::JSRunMicrotasksEntry));
    }
    unreachable!()
}

pub unsafe fn new_script_context(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    host_defined_options: DirectHandle<FixedArray>,
) -> MaybeDirectHandle<Context> {
    // TODO(cbruni, 1244145): Use passed in host_defined_options.
    // Creating a script context is a side effect, so abort if that's not
    // allowed.
    if isolate.should_check_side_effects() {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate.factory().new_eval_error(MessageTemplate::NoSideEffectDebugEvaluate).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return MaybeDirectHandle::new();
    }
    rt::object!(save = SaveAndSwitchContext::construct(isolate, function.context()));
    let sfi = function.shared();
    let script = Handle_2::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script()), isolate);
    let scope_info = <DirectHandle<ScopeInfo>>::with_object(sfi.scope_info(), isolate);
    // Make sure this is the first time we're running this function.
    check!(is_native_context_heap_object(function.context().base), c"IsNativeContext(function->context())");
    let native_context = <DirectHandle<NativeContext>>::with_object(
        cast::<NativeContext, Context, _, Tagged<NativeContext>>(function.context()),
        isolate,
    );
    let global_object = <DirectHandle<JSGlobalObject>>::with_object(native_context.global_object(), isolate);
    let script_context = Handle_2::with_object(native_context.script_context_table(), isolate);
    // Returns true, with a pending exception, if declaring `name` with `mode`
    // would be a disallowed redeclaration of a variable already present in
    // `script_context`. Reads `script_context`, so callers must keep it pointing
    // at the current table.
    let has_lexical_clash = {
        let script_context = script_context.p();
        move |name: DirectHandle<String>, mode: VariableMode| -> bool {
            let mut lookup = rt::room!(VariableLookupResult);
            if !script_context.lookup(name, lookup.p()) {
                return false;
            }
            if !is_lexical_variable_mode(mode) && !is_lexical_variable_mode(lookup.mode) {
                return false;
            }
            let context = <DirectHandle<Context>>::with_object(script_context.get(lookup.context_index), isolate);
            // If we are trying to redeclare a REPL-mode let as a let, REPL-mode const
            // as a const, REPL-mode using as a using and REPL-mode await using as an
            // await using allow it.
            if mode == lookup.mode
                && is_lexical_variable_mode(mode)
                && scope_info.is_repl_mode_scope()
                && context.scope_info().is_repl_mode_scope()
            {
                return false;
            }
            // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation:
            // If envRec.has_lexical_declaration(name) is true, throw a syntax_error
            // exception.
            rt::local!(location = MessageLocation::construct_with_script(script, 0, 1));
            isolate.throw_at(
                DirectHandle::from_handle(
                    isolate.factory().new_syntax_error_with_args_direct_handle(MessageTemplate::VarRedeclaration, name),
                ),
                location,
            );
            true
        }
    };
    // Find name clashes.
    let initial_length = *Ptr::to(&mut script_context.length(ACQUIRE_LOAD)).value_move();
    let range = ScopeInfo::iterate_local_names(scope_info);
    let begin = range.begin();
    let end = range.end();
    while ne(begin, end) {
        let name_it = begin.deref();
        let name = Handle_2::with_object(name_it.name(), isolate);
        let mode = scope_info.context_local_mode(name_it.index());
        if has_lexical_clash(<DirectHandle<String>>::from_handle(name), mode) {
            return MaybeDirectHandle::new();
        }
        if is_lexical_variable_mode(mode) {
            let has_restricted = JSGlobalObject::has_restricted_global_property(
                isolate,
                global_object,
                DirectHandle::from_handle_string(name),
            );
            if has_restricted.is_nothing() {
                return MaybeDirectHandle::new();
            }
            if has_restricted.from_just() {
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 3.a:
                // If envRec.HasVarDeclaration(name) is true, throw a syntax_error
                // exception.
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 3.d:
                // If hasRestrictedGlobal is true, throw a syntax_error exception.
                rt::local!(location = MessageLocation::construct_with_script(script, 0, 1));
                isolate.throw_at(
                    DirectHandle::from_handle(
                        isolate.factory().new_syntax_error_with_args_handle(MessageTemplate::VarRedeclaration, name),
                    ),
                    location,
                );
                return MaybeDirectHandle::new();
            }
            JSGlobalObject::invalidate_property_cell(global_object, DirectHandle::from_handle_string(name));
            // has_restricted_global_property can run user code via a global-object
            // property interceptor, which may re-entrantly add script contexts and
            // replace the table. Reload it so the clash checks above on later
            // iterations (and the extension below) observe those additions instead
            // of clobbering them. patch_value reuses the handle rather than allocating
            // one per iteration.
            script_context.patch_value(native_context.script_context_table());
        }
        begin.inc();
    }
    // The per-name check above runs before that name's interceptor, so a
    // re-entrant declaration clashing with the current or an already-checked
    // name goes unnoticed there and ScriptContextTable::Add below would silently
    // add a duplicate. If an interceptor grew the table, re-check every name
    // against the now-final table, which contains all re-entrant additions.
    if *Ptr::to(&mut script_context.length(ACQUIRE_LOAD)).value_move() != initial_length {
        let range_2 = ScopeInfo::iterate_local_names(scope_info);
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while ne(begin_2, end_2) {
            let name_it = begin_2.deref();
            let name = Handle_2::with_object(name_it.name(), isolate);
            let mode = scope_info.context_local_mode(name_it.index());
            if has_lexical_clash(<DirectHandle<String>>::from_handle(name), mode) {
                return MaybeDirectHandle::new();
            }
            begin_2.inc();
        }
    }
    let result = isolate.factory().new_script_context(native_context, scope_info);
    result.initialize(isolate);
    // In REPL mode, we are allowed to add/modify let/const/using/await using
    // variables. We use the previous defined script context for those.
    let ignore_duplicates = scope_info.is_repl_mode_scope();
    let new_script_context_table = <DirectHandle<ScriptContextTable>>::from_handle(ScriptContextTable::add(
        isolate,
        script_context,
        result,
        ignore_duplicates,
    ));
    native_context.synchronized_set_script_context_table(new_script_context_table.deref());
    MaybeDirectHandle::from_direct_handle(result)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn invoke(isolate: Ptr<Isolate>, params: Ptr<InvokeParams>) -> MaybeHandle<Object> {
    rt::dcheck!(!is_js_global_object(params.receiver.deref_object()));
    // DCHECK_LE(params.args.size(), FixedArray::MAX_LENGTH);
    rt::dcheck!(!isolate.has_exception());
    // Runtime code must be able to get the "current" isolate from TLS, and this
    // must equal the isolate we execute in.
    rt::dcheck!(isolate == Isolate::try_get_current());
    // If we have PKU support for Wasm, ensure that code is currently write
    // protected for this thread.
    rt::dcheck!(
        !{
            get_wasm_code_manager();
            WasmCodeManager::has_memory_protection_key_support()
        } || !{
            get_wasm_code_manager();
            WasmCodeManager::memory_protection_key_writable()
        }
    );
    // api callbacks can be called directly, unless we want to take the detour
    // through JS to set up a frame for break-at-entry.
    if is_js_function(params.target.deref_object()) {
        let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(params.target);
        if (!params.is_construct || is_constructor_heap_object(function.deref().base))
            && function.shared().is_api_function()
            && !function.shared().break_at_entry(isolate)
        {
            rt::object!(save = SaveAndSwitchContext::construct(isolate, function.context()));
            // DCHECK(is_js_global_object(function->context()->global_object()));
            let receiver: DirectHandle<Object, Handle<Object>> = if params.is_construct {
                DirectHandle::<Object, Handle<Object>>::from_handle_tdz_hole(isolate.factory().tdz_hole_value())
            } else {
                params.receiver
            };
            let fun_data =
                <DirectHandle<FunctionTemplateInfo>>::with_object(function.shared().api_func_data(), isolate);
            let value = Builtins::invoke_api_function(
                isolate,
                params.is_construct,
                fun_data,
                receiver,
                params.args,
                cast::<HeapObject, Object, _, _>(params.new_target),
                params.overrider_side_effect_type,
            );
            let has_exception = value.is_null();
            rt::dcheck!(has_exception == isolate.has_exception());
            if has_exception {
                isolate.report_pending_messages(matches!(params.message_handling, MessageHandling::Report));
                return MaybeHandle::new();
            } else {
                isolate.clear_pending_message();
            }
            return value;
        }
        // Set up a ScriptContext when running scripts that need it.
        if function.shared().needs_script_context() {
            let mut context = <DirectHandle<Context>>::new();
            let host_defined_options = params.get_and_reset_host_defined_options();
            if !new_script_context(isolate, function, host_defined_options).to_handle(context.p()) {
                isolate.report_pending_messages(matches!(params.message_handling, MessageHandling::Report));
                return MaybeHandle::new();
            }
            // We mutate the context if we allocate a script context. This is
            // guaranteed to only happen once in a native context since scripts will
            // always produce name clashes with themselves.
            function.set_context(context.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }
    // Entering JavaScript.
    let _state = rt::scoped(VMState::<{ StateTag::JS as u16 }>::new(isolate));
    if !AllowJavascriptExecution::is_allowed(isolate) {
        rt::fatal!(v8_fatal, c"Invoke in DisallowJavascriptExecutionScope");
    }
    if !ThrowOnJavascriptExecution::is_allowed(isolate) {
        isolate.throw_illegal_operation();
        isolate.report_pending_messages(matches!(params.message_handling, MessageHandling::Report));
        return MaybeHandle::new();
    }
    if !DumpOnJavascriptExecution::is_allowed(isolate) {
        V8::get_current_platform().dyn_dump_without_crashing();
        if params.is_construct {
            // TODO(crbug.com/576333024): Fix callers to handle empty return values
            // without a pending exception when DumpOnJavascriptExecution disallows
            // execution.
            return MaybeHandle::from_handle(isolate.factory().new_js_object(
                DirectHandle::from_handle(isolate.object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        return MaybeHandle::from_handle(isolate.factory().undefined_value());
    }
    isolate.increment_javascript_execution_counter();
    if matches!(params.execution_target, ExecutionTarget::Callable) {
        let mut context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
        if !is_undefined_object(context.script_execution_callback()) {
            let callback = to_c_data::<{ API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG }, *mut v8_isolate::Isolate>(
                isolate,
                context.script_execution_callback(),
            );
            let api_isolate = isolate.cast::<v8_isolate::Isolate>();
            let api_context = Utils::to_local_native_context(context);
            rt::known(callback)(api_isolate.raw(), rt::same_bytes(api_context));
            rt::dcheck!(!isolate.has_exception());
            // TODO(http://crbug.com/486958027): temporary measure for figuring out
            // who tries to throw exceptions in C++ microtasks.
            let maybe_microtask =
                TaggedObject::from_tagged_impl(isolate.factory().current_microtask().deref_heap_object().base);
            if is_callback_task(maybe_microtask) {
                let mut maybe_microtask_map = <Tagged<Map>>::new();
                if is_heap_object(maybe_microtask) {
                    maybe_microtask_map = cast::<HeapObject, Object, _, TaggedHeapObject>(maybe_microtask).map();
                }
                isolate.push_stack_trace_and_continue(
                    Ptr::new(params.target.deref_object().ptr() as *mut rt::c_void),
                    Ptr::new(maybe_microtask.ptr() as *mut rt::c_void),
                    Ptr::new(maybe_microtask_map.base.base.ptr() as *mut rt::c_void),
                    Ptr::new(rt::fn_address(callback) as *mut rt::c_void),
                    Ptr::null(),
                    Ptr::null(),
                );
            }
            // Always throw an exception to abort execution, if callback exists.
            isolate.throw_illegal_operation();
            return MaybeHandle::new();
        }
    }
    // Placeholder for return value.
    let code = js_entry(isolate, params.execution_target, params.is_construct);
    let value: TaggedObject = {
        // Save and restore context around invocation.
        rt::object!(save = SaveContext::construct(isolate));
        if V8_FLAGS.clear_exceptions_on_js_entry.to_value() {
            isolate.clear_exception();
        }
        if matches!(params.execution_target, ExecutionTarget::Callable) {
            // clang-format off
            // {new_target}, {target}, {receiver}, return value: tagged pointers
            // {argv}: pointer to array of tagged pointers
            // clang-format on
            let mut stub_entry = GeneratedCodeFn_3::new(GeneratedCodeUsizeUsizeUsize::from_address_usize_usize_usize(
                isolate.raw(),
                code.instruction_start(),
            ));
            let orig_func = params.new_target.deref_object().ptr();
            let func = params.target.deref_object().ptr();
            let recv = params.receiver.deref_object().ptr();
            let argc = params.args.size() as i32;
            let argv = params.args.data().cast::<Ptr<usize>>();
            // Block the allocation of handles without explicit handle scopes.
            TaggedObject::with_usize(GeneratedCodeUsizeUsizeUsize::call_usize_usize_usize(
                stub_entry.base.p().raw(),
                isolate.isolate_data_mut().isolate_root(),
                orig_func,
                func,
                recv,
                js_parameter_count(argc) as isize,
                argv.raw() as *mut *mut usize,
            ))
        } else {
            rt::dcheck!(matches!(params.execution_target, ExecutionTarget::RunMicrotasks));
            // clang-format off
            // return value: tagged pointers
            // {microtask_queue}: pointer to a C++ object
            // clang-format on
            let mut stub_entry = GeneratedCodeFn::new(GeneratedCode::<unsafe fn(usize, *mut MicrotaskQueue) -> usize>::from_address_usize_usize_microtask_queue(isolate.raw(), code.instruction_start()));
            // Block the allocation of handles without explicit handle scopes.
            TaggedObject::with_usize(
                GeneratedCode::<unsafe fn(usize, *mut MicrotaskQueue) -> usize>::call_usize_microtask_queue(
                    stub_entry.base.p().raw(),
                    isolate.isolate_data_mut().isolate_root(),
                    params.microtask_queue.raw(),
                ),
            )
        }
    };
    // Update the pending exception flag and return the value.
    let has_exception = is_exception_hole_object(value);
    rt::dcheck!(has_exception == isolate.has_exception());
    if has_exception {
        isolate.report_pending_messages(matches!(params.message_handling, MessageHandling::Report));
        return MaybeHandle::new();
    } else {
        isolate.clear_pending_message();
    }
    MaybeHandle::from_handle_2(Handle::<Object>::with_object_object(value, isolate))
}

pub unsafe fn invoke_with_try_catch(isolate: Ptr<Isolate>, params: Ptr<InvokeParams>) -> MaybeDirectHandle<Object> {
    // DCHECK_IMPLIES(v8_flags.strict_termination_checks, !isolate->is_execution_terminating());
    if !params.exception_out.is_null() {
        *params.exception_out.m() = MaybeDirectHandle::new();
    }
    // Enter a try-block while executing the JavaScript code. To avoid
    // duplicate error printing it must be non-verbose.  Also, to avoid
    // creating message objects during stack overflow we shouldn't
    // capture messages.
    rt::object!(catcher = TryCatch::construct(isolate.cast()));
    catcher.set_verbose(false);
    catcher.set_capture_message(false);
    Isolate::mark_try_catch_internal(catcher);
    let maybe_result = MaybeDirectHandle::from_maybe_handle(invoke(isolate, params));
    if !maybe_result.is_null() {
        rt::dcheck!(!isolate.has_exception());
        return maybe_result;
    }
    rt::dcheck!(isolate.has_exception());
    if isolate.is_execution_terminating() {
        return maybe_result;
    }
    if !params.exception_out.is_null() {
        rt::dcheck!(catcher.has_caught());
        *params.exception_out.m() =
            MaybeDirectHandle::from_direct_handle_2(Utils::open_direct_handle_data(catcher.exception().deref().cast()));
    }
    maybe_result
}

impl Execution {
    pub unsafe fn call(
        isolate: Ptr<Isolate>,
        callable: DirectHandle<Object, Handle<Object>>,
        receiver: DirectHandle<Object, Handle<Object>>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> MaybeHandle<Object> {
        // Use Execution::call_script instead for scripts:
        // DCHECK_IMPLIES(is_js_function(*callable), !Cast<JSFunction>(*callable)->shared()->is_script());
        invoke(isolate, Ptr::to(&mut InvokeParams::set_up_for_call(isolate, callable, receiver, args)))
    }

    // DCHECK(script_function->shared()->is_script());
    // DCHECK(is_js_global_proxy(*receiver) || is_js_global_object(*receiver));
    pub unsafe fn call_script(
        isolate: Ptr<Isolate>,
        script_function: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object, Handle<Object>>,
        mut host_defined_options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<Object> {
        invoke(
            isolate,
            Ptr::to(&mut InvokeParams::set_up_for_call(
                isolate,
                DirectHandle::from_direct_handle_js_function(script_function),
                receiver,
                Vector::with_data(host_defined_options.p(), 1),
            )),
        )
    }

    pub unsafe fn call_builtin(
        isolate: Ptr<Isolate>,
        builtin: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object, Handle<Object>>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> MaybeHandle<Object> {
        // DCHECK(builtin->code(isolate)->is_builtin());
        let _no_break = rt::scoped(DisableBreak::new(isolate.debug(), true));
        invoke(
            isolate,
            Ptr::to(&mut InvokeParams::set_up_for_call(
                isolate,
                DirectHandle::from_direct_handle_js_function(builtin),
                receiver,
                args,
            )),
        )
    }

    /// Construct object from function, the caller supplies an array of
    /// arguments.
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        constructor: DirectHandle<Object, Handle<Object>>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> MaybeDirectHandle<JSReceiver> {
        Self::make_object(isolate, constructor, constructor, args, SideEffectType::HasSideEffect)
    }

    pub unsafe fn make_object(
        isolate: Ptr<Isolate>,
        constructor: DirectHandle<Object, Handle<Object>>,
        new_target: DirectHandle<Object, Handle<Object>>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
        overrider_side_effect_type: SideEffectType,
    ) -> MaybeDirectHandle<JSReceiver> {
        MaybeDirectHandle::from_maybe_handle(cast::<JSReceiver, Object, _, MaybeHandle<JSReceiver>>(invoke(
            isolate,
            Ptr::to(&mut InvokeParams::set_up_for_new(
                isolate,
                constructor,
                new_target,
                args,
                overrider_side_effect_type,
            )),
        )))
    }

    pub unsafe fn try_call_script(
        isolate: Ptr<Isolate>,
        script_function: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object, Handle<Object>>,
        host_defined_options: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<Object> {
        // DCHECK(script_function->shared()->is_script());
        rt::dcheck!(is_js_global_proxy(receiver.deref_object()) || is_js_global_object(receiver.deref_object()));
        let mut argument = DirectHandle::<Object, Handle<Object>>::from_direct_handle_fixed_array(host_defined_options);
        invoke_with_try_catch(
            isolate,
            Ptr::to(&mut InvokeParams::set_up_for_try_call(
                isolate,
                DirectHandle::from_direct_handle_js_function(script_function),
                receiver,
                Vector::with_data(argument.p(), 1),
                MessageHandling::KeepPending,
                Ptr::null(),
            )),
        )
    }

    pub unsafe fn try_call(
        isolate: Ptr<Isolate>,
        callable: DirectHandle<Object, Handle<Object>>,
        receiver: DirectHandle<Object, Handle<Object>>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
        message_handling: MessageHandling,
        exception_out: Ptr<MaybeDirectHandle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        // Use Execution::try_call_script instead for scripts:
        // DCHECK_IMPLIES(is_js_function(*callable), !Cast<JSFunction>(*callable)->shared()->is_script());
        invoke_with_try_catch(
            isolate,
            Ptr::to(&mut InvokeParams::set_up_for_try_call(
                isolate,
                callable,
                receiver,
                args,
                message_handling,
                exception_out,
            )),
        )
    }

    /// Convenience method for performing run_microtasks
    pub unsafe fn try_run_microtasks(
        isolate: Ptr<Isolate>,
        microtask_queue: Ptr<MicrotaskQueue>,
    ) -> MaybeDirectHandle<Object> {
        invoke_with_try_catch(isolate, Ptr::to(&mut InvokeParams::set_up_for_run_microtasks(isolate, microtask_queue)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackHandlerMarker {
    pub next: usize,
    pub padding: usize,
}

const _: () = assert!(offset_of!(StackHandlerMarker, next) == StackHandlerConstants::NEXT_OFFSET as usize);

const _: () = assert!(offset_of!(StackHandlerMarker, padding) == StackHandlerConstants::PADDING_OFFSET as usize);

const _: () = assert!(size_of::<StackHandlerMarker>() == StackHandlerConstants::SIZE as usize);

impl Execution {
    pub unsafe fn call_wasm(
        isolate: Ptr<Isolate>,
        wrapper_code: DirectHandle<Code>,
        wasm_call_target: WasmCodePointer,
        object_ref: DirectHandle<Object, Handle<Object>>,
        packed_args: usize,
    ) {
        // Runtime code must be able to get the "current" isolate from TLS, and this
        // must equal the isolate we execute in.
        rt::dcheck!(isolate == Isolate::try_get_current());
        let stub_entry = GeneratedCodeFn_2::new(GeneratedCodeUsizeUsizeU32::from_address_usize_u32(
            isolate.raw(),
            wrapper_code.instruction_start(),
        ));
        // Save and restore context around invocation and block the
        // allocation of handles without explicit handle scopes.
        rt::object!(save = SaveContext::construct(isolate));
        let saved_c_entry_fp = *isolate.c_entry_fp_address();
        let saved_js_entry_sp = *isolate.js_entry_sp_address();
        if saved_js_entry_sp == NULL_ADDRESS {
            *isolate.js_entry_sp_address().m() = get_current_stack_position();
        }
        let mut stack_handler = rt::room!(StackHandlerMarker);
        stack_handler.next = isolate.thread_local_top_mut().handler;
        stack_handler.padding = 0;
        isolate.thread_local_top_mut().m().handler = stack_handler.p().raw() as usize;
        const { assert!(CWasmEntryParameters::CodeEntry as i32 == 0) };
        const { assert!(CWasmEntryParameters::ObjectRef as i32 == 1) };
        const { assert!(CWasmEntryParameters::ArgumentsBuffer as i32 == 2) };
        const { assert!(CWasmEntryParameters::CEntryFp as i32 == 3) };
        let result = GeneratedCodeUsizeUsizeU32::call_sandboxed_with_4_args(
            &stub_entry,
            wasm_call_target.value(),
            object_ref.deref_object().ptr(),
            packed_args,
            saved_c_entry_fp,
        );
        if result != NULL_ADDRESS {
            isolate.set_exception(TaggedObject::with_usize(result));
        }
        isolate.thread_local_top_mut().m().handler = stack_handler.next;
        if saved_js_entry_sp == NULL_ADDRESS {
            *isolate.js_entry_sp_address().m() = saved_js_entry_sp;
        }
        *isolate.c_entry_fp_address().m() = saved_c_entry_fp;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/execution.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
