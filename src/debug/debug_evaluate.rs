// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-evaluate.cc, src/debug/debug-evaluate.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::{ScriptCompiler, ScriptCompiler_CompilationDetails};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{
    NOT_NATIVES_CODE, NO_PARSE_RESTRICTION, REPLMode, StackFrameId, kNoSourcePosition, language_mode,
    parsing_while_debugging,
};
use crate::src::copies::base::iterator::Reversed_vector_ContextChainElement;
use crate::src::copies::lib::__iterator::reverse_iterator::{op_ne_2722, reverse_iterator_9038};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_29dd, op_eq___wrap_iter_29dd_ref};
use crate::src::copies::lib::__optional::optional::{__optional_storage_base_DebugScriptScope, optional_DebugScriptScope};
use crate::src::copies::lib::__utility::pair::{
    get_0_Handle_String__Handle_Object, get_1_Handle_String__Handle_Object, pair_Handle_String__Handle_Object,
};
use crate::src::copies::lib::__vector::vector::{vector_1435, vector_ContextChainElement};
use crate::src::debug::debug::{Debug, DisableBreak};
use crate::src::debug::debug_block_list::{CalculateScopeBlockList, EnsureLocalsBlockList};
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{EvaluateGlobalMode, evaluate_global_mode};
use crate::src::debug::debug_scope_info::DebugScriptScope;
use crate::src::debug::debug_scopes::{ScopeIterator, scope_iterator_mode};
use crate::src::debug::debug_wasm_objects::GetWasmDebugProxy;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    CommonFrame, CommonFrameWithJSLinkage, DebuggableStackFrameIterator, JavaScriptFrame, JavaScriptStackFrameIterator,
    StackFrame, WasmFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_FixedArray, DirectHandle_JSAny, DirectHandle_JSFunction, DirectHandle_JSObject,
    DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_ScopeInfo, DirectHandle_SharedFunctionInfo, DirectHandle_StringSet, DirectHandle_String_,
    Handle_BytecodeArray, Handle_Context, Handle_JSObject, Handle_Object, Handle_ScopeInfo, Handle_StringSet,
    Handle_String_, direct_handle_ScopeInfo,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140, handle_Context,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_Object, MaybeDirectHandle_ScopeInfo, MaybeDirectHandle_SharedFunctionInfo, MaybeHandle_Object,
};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::objects::casting::{Cast_Context_Object_Tagged, Cast_Script_HeapObject_Tagged, Cast_String__Object_Tagged};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{DebugInfo, DebugInfo_SideEffectState};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::IsNativeContext_Tagged_HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsTdzHole;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Context, Tagged_JSObject};
use crate::src::objects::tagged_impl::Print_1_usize;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::utils::PrintF;

pub unsafe fn GetFunctionInfo(
    isolate: *mut Isolate,
    source: Handle_String_,
    repl_mode: REPLMode,
) -> MaybeDirectHandle_SharedFunctionInfo {
    let mut script_details = ScriptDetails::new_Handle_Object(
        Handle_Object::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        ScriptOriginOptions::new_bool(true, true, false, false),
    );
    script_details.repl_mode = repl_mode;
    let mut compilation_details = ScriptCompiler_CompilationDetails::new();
    Compiler::GetSharedFunctionInfoForScript(
        isolate,
        source,
        &raw const script_details,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
        NOT_NATIVES_CODE,
        &raw mut compilation_details,
    )
}

