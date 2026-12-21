// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-evaluate.cc, src/debug/debug-evaluate.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::{CompilationDetails, NoCacheReason, ScriptCompiler};
use crate::lib::iterator::{eq_wrap_iter, ne_ptr___wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::vector::{VectorStringPairHandle, vector};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::Vector;
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{
    LanguageMode, NO_SOURCE_POSITION, NativesFlag, ParseRestriction, ParsingWhileDebugging, REPLMode, StackFrameId,
};
use crate::src::debug::debug::DisableBreak;
use crate::src::debug::debug_block_list::{calculate_scope_block_list, ensure_locals_block_list};
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::EvaluateGlobalMode;
use crate::src::debug::debug_scopes::{ScopeIterator, ScopeIteratorMode, ScopeIteratorScopeType};
use crate::src::debug::debug_wasm_objects::get_wasm_debug_proxy;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    DebuggableStackFrameIterator, JavaScriptFrame, JavaScriptStackFrameIterator, WasmFrame,
};
use crate::src::execution::isolate::{Isolate, assign_return_on_exception};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::SideEffectState;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{HeapObject, is_native_context_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_tdz_hole_object;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::string_set::StringSet;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::print;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::fixed_array::TaggedArrayBase, src::objects::heap_object::is_string,
    src::objects::oddball_predicates::is_the_hole_object,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugEvaluate {
    pub _empty: u8,
}

/// This class builds a context chain for evaluation of expressions
/// in debugger.
/// The scope chain leading up to a breakpoint where evaluation occurs
/// looks like:
/// - [a mix of with, catch and block scopes]
///    - [function stack + context]
///      - [outer context]
/// The builder materializes all stack variables into properties of objects;
/// the expression is then evaluated as if it is inside a series of 'with'
/// statements using those objects. To this end, the builder builds a new
/// context chain, based on a scope chain:
///   - every With and Catch scope begets a cloned context
///   - Block scope begets one or two contexts:
///       - if a block has context-allocated variables, its context is cloned
///       - stack locals are materialized as a With context
///   - Local scope begets a With context for materialized locals, chained to
///     original function context. Original function context is the end of
///     the chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextBuilder {
    pub evaluation_context: Handle_2<Context>,
    pub context_chain: vector<ContextChainElement, allocator<ContextChainElement>>,
    pub isolate: Ptr<Isolate>,
    pub frame_inspector: FrameInspector,
    pub scope_iterator: ScopeIterator,
    pub scope_index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextChainElement {
    pub wrapped_context: Handle_2<Context>,
    pub materialized_object: Handle_2<JSObject>,
    pub blocklist: Handle_2<StringSet>,
    pub original_values: VectorStringPairHandle,
}

impl rt::Destroy for ContextChainElement {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextChainElement) { ContextChainElement::destroy(&*this) }
}

impl ContextBuilder {
    #[inline]
    pub unsafe fn evaluation_context(&self) -> DirectHandle<Context> {
        DirectHandle::from_handle(self.evaluation_context)
    }
}

impl ContextChainElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            wrapped_context: Handle_2::new(),
            materialized_object: Handle_2::new(),
            blocklist: Handle_2::new(),
            original_values: VectorStringPairHandle::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            wrapped_context: other.wrapped_context,
            materialized_object: other.materialized_object,
            blocklist: other.blocklist,
            original_values: VectorStringPairHandle::new_move(other.original_values.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            wrapped_context: other.wrapped_context,
            materialized_object: other.materialized_object,
            blocklist: other.blocklist,
            original_values: VectorStringPairHandle::new_copy_vector_3(other.original_values.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.original_values.destroy(); }
}

impl rt::Destroy for ContextBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextBuilder) { ContextBuilder::destroy(&*this) }
}

impl ContextBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.scope_iterator.destroy();
        self.frame_inspector.destroy();
        self.context_chain.destroy_2();
    }
}

rt::forward!(ContextChainElement as NewWithZone<Ptr<ContextChainElement>, false, (), (), (), false>: new(other: Ptr<ContextChainElement>) -> Self = Self::new_copy);

pub unsafe fn get_function_info(
    isolate: Ptr<Isolate>,
    source: Handle_2<String>,
    repl_mode: REPLMode,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    let mut script_details = ScriptDetails::with_script_name(
        Handle::from_handle(isolate.factory().empty_string()),
        ScriptOriginOptions::with_is_shared_cross_origin(true, true, false, false),
    );
    script_details.repl_mode = repl_mode;
    let mut compilation_details = CompilationDetails::new();
    Compiler::get_shared_function_info_for_script(
        isolate,
        source,
        script_details.p(),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
        NativesFlag::NOT_NATIVES_CODE,
        compilation_details.p(),
    )
}

