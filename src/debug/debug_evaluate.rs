// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-evaluate.cc, src/debug/debug-evaluate.h

use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::{CompilationDetails, NoCacheReason, ScriptCompiler};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::optional::{OptionalStorageBaseDebugScriptScope, optional};
use crate::lib::utility::PairStringHandleConst;
use crate::lib::vector::{VectorContextChainElement, VectorStringHandlePairAllocator};
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{
    LanguageMode, NO_SOURCE_POSITION, NativesFlag, ParseRestriction, ParsingWhileDebugging, REPLMode, StackFrameId,
};
use crate::src::debug::debug::{Debug, DisableBreak};
use crate::src::debug::debug_block_list::{calculate_scope_block_list, ensure_locals_block_list};
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::EvaluateGlobalMode;
use crate::src::debug::debug_scope_info::DebugScriptScope;
use crate::src::debug::debug_scopes::{ScopeIterator, ScopeIteratorMode, ScopeIteratorScopeType};
use crate::src::debug::debug_wasm_objects::get_wasm_debug_proxy;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    CommonFrame, CommonFrameWithJSLinkage, DebuggableStackFrameIterator, JavaScriptFrame, JavaScriptStackFrameIterator,
    StackFrame, WasmFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::SideEffectState;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, is_native_context_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_tdz_hole_object;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_impl::print;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::utils::utils::print_f;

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
    pub evaluation_context: Handle<Context>,
    pub context_chain: VectorContextChainElement,
    pub isolate: *mut Isolate,
    pub frame_inspector: FrameInspector,
    pub scope_iterator: ScopeIterator,
    pub scope_index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextChainElement {
    pub wrapped_context: Handle<Context>,
    pub materialized_object: Handle<JSObject>,
    pub blocklist: Handle<StringSet>,
    pub original_values: VectorStringHandlePairAllocator,
}

impl rt::Destroy for ContextChainElement {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextChainElement) { ContextChainElement::destroy(this) }
}

impl ContextBuilder {
    #[inline]
    pub unsafe fn evaluation_context(this: *const Self) -> DirectHandle<Context> {
        DirectHandle::<Context>::from_handle((*this).evaluation_context)
    }
}

impl ContextChainElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            wrapped_context: Handle::<Context>::new(),
            materialized_object: Handle::<JSObject>::new(),
            blocklist: Handle::<StringSet>::new(),
            original_values: VectorStringHandlePairAllocator::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            wrapped_context: (*p1).wrapped_context,
            materialized_object: (*p1).materialized_object,
            blocklist: (*p1).blocklist,
            original_values: VectorStringHandlePairAllocator::new_move(&raw mut (*p1).original_values),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).wrapped_context = (*p1).wrapped_context;
        (*this).materialized_object = (*p1).materialized_object;
        (*this).blocklist = (*p1).blocklist;
        VectorStringHandlePairAllocator::construct_copy_vector_6(
            &raw mut (*this).original_values,
            &raw const (*p1).original_values,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringHandlePairAllocator::destroy(&raw mut (*this).original_values);
    }
}

impl rt::Destroy for ContextBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextBuilder) { ContextBuilder::destroy(this) }
}

impl ContextBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ScopeIterator::destroy(&raw mut (*this).scope_iterator);
        FrameInspector::destroy(&raw mut (*this).frame_inspector);
        VectorContextChainElement::destroy_2(&raw mut (*this).context_chain);
    }
}

impl New<*mut ContextChainElement, false, (), (), (), false> for ContextChainElement {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ContextChainElement::new_move(p1) }
}

impl ConstructCopy<*const ContextChainElement, 0, (), (), (), (), (), (), (), (), (), (), 0> for ContextChainElement {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ContextChainElement::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ContextChainElement {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ContextChainElement::destroy(this) }
}