impl DebugEvaluate {
    pub unsafe fn Global(
        isolate: *mut Isolate,
        source: Handle_String_,
        mode: EvaluateGlobalMode,
        repl_mode: REPLMode,
    ) -> MaybeDirectHandle_Object {
        let mut shared_info = DirectHandle_SharedFunctionInfo::new();
        if !GetFunctionInfo(isolate, source, repl_mode).ToHandle_SharedFunctionInfo(&raw mut shared_info) {
            return MaybeDirectHandle_Object::new();
        }
        let context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
        let function: DirectHandle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                isolate,
                shared_info,
                DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(context),
            );
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
        };
        let _disable_break_scope = rt::scoped(DisableBreak::new(
            Isolate::debug(isolate),
            mode == evaluate_global_mode::kDisableBreaks
                || mode == evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
        ));
        if mode == evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect {
            Debug::StartSideEffectCheckMode(Isolate::debug(isolate));
        }
        // TODO(cbruni, 1244145): Use host-defined options from script context.
        let host_defined_options = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Script::host_defined_options(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(
                        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            isolate,
        );
        let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::CallScript(
            isolate,
            function,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(DirectHandle_JSObject::new_Tagged_JSObject(
                Tagged_JSObject::new_JSGlobalProxy(NativeContext::global_proxy(
                    context.op_arrow().op_arrow().op_arrow(),
                )),
                isolate,
            )),
            DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(host_defined_options),
        ));
        if mode == evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect {
            Debug::StopSideEffectCheckMode(Isolate::debug(isolate));
        }
        result
    }

    pub unsafe fn Local(
        isolate: *mut Isolate,
        frame_id: StackFrameId,
        inlined_jsframe_index: i32,
        source: DirectHandle_String_,
        throw_on_side_effect: bool,
        scope_index: i32,
    ) -> MaybeDirectHandle_Object {
        // Handle the processing of break.
        let _disable_break_scope = rt::scoped(DisableBreak::new(Isolate::debug(isolate), true));
        // Get the frame where the debugging is performed.
        let mut it = rt::room!(DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor_StackFrameId(&raw mut it, isolate, frame_id);
        if DebuggableStackFrameIterator::is_wasm(&raw const it) {
            let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(&raw const it) as *mut StackFrame);
            let outer_info = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                JSFunction::shared(
                    Context::empty_function(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context)
                        .op_arrow(),
                ),
                isolate,
            );
            let context_extension = GetWasmDebugProxy(frame);
            let scope_info = ScopeInfo::CreateForWithScope(
                isolate,
                MaybeDirectHandle_ScopeInfo::new_ScopeInfo(Handle_ScopeInfo::null()),
            );
            let context = DirectHandle_Context::new_Context(Factory::NewWithContext(
                Isolate::factory(isolate),
                DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
                scope_info,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(context_extension),
            ));
            return Self::Evaluate(
                isolate,
                outer_info,
                context,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(context_extension),
                source,
                throw_on_side_effect,
            );
        }
        rt::check!(DebuggableStackFrameIterator::is_javascript(&raw const it), V8_Fatal, c"it.is_javascript()");
        let frame = DebuggableStackFrameIterator::javascript_frame(&raw const it);
        // This is not a lot different than DebugEvaluate::Global, except that
        // variables accessible by the function we are evaluating from are
        // materialized and included on top of the native context. Changes to
        // the materialized object are written back afterwards.
        // Note that the native context is taken from the original context chain,
        // which may not be the current native context of the isolate.
        rt::large!(context_builder, DebugEvaluate_ContextBuilder);
        DebugEvaluate_ContextBuilder::ctor(context_builder, isolate, frame, inlined_jsframe_index, scope_index);
        let _context_builder = rt::guard(context_builder);
        if Isolate::has_exception(isolate) {
            return MaybeDirectHandle_Object::new();
        }
        let context = DebugEvaluate_ContextBuilder::evaluation_context(context_builder);
        if context.is_null() {
            return MaybeDirectHandle_Object::new();
        }
        let receiver = DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalProxy(Context::global_proxy(context.op_arrow().op_arrow().op_arrow())),
            isolate,
        );
        let maybe_result = Self::Evaluate(
            isolate,
            DebugEvaluate_ContextBuilder::outer_info(context_builder),
            context,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(receiver),
            source,
            throw_on_side_effect,
        );
        if !maybe_result.is_null() {
            DebugEvaluate_ContextBuilder::UpdateValues(context_builder);
        }
        maybe_result
    }

    pub unsafe fn WithTopmostArguments(
        isolate: *mut Isolate,
        source: DirectHandle_String_,
    ) -> MaybeDirectHandle_Object {
        // Handle the processing of break.
        let _disable_break_scope = rt::scoped(DisableBreak::new(Isolate::debug(isolate), true));
        let factory = Isolate::factory(isolate);
        let mut it = rt::room!(JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
        // Get context and receiver.
        let this_1 = JavaScriptStackFrameIterator::frame(&raw const it) as *const JavaScriptFrame;
        let native_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
            Tagged_Context::new_NativeContext(Context::native_context(
                Cast_Context_Object_Tagged(JavaScriptFrame::context(this_1), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            )),
            isolate,
        );
        // Materialize arguments as property on an extension object.
        let materialized = DirectHandle_JSObject::new_JSObject(Factory::NewSlowJSObjectWithNullProto(factory));
        let arguments_str = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::arguments_string(
            factory as *mut FactoryBase_Factory,
        ));
        JSObject::SetOwnPropertyIgnoreAttributes(
            materialized,
            DirectHandle_Name::new_String__DirectHandle_String_(arguments_str),
            DirectHandle_Object::new_JSObject(Accessors::FunctionGetArguments(
                JavaScriptStackFrameIterator::frame(&raw const it),
                0,
            )),
            NONE,
        )
        .Check();
        // Materialize receiver.
        let this_2 = JavaScriptStackFrameIterator::frame(&raw const it) as *const CommonFrameWithJSLinkage;
        let this_value =
            DirectHandle_Object::new_Tagged_Object_Isolate_ptr(CommonFrameWithJSLinkage::receiver(this_2), isolate);
        if !IsTdzHole(this_value.op_deref()) {
            let this_str = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::this_string(
                factory as *mut FactoryBase_Factory,
            ));
            JSObject::SetOwnPropertyIgnoreAttributes(
                materialized,
                DirectHandle_Name::new_String__DirectHandle_String_(this_str),
                this_value,
                NONE,
            )
            .Check();
        }
        // Use extension object in a debug-evaluate scope.
        let scope_info = ScopeInfo::CreateForWithScope(
            isolate,
            MaybeDirectHandle_ScopeInfo::new_ScopeInfo(Handle_ScopeInfo::null()),
        );
        ScopeInfo::SetIsDebugEvaluateScope(scope_info.op_arrow().op_arrow().op_arrow());
        let evaluation_context = DirectHandle_Context::new_Context(Factory::NewDebugEvaluateContext(
            factory,
            native_context,
            scope_info,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(materialized),
            DirectHandle_Context::new(),
        ));
        let outer_info = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(Context::empty_function(native_context.op_arrow().op_arrow().op_arrow()).op_arrow()),
            isolate,
        );
        let receiver = DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalProxy(Context::global_proxy(native_context.op_arrow().op_arrow().op_arrow())),
            isolate,
        );
        let throw_on_side_effect: bool = false;
        let maybe_result = Self::Evaluate(
            isolate,
            outer_info,
            evaluation_context,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(receiver),
            source,
            throw_on_side_effect,
        );
        maybe_result
    }

    // Compile and evaluate source for the given context.
    pub unsafe fn Evaluate(
        isolate: *mut Isolate,
        outer_info: DirectHandle_SharedFunctionInfo,
        context: DirectHandle_Context,
        receiver: DirectHandle_Object,
        source: DirectHandle_String_,
        throw_on_side_effect: bool,
    ) -> MaybeDirectHandle_Object {
        let mut eval_fun = DirectHandle_JSFunction::new();
        if !Compiler::GetFunctionFromEval(
            isolate,
            source,
            outer_info,
            context,
            language_mode::kSloppy,
            NO_PARSE_RESTRICTION,
            kNoSourcePosition,
            kNoSourcePosition,
            parsing_while_debugging::kYes,
            false,
        )
        .To_JSFunction(&raw mut eval_fun)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let mut result = Handle_Object::new();
        if throw_on_side_effect {
            Debug::StartSideEffectCheckMode(Isolate::debug(isolate));
        }
        let success: bool = Execution::Call(
            isolate,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(eval_fun),
            receiver,
            Vector_const_DirectHandle_Object::new(),
        )
        .ToHandle_Object(&raw mut result);
        if throw_on_side_effect {
            Debug::StopSideEffectCheckMode(Isolate::debug(isolate));
        }
        if !success {}
        MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(if success {
            MaybeHandle_Object::new_Object(result)
        } else {
            MaybeHandle_Object::new()
        })
    }
}