impl DebugEvaluate {
    pub unsafe fn global(
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        mode: EvaluateGlobalMode,
        repl_mode: REPLMode,
    ) -> MaybeDirectHandle<Object> {
        let mut shared_info = <DirectHandle<SharedFunctionInfo>>::new();
        if !get_function_info(isolate, source, repl_mode).to_handle(shared_info.p()) {
            return MaybeDirectHandle::new();
        }
        let context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
        let function: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    shared_info,
                    DirectHandle::from_direct_handle_native_context(context)
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        let _disable_break_scope = rt::scoped(DisableBreak::new(
            isolate.debug(),
            matches!(mode, EvaluateGlobalMode::DisableBreaks | EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect),
        ));
        if matches!(mode, EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect) {
            isolate.debug().start_side_effect_check_mode();
        }
        // TODO(cbruni, 1244145): Use host-defined options from script context.
        let host_defined_options = <DirectHandle<FixedArray>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(function.shared().script()).host_defined_options(),
            isolate,
        );
        let result = MaybeDirectHandle::from_maybe_handle(Execution::call_script(
            isolate,
            function,
            DirectHandle::from_direct_handle_js_object(<DirectHandle<JSObject>>::with_object(
                <Tagged<JSObject>>::from_tagged(context.global_proxy()),
                isolate,
            )),
            DirectHandle::from_direct_handle_fixed_array(host_defined_options),
        ));
        if matches!(mode, EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect) {
            isolate.debug().stop_side_effect_check_mode();
        }
        result
    }

    /// Evaluate a piece of JavaScript in the context of a stack frame for
    /// debugging.  Things that need special attention are:
    /// - Parameters and stack-allocated locals need to be materialized.  Altered
    ///   values need to be written back to the stack afterwards.
    /// - The arguments object needs to materialized.
    /// The stack frame can be either a JavaScript stack frame or a Wasm
    /// stack frame. In the latter case, a special Debug Proxy API is
    /// provided to peek into the Wasm state.
    pub unsafe fn local(
        isolate: Ptr<Isolate>,
        frame_id: StackFrameId,
        inlined_jsframe_index: i32,
        source: DirectHandle<String>,
        throw_on_side_effect: bool,
        scope_index: i32,
    ) -> MaybeDirectHandle<Object> {
        // Handle the processing of break.
        let _disable_break_scope = rt::scoped(DisableBreak::new(isolate.debug(), true));
        // Get the frame where the debugging is performed.
        rt::local!(it = DebuggableStackFrameIterator::construct_with_id(isolate, frame_id));
        if it.is_wasm() {
            let frame = WasmFrame::cast(it.frame().cast());
            let outer_info = <DirectHandle<SharedFunctionInfo>>::with_object(
                isolate.native_context().empty_function().shared(),
                isolate,
            );
            let context_extension = get_wasm_debug_proxy(frame);
            let scope_info = ScopeInfo::create_for_with_scope(
                isolate,
                MaybeDirectHandle::from_handle::<ScopeInfo, _>(Handle_2::<ScopeInfo>::null()),
            );
            let context = <DirectHandle<Context>>::from_handle(isolate.factory().new_with_context(
                <DirectHandle<Context>>::from_handle_native_context(isolate.native_context()),
                scope_info,
                DirectHandle::from_direct_handle_js_object(context_extension),
            ));
            return Self::evaluate(
                isolate,
                outer_info,
                context,
                DirectHandle::from_direct_handle_js_object(context_extension),
                source,
                throw_on_side_effect,
            );
        }
        check!(it.is_javascript(), c"it.is_javascript()");
        let frame = it.javascript_frame();
        // This is not a lot different than DebugEvaluate::Global, except that
        // variables accessible by the function we are evaluating from are
        // materialized and included on top of the native context. Changes to
        // the materialized object are written back afterwards.
        // Note that the native context is taken from the original context chain,
        // which may not be the current native context of the isolate.
        rt::object!(context_builder = ContextBuilder::construct(isolate, frame, inlined_jsframe_index, scope_index));
        if isolate.has_exception() {
            return MaybeDirectHandle::new();
        }
        let context = context_builder.evaluation_context();
        if context.is_null() {
            return MaybeDirectHandle::new();
        }
        let receiver =
            <DirectHandle<JSObject>>::with_object(<Tagged<JSObject>>::from_tagged(context.global_proxy()), isolate);
        let maybe_result = Self::evaluate(
            isolate,
            context_builder.outer_info(),
            context,
            DirectHandle::from_direct_handle_js_object(receiver),
            source,
            throw_on_side_effect,
        );
        if !maybe_result.is_null() {
            context_builder.update_values();
        }
        maybe_result
    }

    /// This is used for break-at-entry for builtins and API functions.
    /// Evaluate a piece of JavaScript in the native context, but with the
    /// materialized arguments object and receiver of the current call.
    pub unsafe fn with_topmost_arguments(
        isolate: Ptr<Isolate>,
        source: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        // Handle the processing of break.
        let _disable_break_scope = rt::scoped(DisableBreak::new(isolate.debug(), true));
        let factory = isolate.factory();
        rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
        // Get context and receiver.
        let native_context = <DirectHandle<Context>>::with_object(
            <Tagged<Context>>::from_tagged(
                cast::<Context, Object, _, Tagged<Context>>(it.frame().context()).native_context(),
            ),
            isolate,
        );
        // Materialize arguments as property on an extension object.
        let materialized = <DirectHandle<JSObject>>::from_handle(factory.new_slow_js_object_with_null_proto());
        let arguments_str = <DirectHandle<String>>::from_handle_internalized_string(factory.arguments_string_2());
        JSObject::set_own_property_ignore_attributes(
            materialized,
            DirectHandle::from_direct_handle(arguments_str),
            DirectHandle::from_handle_js_object(Accessors::function_get_arguments(it.frame(), 0)),
            NONE,
        )
        .check();
        // Materialize receiver.
        let this_value = DirectHandle::<Object, Handle<Object>>::with_object_object(it.frame().receiver(), isolate);
        rt::dcheck!(!is_the_hole_object(this_value.deref_object()));
        rt::dcheck!(it.frame().is_constructor() == is_tdz_hole_object(this_value.deref_object()));
        if !is_tdz_hole_object(this_value.deref_object()) {
            let this_str = <DirectHandle<String>>::from_handle_internalized_string(factory.this_string());
            JSObject::set_own_property_ignore_attributes(
                materialized,
                DirectHandle::from_direct_handle(this_str),
                this_value,
                NONE,
            )
            .check();
        }
        // Use extension object in a debug-evaluate scope.
        let scope_info = ScopeInfo::create_for_with_scope(
            isolate,
            MaybeDirectHandle::from_handle::<ScopeInfo, _>(Handle_2::<ScopeInfo>::null()),
        );
        scope_info.set_is_debug_evaluate_scope();
        let evaluation_context = <DirectHandle<Context>>::from_handle(factory.new_debug_evaluate_context(
            native_context,
            scope_info,
            DirectHandle::from_direct_handle_js_object(materialized),
            DirectHandle::new(),
        ));
        let outer_info =
            <DirectHandle<SharedFunctionInfo>>::with_object(native_context.empty_function().shared(), isolate);
        let receiver = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(native_context.global_proxy()),
            isolate,
        );
        let throw_on_side_effect = false;
        let maybe_result = Self::evaluate(
            isolate,
            outer_info,
            evaluation_context,
            DirectHandle::from_direct_handle_js_object(receiver),
            source,
            throw_on_side_effect,
        );
        maybe_result
    }

    /// Compile and evaluate source for the given context.
    pub unsafe fn evaluate(
        isolate: Ptr<Isolate>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        context: DirectHandle<Context>,
        receiver: DirectHandle<Object, Handle<Object>>,
        source: DirectHandle<String>,
        throw_on_side_effect: bool,
    ) -> MaybeDirectHandle<Object> {
        let mut eval_fun = <DirectHandle<JSFunction>>::new();
        assign_return_on_exception!(
            eval_fun.p(),
            Compiler::get_function_from_eval(
                isolate,
                source,
                outer_info,
                context,
                LanguageMode::Sloppy,
                ParseRestriction::NO_PARSE_RESTRICTION,
                NO_SOURCE_POSITION,
                NO_SOURCE_POSITION,
                ParsingWhileDebugging::Yes,
                false
            )
        );
        let mut result = Handle::<Object>::new();
        if throw_on_side_effect {
            isolate.debug().start_side_effect_check_mode();
        }
        let success =
            Execution::call(isolate, DirectHandle::from_direct_handle_js_function(eval_fun), receiver, Vector::new())
                .to_handle_2(result.p());
        if throw_on_side_effect {
            isolate.debug().stop_side_effect_check_mode();
            // DCHECK(isolate->has_exception());
        }
        MaybeDirectHandle::from_maybe_handle(if success {
            MaybeHandle::from_handle_2(result)
        } else {
            MaybeHandle::<Object>::new()
        })
    }
}