pub unsafe fn get_function_info(
    isolate: *mut Isolate,
    source: Handle<String>,
    repl_mode: REPLMode,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    let mut script_details = ScriptDetails::with_script_name(
        Handle::<Object>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
        ScriptOriginOptions::with_is_shared_cross_origin(true, true, false, false),
    );
    script_details.repl_mode = repl_mode;
    let mut compilation_details = CompilationDetails::new();
    Compiler::get_shared_function_info_for_script(
        isolate,
        source,
        &raw const script_details,
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
        NativesFlag::NOT_NATIVES_CODE,
        &raw mut compilation_details,
    )
}

impl DebugEvaluate {
    pub unsafe fn global(
        isolate: *mut Isolate,
        source: Handle<String>,
        mode: EvaluateGlobalMode,
        repl_mode: REPLMode,
    ) -> MaybeDirectHandle<Object> {
        let mut shared_info = DirectHandle::<SharedFunctionInfo>::new();
        if !get_function_info(isolate, source, repl_mode).to_handle(&raw mut shared_info) {
            return MaybeDirectHandle::new();
        }
        let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
        let function: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    shared_info,
                    DirectHandle::<Context>::from_direct_handle_native_context(context)
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        let _disable_break_scope = rt::scoped(DisableBreak::new(
            Isolate::debug(isolate),
            matches!(mode, EvaluateGlobalMode::DisableBreaks | EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect),
        ));
        if matches!(mode, EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect) {
            Debug::start_side_effect_check_mode(Isolate::debug(isolate));
        }
        // TODO(cbruni, 1244145): Use host-defined options from script context.
        let host_defined_options = DirectHandle::<FixedArray>::with_object(
            Script::host_defined_options(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                ))
                .arrow(),
            ),
            isolate,
        );
        let result = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call_script(
            isolate,
            function,
            DirectHandle::<Object>::from_direct_handle_js_object(DirectHandle::<JSObject>::with_object(
                <Tagged<JSObject>>::from_tagged::<JSGlobalProxy>(NativeContext::global_proxy(
                    context.arrow().arrow().arrow(),
                )),
                isolate,
            )),
            DirectHandle::<Object>::from_direct_handle_fixed_array(host_defined_options),
        ));
        if matches!(mode, EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect) {
            Debug::stop_side_effect_check_mode(Isolate::debug(isolate));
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
        isolate: *mut Isolate,
        frame_id: StackFrameId,
        inlined_jsframe_index: i32,
        source: DirectHandle<String>,
        throw_on_side_effect: bool,
        scope_index: i32,
    ) -> MaybeDirectHandle<Object> {
        // Handle the processing of break.
        let _disable_break_scope = rt::scoped(DisableBreak::new(Isolate::debug(isolate), true));
        // Get the frame where the debugging is performed.
        rt::local!(it = DebuggableStackFrameIterator::construct_with_id(isolate, frame_id));
        if DebuggableStackFrameIterator::is_wasm(it) {
            let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
            let outer_info = DirectHandle::<SharedFunctionInfo>::with_object(
                JSFunction::shared(
                    Context::empty_function(Isolate::native_context(isolate).arrow().arrow() as *const Context).arrow(),
                ),
                isolate,
            );
            let context_extension = get_wasm_debug_proxy(frame);
            let scope_info = ScopeInfo::create_for_with_scope(
                isolate,
                MaybeDirectHandle::<ScopeInfo>::from_handle::<ScopeInfo>(Handle::<ScopeInfo>::null()),
            );
            let context = DirectHandle::<Context>::from_handle(Factory::new_with_context(
                Isolate::factory(isolate),
                DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate)),
                scope_info,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(context_extension),
            ));
            return Self::evaluate(
                isolate,
                outer_info,
                context,
                DirectHandle::<Object>::from_direct_handle_js_object(context_extension),
                source,
                throw_on_side_effect,
            );
        }
        check!(DebuggableStackFrameIterator::is_javascript(it), c"it.is_javascript()");
        let frame = DebuggableStackFrameIterator::javascript_frame(it);
        // This is not a lot different than DebugEvaluate::Global, except that
        // variables accessible by the function we are evaluating from are
        // materialized and included on top of the native context. Changes to
        // the materialized object are written back afterwards.
        // Note that the native context is taken from the original context chain,
        // which may not be the current native context of the isolate.
        rt::object!(context_builder = ContextBuilder::construct(isolate, frame, inlined_jsframe_index, scope_index));
        if Isolate::has_exception(isolate) {
            return MaybeDirectHandle::new();
        }
        let context = ContextBuilder::evaluation_context(context_builder);
        if context.is_null() {
            return MaybeDirectHandle::new();
        }
        let receiver = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalProxy>(Context::global_proxy(context.arrow().arrow().arrow())),
            isolate,
        );
        let maybe_result = Self::evaluate(
            isolate,
            ContextBuilder::outer_info(context_builder),
            context,
            DirectHandle::<Object>::from_direct_handle_js_object(receiver),
            source,
            throw_on_side_effect,
        );
        if !maybe_result.is_null() {
            ContextBuilder::update_values(context_builder);
        }
        maybe_result
    }

    /// This is used for break-at-entry for builtins and API functions.
    /// Evaluate a piece of JavaScript in the native context, but with the
    /// materialized arguments object and receiver of the current call.
    pub unsafe fn with_topmost_arguments(
        isolate: *mut Isolate,
        source: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        // Handle the processing of break.
        let _disable_break_scope = rt::scoped(DisableBreak::new(Isolate::debug(isolate), true));
        let factory = Isolate::factory(isolate);
        rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
        // Get context and receiver.
        let object = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
        let native_context = DirectHandle::<Context>::with_object(
            <Tagged<Context>>::from_tagged::<NativeContext>(Context::native_context(
                cast::<TaggedObject, Tagged<Context>, Context, Object>(JavaScriptFrame::context(object)).arrow(),
            )),
            isolate,
        );
        // Materialize arguments as property on an extension object.
        let materialized = DirectHandle::<JSObject>::from_handle(Factory::new_slow_js_object_with_null_proto(factory));
        let arguments_str =
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::arguments_string_2::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>));
        JSObject::set_own_property_ignore_attributes(
            materialized,
            DirectHandle::<Name>::from_direct_handle(arguments_str),
            DirectHandle::<Object>::from_handle_js_object(Accessors::function_get_arguments(
                JavaScriptStackFrameIterator::frame(it),
                0,
            )),
            NONE,
        )
        .check();
        // Materialize receiver.
        let object_2 = JavaScriptStackFrameIterator::frame(it) as *const CommonFrameWithJSLinkage;
        let this_value =
            DirectHandle::<Object>::with_object_object(CommonFrameWithJSLinkage::receiver(object_2), isolate);
        if !is_tdz_hole_object(this_value.deref_object()) {
            let this_str = DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::this_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            );
            JSObject::set_own_property_ignore_attributes(
                materialized,
                DirectHandle::<Name>::from_direct_handle(this_str),
                this_value,
                NONE,
            )
            .check();
        }
        // Use extension object in a debug-evaluate scope.
        let scope_info = ScopeInfo::create_for_with_scope(
            isolate,
            MaybeDirectHandle::<ScopeInfo>::from_handle::<ScopeInfo>(Handle::<ScopeInfo>::null()),
        );
        ScopeInfo::set_is_debug_evaluate_scope(scope_info.arrow().arrow().arrow());
        let evaluation_context = DirectHandle::<Context>::from_handle(Factory::new_debug_evaluate_context(
            factory,
            native_context,
            scope_info,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(materialized),
            DirectHandle::<Context>::new(),
        ));
        let outer_info = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(Context::empty_function(native_context.arrow().arrow().arrow()).arrow()),
            isolate,
        );
        let receiver = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalProxy>(Context::global_proxy(
                native_context.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let throw_on_side_effect = false;
        let maybe_result = Self::evaluate(
            isolate,
            outer_info,
            evaluation_context,
            DirectHandle::<Object>::from_direct_handle_js_object(receiver),
            source,
            throw_on_side_effect,
        );
        maybe_result
    }

    /// Compile and evaluate source for the given context.
    pub unsafe fn evaluate(
        isolate: *mut Isolate,
        outer_info: DirectHandle<SharedFunctionInfo>,
        context: DirectHandle<Context>,
        receiver: DirectHandle<Object>,
        source: DirectHandle<String>,
        throw_on_side_effect: bool,
    ) -> MaybeDirectHandle<Object> {
        let mut eval_fun = DirectHandle::<JSFunction>::new();
        if !Compiler::get_function_from_eval(
            isolate,
            source,
            outer_info,
            context,
            LanguageMode::Sloppy,
            ParseRestriction::NO_PARSE_RESTRICTION,
            NO_SOURCE_POSITION,
            NO_SOURCE_POSITION,
            ParsingWhileDebugging::Yes,
            false,
        )
        .to(&raw mut eval_fun)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut result = Handle::<Object>::new();
        if throw_on_side_effect {
            Debug::start_side_effect_check_mode(Isolate::debug(isolate));
        }
        let success = Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(eval_fun),
            receiver,
            ConstVector::<DirectHandle<Object>>::new(),
        )
        .to_handle(&raw mut result);
        if throw_on_side_effect {
            Debug::stop_side_effect_check_mode(Isolate::debug(isolate));
        }
        MaybeDirectHandle::from_maybe_handle(if success {
            MaybeHandle::<Object>::from_handle::<Object>(result)
        } else {
            MaybeHandle::<Object>::new()
        })
    }
}