impl DebugEvaluate_ContextBuilder {
    pub unsafe fn outer_info(this: *const Self) -> DirectHandle_SharedFunctionInfo {
        direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
            JSFunction::shared(FrameInspector::GetFunction(&raw const (*this).frame_inspector_).op_arrow().op_arrow()),
            (*this).isolate_,
        )
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        frame: *mut JavaScriptFrame,
        inlined_jsframe_index: i32,
        scope_index: i32,
    ) {
        (*this).evaluation_context_ = Handle_Context::new();
        (*this).context_chain_ = vector_ContextChainElement::new();
        (*this).isolate_ = isolate;
        FrameInspector::ctor(
            &raw mut (*this).frame_inspector_,
            frame as *mut CommonFrame,
            inlined_jsframe_index,
            isolate,
        );
        ScopeIterator::ctor(&raw mut (*this).scope_iterator_, isolate, &raw mut (*this).frame_inspector_);
        (*this).scope_index_ = scope_index;
        let factory = Isolate::factory(isolate);
        if !ScopeIterator::AdvanceToScopeNumber(&raw mut (*this).scope_iterator_, scope_index) {
            return;
        }
        if ScopeIterator::InInnerScope(&raw const (*this).scope_iterator_) {
            (*this).evaluation_context_ = handle_Context(
                JSFunction::context(
                    FrameInspector::GetFunction(&raw const (*this).frame_inspector_).op_arrow().op_arrow(),
                ),
                isolate,
            );
        } else {
            (*this).evaluation_context_ = ScopeIterator::EvaluationContext(&raw const (*this).scope_iterator_);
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
        //  - The various block lists are calculated by EnsureLocalsBlockList.
        // Context::Lookup has special handling for debug-evaluate contexts:
        //  - Look up in the materialized stack variables.
        //  - Look up in the original context.
        //  - Once we have seen a debug-evaluate context we start to take the
        //    block lists into account before moving up the context chain.
        while ScopeIterator::InInnerScope(&raw const (*this).scope_iterator_) {
            {
                let scope_type = ScopeIterator::Type(&raw const (*this).scope_iterator_);
                if scope_type as i32 == ScopeIterator::ScopeTypeScript as i32 {
                    break;
                }
                let mut context_chain_element = DebugEvaluate_ContextBuilder_ContextChainElement::new();
                let _context_chain_element = rt::guard(&raw mut context_chain_element);
                if scope_type as i32 == ScopeIterator::ScopeTypeLocal as i32
                    || ScopeIterator::DeclaresLocals(&raw const (*this).scope_iterator_, scope_iterator_mode::STACK)
                {
                    context_chain_element.materialized_object =
                        ScopeIterator::ScopeObject(&raw mut (*this).scope_iterator_, scope_iterator_mode::STACK);
                    let keys = DirectHandle_FixedArray::new_FixedArray(
                        KeyAccumulator::GetKeys_Isolate_ptr(
                            (*this).isolate_,
                            DirectHandle_JSReceiver::new_JSObject(context_chain_element.materialized_object),
                            key_collection_mode::kOwnOnly,
                            ENUMERABLE_STRINGS,
                            get_keys_conversion::kConvertToString,
                            false,
                            true,
                        )
                        .ToHandleChecked(),
                    );
                    let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
                    ));
                    vector_1435::reserve(&raw mut context_chain_element.original_values, keys_len as usize);
                    for i in 0..keys_len {
                        let mut key = Handle_String_::new_Tagged_String__Isolate_ptr(
                            Cast_String__Object_Tagged(
                                TaggedArrayBase_FixedArray_Object::get(
                                    keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        let mut it = rt::room!(LookupIterator);
                        {
                            let mut t_1 = rt::room!(PropertyKey);
                            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                                &raw mut it,
                                (*this).isolate_,
                                DirectHandle_JSAny::new_JSObject(context_chain_element.materialized_object),
                                *{
                                    PropertyKey::ctor_String__Handle(&raw mut t_1, (*this).isolate_, key);
                                    &raw mut t_1
                                },
                                LookupIterator::OWN_SKIP_INTERCEPTOR,
                            );
                        }
                        if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
                            continue;
                        }
                        vector_1435::emplace_back_Handle_String__ref_Handle_Object(
                            &raw mut context_chain_element.original_values,
                            &raw mut key,
                            &mut LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
                        );
                    }
                }
                if ScopeIterator::HasContext(&raw const (*this).scope_iterator_) {
                    context_chain_element.wrapped_context =
                        ScopeIterator::CurrentContext(&raw const (*this).scope_iterator_);
                }
                vector_ContextChainElement::push_back(
                    &raw mut (*this).context_chain_,
                    &raw const context_chain_element,
                );
            }
            ScopeIterator::Next(&raw mut (*this).scope_iterator_);
        }
        let mut scope_info: DirectHandle_ScopeInfo =
            if IsNativeContext_Tagged_HeapObject((*this).evaluation_context_.op_deref().base) {
                DirectHandle_ScopeInfo::null()
            } else {
                direct_handle_ScopeInfo(Context::scope_info((*this).evaluation_context_.op_arrow().op_arrow()), isolate)
            };
        let mut first: bool = true;
        let range_1 = Reversed_vector_ContextChainElement(&raw mut (*this).context_chain_);
        let mut begin_1: reverse_iterator_9038 = range_1.begin();
        let end_1: reverse_iterator_9038 = range_1.end();
        while op_ne_2722(begin_1, end_1) {
            {
                let mut element = rt::room!(DebugEvaluate_ContextBuilder_ContextChainElement);
                DebugEvaluate_ContextBuilder_ContextChainElement::ctor(&raw mut element, begin_1.op_deref());
                let _element = rt::guard(&raw mut element);
                scope_info = ScopeInfo::CreateForWithScope(
                    isolate,
                    MaybeDirectHandle_ScopeInfo::new_ScopeInfo_DirectHandle_ScopeInfo(scope_info),
                );
                ScopeInfo::SetIsDebugEvaluateScope(scope_info.op_arrow().op_arrow().op_arrow());
                // In the case where the "paused function scope" is the script scope
                // itself, we don't need (and don't have) a blocklist.
                let paused_scope_is_script_scope: bool = ScopeIterator::Done(&raw const (*this).scope_iterator_)
                    || ScopeIterator::InInnerScope(&raw const (*this).scope_iterator_);
                if first && !paused_scope_is_script_scope {
                    // The DebugEvaluateContext we create for the closure scope is the only
                    // DebugEvaluateContext with a block list. This means we'll retrieve
                    // the existing block list from the paused function scope (calculating
                    // it if needed) and also associate the temporary scope_info we create
                    // here with that blocklist.
                    let block_list = EnsureLocalsBlockList((*this).isolate_, Self::outer_info(this));
                    Isolate::LocalsBlockListCacheSet(
                        (*this).isolate_,
                        scope_info,
                        DirectHandle_ScopeInfo::new(),
                        DirectHandle_StringSet::new_StringSet(block_list),
                    );
                }
                first = false;
                (*this).evaluation_context_ = Factory::NewDebugEvaluateContext(
                    factory,
                    DirectHandle_Context::new_Context((*this).evaluation_context_),
                    scope_info,
                    DirectHandle_JSReceiver::new_JSObject(element.materialized_object),
                    DirectHandle_Context::new_Context(element.wrapped_context),
                );
            }
            reverse_iterator_9038::op_inc(&raw mut begin_1);
        }
        let mut target_scope = ScopeIterator::CurrentDebugScope(&raw const (*this).scope_iterator_);
        let target_scope_is_contextless: bool =
            __optional_storage_base_DebugScriptScope::has_value(&raw const target_scope.base.base.base.base.base)
                && !DebugScriptScope::needs_context(optional_DebugScriptScope::op_arrow(&raw mut target_scope));
        if vector_ContextChainElement::empty(&raw const (*this).context_chain_)
            && (!IsNativeContext_Tagged_HeapObject((*this).evaluation_context_.op_deref().base)
                || target_scope_is_contextless)
        {
            // When evaluating in an outer scope (!InInnerScope()), context_chain_ is
            // empty. We must still wrap evaluation_context_ in a DebugEvaluateContext
            // so that Context::Lookup sets has_seen_debug_evaluate_context = true and
            // consults the blocklist stored in LocalsBlockListCache on outer contexts.
            // If the target outer scope does not have its own runtime Context, we also
            // calculate its [S_eval, K) blocklist on the fly and attach it to the
            // synthetic scope_info. This is also required if the closest outer
            // context is the native context.
            EnsureLocalsBlockList((*this).isolate_, Self::outer_info(this));
            scope_info = ScopeInfo::CreateForWithScope(
                isolate,
                MaybeDirectHandle_ScopeInfo::new_ScopeInfo_DirectHandle_ScopeInfo(scope_info),
            );
            ScopeInfo::SetIsDebugEvaluateScope(scope_info.op_arrow().op_arrow().op_arrow());
            if target_scope_is_contextless {
                let block_list = CalculateScopeBlockList(
                    (*this).isolate_,
                    *optional_DebugScriptScope::op_deref(&raw mut target_scope),
                );
                Isolate::LocalsBlockListCacheSet(
                    (*this).isolate_,
                    scope_info,
                    DirectHandle_ScopeInfo::new(),
                    DirectHandle_StringSet::new_StringSet(block_list),
                );
            }
            (*this).evaluation_context_ = Factory::NewDebugEvaluateContext(
                factory,
                DirectHandle_Context::new_Context((*this).evaluation_context_),
                scope_info,
                DirectHandle_JSReceiver::new(),
                DirectHandle_Context::new(),
            );
        }
    }

    pub unsafe fn UpdateValues(this: *mut Self) {
        ScopeIterator::Restart(&raw mut (*this).scope_iterator_);
        ScopeIterator::AdvanceToScopeNumber(&raw mut (*this).scope_iterator_, (*this).scope_index_);
        for element in rt::each(
            vector_ContextChainElement::begin(&raw mut (*this).context_chain_).__i_,
            vector_ContextChainElement::end(&raw mut (*this).context_chain_).__i_,
        ) {
            if !(*element).materialized_object.base.is_null() {
                let mut begin_2 = vector_1435::begin(&raw mut (*element).original_values);
                let end_2 = vector_1435::end(&raw mut (*element).original_values);
                while !op_eq___wrap_iter_29dd_ref(begin_2, end_2) {
                    'next: {
                        let parts: *const pair_Handle_String__Handle_Object = begin_2.op_deref();
                        let key: *const Handle_String_ = get_0_Handle_String__Handle_Object(parts);
                        let original_value: *const Handle_Object = get_1_Handle_String__Handle_Object(parts);
                        let mut it = rt::room!(LookupIterator);
                        {
                            let mut t_1 = rt::room!(PropertyKey);
                            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                                &raw mut it,
                                (*this).isolate_,
                                DirectHandle_JSAny::new_JSObject((*element).materialized_object),
                                *{
                                    PropertyKey::ctor_String__Handle(&raw mut t_1, (*this).isolate_, *key);
                                    &raw mut t_1
                                },
                                LookupIterator::OWN_SKIP_INTERCEPTOR,
                            );
                        }
                        if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
                            break 'next;
                        }
                        let new_value = DirectHandle_Object::new_Object(LookupIterator::GetDataValue(
                            &raw const it,
                            AllowAllocation::new(true),
                        ));
                        if Object::SameValue(new_value.op_deref(), (*original_value).op_deref()) {
                            break 'next;
                        }
                        ScopeIterator::SetVariableValue(&raw mut (*this).scope_iterator_, *key, new_value);
                    }
                    __wrap_iter_29dd::op_inc(&raw mut begin_2);
                }
            }
            ScopeIterator::Next(&raw mut (*this).scope_iterator_);
        }
    }
}