impl ContextBuilder {
    pub unsafe fn outer_info(&self) -> DirectHandle<SharedFunctionInfo> {
        direct_handle_tagged(self.frame_inspector.get_function().shared(), self.isolate)
    }

    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        frame: Ptr<JavaScriptFrame>,
        inlined_jsframe_index: i32,
        scope_index: i32,
    ) {
        self.m().evaluation_context = Handle_2::<Context>::new();
        self.m().context_chain = vector::<ContextChainElement, allocator<ContextChainElement>>::new();
        self.m().isolate = isolate;
        self.frame_inspector.construct(frame.cast(), inlined_jsframe_index, isolate);
        self.scope_iterator.construct(isolate, self.frame_inspector.p());
        self.m().scope_index = scope_index;
        let factory = isolate.factory();
        if !self.scope_iterator.advance_to_scope_number(scope_index) {
            return;
        }
        if self.scope_iterator.in_inner_scope() {
            self.m().evaluation_context =
                handle::<_, Handle_2<Context>>(self.frame_inspector.get_function().context(), isolate);
        } else {
            self.m().evaluation_context = self.scope_iterator.evaluation_context();
        }
        // To evaluate as if we were running eval at the point of the debug break,
        // we reconstruct the context chain as follows:
        //  - To make stack-allocated variables visible, we materialize them and
        //    use a debug-evaluate context to wrap both the materialized object and
        //    the original context.
        //  - Each scope from the break position up to the function scope is wrapped
        //    in a debug-evaluate context.
        //  - Between the function scope and the native context, we only resolve
        //    variable names that are guaranteed to not be shadowed by stack-allocated
        //    variables. ScopeInfos between the function scope and the native
        //    context have a blocklist attached to implement that.
        //  - The various block lists are calculated by ensure_locals_block_list.
        // Context::lookup has special handling for debug-evaluate contexts:
        //  - Look up in the materialized stack variables.
        //  - Look up in the original context.
        //  - Once we have seen a debug-evaluate context we start to take the
        //    block lists into account before moving up the context chain.
        while self.scope_iterator.in_inner_scope() {
            {
                let scope_type = self.scope_iterator.type_();
                if matches!(scope_type, ScopeIteratorScopeType::ScopeTypeScript) {
                    break;
                }
                rt::scoped!(ContextChainElement, context_chain_element = ContextChainElement::new());
                if matches!(scope_type, ScopeIteratorScopeType::ScopeTypeLocal)
                    || self.scope_iterator.declares_locals(ScopeIteratorMode::STACK)
                {
                    context_chain_element.materialized_object =
                        self.scope_iterator.scope_object(ScopeIteratorMode::STACK);
                    let keys = <DirectHandle<FixedArray>>::from_handle(
                        KeyAccumulator::get_keys_isolate(
                            self.isolate,
                            DirectHandle::from_handle_js_object(context_chain_element.materialized_object),
                            KeyCollectionMode::OwnOnly,
                            ENUMERABLE_STRINGS,
                            GetKeysConversion::ConvertToString,
                            false,
                            true,
                        )
                        .to_handle_checked(),
                    );
                    let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
                    context_chain_element.original_values.reserve(keys_len as usize);
                    for i in 0..keys_len {
                        rt::dcheck!(is_string(<TaggedArrayBase<FixedArray, Object>>::get(&keys, i)));
                        let key =
                            Handle_2::with_object(cast::<String, Object, _, Tagged<String>>(keys.get(i)), self.isolate);
                        rt::local!(it, LookupIterator);
                        {
                            rt::local!(t, PropertyKey);
                            it.construct_with_key(
                                self.isolate,
                                DirectHandle::from_handle_js_object(context_chain_element.materialized_object),
                                *{
                                    t.construct::<String, _>(self.isolate, key);
                                    t
                                },
                                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR,
                            );
                        }
                        if !matches!(it.state(), LookupIteratorState::DATA) {
                            continue;
                        }
                        let a = LookupIterator::get_data_value(it.raw(), AllowAllocation::new(true));
                        context_chain_element
                            .original_values
                            .emplace_back_with_2_args::<Ptr<Handle_2<String>>, Handle<Object>, _, _>(key, a);
                    }
                }
                if self.scope_iterator.has_context() {
                    context_chain_element.wrapped_context = self.scope_iterator.current_context();
                }
                self.context_chain.push_back_copy_2(context_chain_element.p());
            }
            self.scope_iterator.next();
        }
        let mut scope_info: DirectHandle<ScopeInfo> =
            if is_native_context_heap_object(self.evaluation_context.deref().base) {
                <DirectHandle<ScopeInfo>>::null()
            } else {
                direct_handle_tagged::<ScopeInfo, _, Handle_2<ScopeInfo>>(self.evaluation_context.scope_info(), isolate)
            };
        let mut first = true;
        let range = reversed(self.context_chain.p());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            {
                rt::scoped!(ContextChainElement, element = ContextChainElement::new_copy(begin.deref()));
                scope_info =
                    ScopeInfo::create_for_with_scope(isolate, MaybeDirectHandle::from_direct_handle(scope_info));
                scope_info.set_is_debug_evaluate_scope();
                // In the case where the "paused function scope" is the script scope
                // itself, we don't need (and don't have) a blocklist.
                let paused_scope_is_script_scope = self.scope_iterator.done() || self.scope_iterator.in_inner_scope();
                if first && !paused_scope_is_script_scope {
                    // The DebugEvaluateContext we create for the closure scope is the only
                    // DebugEvaluateContext with a block list. This means we'll retrieve
                    // the existing block list from the paused function scope (calculating
                    // it if needed) and also associate the temporary scope_info we create
                    // here with that blocklist.
                    let block_list = ensure_locals_block_list(self.isolate, self.outer_info());
                    self.isolate.locals_block_list_cache_set(
                        scope_info,
                        DirectHandle::new(),
                        DirectHandle::from_handle(block_list),
                    );
                }
                first = false;
                self.m().evaluation_context = factory.new_debug_evaluate_context(
                    DirectHandle::from_handle(self.evaluation_context),
                    scope_info,
                    DirectHandle::from_handle_js_object(element.materialized_object),
                    DirectHandle::from_handle(element.wrapped_context),
                );
            }
            begin.inc();
        }
        let target_scope = self.scope_iterator.current_debug_scope();
        let target_scope_is_contextless =
            target_scope.base.has_value_2() && !target_scope.arrow_mut_2().needs_context();
        if self.context_chain.empty()
            && (!is_native_context_heap_object(self.evaluation_context.deref().base) || target_scope_is_contextless)
        {
            // When evaluating in an outer scope (!in_inner_scope()), context_chain is
            // empty. We must still wrap evaluation_context in a DebugEvaluateContext
            // so that Context::lookup sets has_seen_debug_evaluate_context = true and
            // consults the blocklist stored in LocalsBlockListCache on outer contexts.
            // If the target outer scope does not have its own runtime Context, we also
            // calculate its [S_eval, K) blocklist on the fly and attach it to the
            // synthetic scope_info. This is also required if the closest outer
            // context is the native context.
            ensure_locals_block_list(self.isolate, self.outer_info());
            scope_info = ScopeInfo::create_for_with_scope(isolate, MaybeDirectHandle::from_direct_handle(scope_info));
            scope_info.set_is_debug_evaluate_scope();
            if target_scope_is_contextless {
                let block_list = calculate_scope_block_list(self.isolate, *target_scope.deref_mut());
                self.isolate.locals_block_list_cache_set(
                    scope_info,
                    DirectHandle::new(),
                    DirectHandle::from_handle(block_list),
                );
            }
            self.m().evaluation_context = factory.new_debug_evaluate_context(
                DirectHandle::from_handle(self.evaluation_context),
                scope_info,
                DirectHandle::new(),
                DirectHandle::new(),
            );
        }
    }

    pub unsafe fn update_values(&self) {
        self.scope_iterator.restart();
        self.scope_iterator.advance_to_scope_number(self.scope_index);
        for element in rt::each(self.context_chain.begin_mut().__i, self.context_chain.end_mut().__i) {
            if !element.materialized_object.base.is_null() {
                let begin = element.original_values.begin_mut();
                let end = element.original_values.end_mut();
                while !eq_wrap_iter(begin, end) {
                    'next: {
                        let parts = begin.deref();
                        let key = parts.first.p();
                        let original_value = parts.second.p();
                        rt::local!(it, LookupIterator);
                        {
                            rt::local!(t, PropertyKey);
                            it.construct_with_key(
                                self.isolate,
                                DirectHandle::from_handle_js_object(element.materialized_object),
                                *{
                                    t.construct::<String, _>(self.isolate, *key);
                                    t
                                },
                                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR,
                            );
                        }
                        if !matches!(it.state(), LookupIteratorState::DATA) {
                            break 'next;
                        }
                        let new_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                            LookupIterator::get_data_value(it.raw(), AllowAllocation::new(true)),
                        );
                        if Object::same_value(new_value.deref_object(), (*original_value).deref_object()) {
                            break 'next;
                        }
                        self.scope_iterator.set_variable_value(*key, new_value);
                    }
                    begin.inc();
                }
            }
            self.scope_iterator.next();
        }
    }
}

impl DebugEvaluate {
    pub unsafe fn is_side_effect_free_intrinsic(id: FunctionId) -> bool {
        match id {
            FunctionId::NumberToStringSlow
            | FunctionId::ToBigInt
            | FunctionId::ToLength
            | FunctionId::ToNumber
            | FunctionId::ToObject
            | FunctionId::ToString
            | FunctionId::IsArray
            | FunctionId::IsJSProxy
            | FunctionId::IsJSReceiver
            | FunctionId::IsSmi
            | FunctionId::LoadLookupSlotForCall
            | FunctionId::GetPrivateMember
            | FunctionId::GetProperty
            | FunctionId::HasPrivateMember
            | FunctionId::ArraySpeciesConstructor
            | FunctionId::HasFastPackedElements
            | FunctionId::NewArray
            | FunctionId::NormalizeElements
            | FunctionId::TypedArrayGetBuffer
            | FunctionId::NewTypeError
            | FunctionId::ReThrow
            | FunctionId::ThrowCalledNonCallable
            | FunctionId::ThrowInvalidStringLength
            | FunctionId::ThrowIteratorError
            | FunctionId::ThrowIteratorResultNotAnObject
            | FunctionId::ThrowPatternAssignmentNonCoercible
            | FunctionId::ThrowReferenceError
            | FunctionId::ThrowSymbolIteratorInvalid
            | FunctionId::StringReplaceOneCharWithString
            | FunctionId::StringSubstring
            | FunctionId::StringToNumber
            | FunctionId::BigIntEqualToBigInt
            | FunctionId::BigIntToNumber
            | FunctionId::CreateArrayLiteral
            | FunctionId::CreateObjectLiteral
            | FunctionId::CreateRegExpLiteral
            | FunctionId::DefineClass
            | FunctionId::AllocateInYoungGeneration
            | FunctionId::AllocateInOldGeneration
            | FunctionId::ArrayIncludes_Slow
            | FunctionId::ArrayIndexOf
            | FunctionId::ArrayIsArray
            | FunctionId::GetFunctionName
            | FunctionId::GlobalPrint
            | FunctionId::HasProperty
            | FunctionId::ObjectCreate
            | FunctionId::ObjectEntries
            | FunctionId::ObjectEntriesSkipFastPath
            | FunctionId::ObjectHasOwnProperty
            | FunctionId::ObjectKeys
            | FunctionId::ObjectValues
            | FunctionId::ObjectValuesSkipFastPath
            | FunctionId::ObjectGetOwnPropertyNames
            | FunctionId::ObjectGetOwnPropertyNamesTryFast
            | FunctionId::ObjectIsExtensible
            | FunctionId::RegExpInitializeAndCompile
            | FunctionId::StackGuard
            | FunctionId::HandleNoHeapWritesInterrupts
            | FunctionId::StringAdd
            | FunctionId::StringCharCodeAt
            | FunctionId::StringEqual
            | FunctionId::StringParseFloat
            | FunctionId::StringParseInt
            | FunctionId::SymbolDescriptiveString
            | FunctionId::ThrowRangeError
            | FunctionId::ThrowTypeError
            | FunctionId::ToName
            | FunctionId::TransitionElementsKind
            | FunctionId::Call
            | FunctionId::CompleteInobjectSlackTrackingForMap
            | FunctionId::HasInPrototypeChain
            | FunctionId::IncrementUseCounter
            | FunctionId::MaxSmi
            | FunctionId::NewObject
            | FunctionId::StringMaxLength
            | FunctionId::StringToArray
            | FunctionId::AsyncFunctionEnter
            | FunctionId::AsyncFunctionResolve
            | FunctionId::GetOptimizationStatus
            | FunctionId::OptimizeFunctionOnNextCall
            | FunctionId::OptimizeOsr
            | FunctionId::InlineAsyncFunctionEnter
            | FunctionId::InlineAsyncFunctionResolve => true,
            _ => {
                if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
                    printf(
                        c"[debug-evaluate] intrinsic %s may cause side effect.\n".p(),
                        rt::va!(Runtime::function_for_id(id).name),
                    );
                }
                false
            }
        }
    }
}

