// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/execution.cc, src/execution/execution.h

use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_unwinder::StateTag;
use crate::src::api::api::{Utils, to_c_data};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::ConstVector;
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
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::simulator::{
    GeneratedCode, GeneratedCodeFn, GeneratedCodeFn_2, GeneratedCodeFn_3, GeneratedCodeUsizeUsizeU32,
    GeneratedCodeUsizeUsizeUsize,
};
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{
    HeapObject, is_callback_task, is_js_function, is_js_global_object, is_native_context_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_constructor_heap_object};
use crate::src::objects::oddball_predicates::{is_exception_hole_object, is_undefined_object};
use crate::src::objects::scope_info::{LocalNamesRange, LocalNamesRangeIterator, ScopeInfo, VariableLookupResult, ne};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::utils::utils::get_current_stack_position;
use crate::src::wasm::wasm_constants::CWasmEntryParameters;
use rt::offset_of;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Platform;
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

pub unsafe fn normalize_receiver(isolate: *mut Isolate, receiver: DirectHandle<Object>) -> DirectHandle<Object> {
    // Convert calls on global objects to be calls on the global
    // receiver instead to avoid having a 'this' pointer which refers
    // directly to a global object.
    if is_js_global_object(receiver.deref_object()) {
        return DirectHandle::from_direct_handle_js_global_proxy(direct_handle_tagged::<
            JSGlobalProxy,
            Tagged<JSGlobalProxy>,
        >(
            JSGlobalObject::global_proxy(
                cast::<JSGlobalObject, Object, _, DirectHandle<JSGlobalObject>>(receiver).arrow().arrow().arrow(),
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
    pub args: ConstVector<DirectHandle<Object>>,
    pub new_target: DirectHandle<Object>,
    pub microtask_queue: *mut MicrotaskQueue,
    pub message_handling: MessageHandling,
    pub exception_out: *mut MaybeDirectHandle<Object>,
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
            args: ConstVector::new(),
            new_target: DirectHandle::new(),
            microtask_queue: ptr::null_mut(),
            message_handling: MessageHandling::Report,
            exception_out: ptr::null_mut(),
            is_construct: false,
            execution_target: ExecutionTarget::Callable,
            overrider_side_effect_type: SideEffectType::HasSideEffect,
        }
    }

    #[inline]
    pub unsafe fn get_and_reset_host_defined_options(this: *mut Self) -> DirectHandle<FixedArray> {
        // DCHECK(is_script());
        // DCHECK_EQ(args.size(), 1);
        let options = cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(*(*this).args.index(0));
        (*this).args = ConstVector::new();
        options
    }

    pub unsafe fn set_up_for_new(
        isolate: *mut Isolate,
        constructor: DirectHandle<Object>,
        new_target: DirectHandle<Object>,
        args: ConstVector<DirectHandle<Object>>,
        overrider_side_effect_type: SideEffectType,
    ) -> Self {
        let mut params = Self::new();
        params.target = constructor;
        params.receiver = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        // DCHECK(!params.is_script());
        params.args = args;
        params.new_target = new_target;
        params.microtask_queue = ptr::null_mut();
        params.message_handling = MessageHandling::Report;
        params.exception_out = ptr::null_mut();
        params.is_construct = true;
        params.execution_target = ExecutionTarget::Callable;
        params.overrider_side_effect_type = overrider_side_effect_type;
        params
    }

    pub unsafe fn set_up_for_call(
        isolate: *mut Isolate,
        callable: DirectHandle<Object>,
        receiver: DirectHandle<Object>,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Self {
        let mut params = Self::new();
        params.target = callable;
        params.receiver = normalize_receiver(isolate, receiver);
        // Check for host-defined options argument for scripts.
        // DCHECK_IMPLIES(params.is_script(), args.size() == 1);
        // DCHECK_IMPLIES(params.is_script(), is_fixed_array(*args[0]));
        params.args = args;
        params.new_target = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        params.microtask_queue = ptr::null_mut();
        params.message_handling = MessageHandling::Report;
        params.exception_out = ptr::null_mut();
        params.is_construct = false;
        params.execution_target = ExecutionTarget::Callable;
        params
    }

    pub unsafe fn set_up_for_try_call(
        isolate: *mut Isolate,
        callable: DirectHandle<Object>,
        receiver: DirectHandle<Object>,
        args: ConstVector<DirectHandle<Object>>,
        message_handling: MessageHandling,
        exception_out: *mut MaybeDirectHandle<Object>,
    ) -> Self {
        let mut params = Self::new();
        params.target = callable;
        params.receiver = normalize_receiver(isolate, receiver);
        // Check for host-defined options argument for scripts.
        // DCHECK_IMPLIES(params.is_script(), args.size() == 1);
        // DCHECK_IMPLIES(params.is_script(), is_fixed_array(*args[0]));
        params.args = args;
        params.new_target = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        params.microtask_queue = ptr::null_mut();
        params.message_handling = message_handling;
        params.exception_out = exception_out;
        params.is_construct = false;
        params.execution_target = ExecutionTarget::Callable;
        params
    }

    pub unsafe fn set_up_for_run_microtasks(isolate: *mut Isolate, microtask_queue: *mut MicrotaskQueue) -> Self {
        let undefined = FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
        let mut params = Self::new();
        params.target = DirectHandle::<Object>::from_handle_undefined(undefined);
        params.receiver = DirectHandle::<Object>::from_handle_undefined(undefined);
        params.args = ConstVector::<DirectHandle<Object>>::new();
        params.new_target = DirectHandle::<Object>::from_handle_undefined(undefined);
        params.microtask_queue = microtask_queue;
        params.message_handling = MessageHandling::Report;
        params.exception_out = ptr::null_mut();
        params.is_construct = false;
        params.execution_target = ExecutionTarget::RunMicrotasks;
        params
    }
}

pub unsafe fn js_entry(
    isolate: *mut Isolate,
    execution_target: ExecutionTarget,
    is_construct: bool,
) -> DirectHandle<Code> {
    if is_construct {
        rt::dcheck!(matches!(execution_target, ExecutionTarget::Callable));
        return DirectHandle::from_handle(Builtins::code_handle(Isolate::builtins(isolate), builtin::JSConstructEntry));
    } else if matches!(execution_target, ExecutionTarget::Callable) {
        rt::dcheck!(!is_construct);
        return DirectHandle::from_handle(Builtins::code_handle(Isolate::builtins(isolate), builtin::JSEntry));
    } else if matches!(execution_target, ExecutionTarget::RunMicrotasks) {
        rt::dcheck!(!is_construct);
        return DirectHandle::from_handle(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::JSRunMicrotasksEntry,
        ));
    }
    unreachable!()
}

pub unsafe fn new_script_context(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    host_defined_options: DirectHandle<FixedArray>,
) -> MaybeDirectHandle<Context> {
    // TODO(cbruni, 1244145): Use passed in host_defined_options.
    // Creating a script context is a side effect, so abort if that's not
    // allowed.
    if Isolate::should_check_side_effects(isolate) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_eval_error(Isolate::factory(isolate), MessageTemplate::NoSideEffectDebugEvaluate)
                    .deref()
                    .base
                    .base,
            ),
            ptr::null_mut(),
            false,
        );
        return MaybeDirectHandle::new();
    }
    rt::object!(save = SaveAndSwitchContext::construct(isolate, JSFunction::context(function.arrow().arrow().arrow())));
    let sfi = JSFunction::shared(function.arrow().arrow().arrow());
    let script = Handle::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(sfi.arrow())),
        isolate,
    );
    let scope_info = DirectHandle::with_object(SharedFunctionInfo::scope_info(sfi.arrow()), isolate);
    // Make sure this is the first time we're running this function.
    check!(
        is_native_context_heap_object(JSFunction::context(function.arrow().arrow().arrow()).base),
        c"IsNativeContext(function->context())"
    );
    let native_context = DirectHandle::with_object(
        cast::<NativeContext, Context, _, Tagged<NativeContext>>(JSFunction::context(function.arrow().arrow().arrow())),
        isolate,
    );
    let global_object =
        DirectHandle::with_object(NativeContext::global_object(native_context.arrow().arrow().arrow()), isolate);
    let mut script_context = Handle::with_object(
        Context::script_context_table(native_context.arrow().arrow().arrow() as *const Context),
        isolate,
    );
    // Returns true, with a pending exception, if declaring `name` with `mode`
    // would be a disallowed redeclaration of a variable already present in
    // `script_context`. Reads `script_context`, so callers must keep it pointing
    // at the current table.
    let has_lexical_clash = {
        let script_context = &raw const script_context;
        move |name: DirectHandle<String>, mode: VariableMode| -> bool {
            let mut lookup = rt::room!(VariableLookupResult);
            if !ScriptContextTable::lookup((*script_context).arrow().arrow(), name, &raw mut lookup) {
                return false;
            }
            if !is_lexical_variable_mode(mode) && !is_lexical_variable_mode(lookup.mode) {
                return false;
            }
            let context = DirectHandle::with_object(
                ScriptContextTable::get((*script_context).arrow().arrow(), lookup.context_index),
                isolate,
            );
            // If we are trying to redeclare a REPL-mode let as a let, REPL-mode const
            // as a const, REPL-mode using as a using and REPL-mode await using as an
            // await using allow it.
            if mode == lookup.mode
                && is_lexical_variable_mode(mode)
                && ScopeInfo::is_repl_mode_scope(scope_info.arrow().arrow().arrow())
                && ScopeInfo::is_repl_mode_scope(Context::scope_info(context.arrow().arrow().arrow()).arrow())
            {
                return false;
            }
            // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation:
            // If envRec.has_lexical_declaration(name) is true, throw a syntax_error
            // exception.
            rt::local!(location = MessageLocation::construct_with_script(script, 0, 1));
            Isolate::throw_at(
                isolate,
                DirectHandle::from_handle(Factory::new_syntax_error_with_args_direct_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::VarRedeclaration,
                    name,
                )),
                location,
            );
            true
        }
    };
    // Find name clashes.
    let initial_length =
        *SafeHeapObjectSize::value_move(&mut ScriptContextTable::length(script_context.arrow().arrow(), ACQUIRE_LOAD));
    let range = ScopeInfo::iterate_local_names(scope_info);
    let mut begin = LocalNamesRange::begin(&raw const range);
    let end = LocalNamesRange::end(&raw const range);
    while ne(begin, end) {
        let name_it = LocalNamesRangeIterator::deref(&raw const begin);
        let name = Handle::with_object(LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::name(name_it), isolate);
        let mode =
            ScopeInfo::context_local_mode(scope_info.arrow().arrow().arrow(), LocalNamesRangeIterator::index(name_it));
        if has_lexical_clash(DirectHandle::from_handle(name), mode) {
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
            if Maybe::from_just(&raw const has_restricted) {
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 3.a:
                // If envRec.HasVarDeclaration(name) is true, throw a syntax_error
                // exception.
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 3.d:
                // If hasRestrictedGlobal is true, throw a syntax_error exception.
                rt::local!(location = MessageLocation::construct_with_script(script, 0, 1));
                Isolate::throw_at(
                    isolate,
                    DirectHandle::from_handle(Factory::new_syntax_error_with_args_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::VarRedeclaration,
                        name,
                    )),
                    location,
                );
                return MaybeDirectHandle::new();
            }
            JSGlobalObject::invalidate_property_cell(global_object, DirectHandle::from_handle_string(name));
            // has_restricted_global_property can run user code via a global-object
            // property interceptor, which may re-entrantly add script contexts and
            // replace the table. Reload it so the clash checks above on later
            // iterations (and the extension below) observe those additions instead
            // of clobbering them. PatchValue reuses the handle rather than allocating
            // one per iteration.
            Handle::patch_value(
                &raw mut script_context,
                Context::script_context_table(native_context.arrow().arrow().arrow() as *const Context),
            );
        }
        LocalNamesRangeIterator::inc(&raw mut begin);
    }
    // The per-name check above runs before that name's interceptor, so a
    // re-entrant declaration clashing with the current or an already-checked
    // name goes unnoticed there and ScriptContextTable::Add below would silently
    // add a duplicate. If an interceptor grew the table, re-check every name
    // against the now-final table, which contains all re-entrant additions.
    if *SafeHeapObjectSize::value_move(&mut ScriptContextTable::length(script_context.arrow().arrow(), ACQUIRE_LOAD))
        != initial_length
    {
        let range_2 = ScopeInfo::iterate_local_names(scope_info);
        let mut begin_2 = LocalNamesRange::begin(&raw const range_2);
        let end_2 = LocalNamesRange::end(&raw const range_2);
        while ne(begin_2, end_2) {
            let name_it = LocalNamesRangeIterator::deref(&raw const begin_2);
            let name = Handle::with_object(LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::name(name_it), isolate);
            let mode = ScopeInfo::context_local_mode(
                scope_info.arrow().arrow().arrow(),
                LocalNamesRangeIterator::index(name_it),
            );
            if has_lexical_clash(DirectHandle::from_handle(name), mode) {
                return MaybeDirectHandle::new();
            }
            LocalNamesRangeIterator::inc(&raw mut begin_2);
        }
    }
    let result = Factory::new_script_context(Isolate::factory(isolate), native_context, scope_info);
    Context::initialize(result.arrow().arrow().arrow(), isolate);
    // In REPL mode, we are allowed to add/modify let/const/using/await using
    // variables. We use the previous defined script context for those.
    let ignore_duplicates = ScopeInfo::is_repl_mode_scope(scope_info.arrow().arrow().arrow());
    let new_script_context_table =
        DirectHandle::from_handle(ScriptContextTable::add(isolate, script_context, result, ignore_duplicates));
    NativeContext::synchronized_set_script_context_table(
        native_context.arrow().arrow().arrow(),
        new_script_context_table.deref(),
    );
    MaybeDirectHandle::from_direct_handle(result)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn invoke(isolate: *mut Isolate, params: *const InvokeParams) -> MaybeHandle<Object> {
    rt::dcheck!(!is_js_global_object((*params).receiver.deref_object()));
    // DCHECK_LE(params.args.size(), FixedArray::MAX_LENGTH);
    rt::dcheck!(!Isolate::has_exception(isolate));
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
    if is_js_function((*params).target.deref_object()) {
        let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>((*params).target);
        if (!(*params).is_construct || is_constructor_heap_object(function.deref().base))
            && SharedFunctionInfo::is_api_function(JSFunction::shared(function.arrow().arrow().arrow()).arrow())
            && !SharedFunctionInfo::break_at_entry(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                isolate,
            )
        {
            rt::object!(
                save = SaveAndSwitchContext::construct(isolate, JSFunction::context(function.arrow().arrow().arrow()))
            );
            // DCHECK(is_js_global_object(function->context()->global_object()));
            let receiver: DirectHandle<Object> = if (*params).is_construct {
                DirectHandle::<Object>::from_handle_tdz_hole(FactoryBase::tdz_hole_value::<Isolate>(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase<Factory>))
            } else {
                (*params).receiver
            };
            let fun_data = DirectHandle::with_object(
                SharedFunctionInfo::api_func_data(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
                isolate,
            );
            let value = Builtins::invoke_api_function(
                isolate,
                (*params).is_construct,
                fun_data,
                receiver,
                (*params).args,
                cast::<HeapObject, Object, _, _>((*params).new_target),
                (*params).overrider_side_effect_type,
            );
            let has_exception = value.base.is_null();
            rt::dcheck!(has_exception == Isolate::has_exception(isolate));
            if has_exception {
                Isolate::report_pending_messages(
                    isolate,
                    matches!((*params).message_handling, MessageHandling::Report),
                );
                return MaybeHandle::new();
            } else {
                Isolate::clear_pending_message(isolate);
            }
            return value;
        }
        // Set up a ScriptContext when running scripts that need it.
        if SharedFunctionInfo::needs_script_context(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
            let mut context = DirectHandle::<Context>::new();
            let host_defined_options = InvokeParams::get_and_reset_host_defined_options(params as *mut InvokeParams);
            if !new_script_context(isolate, function, host_defined_options).to_handle(&raw mut context) {
                Isolate::report_pending_messages(
                    isolate,
                    matches!((*params).message_handling, MessageHandling::Report),
                );
                return MaybeHandle::new();
            }
            // We mutate the context if we allocate a script context. This is
            // guaranteed to only happen once in a native context since scripts will
            // always produce name clashes with themselves.
            JSFunction::set_context(
                function.arrow().arrow().arrow(),
                context.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
    // Entering JavaScript.
    let _state = rt::scoped(VMState::<{ StateTag::JS as u16 }>::new(isolate));
    if !AllowJavascriptExecution::is_allowed(isolate) {
        rt::fatal!(v8_fatal, c"Invoke in DisallowJavascriptExecutionScope");
    }
    if !ThrowOnJavascriptExecution::is_allowed(isolate) {
        Isolate::throw_illegal_operation(isolate);
        Isolate::report_pending_messages(isolate, matches!((*params).message_handling, MessageHandling::Report));
        return MaybeHandle::new();
    }
    if !DumpOnJavascriptExecution::is_allowed(isolate) {
        Platform::dyn_dump_without_crashing(V8::get_current_platform());
        if (*params).is_construct {
            // TODO(crbug.com/576333024): Fix callers to handle empty return values
            // without a pending exception when DumpOnJavascriptExecution disallows
            // execution.
            return MaybeHandle::from_handle(Factory::new_js_object(
                Isolate::factory(isolate),
                DirectHandle::from_handle(Isolate::object_function(isolate)),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        return MaybeHandle::from_handle(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
    }
    Isolate::increment_javascript_execution_counter(isolate);
    if matches!((*params).execution_target, ExecutionTarget::Callable) {
        let mut context = DirectHandle::from_handle(Isolate::native_context(isolate));
        if !is_undefined_object(Context::script_execution_callback(context.arrow().arrow().arrow() as *const Context)) {
            let callback = to_c_data::<{ API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG }, *mut v8_isolate::Isolate>(
                isolate,
                Context::script_execution_callback(context.arrow().arrow().arrow() as *const Context),
            );
            let api_isolate = isolate as *mut v8_isolate::Isolate;
            let api_context = Utils::to_local_native_context(context);
            rt::known(callback)(api_isolate, rt::same_bytes(api_context));
            rt::dcheck!(!Isolate::has_exception(isolate));
            // TODO(http://crbug.com/486958027): temporary measure for figuring out
            // who tries to throw exceptions in C++ microtasks.
            let maybe_microtask = TaggedObject::from_tagged_impl(
                Factory::current_microtask(Isolate::factory(isolate)).deref_heap_object().base,
            );
            if is_callback_task(maybe_microtask) {
                let mut maybe_microtask_map = <Tagged<Map>>::new();
                if is_heap_object(maybe_microtask) {
                    maybe_microtask_map =
                        HeapObject::map(cast::<HeapObject, Object, _, TaggedHeapObject>(maybe_microtask).arrow());
                }
                Isolate::push_stack_trace_and_continue(
                    isolate,
                    (*params).target.deref_object().base.ptr() as *mut rt::c_void,
                    maybe_microtask.base.ptr() as *mut rt::c_void,
                    maybe_microtask_map.base.base.ptr() as *mut rt::c_void,
                    rt::fn_address(callback) as *mut rt::c_void,
                    ptr::null_mut(),
                    ptr::null_mut(),
                );
            }
            // Always throw an exception to abort execution, if callback exists.
            Isolate::throw_illegal_operation(isolate);
            return MaybeHandle::new();
        }
    }
    // Placeholder for return value.
    let code = js_entry(isolate, (*params).execution_target, (*params).is_construct);
    let value: TaggedObject = {
        // Save and restore context around invocation.
        rt::object!(save = SaveContext::construct(isolate));
        if V8_FLAGS.clear_exceptions_on_js_entry.to_value() {
            Isolate::clear_exception(isolate);
        }
        if matches!((*params).execution_target, ExecutionTarget::Callable) {
            // clang-format off
            // {new_target}, {target}, {receiver}, return value: tagged pointers
            // {argv}: pointer to array of tagged pointers
            // clang-format on
            let mut stub_entry = GeneratedCodeFn_3::new(GeneratedCodeUsizeUsizeUsize::from_address_usize_usize_usize(
                isolate,
                Code::instruction_start(code.arrow().arrow().arrow()),
            ));
            let orig_func = (*params).new_target.deref_object().base.ptr();
            let func = (*params).target.deref_object().base.ptr();
            let recv = (*params).receiver.deref_object().base.ptr();
            let argc = (*params).args.size() as i32;
            let argv = (*params).args.data() as *mut *mut usize;
            // Block the allocation of handles without explicit handle scopes.
            TaggedObject::with_usize(GeneratedCodeUsizeUsizeUsize::call_usize_usize_usize(
                &raw mut stub_entry.base,
                IsolateData::isolate_root(Isolate::isolate_data_mut(isolate)),
                orig_func,
                func,
                recv,
                js_parameter_count(argc) as isize,
                argv,
            ))
        } else {
            rt::dcheck!(matches!((*params).execution_target, ExecutionTarget::RunMicrotasks));
            // clang-format off
            // return value: tagged pointers
            // {microtask_queue}: pointer to a C++ object
            // clang-format on
            let mut stub_entry = GeneratedCodeFn::new(GeneratedCode::<unsafe fn(usize, *mut MicrotaskQueue) -> usize>::from_address_usize_usize_microtask_queue(isolate, Code::instruction_start(code.arrow().arrow().arrow())));
            // Block the allocation of handles without explicit handle scopes.
            TaggedObject::with_usize(
                GeneratedCode::<unsafe fn(usize, *mut MicrotaskQueue) -> usize>::call_usize_microtask_queue(
                    &raw mut stub_entry.base,
                    IsolateData::isolate_root(Isolate::isolate_data_mut(isolate)),
                    (*params).microtask_queue,
                ),
            )
        }
    };
    // Update the pending exception flag and return the value.
    let has_exception = is_exception_hole_object(value);
    rt::dcheck!(has_exception == Isolate::has_exception(isolate));
    if has_exception {
        Isolate::report_pending_messages(isolate, matches!((*params).message_handling, MessageHandling::Report));
        return MaybeHandle::new();
    } else {
        Isolate::clear_pending_message(isolate);
    }
    MaybeHandle::from_handle(Handle::<Object>::with_object_object(value, isolate))
}

pub unsafe fn invoke_with_try_catch(isolate: *mut Isolate, params: *const InvokeParams) -> MaybeDirectHandle<Object> {
    // DCHECK_IMPLIES(v8_flags.strict_termination_checks, !isolate->is_execution_terminating());
    if !(*params).exception_out.is_null() {
        *(*params).exception_out = MaybeDirectHandle::new();
    }
    // Enter a try-block while executing the JavaScript code. To avoid
    // duplicate error printing it must be non-verbose.  Also, to avoid
    // creating message objects during stack overflow we shouldn't
    // capture messages.
    rt::object!(catcher = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
    TryCatch::set_verbose(catcher, false);
    TryCatch::set_capture_message(catcher, false);
    Isolate::mark_try_catch_internal(catcher);
    let maybe_result = MaybeDirectHandle::from_maybe_handle(invoke(isolate, params));
    if !maybe_result.is_null() {
        rt::dcheck!(!Isolate::has_exception(isolate));
        return maybe_result;
    }
    rt::dcheck!(Isolate::has_exception(isolate));
    if Isolate::is_execution_terminating(isolate) {
        return maybe_result;
    }
    if !(*params).exception_out.is_null() {
        rt::dcheck!(TryCatch::has_caught(catcher));
        *(*params).exception_out = MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_data(Local::deref(
            &TryCatch::exception(catcher),
        )
            as *const Data));
    }
    maybe_result
}

impl Execution {
    pub unsafe fn call(
        isolate: *mut Isolate,
        callable: DirectHandle<Object>,
        receiver: DirectHandle<Object>,
        args: ConstVector<DirectHandle<Object>>,
    ) -> MaybeHandle<Object> {
        // Use Execution::call_script instead for scripts:
        // DCHECK_IMPLIES(is_js_function(*callable), !Cast<JSFunction>(*callable)->shared()->is_script());
        invoke(isolate, &InvokeParams::set_up_for_call(isolate, callable, receiver, args))
    }

    // DCHECK(script_function->shared()->is_script());
    // DCHECK(is_js_global_proxy(*receiver) || is_js_global_object(*receiver));
    pub unsafe fn call_script(
        isolate: *mut Isolate,
        script_function: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object>,
        host_defined_options: DirectHandle<Object>,
    ) -> MaybeHandle<Object> {
        invoke(
            isolate,
            &InvokeParams::set_up_for_call(
                isolate,
                DirectHandle::from_direct_handle_js_function(script_function),
                receiver,
                ConstVector::with_data(&raw const host_defined_options, 1),
            ),
        )
    }

    pub unsafe fn call_builtin(
        isolate: *mut Isolate,
        builtin: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object>,
        args: ConstVector<DirectHandle<Object>>,
    ) -> MaybeHandle<Object> {
        // DCHECK(builtin->code(isolate)->is_builtin());
        let _no_break = rt::scoped(DisableBreak::new(Isolate::debug(isolate), true));
        invoke(
            isolate,
            &InvokeParams::set_up_for_call(
                isolate,
                DirectHandle::from_direct_handle_js_function(builtin),
                receiver,
                args,
            ),
        )
    }

    /// Construct object from function, the caller supplies an array of
    /// arguments.
    pub unsafe fn make(
        isolate: *mut Isolate,
        constructor: DirectHandle<Object>,
        args: ConstVector<DirectHandle<Object>>,
    ) -> MaybeDirectHandle<JSReceiver> {
        Self::make_object(isolate, constructor, constructor, args, SideEffectType::HasSideEffect)
    }

    pub unsafe fn make_object(
        isolate: *mut Isolate,
        constructor: DirectHandle<Object>,
        new_target: DirectHandle<Object>,
        args: ConstVector<DirectHandle<Object>>,
        overrider_side_effect_type: SideEffectType,
    ) -> MaybeDirectHandle<JSReceiver> {
        MaybeDirectHandle::from_maybe_handle(cast::<JSReceiver, Object, _, MaybeHandle<JSReceiver>>(invoke(
            isolate,
            &InvokeParams::set_up_for_new(isolate, constructor, new_target, args, overrider_side_effect_type),
        )))
    }

    pub unsafe fn try_call_script(
        isolate: *mut Isolate,
        script_function: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object>,
        host_defined_options: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<Object> {
        // DCHECK(script_function->shared()->is_script());
        rt::dcheck!(is_js_global_proxy(receiver.deref_object()) || is_js_global_object(receiver.deref_object()));
        let argument = DirectHandle::<Object>::from_direct_handle_fixed_array(host_defined_options);
        invoke_with_try_catch(
            isolate,
            &InvokeParams::set_up_for_try_call(
                isolate,
                DirectHandle::from_direct_handle_js_function(script_function),
                receiver,
                ConstVector::with_data(&raw const argument, 1),
                MessageHandling::KeepPending,
                ptr::null_mut(),
            ),
        )
    }

    pub unsafe fn try_call(
        isolate: *mut Isolate,
        callable: DirectHandle<Object>,
        receiver: DirectHandle<Object>,
        args: ConstVector<DirectHandle<Object>>,
        message_handling: MessageHandling,
        exception_out: *mut MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        // Use Execution::try_call_script instead for scripts:
        // DCHECK_IMPLIES(is_js_function(*callable), !Cast<JSFunction>(*callable)->shared()->is_script());
        invoke_with_try_catch(
            isolate,
            &InvokeParams::set_up_for_try_call(isolate, callable, receiver, args, message_handling, exception_out),
        )
    }

    /// Convenience method for performing run_microtasks
    pub unsafe fn try_run_microtasks(
        isolate: *mut Isolate,
        microtask_queue: *mut MicrotaskQueue,
    ) -> MaybeDirectHandle<Object> {
        invoke_with_try_catch(isolate, &InvokeParams::set_up_for_run_microtasks(isolate, microtask_queue))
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
        isolate: *mut Isolate,
        wrapper_code: DirectHandle<Code>,
        wasm_call_target: WasmCodePointer,
        object_ref: DirectHandle<Object>,
        packed_args: usize,
    ) {
        // Runtime code must be able to get the "current" isolate from TLS, and this
        // must equal the isolate we execute in.
        rt::dcheck!(isolate == Isolate::try_get_current());
        let mut stub_entry = GeneratedCodeFn_2::new(GeneratedCodeUsizeUsizeU32::from_address_usize_u32(
            isolate,
            Code::instruction_start(wrapper_code.arrow().arrow().arrow()),
        ));
        // Save and restore context around invocation and block the
        // allocation of handles without explicit handle scopes.
        rt::object!(save = SaveContext::construct(isolate));
        let saved_c_entry_fp = *Isolate::c_entry_fp_address(isolate);
        let saved_js_entry_sp = *Isolate::js_entry_sp_address(isolate);
        if saved_js_entry_sp == NULL_ADDRESS {
            *Isolate::js_entry_sp_address(isolate) = get_current_stack_position();
        }
        let mut stack_handler = rt::room!(StackHandlerMarker);
        stack_handler.next = (*Isolate::thread_local_top_mut(isolate)).handler;
        stack_handler.padding = 0;
        (*Isolate::thread_local_top_mut(isolate)).handler = &raw mut stack_handler as usize;
        const { assert!(CWasmEntryParameters::CodeEntry as i32 == 0) };
        const { assert!(CWasmEntryParameters::ObjectRef as i32 == 1) };
        const { assert!(CWasmEntryParameters::ArgumentsBuffer as i32 == 2) };
        const { assert!(CWasmEntryParameters::CEntryFp as i32 == 3) };
        let result = GeneratedCodeUsizeUsizeU32::call_sandboxed_with_4_args(
            &raw mut stub_entry.base,
            wasm_call_target.value(),
            object_ref.deref_object().base.ptr(),
            packed_args,
            saved_c_entry_fp,
        );
        if result != NULL_ADDRESS {
            Isolate::set_exception(isolate, TaggedObject::with_usize(result));
        }
        (*Isolate::thread_local_top_mut(isolate)).handler = stack_handler.next;
        if saved_js_entry_sp == NULL_ADDRESS {
            *Isolate::js_entry_sp_address(isolate) = saved_js_entry_sp;
        }
        *Isolate::c_entry_fp_address(isolate) = saved_c_entry_fp;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/execution.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