impl DebugEvaluate {
    // static
    pub unsafe fn IsSideEffectFreeIntrinsic(id: Runtime_FunctionId) -> bool {
        match id {
            Runtime::kNumberToStringSlow
            | Runtime::kToBigInt
            | Runtime::kToLength
            | Runtime::kToNumber
            | Runtime::kToObject
            | Runtime::kToString
            | Runtime::kIsArray
            | Runtime::kIsJSProxy
            | Runtime::kIsJSReceiver
            | Runtime::kIsSmi
            | Runtime::kLoadLookupSlotForCall
            | Runtime::kGetPrivateMember
            | Runtime::kGetProperty
            | Runtime::kHasPrivateMember
            | Runtime::kArraySpeciesConstructor
            | Runtime::kHasFastPackedElements
            | Runtime::kNewArray
            | Runtime::kNormalizeElements
            | Runtime::kTypedArrayGetBuffer
            | Runtime::kNewTypeError
            | Runtime::kReThrow
            | Runtime::kThrowCalledNonCallable
            | Runtime::kThrowInvalidStringLength
            | Runtime::kThrowIteratorError
            | Runtime::kThrowIteratorResultNotAnObject
            | Runtime::kThrowPatternAssignmentNonCoercible
            | Runtime::kThrowReferenceError
            | Runtime::kThrowSymbolIteratorInvalid
            | Runtime::kStringReplaceOneCharWithString
            | Runtime::kStringSubstring
            | Runtime::kStringToNumber
            | Runtime::kBigIntEqualToBigInt
            | Runtime::kBigIntToNumber
            | Runtime::kCreateArrayLiteral
            | Runtime::kCreateObjectLiteral
            | Runtime::kCreateRegExpLiteral
            | Runtime::kDefineClass
            | Runtime::kAllocateInYoungGeneration
            | Runtime::kAllocateInOldGeneration
            | Runtime::kArrayIncludes_Slow
            | Runtime::kArrayIndexOf
            | Runtime::kArrayIsArray
            | Runtime::kGetFunctionName
            | Runtime::kGlobalPrint
            | Runtime::kHasProperty
            | Runtime::kObjectCreate
            | Runtime::kObjectEntries
            | Runtime::kObjectEntriesSkipFastPath
            | Runtime::kObjectHasOwnProperty
            | Runtime::kObjectKeys
            | Runtime::kObjectValues
            | Runtime::kObjectValuesSkipFastPath
            | Runtime::kObjectGetOwnPropertyNames
            | Runtime::kObjectGetOwnPropertyNamesTryFast
            | Runtime::kObjectIsExtensible
            | Runtime::kRegExpInitializeAndCompile
            | Runtime::kStackGuard
            | Runtime::kHandleNoHeapWritesInterrupts
            | Runtime::kStringAdd
            | Runtime::kStringCharCodeAt
            | Runtime::kStringEqual
            | Runtime::kStringParseFloat
            | Runtime::kStringParseInt
            | Runtime::kSymbolDescriptiveString
            | Runtime::kThrowRangeError
            | Runtime::kThrowTypeError
            | Runtime::kToName
            | Runtime::kTransitionElementsKind
            | Runtime::kCall
            | Runtime::kCompleteInobjectSlackTrackingForMap
            | Runtime::kHasInPrototypeChain
            | Runtime::kIncrementUseCounter
            | Runtime::kMaxSmi
            | Runtime::kNewObject
            | Runtime::kStringMaxLength
            | Runtime::kStringToArray
            | Runtime::kAsyncFunctionEnter
            | Runtime::kAsyncFunctionResolve
            | Runtime::kGetOptimizationStatus
            | Runtime::kOptimizeFunctionOnNextCall
            | Runtime::kOptimizeOsr
            | Runtime::kInlineAsyncFunctionEnter
            | Runtime::kInlineAsyncFunctionResolve => true,
            _ => {
                if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                    PrintF(
                        c"[debug-evaluate] intrinsic %s may cause side effect.\n".as_ptr(),
                        rt::va!((*Runtime::FunctionForId(id)).name),
                    );
                }
                false
            }
        }
    }
}