pub unsafe fn bytecode_has_no_side_effect(bytecode: Bytecode) -> bool {
    if Bytecodes::is_without_external_side_effects(bytecode) {
        return true;
    }
    if Bytecodes::is_call_or_construct(bytecode) {
        return true;
    }
    if Bytecodes::is_jump_if_to_boolean(bytecode) {
        return true;
    }
    if Bytecodes::is_prefix_scaling_bytecode(bytecode) {
        return true;
    }
    match bytecode {
        // Allowlist for bytecodes.
        // Loads.
        // Arithmetics.
        // Contexts.
        // Literals.
        // Allocations.
        // Comparisons.
        // Conversions.
        // Misc.
        // Coverage counters.
        Bytecode::LdaLookupSlot
        | Bytecode::LdaGlobal
        | Bytecode::GetNamedProperty
        | Bytecode::GetKeyedProperty
        | Bytecode::LdaGlobalInsideTypeof
        | Bytecode::LdaLookupSlotInsideTypeof
        | Bytecode::GetIterator
        | Bytecode::ArrayDestructure
        | Bytecode::Add
        | Bytecode::AddSmi
        | Bytecode::Sub
        | Bytecode::SubSmi
        | Bytecode::Mul
        | Bytecode::MulSmi
        | Bytecode::Div
        | Bytecode::DivSmi
        | Bytecode::Mod
        | Bytecode::ModSmi
        | Bytecode::Exp
        | Bytecode::ExpSmi
        | Bytecode::Negate
        | Bytecode::BitwiseAnd
        | Bytecode::BitwiseAndSmi
        | Bytecode::BitwiseNot
        | Bytecode::BitwiseOr
        | Bytecode::BitwiseOrSmi
        | Bytecode::BitwiseXor
        | Bytecode::BitwiseXorSmi
        | Bytecode::ShiftLeft
        | Bytecode::ShiftLeftSmi
        | Bytecode::ShiftRight
        | Bytecode::ShiftRightSmi
        | Bytecode::ShiftRightLogical
        | Bytecode::ShiftRightLogicalSmi
        | Bytecode::Inc
        | Bytecode::Dec
        | Bytecode::LogicalNot
        | Bytecode::ToBooleanLogicalNot
        | Bytecode::TypeOf
        | Bytecode::CreateBlockContext
        | Bytecode::CreateCatchContext
        | Bytecode::CreateFunctionContext
        | Bytecode::CreateFunctionContextWithCells
        | Bytecode::CreateEvalContext
        | Bytecode::CreateWithContext
        | Bytecode::CreateArrayLiteral
        | Bytecode::CreateEmptyArrayLiteral
        | Bytecode::CreateArrayFromIterable
        | Bytecode::CreateObjectLiteral
        | Bytecode::CreateEmptyObjectLiteral
        | Bytecode::CreateRegExpLiteral
        | Bytecode::CreateClosure
        | Bytecode::CreateUnmappedArguments
        | Bytecode::CreateRestParameter
        | Bytecode::TestEqual
        | Bytecode::TestEqualStrict
        | Bytecode::TestLessThan
        | Bytecode::TestLessThanOrEqual
        | Bytecode::TestGreaterThan
        | Bytecode::TestGreaterThanOrEqual
        | Bytecode::TestInstanceOf
        | Bytecode::TestIn
        | Bytecode::TestReferenceEqual
        | Bytecode::TestUndetectable
        | Bytecode::TestTypeOf
        | Bytecode::TestUndefined
        | Bytecode::TestNull
        | Bytecode::ToObject
        | Bytecode::ToName
        | Bytecode::ToNumber
        | Bytecode::ToNumeric
        | Bytecode::ToString
        | Bytecode::ToBoolean
        | Bytecode::IncBlockCounter
        | Bytecode::ForInEnumerate
        | Bytecode::ForInPrepare
        | Bytecode::ForInNext
        | Bytecode::ForInStep
        | Bytecode::JumpLoop
        | Bytecode::Throw
        | Bytecode::ReThrow
        | Bytecode::ThrowReferenceErrorIfTdzHole
        | Bytecode::ThrowSuperNotCalledIfTdzHole
        | Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole
        | Bytecode::Illegal
        | Bytecode::CallJSRuntime
        | Bytecode::Return
        | Bytecode::SetPendingMessage => true,
        _ => false,
    }
}