impl ContextBuilder {
    pub unsafe fn outer_info(this: *const Self) -> DirectHandle<SharedFunctionInfo> {
        direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            JSFunction::shared(FrameInspector::get_function(&raw const (*this).frame_inspector).arrow().arrow()),
            (*this).isolate,
        )
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        frame: *mut JavaScriptFrame,
        inlined_jsframe_index: i32,
        scope_index: i32,
    ) {
        (*this).evaluation_context = Handle::<Context>::new();
        (*this).context_chain = VectorContextChainElement::new();
        (*this).isolate = isolate;
        FrameInspector::construct(
            &raw mut (*this).frame_inspector,
            frame as *mut CommonFrame,
            inlined_jsframe_index,
            isolate,
        );
        ScopeIterator::construct(&raw mut (*this).scope_iterator, isolate, &raw mut (*this).frame_inspector);
        (*this).scope_index = scope_index;
        let factory = Isolate::factory(isolate);
        if !ScopeIterator::advance_to_scope_number(&raw mut (*this).scope_iterator, scope_index) {
            return;
        }
        if ScopeIterator::in_inner_scope(&raw const (*this).scope_iterator) {
            (*this).evaluation_context = handle::<Tagged<Context>, Context>(
                JSFunction::context(FrameInspector::get_function(&raw const (*this).frame_inspector).arrow().arrow()),
                isolate,
            );
        } else {
            (*this).evaluation_context = ScopeIterator::evaluation_context(&raw const (*this).scope_iterator);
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
        while ScopeIterator::in_inner_scope(&raw const (*this).scope_iterator) {
            {
                let scope_type = ScopeIterator::type_(&raw const (*this).scope_iterator);
                if matches!(scope_type, ScopeIteratorScopeType::ScopeTypeScript) {
                    break;
                }
                rt::scoped!(ContextChainElement, context_chain_element = ContextChainElement::new());
                if matches!(scope_type, ScopeIteratorScopeType::ScopeTypeLocal)
                    || ScopeIterator::declares_locals(&raw const (*this).scope_iterator, ScopeIteratorMode::STACK)
                {
                    context_chain_element.materialized_object =
                        ScopeIterator::scope_object(&raw mut (*this).scope_iterator, ScopeIteratorMode::STACK);
                    let keys = DirectHandle::<FixedArray>::from_handle(
                        KeyAccumulator::get_keys_isolate(
                            (*this).isolate,
                            DirectHandle::<JSReceiver>::from_handle_js_object(
                                context_chain_element.materialized_object,
                            ),
                            KeyCollectionMode::OwnOnly,
                            ENUMERABLE_STRINGS,
                            GetKeysConversion::ConvertToString,
                            false,
                            true,
                        )
                        .to_handle_checked(),
                    );
                    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                        keys.arrow().arrow().arrow() as *const FixedArrayBase,
                    ));
                    VectorStringHandlePairAllocator::reserve(
                        &raw mut context_chain_element.original_values,
                        keys_len as usize,
                    );
                    for i in 0..keys_len {
                        let key = Handle::<String>::with_object(
                            cast::<TaggedObject, Tagged<String>, String, Object>(
                                <TaggedArrayBase<FixedArray, Object>>::get(
                                    keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                    i,
                                ),
                            ),
                            (*this).isolate,
                        );
                        rt::local!(it, LookupIterator);
                        {
                            rt::local!(t, PropertyKey);
                            LookupIterator::construct_with_key(
                                it,
                                (*this).isolate,
                                DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(
                                    context_chain_element.materialized_object,
                                ),
                                *{
                                    PropertyKey::construct_handle_2::<String>(t, (*this).isolate, key);
                                    t
                                },
                                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR,
                            );
                        }
                        if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
                            continue;
                        }
                        let a = LookupIterator::get_data_value(
                            it,
                            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                        );
                        VectorStringHandlePairAllocator::emplace_back::<
                            Handle<String>,
                            Handle<Object>,
                            *mut Handle<String>,
                            Handle<Object>,
                        >(&raw mut context_chain_element.original_values, key, a);
                    }
                }
                if ScopeIterator::has_context(&raw const (*this).scope_iterator) {
                    context_chain_element.wrapped_context =
                        ScopeIterator::current_context(&raw const (*this).scope_iterator);
                }
                VectorContextChainElement::push_back_6(
                    &raw mut (*this).context_chain,
                    &raw const context_chain_element,
                );
            }
            ScopeIterator::next(&raw mut (*this).scope_iterator);
        }
        let mut scope_info: DirectHandle<ScopeInfo> =
            if is_native_context_heap_object((*this).evaluation_context.deref().base) {
                DirectHandle::<ScopeInfo>::null()
            } else {
                direct_handle_tagged::<Tagged<ScopeInfo>, ScopeInfo>(
                    Context::scope_info((*this).evaluation_context.arrow().arrow()),
                    isolate,
                )
            };
        let mut first = true;
        let range = reversed::<
            *mut VectorContextChainElement,
            reverse_iterator<__wrap_iter<*mut ContextChainElement>>,
            VectorContextChainElement,
        >(&raw mut (*this).context_chain);
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr___wrap_iter::<*mut ContextChainElement>(begin, end) {
            {
                rt::object!(element = ContextChainElement::construct_copy(begin.deref_4()));
                scope_info = ScopeInfo::create_for_with_scope(
                    isolate,
                    MaybeDirectHandle::<ScopeInfo>::from_direct_handle(scope_info),
                );
                ScopeInfo::set_is_debug_evaluate_scope(scope_info.arrow().arrow().arrow());
                // In the case where the "paused function scope" is the script scope
                // itself, we don't need (and don't have) a blocklist.
                let paused_scope_is_script_scope = ScopeIterator::done(&raw const (*this).scope_iterator)
                    || ScopeIterator::in_inner_scope(&raw const (*this).scope_iterator);
                if first && !paused_scope_is_script_scope {
                    // The DebugEvaluateContext we create for the closure scope is the only
                    // DebugEvaluateContext with a block list. This means we'll retrieve
                    // the existing block list from the paused function scope (calculating
                    // it if needed) and also associate the temporary scope_info we create
                    // here with that blocklist.
                    let block_list = ensure_locals_block_list((*this).isolate, Self::outer_info(this));
                    Isolate::locals_block_list_cache_set(
                        (*this).isolate,
                        scope_info,
                        DirectHandle::<ScopeInfo>::new(),
                        DirectHandle::<StringSet>::from_handle(block_list),
                    );
                }
                first = false;
                (*this).evaluation_context = Factory::new_debug_evaluate_context(
                    factory,
                    DirectHandle::<Context>::from_handle((*this).evaluation_context),
                    scope_info,
                    DirectHandle::<JSReceiver>::from_handle_js_object((*element).materialized_object),
                    DirectHandle::<Context>::from_handle((*element).wrapped_context),
                );
            }
            reverse_iterator::<__wrap_iter<*mut ContextChainElement>>::inc(&raw mut begin);
        }
        let mut target_scope = ScopeIterator::current_debug_scope(&raw const (*this).scope_iterator);
        let target_scope_is_contextless =
            OptionalStorageBaseDebugScriptScope::has_value_3(&raw const target_scope.base.base.base.base.base)
                && !DebugScriptScope::needs_context(optional::<DebugScriptScope>::arrow_mut(&raw mut target_scope));
        if VectorContextChainElement::empty(&raw const (*this).context_chain)
            && (!is_native_context_heap_object((*this).evaluation_context.deref().base) || target_scope_is_contextless)
        {
            // When evaluating in an outer scope (!in_inner_scope()), context_chain is
            // empty. We must still wrap evaluation_context in a DebugEvaluateContext
            // so that Context::lookup sets has_seen_debug_evaluate_context = true and
            // consults the blocklist stored in LocalsBlockListCache on outer contexts.
            // If the target outer scope does not have its own runtime Context, we also
            // calculate its [S_eval, K) blocklist on the fly and attach it to the
            // synthetic scope_info. This is also required if the closest outer
            // context is the native context.
            ensure_locals_block_list((*this).isolate, Self::outer_info(this));
            scope_info = ScopeInfo::create_for_with_scope(
                isolate,
                MaybeDirectHandle::<ScopeInfo>::from_direct_handle(scope_info),
            );
            ScopeInfo::set_is_debug_evaluate_scope(scope_info.arrow().arrow().arrow());
            if target_scope_is_contextless {
                let block_list = calculate_scope_block_list(
                    (*this).isolate,
                    *optional::<DebugScriptScope>::deref_mut_2(&raw mut target_scope),
                );
                Isolate::locals_block_list_cache_set(
                    (*this).isolate,
                    scope_info,
                    DirectHandle::<ScopeInfo>::new(),
                    DirectHandle::<StringSet>::from_handle(block_list),
                );
            }
            (*this).evaluation_context = Factory::new_debug_evaluate_context(
                factory,
                DirectHandle::<Context>::from_handle((*this).evaluation_context),
                scope_info,
                DirectHandle::<JSReceiver>::new(),
                DirectHandle::<Context>::new(),
            );
        }
    }

    pub unsafe fn update_values(this: *mut Self) {
        ScopeIterator::restart(&raw mut (*this).scope_iterator);
        ScopeIterator::advance_to_scope_number(&raw mut (*this).scope_iterator, (*this).scope_index);
        for element in rt::each(
            VectorContextChainElement::begin(&raw mut (*this).context_chain).__i,
            VectorContextChainElement::end(&raw mut (*this).context_chain).__i,
        ) {
            if !(*element).materialized_object.base.is_null() {
                let mut begin = VectorStringHandlePairAllocator::begin(&raw mut (*element).original_values);
                let end = VectorStringHandlePairAllocator::end(&raw mut (*element).original_values);
                while !eq_wrap_iter::<PairStringHandleConst>(begin, end) {
                    'next: {
                        let parts = begin.deref() as *const PairStringHandleConst;
                        let key = &raw const (*parts).first;
                        let original_value = &raw const (*parts).second;
                        rt::local!(it, LookupIterator);
                        {
                            rt::local!(t, PropertyKey);
                            LookupIterator::construct_with_key(
                                it,
                                (*this).isolate,
                                DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(
                                    (*element).materialized_object,
                                ),
                                *{
                                    PropertyKey::construct_handle_2::<String>(t, (*this).isolate, *key);
                                    t
                                },
                                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR,
                            );
                        }
                        if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
                            break 'next;
                        }
                        let new_value = DirectHandle::<Object>::from_handle(LookupIterator::get_data_value(
                            it,
                            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                        ));
                        if Object::same_value(new_value.deref_object(), (*original_value).deref_object()) {
                            break 'next;
                        }
                        ScopeIterator::set_variable_value(&raw mut (*this).scope_iterator, *key, new_value);
                    }
                    __wrap_iter::<*mut PairStringHandleConst>::inc_2(&raw mut begin);
                }
            }
            ScopeIterator::next(&raw mut (*this).scope_iterator);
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
                if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                    print_f(
                        c"[debug-evaluate] intrinsic %s may cause side effect.\n".as_ptr(),
                        rt::va!((*Runtime::function_for_id(id)).name),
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
            if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                print_f(c"[debug-evaluate] built-in %s may cause side effect.\n".as_ptr(), rt::va!(Builtins::name(id)));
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
        isolate: *mut Isolate,
        info: DirectHandle<SharedFunctionInfo>,
    ) -> SideEffectState {
        if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            print_f(
                c"[debug-evaluate] Checking function %s for side effect.\n".as_ptr(),
                rt::va!(rt::scoped(SharedFunctionInfo::debug_name_c_str(info.arrow().arrow().arrow())).0.get()),
            );
        }
        if SharedFunctionInfo::has_bytecode_array(info.arrow().arrow().arrow()) {
            // Check bytecodes against allowlist.
            let bytecode_array = Handle::<BytecodeArray>::with_object(
                SharedFunctionInfo::get_bytecode_array_isolate(info.arrow().arrow().arrow(), isolate),
                isolate,
            );
            if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                print(bytecode_array.deref().base.base);
            }
            let mut requires_runtime_checks = false;
            {
                rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
                while !BytecodeArrayIterator::done(it) {
                    'next: {
                        let bytecode = BytecodeArrayIterator::current_bytecode(it);
                        if bytecode_has_no_side_effect(bytecode) {
                            break 'next;
                        }
                        if bytecode_requires_runtime_check(bytecode) {
                            requires_runtime_checks = true;
                            break 'next;
                        }
                        if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                            print_f(
                                c"[debug-evaluate] bytecode %s may cause side effect.\n".as_ptr(),
                                rt::va!(Bytecodes::to_string(bytecode)),
                            );
                        }
                        // Did not match allowlist.
                        return SideEffectState::HasSideEffects;
                    }
                    BytecodeArrayIterator::advance(it);
                }
            }
            return if requires_runtime_checks {
                SideEffectState::RequiresRuntimeChecks
            } else {
                SideEffectState::HasNoSideEffect
            };
        } else if SharedFunctionInfo::is_api_function(info.arrow().arrow().arrow()) {
            let code = SharedFunctionInfo::get_code(info.arrow().arrow().arrow(), isolate);
            if Code::is_builtin(code.arrow()) {
                return if Code::builtin_id(code.arrow()) == builtin::HandleApiCallOrConstruct {
                    SideEffectState::HasNoSideEffect
                } else {
                    SideEffectState::HasSideEffects
                };
            }
        } else {
            // Check built-ins against allowlist.
            let builtin: Builtin = if SharedFunctionInfo::has_builtin_id(info.arrow().arrow().arrow()) {
                SharedFunctionInfo::builtin_id(info.arrow().arrow().arrow())
            } else {
                builtin::NoBuiltinId
            };
            if !Builtins::IsBuiltinId(builtin) {
                return SideEffectState::HasSideEffects;
            }
            let state = builtin_get_side_effect_state(builtin);
            return state;
        }
        SideEffectState::HasSideEffects
    }

    pub unsafe fn apply_side_effect_checks(bytecode_array: Handle<BytecodeArray>) {
        {
            rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
            while !BytecodeArrayIterator::done(it) {
                let bytecode = BytecodeArrayIterator::current_bytecode(it);
                if bytecode_requires_runtime_check(bytecode) {
                    BytecodeArrayIterator::apply_debug_break(it);
                }
                BytecodeArrayIterator::advance(it);
            }
        }
    }
}