pub unsafe fn BytecodeHasNoSideEffect(bytecode: Bytecode) -> bool {
    if Bytecodes::IsWithoutExternalSideEffects(bytecode) {
        return true;
    }
    if Bytecodes::IsCallOrConstruct(bytecode) {
        return true;
    }
    if Bytecodes::IsJumpIfToBoolean(bytecode) {
        return true;
    }
    if Bytecodes::IsPrefixScalingBytecode(bytecode) {
        return true;
    }
    match bytecode {
        bytecode::kLdaLookupSlot
        | bytecode::kLdaGlobal
        | bytecode::kGetNamedProperty
        | bytecode::kGetKeyedProperty
        | bytecode::kLdaGlobalInsideTypeof
        | bytecode::kLdaLookupSlotInsideTypeof
        | bytecode::kGetIterator
        | bytecode::kArrayDestructure
        | bytecode::kAdd
        | bytecode::kAddSmi
        | bytecode::kSub
        | bytecode::kSubSmi
        | bytecode::kMul
        | bytecode::kMulSmi
        | bytecode::kDiv
        | bytecode::kDivSmi
        | bytecode::kMod
        | bytecode::kModSmi
        | bytecode::kExp
        | bytecode::kExpSmi
        | bytecode::kNegate
        | bytecode::kBitwiseAnd
        | bytecode::kBitwiseAndSmi
        | bytecode::kBitwiseNot
        | bytecode::kBitwiseOr
        | bytecode::kBitwiseOrSmi
        | bytecode::kBitwiseXor
        | bytecode::kBitwiseXorSmi
        | bytecode::kShiftLeft
        | bytecode::kShiftLeftSmi
        | bytecode::kShiftRight
        | bytecode::kShiftRightSmi
        | bytecode::kShiftRightLogical
        | bytecode::kShiftRightLogicalSmi
        | bytecode::kInc
        | bytecode::kDec
        | bytecode::kLogicalNot
        | bytecode::kToBooleanLogicalNot
        | bytecode::kTypeOf
        | bytecode::kCreateBlockContext
        | bytecode::kCreateCatchContext
        | bytecode::kCreateFunctionContext
        | bytecode::kCreateFunctionContextWithCells
        | bytecode::kCreateEvalContext
        | bytecode::kCreateWithContext
        | bytecode::kCreateArrayLiteral
        | bytecode::kCreateEmptyArrayLiteral
        | bytecode::kCreateArrayFromIterable
        | bytecode::kCreateObjectLiteral
        | bytecode::kCreateEmptyObjectLiteral
        | bytecode::kCreateRegExpLiteral
        | bytecode::kCreateClosure
        | bytecode::kCreateUnmappedArguments
        | bytecode::kCreateRestParameter
        | bytecode::kTestEqual
        | bytecode::kTestEqualStrict
        | bytecode::kTestLessThan
        | bytecode::kTestLessThanOrEqual
        | bytecode::kTestGreaterThan
        | bytecode::kTestGreaterThanOrEqual
        | bytecode::kTestInstanceOf
        | bytecode::kTestIn
        | bytecode::kTestReferenceEqual
        | bytecode::kTestUndetectable
        | bytecode::kTestTypeOf
        | bytecode::kTestUndefined
        | bytecode::kTestNull
        | bytecode::kToObject
        | bytecode::kToName
        | bytecode::kToNumber
        | bytecode::kToNumeric
        | bytecode::kToString
        | bytecode::kToBoolean
        | bytecode::kIncBlockCounter
        | bytecode::kForInEnumerate
        | bytecode::kForInPrepare
        | bytecode::kForInNext
        | bytecode::kForInStep
        | bytecode::kJumpLoop
        | bytecode::kThrow
        | bytecode::kReThrow
        | bytecode::kThrowReferenceErrorIfTdzHole
        | bytecode::kThrowSuperNotCalledIfTdzHole
        | bytecode::kThrowSuperAlreadyCalledIfNotTdzHole
        | bytecode::kIllegal
        | bytecode::kCallJSRuntime
        | bytecode::kReturn
        | bytecode::kSetPendingMessage => true,
        _ => false,
    }
}