pub unsafe fn builtin_get_side_effect_state(id: Builtin) -> SideEffectState {
    match id {
        // Allowlist for builtins.
        // Object builtins.
        // Array builtins.
        // Trace builtins.
        // TypedArray builtins.
        // ArrayBuffer builtins.
        // DataView builtins.
        // Boolean builtins.
        // Date builtins.
        // DisposableStack builtins.
        // AsyncDisposableStack builtins.
        // Map builtins.
        // WeakMap builtins.
        // Math builtins.
        // Number builtins.
        // BigInt builtins.
        // Set builtins.
        // WeakSet builtins.
        // String builtins. Strings are immutable.
        // Symbol builtins.
        // JSON builtins.
        // Global function builtins.
        // Function builtins.
        // Error builtins.
        // RegExp builtins.
        // Reflect builtins.
        // Internal.
        // TODO(crbug.com/573914678): Instantiating a Wasm module can have side
        // effects via active segments or a Wasm start function.
        builtin::ObjectConstructor
        | builtin::ObjectCreate
        | builtin::ObjectEntries
        | builtin::ObjectGetOwnPropertyDescriptor
        | builtin::ObjectGetOwnPropertyDescriptors
        | builtin::ObjectGetOwnPropertyNames
        | builtin::ObjectGetOwnPropertySymbols
        | builtin::ObjectGetPrototypeOf
        | builtin::ObjectGroupBy
        | builtin::ObjectHasOwn
        | builtin::ObjectIs
        | builtin::ObjectIsExtensible
        | builtin::ObjectIsFrozen
        | builtin::ObjectIsSealed
        | builtin::ObjectKeys
        | builtin::ObjectPrototypeValueOf
        | builtin::ObjectValues
        | builtin::ObjectPrototypeHasOwnProperty
        | builtin::ObjectPrototypeIsPrototypeOf
        | builtin::ObjectPrototypePropertyIsEnumerable
        | builtin::ObjectPrototypeToString
        | builtin::ObjectPrototypeToLocaleString
        | builtin::ArrayIsArray
        | builtin::ArrayConstructor
        | builtin::ArrayFrom
        | builtin::ArrayIndexOf
        | builtin::ArrayOf
        | builtin::ArrayPrototypeValues
        | builtin::ArrayIncludes
        | builtin::ArrayPrototypeAt
        | builtin::ArrayPrototypeConcat
        | builtin::ArrayPrototypeEntries
        | builtin::ArrayPrototypeFind
        | builtin::ArrayPrototypeFindIndex
        | builtin::ArrayPrototypeFindLast
        | builtin::ArrayPrototypeFindLastIndex
        | builtin::ArrayPrototypeFlat
        | builtin::ArrayPrototypeFlatMap
        | builtin::ArrayPrototypeJoin
        | builtin::ArrayPrototypeJoinImpl
        | builtin::ArrayPrototypeKeys
        | builtin::ArrayPrototypeLastIndexOf
        | builtin::ArrayPrototypeSlice
        | builtin::ArrayPrototypeToLocaleString
        | builtin::ArrayPrototypeToReversed
        | builtin::ArrayPrototypeToSorted
        | builtin::ArrayPrototypeToSpliced
        | builtin::ArrayPrototypeToString
        | builtin::ArrayPrototypeWith
        | builtin::ArrayForEach
        | builtin::ArrayEvery
        | builtin::ArraySome
        | builtin::ArrayConcat
        | builtin::ArrayFilter
        | builtin::ArrayMap
        | builtin::ArrayReduce
        | builtin::ArrayReduceRight
        | builtin::IsTraceCategoryEnabled
        | builtin::Trace
        | builtin::TypedArrayConstructor
        | builtin::TypedArrayOf
        | builtin::TypedArrayPrototypeAt
        | builtin::TypedArrayPrototypeBuffer
        | builtin::TypedArrayPrototypeByteLength
        | builtin::TypedArrayPrototypeByteOffset
        | builtin::TypedArrayPrototypeLength
        | builtin::TypedArrayPrototypeEntries
        | builtin::TypedArrayPrototypeKeys
        | builtin::TypedArrayPrototypeValues
        | builtin::TypedArrayPrototypeFind
        | builtin::TypedArrayPrototypeFindIndex
        | builtin::TypedArrayPrototypeFindLast
        | builtin::TypedArrayPrototypeFindLastIndex
        | builtin::TypedArrayPrototypeIncludes
        | builtin::TypedArrayPrototypeJoin
        | builtin::TypedArrayPrototypeIndexOf
        | builtin::TypedArrayPrototypeLastIndexOf
        | builtin::TypedArrayPrototypeSlice
        | builtin::TypedArrayPrototypeSubArray
        | builtin::TypedArrayPrototypeEvery
        | builtin::TypedArrayPrototypeSome
        | builtin::TypedArrayPrototypeToLocaleString
        | builtin::TypedArrayPrototypeFilter
        | builtin::TypedArrayPrototypeMap
        | builtin::TypedArrayPrototypeReduce
        | builtin::TypedArrayPrototypeReduceRight
        | builtin::TypedArrayPrototypeForEach
        | builtin::TypedArrayPrototypeToReversed
        | builtin::TypedArrayPrototypeToSorted
        | builtin::TypedArrayPrototypeWith
        | builtin::ArrayBufferConstructor
        | builtin::ArrayBufferPrototypeGetByteLength
        | builtin::ArrayBufferIsView
        | builtin::ArrayBufferPrototypeSlice
        | builtin::ReturnReceiver
        | builtin::DataViewConstructor
        | builtin::DataViewPrototypeGetBuffer
        | builtin::DataViewPrototypeGetByteLength
        | builtin::DataViewPrototypeGetByteOffset
        | builtin::DataViewPrototypeGetInt8
        | builtin::DataViewPrototypeGetUint8
        | builtin::DataViewPrototypeGetInt16
        | builtin::DataViewPrototypeGetUint16
        | builtin::DataViewPrototypeGetInt32
        | builtin::DataViewPrototypeGetUint32
        | builtin::DataViewPrototypeGetFloat16
        | builtin::DataViewPrototypeGetFloat32
        | builtin::DataViewPrototypeGetFloat64
        | builtin::DataViewPrototypeGetBigInt64
        | builtin::DataViewPrototypeGetBigUint64
        | builtin::BooleanConstructor
        | builtin::BooleanPrototypeToString
        | builtin::BooleanPrototypeValueOf
        | builtin::DateConstructor
        | builtin::DateNow
        | builtin::DateParse
        | builtin::DatePrototypeGetDate
        | builtin::DatePrototypeGetDay
        | builtin::DatePrototypeGetFullYear
        | builtin::DatePrototypeGetHours
        | builtin::DatePrototypeGetMilliseconds
        | builtin::DatePrototypeGetMinutes
        | builtin::DatePrototypeGetMonth
        | builtin::DatePrototypeGetSeconds
        | builtin::DatePrototypeGetTime
        | builtin::DatePrototypeGetTimezoneOffset
        | builtin::DatePrototypeGetUTCDate
        | builtin::DatePrototypeGetUTCDay
        | builtin::DatePrototypeGetUTCFullYear
        | builtin::DatePrototypeGetUTCHours
        | builtin::DatePrototypeGetUTCMilliseconds
        | builtin::DatePrototypeGetUTCMinutes
        | builtin::DatePrototypeGetUTCMonth
        | builtin::DatePrototypeGetUTCSeconds
        | builtin::DatePrototypeGetYear
        | builtin::DatePrototypeToDateString
        | builtin::DatePrototypeToISOString
        | builtin::DatePrototypeToUTCString
        | builtin::DatePrototypeToString
        | builtin::DatePrototypeToLocaleString
        | builtin::DatePrototypeToLocaleDateString
        | builtin::DatePrototypeToLocaleTimeString
        | builtin::DatePrototypeToTimeString
        | builtin::DatePrototypeToJson
        | builtin::DatePrototypeToPrimitive
        | builtin::DatePrototypeValueOf
        | builtin::DisposableStackConstructor
        | builtin::DisposableStackPrototypeGetDisposed
        | builtin::AsyncDisposableStackConstructor
        | builtin::AsyncDisposableStackPrototypeGetDisposed
        | builtin::MapConstructor
        | builtin::MapGroupBy
        | builtin::MapPrototypeForEach
        | builtin::MapPrototypeGet
        | builtin::MapPrototypeHas
        | builtin::MapPrototypeEntries
        | builtin::MapPrototypeGetSize
        | builtin::MapPrototypeKeys
        | builtin::MapPrototypeValues
        | builtin::WeakMapConstructor
        | builtin::WeakMapPrototypeGet
        | builtin::WeakMapPrototypeHas
        | builtin::MathAbs
        | builtin::MathAcos
        | builtin::MathAcosh
        | builtin::MathAsin
        | builtin::MathAsinh
        | builtin::MathAtan
        | builtin::MathAtanh
        | builtin::MathAtan2
        | builtin::MathCeil
        | builtin::MathCbrt
        | builtin::MathExpm1
        | builtin::MathClz32
        | builtin::MathCos
        | builtin::MathCosh
        | builtin::MathExp
        | builtin::MathFloor
        | builtin::MathF16round
        | builtin::MathFround
        | builtin::MathHypot
        | builtin::MathImul
        | builtin::MathLog
        | builtin::MathLog1p
        | builtin::MathLog2
        | builtin::MathLog10
        | builtin::MathMax
        | builtin::MathMin
        | builtin::MathPow
        | builtin::MathRound
        | builtin::MathSign
        | builtin::MathSin
        | builtin::MathSinh
        | builtin::MathSumPrecise
        | builtin::MathSqrt
        | builtin::MathTan
        | builtin::MathTanh
        | builtin::MathTrunc
        | builtin::NumberConstructor
        | builtin::NumberIsFinite
        | builtin::NumberIsInteger
        | builtin::NumberIsNaN
        | builtin::NumberIsSafeInteger
        | builtin::NumberParseFloat
        | builtin::NumberParseInt
        | builtin::NumberPrototypeToExponential
        | builtin::NumberPrototypeToFixed
        | builtin::NumberPrototypeToPrecision
        | builtin::NumberPrototypeToString
        | builtin::NumberPrototypeToLocaleString
        | builtin::NumberPrototypeValueOf
        | builtin::BigIntConstructor
        | builtin::BigIntAsIntN
        | builtin::BigIntAsUintN
        | builtin::BigIntPrototypeToString
        | builtin::BigIntPrototypeValueOf
        | builtin::SetConstructor
        | builtin::SetPrototypeEntries
        | builtin::SetPrototypeForEach
        | builtin::SetPrototypeGetSize
        | builtin::SetPrototypeHas
        | builtin::SetPrototypeValues
        | builtin::WeakSetConstructor
        | builtin::WeakSetPrototypeHas
        | builtin::StringFromCharCode
        | builtin::StringFromCodePoint
        | builtin::StringConstructor
        | builtin::StringListFromIterable
        | builtin::StringPrototypeAnchor
        | builtin::StringPrototypeAt
        | builtin::StringPrototypeBig
        | builtin::StringPrototypeBlink
        | builtin::StringPrototypeBold
        | builtin::StringPrototypeCharAt
        | builtin::StringPrototypeCharCodeAt
        | builtin::StringPrototypeCodePointAt
        | builtin::StringPrototypeConcat
        | builtin::StringPrototypeEndsWith
        | builtin::StringPrototypeFixed
        | builtin::StringPrototypeFontcolor
        | builtin::StringPrototypeFontsize
        | builtin::StringPrototypeIncludes
        | builtin::StringPrototypeIndexOf
        | builtin::StringPrototypeIsWellFormed
        | builtin::StringPrototypeItalics
        | builtin::StringPrototypeLastIndexOf
        | builtin::StringPrototypeLink
        | builtin::StringPrototypeMatch
        | builtin::StringPrototypeMatchAll
        | builtin::StringPrototypePadEnd
        | builtin::StringPrototypePadStart
        | builtin::StringPrototypeRepeat
        | builtin::StringPrototypeReplace
        | builtin::StringPrototypeReplaceAll
        | builtin::StringPrototypeSearch
        | builtin::StringPrototypeSlice
        | builtin::StringPrototypeSmall
        | builtin::StringPrototypeSplit
        | builtin::StringPrototypeStartsWith
        | builtin::StringSlowFlatten
        | builtin::StringPrototypeStrike
        | builtin::StringPrototypeSub
        | builtin::StringPrototypeSubstr
        | builtin::StringPrototypeSubstring
        | builtin::StringPrototypeSup
        | builtin::StringPrototypeToString
        | builtin::StringPrototypeToLocaleLowerCase
        | builtin::StringPrototypeToLocaleUpperCase
        | builtin::StringToLowerCaseIntl
        | builtin::StringPrototypeLocaleCompareIntl
        | builtin::StringPrototypeToLowerCaseIntl
        | builtin::StringPrototypeToUpperCaseIntl
        | builtin::StringPrototypeNormalizeIntl
        | builtin::StringPrototypeToWellFormed
        | builtin::StringPrototypeTrim
        | builtin::StringPrototypeTrimEnd
        | builtin::StringPrototypeTrimStart
        | builtin::StringPrototypeValueOf
        | builtin::StringToNumber
        | builtin::StringSubstring
        | builtin::SymbolConstructor
        | builtin::SymbolKeyFor
        | builtin::SymbolPrototypeToString
        | builtin::SymbolPrototypeValueOf
        | builtin::SymbolPrototypeToPrimitive
        | builtin::JsonParse
        | builtin::JsonStringify
        | builtin::GlobalDecodeURI
        | builtin::GlobalDecodeURIComponent
        | builtin::GlobalEncodeURI
        | builtin::GlobalEncodeURIComponent
        | builtin::GlobalEscape
        | builtin::GlobalUnescape
        | builtin::GlobalIsFinite
        | builtin::GlobalIsNaN
        | builtin::FunctionPrototypeToString
        | builtin::FunctionPrototypeBind
        | builtin::FastFunctionPrototypeBind
        | builtin::FunctionPrototypeCall
        | builtin::FunctionPrototypeApply
        | builtin::FunctionPrototypeLegacyArgumentsGetter
        | builtin::FunctionPrototypeLegacyArgumentsSetter
        | builtin::FunctionPrototypeLegacyCallerGetter
        | builtin::FunctionPrototypeLegacyCallerSetter
        | builtin::ErrorConstructor
        | builtin::RegExpConstructor
        | builtin::ReflectApply
        | builtin::ReflectConstruct
        | builtin::ReflectGetOwnPropertyDescriptor
        | builtin::ReflectGetPrototypeOf
        | builtin::ReflectHas
        | builtin::ReflectIsExtensible
        | builtin::ReflectOwnKeys
        | builtin::StrictPoisonPillThrower
        | builtin::AllocateInYoungGeneration
        | builtin::AllocateInOldGeneration
        | builtin::ConstructVarargs
        | builtin::ConstructWithArrayLike
        | builtin::GetOwnPropertyDescriptor
        | builtin::OrdinaryGetOwnPropertyDescriptor
        | builtin::WasmAllocateInYoungGeneration
        | builtin::WasmAllocateInOldGeneration
        | builtin::WebAssemblyException
        | builtin::WebAssemblyGlobal
        | builtin::WebAssemblyInstance
        | builtin::WebAssemblyMemory
        | builtin::WebAssemblyModule
        | builtin::WebAssemblySuspending
        | builtin::WebAssemblyTable
        | builtin::WebAssemblyTag
        | builtin::GetContinuationPreservedEmbedderData => SideEffectState::HasNoSideEffect,
        // Intl builtins.
        // Intl.Collator builtins.
        // Intl.date_time_format builtins.
        // Intl.DisplayNames builtins.
        // Intl.ListFormat builtins.
        // Intl.Locale builtins.
        // Intl.NumberFormat builtins.
        // Intl.PluralRules builtins.
        // Intl.RelativeTimeFormat builtins.
        builtin::IntlGetCanonicalLocales
        | builtin::CollatorConstructor
        | builtin::CollatorInternalCompare
        | builtin::CollatorPrototypeCompare
        | builtin::CollatorPrototypeResolvedOptions
        | builtin::CollatorSupportedLocalesOf
        | builtin::DateTimeFormatConstructor
        | builtin::DateTimeFormatInternalFormat
        | builtin::DateTimeFormatPrototypeFormat
        | builtin::DateTimeFormatPrototypeFormatRange
        | builtin::DateTimeFormatPrototypeFormatRangeToParts
        | builtin::DateTimeFormatPrototypeFormatToParts
        | builtin::DateTimeFormatPrototypeResolvedOptions
        | builtin::DateTimeFormatSupportedLocalesOf
        | builtin::DisplayNamesConstructor
        | builtin::DisplayNamesPrototypeOf
        | builtin::DisplayNamesPrototypeResolvedOptions
        | builtin::DisplayNamesSupportedLocalesOf
        | builtin::ListFormatConstructor
        | builtin::ListFormatPrototypeFormat
        | builtin::ListFormatPrototypeFormatToParts
        | builtin::ListFormatPrototypeResolvedOptions
        | builtin::ListFormatSupportedLocalesOf
        | builtin::LocaleConstructor
        | builtin::LocalePrototypeBaseName
        | builtin::LocalePrototypeCalendar
        | builtin::LocalePrototypeCaseFirst
        | builtin::LocalePrototypeCollation
        | builtin::LocalePrototypeFirstDayOfWeek
        | builtin::LocalePrototypeGetCalendars
        | builtin::LocalePrototypeGetCollations
        | builtin::LocalePrototypeGetHourCycles
        | builtin::LocalePrototypeGetNumberingSystems
        | builtin::LocalePrototypeGetTextInfo
        | builtin::LocalePrototypeGetTimeZones
        | builtin::LocalePrototypeGetWeekInfo
        | builtin::LocalePrototypeHourCycle
        | builtin::LocalePrototypeLanguage
        | builtin::LocalePrototypeMaximize
        | builtin::LocalePrototypeMinimize
        | builtin::LocalePrototypeNumeric
        | builtin::LocalePrototypeNumberingSystem
        | builtin::LocalePrototypeRegion
        | builtin::LocalePrototypeScript
        | builtin::LocalePrototypeToString
        | builtin::LocalePrototypeVariants
        | builtin::NumberFormatConstructor
        | builtin::NumberFormatInternalFormatNumber
        | builtin::NumberFormatPrototypeFormatNumber
        | builtin::NumberFormatPrototypeFormatToParts
        | builtin::NumberFormatPrototypeResolvedOptions
        | builtin::NumberFormatSupportedLocalesOf
        | builtin::PluralRulesConstructor
        | builtin::PluralRulesPrototypeResolvedOptions
        | builtin::PluralRulesPrototypeSelect
        | builtin::PluralRulesSupportedLocalesOf
        | builtin::RelativeTimeFormatConstructor
        | builtin::RelativeTimeFormatPrototypeFormat
        | builtin::RelativeTimeFormatPrototypeFormatToParts
        | builtin::RelativeTimeFormatPrototypeResolvedOptions
        | builtin::RelativeTimeFormatSupportedLocalesOf => SideEffectState::HasNoSideEffect,
        // Set builtins.
        // Array builtins.
        // Map builtins.
        // Date builtins.
        // DisposableStack builtins.
        // AsyncDisposableStack builtins.
        // RegExp builtins.
        builtin::SetIteratorPrototypeNext
        | builtin::SetPrototypeAdd
        | builtin::SetPrototypeClear
        | builtin::SetPrototypeDelete
        | builtin::ArrayIteratorPrototypeNext
        | builtin::ArrayPrototypeFill
        | builtin::ArrayPrototypePop
        | builtin::ArrayPrototypePush
        | builtin::ArrayPrototypeReverse
        | builtin::ArrayPrototypeShift
        | builtin::ArrayPrototypeUnshift
        | builtin::ArrayPrototypeSort
        | builtin::ArrayPrototypeSplice
        | builtin::ArrayUnshift
        | builtin::MapIteratorPrototypeNext
        | builtin::MapPrototypeClear
        | builtin::MapPrototypeDelete
        | builtin::MapPrototypeSet
        | builtin::DatePrototypeSetDate
        | builtin::DatePrototypeSetFullYear
        | builtin::DatePrototypeSetHours
        | builtin::DatePrototypeSetMilliseconds
        | builtin::DatePrototypeSetMinutes
        | builtin::DatePrototypeSetMonth
        | builtin::DatePrototypeSetSeconds
        | builtin::DatePrototypeSetTime
        | builtin::DatePrototypeSetUTCDate
        | builtin::DatePrototypeSetUTCFullYear
        | builtin::DatePrototypeSetUTCHours
        | builtin::DatePrototypeSetUTCMilliseconds
        | builtin::DatePrototypeSetUTCMinutes
        | builtin::DatePrototypeSetUTCMonth
        | builtin::DatePrototypeSetUTCSeconds
        | builtin::DatePrototypeSetYear
        | builtin::DisposableStackPrototypeUse
        | builtin::DisposableStackPrototypeDispose
        | builtin::DisposableStackPrototypeAdopt
        | builtin::DisposableStackPrototypeDefer
        | builtin::DisposableStackPrototypeMove
        | builtin::AsyncDisposableStackPrototypeUse
        | builtin::AsyncDisposableStackPrototypeDisposeAsync
        | builtin::AsyncDisposableStackPrototypeAdopt
        | builtin::AsyncDisposableStackPrototypeDefer
        | builtin::AsyncDisposableStackPrototypeMove
        | builtin::RegExpPrototypeTest
        | builtin::RegExpPrototypeExec
        | builtin::RegExpPrototypeSplit
        | builtin::RegExpPrototypeFlagsGetter
        | builtin::RegExpPrototypeGlobalGetter
        | builtin::RegExpPrototypeHasIndicesGetter
        | builtin::RegExpPrototypeIgnoreCaseGetter
        | builtin::RegExpPrototypeMatch
        | builtin::RegExpPrototypeMatchAll
        | builtin::RegExpPrototypeMultilineGetter
        | builtin::RegExpPrototypeDotAllGetter
        | builtin::RegExpPrototypeUnicodeGetter
        | builtin::RegExpPrototypeUnicodeSetsGetter
        | builtin::RegExpPrototypeStickyGetter
        | builtin::RegExpPrototypeReplace
        | builtin::RegExpPrototypeSearch => SideEffectState::RequiresRuntimeChecks,
        // Debugging builtins.
        builtin::DebugPrintWord32
        | builtin::DebugPrintWord64
        | builtin::DebugPrintFloat32
        | builtin::DebugPrintFloat64
        | builtin::DebugPrintObject => SideEffectState::HasNoSideEffect,
        // Temporal Builtins
        builtin::TemporalNowInstant
        | builtin::TemporalNowTimeZoneId
        | builtin::TemporalNowPlainDateTimeISO
        | builtin::TemporalNowZonedDateTimeISO
        | builtin::TemporalNowPlainDateISO
        | builtin::TemporalNowPlainTimeISO
        | builtin::TemporalPlainDateConstructor
        | builtin::TemporalPlainDateFrom
        | builtin::TemporalPlainDateCompare
        | builtin::TemporalPlainDatePrototypeCalendarId
        | builtin::TemporalPlainDatePrototypeEra
        | builtin::TemporalPlainDatePrototypeEraYear
        | builtin::TemporalPlainDatePrototypeYear
        | builtin::TemporalPlainDatePrototypeMonth
        | builtin::TemporalPlainDatePrototypeMonthCode
        | builtin::TemporalPlainDatePrototypeDay
        | builtin::TemporalPlainDatePrototypeDayOfWeek
        | builtin::TemporalPlainDatePrototypeDayOfYear
        | builtin::TemporalPlainDatePrototypeWeekOfYear
        | builtin::TemporalPlainDatePrototypeYearOfWeek
        | builtin::TemporalPlainDatePrototypeDaysInWeek
        | builtin::TemporalPlainDatePrototypeDaysInMonth
        | builtin::TemporalPlainDatePrototypeDaysInYear
        | builtin::TemporalPlainDatePrototypeMonthsInYear
        | builtin::TemporalPlainDatePrototypeInLeapYear
        | builtin::TemporalPlainDatePrototypeToPlainYearMonth
        | builtin::TemporalPlainDatePrototypeToPlainMonthDay
        | builtin::TemporalPlainDatePrototypeAdd
        | builtin::TemporalPlainDatePrototypeSubtract
        | builtin::TemporalPlainDatePrototypeWith
        | builtin::TemporalPlainDatePrototypeWithCalendar
        | builtin::TemporalPlainDatePrototypeUntil
        | builtin::TemporalPlainDatePrototypeSince
        | builtin::TemporalPlainDatePrototypeEquals
        | builtin::TemporalPlainDatePrototypeToPlainDateTime
        | builtin::TemporalPlainDatePrototypeToZonedDateTime
        | builtin::TemporalPlainDatePrototypeToString
        | builtin::TemporalPlainDatePrototypeToLocaleString
        | builtin::TemporalPlainDatePrototypeToJSON
        | builtin::TemporalPlainDatePrototypeValueOf
        | builtin::TemporalPlainTimeConstructor
        | builtin::TemporalPlainTimeFrom
        | builtin::TemporalPlainTimeCompare
        | builtin::TemporalPlainTimePrototypeHour
        | builtin::TemporalPlainTimePrototypeMinute
        | builtin::TemporalPlainTimePrototypeSecond
        | builtin::TemporalPlainTimePrototypeMillisecond
        | builtin::TemporalPlainTimePrototypeMicrosecond
        | builtin::TemporalPlainTimePrototypeNanosecond
        | builtin::TemporalPlainTimePrototypeAdd
        | builtin::TemporalPlainTimePrototypeSubtract
        | builtin::TemporalPlainTimePrototypeWith
        | builtin::TemporalPlainTimePrototypeUntil
        | builtin::TemporalPlainTimePrototypeSince
        | builtin::TemporalPlainTimePrototypeRound
        | builtin::TemporalPlainTimePrototypeEquals
        | builtin::TemporalPlainTimePrototypeToString
        | builtin::TemporalPlainTimePrototypeToLocaleString
        | builtin::TemporalPlainTimePrototypeToJSON
        | builtin::TemporalPlainTimePrototypeValueOf
        | builtin::TemporalPlainDateTimeConstructor
        | builtin::TemporalPlainDateTimeFrom
        | builtin::TemporalPlainDateTimeCompare
        | builtin::TemporalPlainDateTimePrototypeCalendarId
        | builtin::TemporalPlainDateTimePrototypeEra
        | builtin::TemporalPlainDateTimePrototypeEraYear
        | builtin::TemporalPlainDateTimePrototypeYear
        | builtin::TemporalPlainDateTimePrototypeMonth
        | builtin::TemporalPlainDateTimePrototypeMonthCode
        | builtin::TemporalPlainDateTimePrototypeDay
        | builtin::TemporalPlainDateTimePrototypeHour
        | builtin::TemporalPlainDateTimePrototypeMinute
        | builtin::TemporalPlainDateTimePrototypeSecond
        | builtin::TemporalPlainDateTimePrototypeMillisecond
        | builtin::TemporalPlainDateTimePrototypeMicrosecond
        | builtin::TemporalPlainDateTimePrototypeNanosecond
        | builtin::TemporalPlainDateTimePrototypeDayOfWeek
        | builtin::TemporalPlainDateTimePrototypeDayOfYear
        | builtin::TemporalPlainDateTimePrototypeWeekOfYear
        | builtin::TemporalPlainDateTimePrototypeYearOfWeek
        | builtin::TemporalPlainDateTimePrototypeDaysInWeek
        | builtin::TemporalPlainDateTimePrototypeDaysInMonth
        | builtin::TemporalPlainDateTimePrototypeDaysInYear
        | builtin::TemporalPlainDateTimePrototypeMonthsInYear
        | builtin::TemporalPlainDateTimePrototypeInLeapYear
        | builtin::TemporalPlainDateTimePrototypeWith
        | builtin::TemporalPlainDateTimePrototypeWithPlainTime
        | builtin::TemporalPlainDateTimePrototypeWithCalendar
        | builtin::TemporalPlainDateTimePrototypeAdd
        | builtin::TemporalPlainDateTimePrototypeSubtract
        | builtin::TemporalPlainDateTimePrototypeUntil
        | builtin::TemporalPlainDateTimePrototypeSince
        | builtin::TemporalPlainDateTimePrototypeRound
        | builtin::TemporalPlainDateTimePrototypeEquals
        | builtin::TemporalPlainDateTimePrototypeToString
        | builtin::TemporalPlainDateTimePrototypeToJSON
        | builtin::TemporalPlainDateTimePrototypeToLocaleString
        | builtin::TemporalPlainDateTimePrototypeValueOf
        | builtin::TemporalPlainDateTimePrototypeToZonedDateTime
        | builtin::TemporalPlainDateTimePrototypeToPlainDate
        | builtin::TemporalPlainDateTimePrototypeToPlainTime
        | builtin::TemporalZonedDateTimeConstructor
        | builtin::TemporalZonedDateTimeFrom
        | builtin::TemporalZonedDateTimeCompare
        | builtin::TemporalZonedDateTimePrototypeTimeZoneId
        | builtin::TemporalZonedDateTimePrototypeCalendarId
        | builtin::TemporalZonedDateTimePrototypeEra
        | builtin::TemporalZonedDateTimePrototypeEraYear
        | builtin::TemporalZonedDateTimePrototypeYear
        | builtin::TemporalZonedDateTimePrototypeMonth
        | builtin::TemporalZonedDateTimePrototypeMonthCode
        | builtin::TemporalZonedDateTimePrototypeDay
        | builtin::TemporalZonedDateTimePrototypeHour
        | builtin::TemporalZonedDateTimePrototypeMinute
        | builtin::TemporalZonedDateTimePrototypeSecond
        | builtin::TemporalZonedDateTimePrototypeMillisecond
        | builtin::TemporalZonedDateTimePrototypeMicrosecond
        | builtin::TemporalZonedDateTimePrototypeNanosecond
        | builtin::TemporalZonedDateTimePrototypeEpochMilliseconds
        | builtin::TemporalZonedDateTimePrototypeEpochNanoseconds
        | builtin::TemporalZonedDateTimePrototypeDayOfWeek
        | builtin::TemporalZonedDateTimePrototypeDayOfYear
        | builtin::TemporalZonedDateTimePrototypeWeekOfYear
        | builtin::TemporalZonedDateTimePrototypeYearOfWeek
        | builtin::TemporalZonedDateTimePrototypeHoursInDay
        | builtin::TemporalZonedDateTimePrototypeDaysInWeek
        | builtin::TemporalZonedDateTimePrototypeDaysInMonth
        | builtin::TemporalZonedDateTimePrototypeDaysInYear
        | builtin::TemporalZonedDateTimePrototypeMonthsInYear
        | builtin::TemporalZonedDateTimePrototypeInLeapYear
        | builtin::TemporalZonedDateTimePrototypeOffsetNanoseconds
        | builtin::TemporalZonedDateTimePrototypeOffset
        | builtin::TemporalZonedDateTimePrototypeWith
        | builtin::TemporalZonedDateTimePrototypeWithPlainTime
        | builtin::TemporalZonedDateTimePrototypeWithTimeZone
        | builtin::TemporalZonedDateTimePrototypeWithCalendar
        | builtin::TemporalZonedDateTimePrototypeAdd
        | builtin::TemporalZonedDateTimePrototypeSubtract
        | builtin::TemporalZonedDateTimePrototypeUntil
        | builtin::TemporalZonedDateTimePrototypeSince
        | builtin::TemporalZonedDateTimePrototypeRound
        | builtin::TemporalZonedDateTimePrototypeEquals
        | builtin::TemporalZonedDateTimePrototypeToString
        | builtin::TemporalZonedDateTimePrototypeToJSON
        | builtin::TemporalZonedDateTimePrototypeToLocaleString
        | builtin::TemporalZonedDateTimePrototypeValueOf
        | builtin::TemporalZonedDateTimePrototypeStartOfDay
        | builtin::TemporalZonedDateTimePrototypeGetTimeZoneTransition
        | builtin::TemporalZonedDateTimePrototypeToInstant
        | builtin::TemporalZonedDateTimePrototypeToPlainDate
        | builtin::TemporalZonedDateTimePrototypeToPlainTime
        | builtin::TemporalZonedDateTimePrototypeToPlainDateTime
        | builtin::TemporalDurationConstructor
        | builtin::TemporalDurationFrom
        | builtin::TemporalDurationCompare
        | builtin::TemporalDurationPrototypeYears
        | builtin::TemporalDurationPrototypeMonths
        | builtin::TemporalDurationPrototypeWeeks
        | builtin::TemporalDurationPrototypeDays
        | builtin::TemporalDurationPrototypeHours
        | builtin::TemporalDurationPrototypeMinutes
        | builtin::TemporalDurationPrototypeSeconds
        | builtin::TemporalDurationPrototypeMilliseconds
        | builtin::TemporalDurationPrototypeMicroseconds
        | builtin::TemporalDurationPrototypeNanoseconds
        | builtin::TemporalDurationPrototypeSign
        | builtin::TemporalDurationPrototypeBlank
        | builtin::TemporalDurationPrototypeWith
        | builtin::TemporalDurationPrototypeNegated
        | builtin::TemporalDurationPrototypeAbs
        | builtin::TemporalDurationPrototypeAdd
        | builtin::TemporalDurationPrototypeSubtract
        | builtin::TemporalDurationPrototypeRound
        | builtin::TemporalDurationPrototypeTotal
        | builtin::TemporalDurationPrototypeToString
        | builtin::TemporalDurationPrototypeToJSON
        | builtin::TemporalDurationPrototypeToLocaleString
        | builtin::TemporalDurationPrototypeValueOf
        | builtin::TemporalInstantConstructor
        | builtin::TemporalInstantFrom
        | builtin::TemporalInstantFromEpochMilliseconds
        | builtin::TemporalInstantFromEpochNanoseconds
        | builtin::TemporalInstantCompare
        | builtin::TemporalInstantPrototypeEpochMilliseconds
        | builtin::TemporalInstantPrototypeEpochNanoseconds
        | builtin::TemporalInstantPrototypeAdd
        | builtin::TemporalInstantPrototypeSubtract
        | builtin::TemporalInstantPrototypeUntil
        | builtin::TemporalInstantPrototypeSince
        | builtin::TemporalInstantPrototypeRound
        | builtin::TemporalInstantPrototypeEquals
        | builtin::TemporalInstantPrototypeToString
        | builtin::TemporalInstantPrototypeToJSON
        | builtin::TemporalInstantPrototypeToLocaleString
        | builtin::TemporalInstantPrototypeValueOf
        | builtin::TemporalInstantPrototypeToZonedDateTimeISO
        | builtin::TemporalPlainYearMonthConstructor
        | builtin::TemporalPlainYearMonthFrom
        | builtin::TemporalPlainYearMonthCompare
        | builtin::TemporalPlainYearMonthPrototypeCalendarId
        | builtin::TemporalPlainYearMonthPrototypeEra
        | builtin::TemporalPlainYearMonthPrototypeEraYear
        | builtin::TemporalPlainYearMonthPrototypeYear
        | builtin::TemporalPlainYearMonthPrototypeMonth
        | builtin::TemporalPlainYearMonthPrototypeMonthCode
        | builtin::TemporalPlainYearMonthPrototypeDaysInYear
        | builtin::TemporalPlainYearMonthPrototypeDaysInMonth
        | builtin::TemporalPlainYearMonthPrototypeMonthsInYear
        | builtin::TemporalPlainYearMonthPrototypeInLeapYear
        | builtin::TemporalPlainYearMonthPrototypeWith
        | builtin::TemporalPlainYearMonthPrototypeAdd
        | builtin::TemporalPlainYearMonthPrototypeSubtract
        | builtin::TemporalPlainYearMonthPrototypeUntil
        | builtin::TemporalPlainYearMonthPrototypeSince
        | builtin::TemporalPlainYearMonthPrototypeEquals
        | builtin::TemporalPlainYearMonthPrototypeToString
        | builtin::TemporalPlainYearMonthPrototypeToJSON
        | builtin::TemporalPlainYearMonthPrototypeToLocaleString
        | builtin::TemporalPlainYearMonthPrototypeValueOf
        | builtin::TemporalPlainYearMonthPrototypeToPlainDate
        | builtin::TemporalPlainMonthDayConstructor
        | builtin::TemporalPlainMonthDayFrom
        | builtin::TemporalPlainMonthDayPrototypeCalendarId
        | builtin::TemporalPlainMonthDayPrototypeMonthCode
        | builtin::TemporalPlainMonthDayPrototypeDay
        | builtin::TemporalPlainMonthDayPrototypeWith
        | builtin::TemporalPlainMonthDayPrototypeEquals
        | builtin::TemporalPlainMonthDayPrototypeToString
        | builtin::TemporalPlainMonthDayPrototypeToJSON
        | builtin::TemporalPlainMonthDayPrototypeToLocaleString
        | builtin::TemporalPlainMonthDayPrototypeValueOf
        | builtin::TemporalPlainMonthDayPrototypeToPlainDate
        | builtin::DatePrototypeToTemporalInstant => SideEffectState::HasNoSideEffect,
        _ => {
            if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
                printf(c"[debug-evaluate] built-in %s may cause side effect.\n".p(), rt::va!(Builtins::name(id)));
            }
            SideEffectState::HasSideEffects
        }
    }
}