pub unsafe fn BuiltinGetSideEffectState(id: Builtin) -> DebugInfo_SideEffectState {
    match id {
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
        | builtin::GetContinuationPreservedEmbedderData => DebugInfo::kHasNoSideEffect,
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
        | builtin::RelativeTimeFormatSupportedLocalesOf => DebugInfo::kHasNoSideEffect,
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
        | builtin::RegExpPrototypeSearch => DebugInfo::kRequiresRuntimeChecks,
        builtin::DebugPrintWord32
        | builtin::DebugPrintWord64
        | builtin::DebugPrintFloat32
        | builtin::DebugPrintFloat64
        | builtin::DebugPrintObject => DebugInfo::kHasNoSideEffect,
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
        | builtin::DatePrototypeToTemporalInstant => DebugInfo::kHasNoSideEffect,
        _ => {
            if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                PrintF(c"[debug-evaluate] built-in %s may cause side effect.\n".as_ptr(), rt::va!(Builtins::name(id)));
            }
            DebugInfo::kHasSideEffects
        }
    }
}

pub unsafe fn BytecodeRequiresRuntimeCheck(bytecode: Bytecode) -> bool {
    match bytecode {
        bytecode::kSetNamedProperty
        | bytecode::kDefineNamedOwnProperty
        | bytecode::kDefineNamedOwnPropertyInLiteral
        | bytecode::kSetKeyedProperty
        | bytecode::kStaInArrayLiteral
        | bytecode::kDefineKeyedOwnPropertyInLiteral
        | bytecode::kStaCurrentContextSlotNoCell
        | bytecode::kForOfNext => true,
        _ => Bytecodes::IsCallRuntime(bytecode),
    }
}

impl DebugEvaluate {
    // static
    pub unsafe fn FunctionGetSideEffectState(
        isolate: *mut Isolate,
        info: DirectHandle_SharedFunctionInfo,
    ) -> DebugInfo_SideEffectState {
        if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            PrintF(
                c"[debug-evaluate] Checking function %s for side effect.\n".as_ptr(),
                rt::va!(rt::scoped(SharedFunctionInfo::DebugNameCStr(info.op_arrow().op_arrow().op_arrow())).0.get()),
            );
        }
        if SharedFunctionInfo::HasBytecodeArray(info.op_arrow().op_arrow().op_arrow()) {
            // Check bytecodes against allowlist.
            let bytecode_array = Handle_BytecodeArray::new_Tagged_BytecodeArray_Isolate_ptr(
                SharedFunctionInfo::GetBytecodeArray_Isolate(info.op_arrow().op_arrow().op_arrow(), isolate),
                isolate,
            );
            if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                Print_1_usize(bytecode_array.op_deref().base.base);
            }
            let mut requires_runtime_checks: bool = false;
            {
                let mut it = rt::room!(BytecodeArrayIterator);
                BytecodeArrayIterator::ctor(&raw mut it, bytecode_array, 0);
                let _it = rt::guard(&raw mut it);
                while !BytecodeArrayIterator::done(&raw const it) {
                    'next: {
                        let bytecode = BytecodeArrayIterator::current_bytecode(&raw const it);
                        if BytecodeHasNoSideEffect(bytecode) {
                            break 'next;
                        }
                        if BytecodeRequiresRuntimeCheck(bytecode) {
                            requires_runtime_checks = true;
                            break 'next;
                        }
                        if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                            PrintF(
                                c"[debug-evaluate] bytecode %s may cause side effect.\n".as_ptr(),
                                rt::va!(Bytecodes::ToString(bytecode)),
                            );
                        }
                        // Did not match allowlist.
                        return DebugInfo::kHasSideEffects;
                    }
                    BytecodeArrayIterator::Advance(&raw mut it);
                }
            }
            return if requires_runtime_checks {
                DebugInfo::kRequiresRuntimeChecks
            } else {
                DebugInfo::kHasNoSideEffect
            };
        } else if SharedFunctionInfo::IsApiFunction(info.op_arrow().op_arrow().op_arrow()) {
            let code = SharedFunctionInfo::GetCode(info.op_arrow().op_arrow().op_arrow(), isolate);
            if Code::is_builtin(code.op_arrow()) {
                return if Code::builtin_id(code.op_arrow()) == builtin::HandleApiCallOrConstruct {
                    DebugInfo::kHasNoSideEffect
                } else {
                    DebugInfo::kHasSideEffects
                };
            }
        } else {
            // Check built-ins against allowlist.
            let builtin: Builtin = if SharedFunctionInfo::HasBuiltinId(info.op_arrow().op_arrow().op_arrow()) {
                SharedFunctionInfo::builtin_id(info.op_arrow().op_arrow().op_arrow())
            } else {
                builtin::NoBuiltinId
            };
            if !Builtins::IsBuiltinId_Builtin(builtin) {
                return DebugInfo::kHasSideEffects;
            }
            let state = BuiltinGetSideEffectState(builtin);
            return state;
        }
        DebugInfo::kHasSideEffects
    }

    // static
    pub unsafe fn ApplySideEffectChecks(bytecode_array: Handle_BytecodeArray) {
        {
            let mut it = rt::room!(BytecodeArrayIterator);
            BytecodeArrayIterator::ctor(&raw mut it, bytecode_array, 0);
            let _it = rt::guard(&raw mut it);
            while !BytecodeArrayIterator::done(&raw const it) {
                let bytecode = BytecodeArrayIterator::current_bytecode(&raw const it);
                if BytecodeRequiresRuntimeCheck(bytecode) {
                    BytecodeArrayIterator::ApplyDebugBreak(&raw mut it);
                }
                BytecodeArrayIterator::Advance(&raw mut it);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugEvaluate {
    pub _empty: u8,
}

// This class builds a context chain for evaluation of expressions
// in debugger.
// The scope chain leading up to a breakpoint where evaluation occurs
// looks like:
// - [a mix of with, catch and block scopes]
//    - [function stack + context]
//      - [outer context]
// The builder materializes all stack variables into properties of objects;
// the expression is then evaluated as if it is inside a series of 'with'
// statements using those objects. To this end, the builder builds a new
// context chain, based on a scope chain:
//   - every With and Catch scope begets a cloned context
//   - Block scope begets one or two contexts:
//       - if a block has context-allocated variables, its context is cloned
//       - stack locals are materialized as a With context
//   - Local scope begets a With context for materialized locals, chained to
//     original function context. Original function context is the end of
//     the chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugEvaluate_ContextBuilder {
    pub evaluation_context_: Handle_Context,
    pub context_chain_: vector_ContextChainElement,
    pub isolate_: *mut Isolate,
    pub frame_inspector_: FrameInspector,
    pub scope_iterator_: ScopeIterator,
    pub scope_index_: i32,
}

impl rt::Destroy for DebugEvaluate_ContextBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugEvaluate_ContextBuilder) { DebugEvaluate_ContextBuilder::dtor(this) }
}