pub unsafe fn bytecode_requires_runtime_check(bytecode: Bytecode) -> bool {
    match bytecode {
        Bytecode::SetNamedProperty
        | Bytecode::DefineNamedOwnProperty
        | Bytecode::DefineNamedOwnPropertyInLiteral
        | Bytecode::SetKeyedProperty
        | Bytecode::StaInArrayLiteral
        | Bytecode::DefineKeyedOwnPropertyInLiteral
        | Bytecode::StaCurrentContextSlotNoCell
        | Bytecode::ForOfNext => true,
        _ => Bytecodes::is_call_runtime(bytecode),
    }
}

impl DebugEvaluate {
    pub unsafe fn function_get_side_effect_state(
        isolate: Ptr<Isolate>,
        info: DirectHandle<SharedFunctionInfo>,
    ) -> SideEffectState {
        if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
            printf(
                c"[debug-evaluate] Checking function %s for side effect.\n".p(),
                rt::va!(rt::scoped(info.debug_name_c_str()).0.get()),
            );
        }
        // DCHECK(info->is_compiled());
        // DCHECK(!info->needs_script_context());
        if info.has_bytecode_array() {
            // Check bytecodes against allowlist.
            let bytecode_array = Handle_2::with_object(info.get_bytecode_array_isolate(isolate), isolate);
            if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
                print(bytecode_array.deref().base.base);
            }
            let mut requires_runtime_checks = false;
            {
                rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
                while !it.done() {
                    'next: {
                        let bytecode = it.current_bytecode();
                        if bytecode_has_no_side_effect(bytecode) {
                            break 'next;
                        }
                        if bytecode_requires_runtime_check(bytecode) {
                            requires_runtime_checks = true;
                            break 'next;
                        }
                        if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
                            printf(
                                c"[debug-evaluate] bytecode %s may cause side effect.\n".p(),
                                rt::va!(Bytecodes::to_string(bytecode)),
                            );
                        }
                        // Did not match allowlist.
                        return SideEffectState::HasSideEffects;
                    }
                    it.advance();
                }
            }
            return if requires_runtime_checks {
                SideEffectState::RequiresRuntimeChecks
            } else {
                SideEffectState::HasNoSideEffect
            };
        } else if info.is_api_function() {
            let code = info.get_code(isolate);
            if code.is_builtin() {
                return if code.builtin_id() == builtin::HandleApiCallOrConstruct {
                    SideEffectState::HasNoSideEffect
                } else {
                    SideEffectState::HasSideEffects
                };
            }
        } else {
            // Check built-ins against allowlist.
            let builtin: Builtin = if info.has_builtin_id() { info.builtin_id() } else { builtin::NoBuiltinId };
            if !Builtins::IsBuiltinId(builtin) {
                return SideEffectState::HasSideEffects;
            }
            let state = builtin_get_side_effect_state(builtin);
            return state;
        }
        SideEffectState::HasSideEffects
    }

    pub unsafe fn apply_side_effect_checks(bytecode_array: Handle_2<BytecodeArray>) {
        rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
        while !it.done() {
            let bytecode = it.current_bytecode();
            if bytecode_requires_runtime_check(bytecode) {
                it.apply_debug_break();
            }
            it.advance();
        }
    }
}