impl DebugEvaluate_ContextBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScopeIterator::dtor(&raw mut (*this).scope_iterator_);
        FrameInspector::dtor(&raw mut (*this).frame_inspector_);
        vector_ContextChainElement::dtor(&raw mut (*this).context_chain_);
    }

    #[inline]
    pub unsafe fn evaluation_context(this: *const Self) -> DirectHandle_Context {
        DirectHandle_Context::new_Context((*this).evaluation_context_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugEvaluate_ContextBuilder_ContextChainElement {
    pub wrapped_context: Handle_Context,
    pub materialized_object: Handle_JSObject,
    pub blocklist: Handle_StringSet,
    pub original_values: vector_1435,
}

impl rt::Destroy for DebugEvaluate_ContextBuilder_ContextChainElement {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugEvaluate_ContextBuilder_ContextChainElement) {
        DebugEvaluate_ContextBuilder_ContextChainElement::dtor(this)
    }
}

impl DebugEvaluate_ContextBuilder_ContextChainElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            wrapped_context: Handle_Context::new(),
            materialized_object: Handle_JSObject::new(),
            blocklist: Handle_StringSet::new(),
            original_values: vector_1435::new(),
        }
    }

    #[inline]
    pub unsafe fn new_ContextChainElement_ref(p1: *mut Self) -> Self {
        Self {
            wrapped_context: (*p1).wrapped_context,
            materialized_object: (*p1).materialized_object,
            blocklist: (*p1).blocklist,
            original_values: vector_1435::new_vector_1435_ref(&raw mut (*p1).original_values),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).wrapped_context = (*p1).wrapped_context;
        (*this).materialized_object = (*p1).materialized_object;
        (*this).blocklist = (*p1).blocklist;
        vector_1435::ctor(&raw mut (*this).original_values, &raw const (*p1).original_values);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_1435::dtor(&raw mut (*this).original_values); }
}
