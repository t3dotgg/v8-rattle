// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-in-js-inlining-reducer-inl.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::is64;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, shl, shl_2};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_3, check_eq_4, check_implies, check_le, unreachable, v8_fatal};
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::{FunctionSig, Signature};
use crate::src::codegen::source_position::{NOT_INLINED_STATIC, SourcePosition};
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::frame_states::{
    FrameStateFunctionInfo, FrameStateInfo, FrameStateType, JSToWasmFrameStateFunctionInfo, OutputFrameStateCombine,
};
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_inlining::JSInliner;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer, AssemblerWasmInJSInliningReducer,
    EmitProjectionReducer, GetSourcePositionFor, GraphEmitter, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, ReduceInputGraphCall};
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataBuilder;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, AnyFrameState, CallTarget, ConstOrV, EagerFrameState, Float32, Float64, LazyFrameState, OpIndex, OptionalV, V,
    Word32, Word64,
};
use crate::src::compiler::turboshaft::operations::{
    ArraySetOpKind, CallOp, OpEffects, Operation, OperationT, ProcessWasmArgumentOp, StructSetOpKind,
    SupportedOperations, TSCallDescriptor,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmBodyInliningResult, WasmInlinedFunctionData, WasmWrapperTSGraphBuilder,
};
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::wasm_compiler_definitions::{
    CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig, get_exactness, get_trap_id_for_trap,
};
use crate::src::copies::base::logging::{cmp_eq_impl_u32, cmp_eq_impl_wasm_module};
use crate::src::copies::lib::ostream::{endl, shl_string_2, shl_wasm_module};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::{MaybeObject, Union, Union3};
use crate::src::roots::roots::RootIndex;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::decoder::{Decoder, NoValidationTag};
use crate::src::wasm::function_body_decoder::{FunctionBody, LoadTransformationKind};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, BinOp, BranchTableImmediate, CallFunctionImmediate, CallIndirectImmediate, CatchCase,
    ContIndexImmediate, ControlBase, DecodingMode, FieldImmediate, GlobalIndexImmediate, HandlerCase, IndexImmediate,
    MemoryAccessImmediate, MemoryCopyImmediate, MemoryIndexImmediate, MemoryInitImmediate, MemoryOrderImmediate,
    NewWithArgs, NewWithArgsIndependentHeapType, NewWithArgsMutrtcvoid, Simd128Immediate, SimdLaneImmediate,
    StringConstImmediate, StructIndexImmediate, TableCopyImmediate, TableIndexImmediate, TableInitImmediate,
    TagIndexImmediate, Trap, UnOp, ValueBaseNoValidationTag, WasmDecoder, WasmFullDecoderAssembler,
};
use crate::src::wasm::turboshaft_graph_interface::{
    array_index_immediate_to_write_barrier, field_immediate_to_write_barrier,
};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, HeapType, IndependentHeapType, LoadType, ModuleTypeIndex, Nullability, StoreType,
    ValueType,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_linkage::WASM_INSTANCE_DATA_PARAMETER_INDEX;
use crate::src::wasm::wasm_module::{WasmFunction, WasmGlobal, WasmModule};
use crate::src::wasm::wasm_objects::{WasmArray, WasmCustomMap, WasmFuncRef, WasmNull, WasmStruct, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{
    EXPR_ANY_CONVERT_EXTERN, EXPR_EXTERN_CONVERT_ANY, EXPR_F32_ABS, EXPR_F32_ADD, EXPR_F32_CEIL, EXPR_F32_CONVERT_F64,
    EXPR_F32_COPY_SIGN, EXPR_F32_DIV, EXPR_F32_EQ, EXPR_F32_FLOOR, EXPR_F32_GE, EXPR_F32_GT, EXPR_F32_LE, EXPR_F32_LT,
    EXPR_F32_MAX, EXPR_F32_MIN, EXPR_F32_MUL, EXPR_F32_NE, EXPR_F32_NEAREST_INT, EXPR_F32_NEG,
    EXPR_F32_REINTERPRET_I32, EXPR_F32_SQRT, EXPR_F32_SUB, EXPR_F32_S_CONVERT_I32, EXPR_F32_S_CONVERT_I64,
    EXPR_F32_TRUNC, EXPR_F32_U_CONVERT_I32, EXPR_F32_U_CONVERT_I64, EXPR_F64_ABS, EXPR_F64_ADD, EXPR_F64_CEIL,
    EXPR_F64_CONVERT_F32, EXPR_F64_COPY_SIGN, EXPR_F64_DIV, EXPR_F64_EQ, EXPR_F64_FLOOR, EXPR_F64_GE, EXPR_F64_GT,
    EXPR_F64_LE, EXPR_F64_LT, EXPR_F64_MAX, EXPR_F64_MIN, EXPR_F64_MUL, EXPR_F64_NE, EXPR_F64_NEAREST_INT,
    EXPR_F64_NEG, EXPR_F64_REINTERPRET_I64, EXPR_F64_SQRT, EXPR_F64_SUB, EXPR_F64_S_CONVERT_I32,
    EXPR_F64_S_CONVERT_I64, EXPR_F64_TRUNC, EXPR_F64_U_CONVERT_I32, EXPR_F64_U_CONVERT_I64, EXPR_I32_ADD, EXPR_I32_AND,
    EXPR_I32_CLZ, EXPR_I32_CONVERT_I64, EXPR_I32_CTZ, EXPR_I32_DIV_S, EXPR_I32_DIV_U, EXPR_I32_EQ, EXPR_I32_EQZ,
    EXPR_I32_GE_S, EXPR_I32_GE_U, EXPR_I32_GT_S, EXPR_I32_GT_U, EXPR_I32_IOR, EXPR_I32_LE_S, EXPR_I32_LE_U,
    EXPR_I32_LT_S, EXPR_I32_LT_U, EXPR_I32_MUL, EXPR_I32_NE, EXPR_I32_POPCNT, EXPR_I32_REINTERPRET_F32, EXPR_I32_REM_S,
    EXPR_I32_REM_U, EXPR_I32_ROL, EXPR_I32_ROR, EXPR_I32_SHL, EXPR_I32_SHR_S, EXPR_I32_SHR_U, EXPR_I32_SUB,
    EXPR_I32_S_CONVERT_F32, EXPR_I32_S_CONVERT_F64, EXPR_I32_S_CONVERT_SAT_F32, EXPR_I32_S_CONVERT_SAT_F64,
    EXPR_I32_S_EXTEND_I16, EXPR_I32_S_EXTEND_I8, EXPR_I32_U_CONVERT_F32, EXPR_I32_U_CONVERT_F64,
    EXPR_I32_U_CONVERT_SAT_F32, EXPR_I32_U_CONVERT_SAT_F64, EXPR_I32_XOR, EXPR_I64_ADD, EXPR_I64_AND, EXPR_I64_CLZ,
    EXPR_I64_CTZ, EXPR_I64_DIV_S, EXPR_I64_DIV_U, EXPR_I64_EQ, EXPR_I64_EQZ, EXPR_I64_GE_S, EXPR_I64_GE_U,
    EXPR_I64_GT_S, EXPR_I64_GT_U, EXPR_I64_IOR, EXPR_I64_LE_S, EXPR_I64_LE_U, EXPR_I64_LT_S, EXPR_I64_LT_U,
    EXPR_I64_MUL, EXPR_I64_NE, EXPR_I64_POPCNT, EXPR_I64_REINTERPRET_F64, EXPR_I64_REM_S, EXPR_I64_REM_U, EXPR_I64_ROL,
    EXPR_I64_ROR, EXPR_I64_SHL, EXPR_I64_SHR_S, EXPR_I64_SHR_U, EXPR_I64_SUB, EXPR_I64_S_CONVERT_F32,
    EXPR_I64_S_CONVERT_F64, EXPR_I64_S_CONVERT_I32, EXPR_I64_S_CONVERT_SAT_F32, EXPR_I64_S_CONVERT_SAT_F64,
    EXPR_I64_S_EXTEND_I16, EXPR_I64_S_EXTEND_I32, EXPR_I64_S_EXTEND_I8, EXPR_I64_U_CONVERT_F32, EXPR_I64_U_CONVERT_F64,
    EXPR_I64_U_CONVERT_I32, EXPR_I64_U_CONVERT_SAT_F32, EXPR_I64_U_CONVERT_SAT_F64, EXPR_I64_XOR, EXPR_REF_AS_NON_NULL,
    EXPR_REF_EQ, EXPR_REF_IS_NULL, TrapReason, WasmOpcode,
};
use crate::src::wasm::wasm_result::WasmError;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInJSInliningReducer {
    pub base: SimplifiedOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
    >,
    /// Caller frame state set by REDUCE_INPUT_GRAPH(Call), consumed by the
    /// immediately following REDUCE(Call) within the same ReduceInputGraphCall
    /// invocation (crbug.com/493307329).
    pub pending_caller_frame_state: OptionalV<EagerFrameState>,
    pub current_wasm_source_position: SourcePosition,
}

impl WasmInJSInliningReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
        >::construct::<AssemblerWasmInJSInliningReducer, List1, (), (), ()>(
            this as *mut SimplifiedOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            >,
        );
        (*this).pending_caller_frame_state = OptionalV::<EagerFrameState>::new();
        (*this).current_wasm_source_position = SourcePosition::unknown();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
        >::destroy(
            this as *mut SimplifiedOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmInJSInliningReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmInJSInliningReducer
    }

    /// Strip ProcessWasmArgumentOp, returning just the unwrapped value so the op
    /// never survives to the instruction selector. The eager frame state is
    /// recovered by REDUCE_INPUT_GRAPH(Call) which has direct access to the input
    /// graph CallOp and its arguments.
    #[inline]
    pub unsafe fn reduce_process_wasm_argument(
        this: *mut Self,
        value: V<Object>,
        frame_state: V<EagerFrameState>,
    ) -> V<Object> {
        // TODO(493307329): It would be cleaner to let the ProcessWasmArgument
        // actually perform the argument conversion, and get rid of the weird logic
        // in REDUCE_INPUT_GRAPH(Call). The ProcessWasmArgument should lower to the
        // actual argument conversion (the from_js() logic) and then the reducer for
        // the call wouldn't do the argument conversion, but only the result
        // conversion.
        value
    }

    /// Intercept the input-graph CallOp to find ProcessWasmArgumentOp arguments
    /// and extract the caller frame state (crbug.com/493307329). This runs before
    /// inputs are mapped, so we can inspect the input graph directly.
    /// The stash is consumed by REDUCE(Call) within the same invocation chain,
    /// so no interleaving or multi-call confusion is possible.
    #[inline]
    pub unsafe fn reduce_input_graph_call(this: *mut Self, ig_index: OpIndex, op: *const CallOp) -> OpIndex {
        if !(*(*op).descriptor).js_wasm_call_parameters.is_null() {
            let range = CallOp::arguments(op);
            for arg in rt::values(range.begin(), range.end()) {
                if Operation::is::<{ OperationT::<ProcessWasmArgumentOp>::OPCODE as u8 }>(Graph::get(
                    AssemblerWasmInJSInliningReducer::input_graph(Self::asm(this)),
                    arg,
                )) {
                    (*this).pending_caller_frame_state =
                        OptionalV::<EagerFrameState>::from_v(GraphVisitor::<Self>::map_to_new_graph_v::<
                            EagerFrameState,
                            false,
                            AssemblerWasmInJSInliningReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ProcessWasmArgumentOp::frame_state(Operation::cast::<ProcessWasmArgumentOp>(Graph::get(
                                AssemblerWasmInJSInliningReducer::input_graph(Self::asm(this)),
                                arg,
                            ))),
                            -1,
                        ));
                    break;
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_input_graph_call(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_call(
        this: *mut Self,
        callee: V<CallTarget>,
        frame_state: OptionalV<LazyFrameState>,
        arguments: ConstVector<OpIndex>,
        descriptor: *const TSCallDescriptor,
        effects: OpEffects,
    ) -> V<Any> {
        // Consume the caller frame state stashed by REDUCE_INPUT_GRAPH(Call).
        let caller_frame_state = (*this).pending_caller_frame_state;
        (*this).pending_caller_frame_state = OptionalV::<EagerFrameState>::new();
        if !(*descriptor).js_wasm_call_parameters.is_null() {
            // The only way we attach this metadata is in the Turbolev frontend when
            // JS-to-Wasm wrapper inlining is enabled.
            check_3!(V8_FLAGS.turbolev, c"v8_flags.turbolev");
            check_3!(V8_FLAGS.wasm_in_js_inlining_wrapper, c"v8_flags.wasm_in_js_inlining_wrapper");
            // We need a `FrameState` for building correct stack traces when inlining
            // potentially trapping Wasm operations.
            check!(frame_state.base.has_value(), c"frame_state.has_value()");
            let native_module = JSWasmCallParameters::native_module((*descriptor).js_wasm_call_parameters);
            let module = NativeModule::module(native_module);
            // The `WasmModule` on the `PipelineData` (set by the Turbolev frontend)
            // and the one from the `NativeModule` should be the same.
            let _cmp = cmp_eq_impl_wasm_module(
                PipelineData::wasm_module(AssemblerWasmInJSInliningReducer::data(Self::asm(this))),
                module,
            );
            rt::check!(_cmp, v8_fatal, c"Asm(). data()->wasm_module() == module");
            let func_idx = JSWasmCallParameters::function_index((*descriptor).js_wasm_call_parameters) as u32;
            let js_context = V::<Context>::cast_op_index(*arguments.index(arguments.size().wrapping_sub(1)));
            // Prepare data for the Wasm-in-JS body inlining, if enabled.
            let mut inlined_function_data = optional::<WasmInlinedFunctionData>::new();
            if V8_FLAGS.wasm_in_js_inlining_body.to_bool() {
                let origin = AssemblerWasmInJSInliningReducer::current_operation_origin(Self::asm(this));
                check!(origin.base.valid(), c"origin.valid()");
                let call_pos = *GrowingOpIndexSidetable::<SourcePosition>::index(
                    Graph::source_positions(AssemblerWasmInJSInliningReducer::input_graph(Self::asm(this))),
                    origin.base,
                );
                check!(call_pos.is_known(), c"call_pos.IsKnown()");
                let wasm_inlined_frame_state = Self::create_wasm_inlined_into_js_frame_state(
                    this,
                    js_context,
                    frame_state.value(),
                    JSWasmCallParameters::shared_fct_info((*descriptor).js_wasm_call_parameters),
                );
                optional::<WasmInlinedFunctionData>::assign_v_3(
                    &raw mut inlined_function_data,
                    &mut WasmInlinedFunctionData {
                        native_module,
                        function_index: func_idx,
                        js_caller_frame_state: wasm_inlined_frame_state,
                        shared_fct_info: SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(
                            (*descriptor).js_wasm_call_parameters,
                        )),
                        call_pos,
                    },
                );
            }
            // The JS-to-Wasm wrapper is always inlined at this point, because the
            // bailouts for that have already happened in `turbolev-graph-builder.cc`.
            // The Wasm-in-JS body inlining may still bailout in `try_inline_wasm_body`.
            let func = vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*module).functions,
                func_idx as usize,
            );
            let sig_id = WasmModule::canonical_sig_id(module, (*func).sig_index);
            let sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_id);
            let inlining_into_js = true;
            rt::local!(
                builder = WasmWrapperTSGraphBuilder::<AssemblerWasmInJSInliningReducer>::construct(
                    AssemblerWasmInJSInliningReducer::phase_zone(Self::asm(this)),
                    Self::asm(this),
                    sig,
                    inlining_into_js,
                    inlined_function_data
                )
            );
            let continuation_frame_state =
                Self::create_js_wasm_call_builtin_continuation_frame_state(this, js_context, frame_state.value(), sig);
            // When inlining into JS, pass the caller frame state (a pre-call Maglev
            // checkpoint) so that we can deopt if a parameter conversion fails
            // (crbug.com/493307329). For numeric types, this enables eager deopt
            // guards that eagerly deopt if we fall off the conversion fastpath, e.g.,
            // not Smi or HeapNumber. In particular, we do not call builtins that
            // could transitively cause a lazy deopt via valueOf/Symbol.toPrimitive.
            check_implies!(
                Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) > 0,
                caller_frame_state.base.has_value(),
                c"sig->parameter_count() > 0 implies caller_frame_state.has_value()"
            );
            let result = WasmWrapperTSGraphBuilder::<AssemblerWasmInJSInliningReducer>::build_js_to_wasm_wrapper_with_inlined_internal_function(builder, JSWasmCallParameters::internal_function((*descriptor).js_wasm_call_parameters), js_context, arguments, OptionalV::<LazyFrameState>::from_v(continuation_frame_state), (*descriptor).lazy_deopt_on_throw, caller_frame_state);
            // The wrapper inlining will always succeed and produce a JS value, except
            // if the wrapper or body inlining _unconditionally_ produced a trap /
            // type error and we are thus in unreachable code.
            check_eq_4!(
                !result.base.valid(),
                AssemblerWasmInJSInliningReducer::generating_unreachable_operations(Self::asm(this)),
                c"!result.valid() == Asm(). generating_unreachable_operations()"
            );
            return result;
        }
        // Do not inline this particular call (because of a bailout or because it
        // is not a Wasm call to begin with.)
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_call::<
                ConstVector<OpIndex>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                Self,
                AssemblerWasmInJSInliningReducer,
            >(
                this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                callee,
                frame_state,
                arguments,
                descriptor,
                effects,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_current_wasm_source_position(this: *mut Self, pos: SourcePosition) {
        (*this).current_wasm_source_position = pos;
    }

    #[inline]
    pub unsafe fn get_source_position_for(this: *mut Self, index: OpIndex) -> SourcePosition {
        if (*this).current_wasm_source_position.is_known() {
            return (*this).current_wasm_source_position;
        }
        GraphEmitter::<StackBottom<AssemblerWasmInJSInliningReducer, List1>>::get_source_position_for(
            this as *mut GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            index,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn try_inline_wasm_body(
        this: *mut Self,
        inlined_data: *const WasmInlinedFunctionData,
        arguments: ConstVector<OpIndex>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> WasmBodyInliningResult {
        let native_module = (*inlined_data).native_module;
        let func_idx = (*inlined_data).function_index;
        let mut frame_state = (*inlined_data).js_caller_frame_state;
        let module = NativeModule::module(native_module);
        let func =
            vector::<WasmFunction, allocator<WasmFunction>>::index(&raw const (*module).functions, func_idx as usize);
        if V8_FLAGS.trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl::<StdoutStream, 14>(
                        shl_wasm_module(
                            shl::<StdoutStream, 12>(
                                shl_string_2(
                                    shl::<StdoutStream, 3>(
                                        shl_2::<StdoutStream, u32>(
                                            shl::<StdoutStream, 28>(
                                                t.live(),
                                                rt::literal(b"Considering Wasm function [\0"),
                                            ),
                                            func_idx,
                                        ),
                                        rt::literal(b"] \0"),
                                    ),
                                    {
                                        JSInliner::wasm_function_name_for_trace(
                                            t_2.p(),
                                            native_module,
                                            func_idx as i32,
                                        );
                                        t_2.live()
                                    },
                                ),
                                rt::literal(b" of module \0"),
                            ),
                            module,
                        ),
                        rt::literal(b" for inlining\0"),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        // TODO(353475584): Support 32-bit platforms by using `Int64LoweringReducer`
        // in the JS pipeline.
        if !is64() {
            if V8_FLAGS.trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 51>(
                            t.live(),
                            rt::literal(b"- not inlining: 32-bit platforms are not supported\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return WasmBodyInliningResult::failed();
        }
        if func_idx < (*module).num_imported_functions {
            if V8_FLAGS.trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 45>(
                            t.live(),
                            rt::literal(b"- not inlining: call to an imported function\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return WasmBodyInliningResult::failed();
        }
        let has_current_catch_block = !AssemblerWasmInJSInliningReducer::current_catch_block(Self::asm(this)).is_null();
        if *LazyDeoptOnThrow::to_bool(&raw const lazy_deopt_on_throw) {
            // Maglev either emits a catch block or uses lazy deopt on throw, but never
            // both.
            // TODO(mliedtke,dlehmann): Support lazy deopts in Wasm in order to allow
            // inlining calls that have LazyDeoptOnThrow{true}.
            if V8_FLAGS.trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 56>(
                            t.live(),
                            rt::literal(b"- not inlining: call marked with LazyDeoptOnThrow{true}\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return WasmBodyInliningResult::failed();
        }
        if has_current_catch_block {
            // TODO(dlehmann): Currently, we never inline into try-blocks due to Wasm
            // traps ignoring catch handlers in the inlined JS frame.
            // Relax this in the future (but this would be an extension over the old
            // Turbofan inlining, so it's not in the MVP.)
            if V8_FLAGS.trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 45>(
                            t.live(),
                            rt::literal(b"- not inlining: a current catch block is set\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return WasmBodyInliningResult::failed();
        }
        let module_bytes = NativeModule::wire_bytes(native_module);
        let start = module_bytes.begin().offset((*func).code.offset() as isize);
        let end = module_bytes.begin().offset((*func).code.end_offset() as isize);
        let func_body = FunctionBody::new((*func).sig, (*func).code.offset(), start, end);
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        let mut detected = WasmDetectedFeatures::new();
        // JS-to-Wasm wrapper inlining doesn't support multi-value at the moment,
        // so we should never reach here with more than 1 return value.
        let mut arguments_without_instance = arguments.sub_vector_from(1);
        let mut trusted_instance_data =
            V::<WasmTrustedInstanceData>::from_op_index(*arguments.index(WASM_INSTANCE_DATA_PARAMETER_INDEX as usize));
        let inlinee_body_and_rest = AssemblerWasmInJSInliningReducer::new_block(Self::asm(this));
        AssemblerOpInterfaceWasmInJSInliningReducer::goto::<
            Self,
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            Self,
            AssemblerWasmInJSInliningReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), inlinee_body_and_rest);
        // First pass: Decode Wasm body to see if we could inline or would bail out.
        // Emit into an unreachable block. We are not interested in the operations at
        // this point, only in the decoder status afterwards.
        let unreachable = AssemblerWasmInJSInliningReducer::new_block(Self::asm(this));
        AssemblerWasmInJSInliningReducer::bind(Self::asm(this), unreachable);
        {
            rt::object!(
                can_inline_decoder = WasmFullDecoderAssembler::construct(
                    AssemblerWasmInJSInliningReducer::phase_zone(Self::asm(this)),
                    env.module,
                    env.enabled_features,
                    &raw mut detected,
                    &raw const func_body,
                    Self::asm(this),
                    &raw mut arguments_without_instance,
                    &raw mut trusted_instance_data,
                    &raw mut frame_state,
                    NOT_INLINED_STATIC.p()
                )
            );
            WasmFullDecoderAssembler::decode_no_validation_tag(can_inline_decoder);
            // The function was already validated, so decoding can only fail if we
            // bailed out due to an unsupported instruction.
            if !Decoder::ok(can_inline_decoder as *const Decoder) {
                if V8_FLAGS.trace_turbo_inlining.to_bool() {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        ostream::shl(
                            shl_string_2(
                                shl::<StdoutStream, 17>(t.live(), rt::literal(b"- not inlining: \0")),
                                WasmError::message(Decoder::error(can_inline_decoder as *const Decoder)),
                            ) as *mut ostream,
                            Some(endl),
                        );
                    }
                }
                AssemblerWasmInJSInliningReducer::bind(Self::asm(this), inlinee_body_and_rest);
                return WasmBodyInliningResult::failed();
            }
        }
        // The inlining succeeded, register the inlined Wasm function in the
        // compilation info.
        let mut inlining_id = OptimizedCompilationInfo::add_inlined_function(
            PipelineData::info(AssemblerWasmInJSInliningReducer::data(Self::asm(this))),
            (*inlined_data).shared_fct_info,
            Handle::<BytecodeArray>::new(),
            (*inlined_data).call_pos,
        );
        // Second pass: Actually emit the inlinee instructions now.
        AssemblerWasmInJSInliningReducer::bind(Self::asm(this), inlinee_body_and_rest);
        rt::object!(
            emitting_decoder = WasmFullDecoderAssembler::construct_assembler(
                AssemblerWasmInJSInliningReducer::phase_zone(Self::asm(this)),
                env.module,
                env.enabled_features,
                &raw mut detected,
                &raw const func_body,
                Self::asm(this),
                &raw mut arguments_without_instance,
                &raw mut trusted_instance_data,
                &raw mut frame_state,
                &raw mut inlining_id
            )
        );
        WasmFullDecoderAssembler::decode_no_validation_tag(emitting_decoder);
        PipelineData::set_wasm_in_js_inlined_any_body(AssemblerWasmInJSInliningReducer::data(Self::asm(this)));
        if V8_FLAGS.trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl::<StdoutStream, 25>(t.live(), rt::literal(b"- inlining Wasm function\0")) as *mut ostream,
                    Some(endl),
                );
            }
        }
        WasmInJsInliningInterface::result(WasmFullDecoderAssembler::interface(emitting_decoder))
    }

    pub unsafe fn create_wasm_inlined_into_js_frame_state(
        this: *mut Self,
        js_context: V<Context>,
        outer_frame_state: V<LazyFrameState>,
        shared_function_info: SharedFunctionInfoRef,
    ) -> V<EagerFrameState> {
        // Wasm functions don't have JavaScript parameters or locals.
        // The only important part of the `FrameState` is the `SharedFunctionInfo`
        // and `FrameStateType`.
        let parameter_count: u16 = 0;
        let max_arguments: u16 = 0;
        let local_count: i32 = 0;
        let frame_type = FrameStateType::WasmInlinedIntoJS;
        let bytecode_array_handle = Handle::<BytecodeArray>::new();
        let zone = ZoneWithName::to_zone_ptr(PipelineData::compilation_zone(AssemblerWasmInJSInliningReducer::data(
            Self::asm(this),
        )));
        let frame_state_function_info = Zone::make::<FrameStateFunctionInfo>(
            zone,
            FrameStateFunctionInfo::new(
                frame_type,
                parameter_count,
                max_arguments,
                local_count,
                SharedFunctionInfoRef::object(&raw const shared_function_info),
                MaybeHandle::<BytecodeArray>::from_handle::<BytecodeArray>(bytecode_array_handle),
                0,
                u32::MAX,
            ),
        ) as *const FrameStateFunctionInfo;
        let frame_state_info = Zone::make::<FrameStateInfo>(
            zone,
            FrameStateInfo::new(BytecodeOffset::none(), OutputFrameStateCombine::ignore(), frame_state_function_info),
        ) as *const FrameStateInfo;
        // We are adding several dummy inputs to the `FrameState` here to satisfy
        // invariants in, e.g. the `InstructionSelector`, even though we never
        // actually deopt to an inlined Wasm function.
        // This `FrameState` is just required for accurate stack traces.
        rt::object!(builder = FrameStateDataBuilder::construct());
        FrameStateDataBuilder::add_parent_frame_state(
            builder,
            V::<AnyFrameState>::from_v::<LazyFrameState>(outer_frame_state),
        );
        // Closure.
        FrameStateDataBuilder::add_input(
            builder,
            MachineType::AnyTagged(),
            AssemblerOpInterfaceWasmInJSInliningReducer::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            )
            .base,
        );
        FrameStateDataBuilder::add_input(builder, MachineType::AnyTagged(), js_context.base);
        // Dummy param, probably for accumulator in Ignition.
        FrameStateDataBuilder::add_unused_register(builder);
        let inlined = true;
        AssemblerOpInterfaceWasmInJSInliningReducer::frame_state::<
            EagerFrameState,
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            Self,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FrameStateDataBuilder::inputs(builder),
            inlined,
            FrameStateDataBuilder::allocate_frame_state_data(builder, frame_state_info, zone),
        )
    }

    pub unsafe fn create_js_wasm_call_builtin_continuation_frame_state(
        this: *mut Self,
        js_context: V<Context>,
        outer_frame_state: V<LazyFrameState>,
        signature: *const CanonicalSig,
    ) -> V<LazyFrameState> {
        let parameter_count: u16 = 0;
        let local_count: i32 = 0;
        let frame_type = FrameStateType::JSToWasmBuiltinContinuation;
        let shared = Handle::<SharedFunctionInfo>::new();
        let zone = ZoneWithName::to_zone_ptr(PipelineData::compilation_zone(AssemblerWasmInJSInliningReducer::data(
            Self::asm(this),
        )));
        let frame_state_function_info = Zone::make::<JSToWasmFrameStateFunctionInfo>(
            zone,
            JSToWasmFrameStateFunctionInfo::new(frame_type, parameter_count, local_count, shared, signature),
        ) as *const FrameStateFunctionInfo;
        let frame_state_info = Zone::make::<FrameStateInfo>(
            zone,
            FrameStateInfo::new(
                Builtins::GetContinuationBytecodeOffset(builtin::JSToWasmLazyDeoptContinuation),
                OutputFrameStateCombine::ignore(),
                frame_state_function_info,
            ),
        ) as *const FrameStateInfo;
        rt::object!(builder = FrameStateDataBuilder::construct());
        FrameStateDataBuilder::add_parent_frame_state(
            builder,
            V::<AnyFrameState>::from_v::<LazyFrameState>(outer_frame_state),
        );
        // Closure
        FrameStateDataBuilder::add_input(
            builder,
            MachineType::AnyTagged(),
            AssemblerOpInterfaceWasmInJSInliningReducer::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            )
            .base,
        );
        FrameStateDataBuilder::add_input(builder, MachineType::AnyTagged(), js_context.base);
        let inlined = true;
        AssemblerOpInterfaceWasmInJSInliningReducer::frame_state::<
            LazyFrameState,
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            Self,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FrameStateDataBuilder::inputs(builder),
            inlined,
            FrameStateDataBuilder::allocate_frame_state_data(builder, frame_state_info, zone),
        )
    }
}

rt::forward!(WasmInJSInliningReducer as Construct<(), (), (), (), (), (), (), (), (), ()>: construct(this: *mut Self) = Self::construct);
rt::forward!(WasmInJSInliningReducer as Destroy: destroy(this: *mut Self) = Self::destroy);
rt::forward!(WasmInJSInliningReducer as ReduceInputGraphCall<(), ()>: reduce_input_graph_call(this: *mut Self, ig_index: OpIndex, op: *const CallOp) -> OpIndex = Self::reduce_input_graph_call);
rt::forward!(WasmInJSInliningReducer as GetSourcePositionFor: get_source_position_for(this: *mut Self, index: OpIndex) -> SourcePosition = Self::get_source_position_for);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: ValueBaseNoValidationTag,
    pub op: V<Any>,
}

impl Value {
    #[inline]
    pub unsafe fn get<T: Copy>(self) -> V<T> { V::<T>::cast::<Any>(self.op) }

    #[inline]
    pub unsafe fn new(args: *const u8, args_2: ValueType) -> Self {
        Self { base: ValueBaseNoValidationTag::new(args, args_2), op: V::<Any>::invalid() }
    }

    #[inline]
    pub unsafe fn new_str(args: *const u8, args_2: IndependentHeapType) -> Self {
        Self { base: ValueBaseNoValidationTag::new(args, args_2.base.to_value_type()), op: V::<Any>::invalid() }
    }

    #[inline]
    pub unsafe fn new_mutrtcvoid(args: *mut *mut rt::c_void, args_2: IndependentHeapType) -> Self {
        Self {
            base: ValueBaseNoValidationTag::new(std::ptr::null::<u8>(), args_2.base.to_value_type()),
            op: V::<Any>::invalid(),
        }
    }
}

rt::forward!(Value as NewWithArgsIndependentHeapType: new(args: *const u8, args_2: IndependentHeapType) -> Self = Self::new_str);

impl<T: Copy, U: Copy> NewWithArgs<T, U> for Value {
    #[inline(always)]
    unsafe fn new(args: *const u8, args_2: ValueType) -> Self { Value::new(args, args_2) }
}

rt::forward!(Value as NewWithArgsMutrtcvoid: new(args: *mut *mut rt::c_void, args_2: IndependentHeapType) -> Self = Self::new_mutrtcvoid);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInJsInliningInterface {
    pub asm: *mut AssemblerWasmInJSInliningReducer,
    /// Since we don't have support for blocks and control-flow yet, this is
    /// essentially a stripped-down version of `ssa_env` from
    /// `TurboshaftGraphBuildingInterface`.
    pub locals: ZoneVector<OpIndex>,
    /// The arguments passed to the to-be-inlined function, _excluding_ the
    /// Wasm instance.
    pub arguments: ConstVector<OpIndex>,
    pub trusted_instance_data: V<WasmTrustedInstanceData>,
    pub frame_state: V<EagerFrameState>,
    pub inlining_id: i32,
    /// Populated only after decoding finished successfully, i.e., didn't bail out.
    pub result: WasmBodyInliningResult,
}

impl WasmInJsInliningInterface {
    #[inline]
    pub unsafe fn new(
        assembler: *mut AssemblerWasmInJSInliningReducer,
        arguments: ConstVector<OpIndex>,
        trusted_instance_data: V<WasmTrustedInstanceData>,
        frame_state: V<EagerFrameState>,
        inlining_id: i32,
    ) -> Self {
        Self {
            asm: assembler,
            locals: ZoneVector::<OpIndex>::new(AssemblerWasmInJSInliningReducer::phase_zone(assembler)),
            arguments,
            trusted_instance_data,
            frame_state,
            inlining_id,
            result: WasmBodyInliningResult::failed(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // End of inlining the Wasm function, so unset the Wasm source position.
        WasmInJSInliningReducer::set_current_wasm_source_position(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            SourcePosition::unknown(),
        );
    }

    #[inline]
    pub unsafe fn result(this: *const Self) -> WasmBodyInliningResult { (*this).result }

    #[inline]
    pub unsafe fn bailout(this: *mut Self, decoder: *mut WasmFullDecoderAssembler) {
        Decoder::errorf::<*const i8>(
            decoder as *mut Decoder,
            c"unsupported operation: %s".as_ptr(),
            WasmFullDecoderAssembler::safe_opcode_name_at(decoder, Decoder::pc(decoder as *const Decoder)),
        );
    }

    #[inline]
    pub unsafe fn start_function(this: *mut Self, decoder: *mut WasmFullDecoderAssembler) {
        // Make sure we have a source positions for generated code before the first
        // Wasm opcode, e.g., initializing locals.
        Self::set_current_wasm_source_position(this, decoder);
        ZoneVector::<OpIndex>::resize_2(
            &raw mut (*this).locals,
            WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(
                decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
            ) as usize,
        );
        // Initialize the function parameters, which are part of the local space.
        // For reference-typed parameters, we wrap the converted JS arguments in a
        // `WasmTypeAnnotationOp` to propagate the static Wasm type information to
        // `WasmGCTypedOptimizationReducer`.
        // We only do this for reference types (is_ref()) because:
        // 1. AnnotateWasmType requires a subtype of Object (Tagged pointer).
        // 2. Primitive types (like i32, f64) are represented as raw machine types
        //    (Word32, Float64) and do not benefit from Wasm GC optimizations.
        // The `WasmTypeAnnotationOp` gets used and eliminated either in the
        // `WasmGCTypedOptimizationReducer` (if optimizations are enabled) or just
        // stripped in the `WasmLoweringReducer`.
        check_le!(
            (*this).arguments.size(),
            ZoneVector::<OpIndex>::size(&raw const (*this).locals),
            c"arguments_.size() <= locals_.size()"
        );
        let mut i: usize = 0;
        while i < (*this).arguments.size() {
            let type_ = FunctionSig::get_param(
                (*(decoder as *mut WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>)).sig,
                i,
            );
            let mut arg = V::<Any>::from_op_index(*(*this).arguments.index(i));
            if type_.base.is_ref() {
                arg = V::<Any>::from_v::<Object>(AssemblerOpInterfaceWasmInJSInliningReducer::annotate_wasm_type::<
                    Object,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::cast::<Any>(arg),
                    type_,
                ));
            }
            *ZoneVector::<OpIndex>::index_mut(&raw mut (*this).locals, i) = arg.base;
            i += 1;
        }
        // Initialize the non-parameter locals.
        let mut index = FunctionSig::parameter_count(
            (*(decoder as *mut WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>)).sig,
        ) as u32;
        let _cmp = cmp_eq_impl_u32(index, (*this).arguments.size());
        rt::check!(_cmp, v8_fatal, c"index == arguments_.size()");
        while index
            < WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(
                decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
            )
        {
            let type_ = WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::local_type(
                decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
                index,
            );
            let op: V<Any> = if !type_.base.is_defaultable() {
                V::<Any>::from_v::<HeapObject>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::root_constant_with_index_2::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                        WasmInJSInliningReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), RootIndex::OptimizedOut
                    ),
                )
            } else {
                AssemblerOpInterfaceWasmInJSInliningReducer::wasm_default_value::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), type_)
            };
            while index
                < WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(
                    decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
                )
                && WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::local_type(
                    decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    index,
                )
                .eq(type_)
            {
                *ZoneVector::<OpIndex>::index_mut(&raw mut (*this).locals, index as usize) = op.base;
                index += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn next_instruction(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: WasmOpcode) {
        Self::set_current_wasm_source_position(this, decoder);
    }

    #[inline]
    pub unsafe fn un_op(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        opcode: WasmOpcode,
        value: Value,
        result: *mut Value,
    ) {
        (*result).op =
            V::<Any>::from_op_index(Self::un_op_impl(this, decoder, opcode, value.op.base, value.base.type_));
    }

    #[inline]
    pub unsafe fn bin_op(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        opcode: WasmOpcode,
        lhs: Value,
        rhs: Value,
        result: *mut Value,
    ) {
        (*result).op = Self::bin_op_impl(this, decoder, opcode, lhs.op.base, rhs.op.base);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn un_op_impl(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        opcode: WasmOpcode,
        arg: OpIndex,
        input_type: ValueType,
    ) -> OpIndex {
        match opcode {
            EXPR_I32_EQZ => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base;
            }
            EXPR_F32_ABS => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float32_abs::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_NEG => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float32_negate::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_SQRT => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float32_sqrt::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_ABS => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float64_abs::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_NEG => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float64_negate::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_SQRT => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float64_sqrt::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_S_CONVERT_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_int32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_U_CONVERT_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_uint32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_S_CONVERT_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_int32_to_float32::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_U_CONVERT_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_uint32_to_float32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_CONVERT_F64 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::truncate_float64_to_float32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_CONVERT_F32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_float32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_REINTERPRET_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_word32_to_float32::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_I32_REINTERPRET_F32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_float32_to_word32::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_I32_CLZ => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_count_leading_zeros::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_I32_S_EXTEND_I8 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_sign_extend8::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_I32_S_EXTEND_I16 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_sign_extend16::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_REF_IS_NULL => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::is_null(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(arg),
                    input_type,
                )
                .base;
            }
            EXPR_REF_AS_NON_NULL => {
                // We abuse ref.as_non_null opcode (which is ordinarily a binary op and
                // not otherwise used in this switch) as a sentinel for the negation of
                // ref.is_null. See `function-body-decoder-impl.h`
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_op_index(arg),
                        input_type,
                    )),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base;
            }
            EXPR_ANY_CONVERT_EXTERN => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::any_convert_extern::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(arg),
                    input_type.base.is_shared(),
                    input_type.base.is_nullable(),
                )
                .base;
            }
            EXPR_EXTERN_CONVERT_ANY => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::extern_convert_any::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(arg),
                    input_type.base.is_nullable(),
                )
                .base;
            }
            // We currently don't support operations that:
            // - could trap,
            // - call a builtin,
            // - need the instance,
            // - require later Int64Lowering (which is currently only compatible with
            //   the Wasm pipeline).
            EXPR_I32_CONVERT_I64
            | EXPR_I64_S_CONVERT_I32
            | EXPR_I64_U_CONVERT_I32
            | EXPR_F64_REINTERPRET_I64
            | EXPR_I64_REINTERPRET_F64
            | EXPR_I64_CLZ
            | EXPR_I64_EQZ
            | EXPR_I64_S_EXTEND_I8
            | EXPR_I64_S_EXTEND_I16
            | EXPR_I64_S_EXTEND_I32
            | EXPR_I32_S_CONVERT_F32
            | EXPR_I32_U_CONVERT_F32
            | EXPR_I32_S_CONVERT_F64
            | EXPR_I32_U_CONVERT_F64
            | EXPR_I64_S_CONVERT_F32
            | EXPR_I64_U_CONVERT_F32
            | EXPR_I64_S_CONVERT_F64
            | EXPR_I64_U_CONVERT_F64
            | EXPR_I32_S_CONVERT_SAT_F32
            | EXPR_I32_U_CONVERT_SAT_F32
            | EXPR_I32_S_CONVERT_SAT_F64
            | EXPR_I32_U_CONVERT_SAT_F64
            | EXPR_I64_S_CONVERT_SAT_F32
            | EXPR_I64_U_CONVERT_SAT_F32
            | EXPR_I64_S_CONVERT_SAT_F64
            | EXPR_I64_U_CONVERT_SAT_F64
            | EXPR_I32_CTZ
            | EXPR_I32_POPCNT
            | EXPR_F32_FLOOR
            | EXPR_F32_CEIL
            | EXPR_F32_TRUNC
            | EXPR_F32_NEAREST_INT
            | EXPR_F64_FLOOR
            | EXPR_F64_CEIL
            | EXPR_F64_TRUNC
            | EXPR_F64_NEAREST_INT
            | EXPR_I64_CTZ
            | EXPR_I64_POPCNT
            | EXPR_F32_S_CONVERT_I64
            | EXPR_F32_U_CONVERT_I64
            | EXPR_F64_S_CONVERT_I64
            | EXPR_F64_U_CONVERT_I64 => {
                // Not supported, but we are aware of it. Bailout below.
            }
            _ => {
                // Fuzzers should alert us when we forget ops, but it's not security
                // critical, so we just bailout below as well.
            }
        }
        Self::bailout(this, decoder);
        V::<Any>::invalid().base
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn bin_op_impl(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        opcode: WasmOpcode,
        lhs: OpIndex,
        rhs: OpIndex,
    ) -> V<Any> {
        match opcode {
            EXPR_I32_ADD => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_SUB => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_MUL => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_mul(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_AND => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_IOR => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_or(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_XOR => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_xor(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_SHL => {
                // If possible, the bitwise-and gets optimized away later.
                return V::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                        ConstOrV::<Word32, u32>::new(0x1f),
                    )),
                ));
            }
            EXPR_I32_SHR_S => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::word32_shift_right_arithmetic(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_op_index(rhs),
                                ConstOrV::<Word32, u32>::new(0x1f),
                            ),
                        ),
                    ),
                );
            }
            EXPR_I32_SHR_U => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::word32_shift_right_logical(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_op_index(rhs),
                                ConstOrV::<Word32, u32>::new(0x1f),
                            ),
                        ),
                    ),
                );
            }
            EXPR_I32_ROR => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_rotate_right(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                        ConstOrV::<Word32, u32>::new(0x1f),
                    )),
                ));
            }
            EXPR_I32_ROL => {
                if SupportedOperations::word32_rol() {
                    return V::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_rotate_left::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                        WasmInJSInliningReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_op_index(rhs),
                                ConstOrV::<Word32, u32>::new(0x1f),
                            ),
                        ),
                    ));
                } else {
                    return V::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_rotate_right(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                                    ConstOrV::<Word32, u32>::new(0x1f),
                                ),
                            ),
                        )),
                    ));
                }
            }
            EXPR_I32_EQ => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_NE => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                    )),
                    ConstOrV::<Word32, u32>::new(0),
                ));
            }
            EXPR_I32_LT_S => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_LE_S => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ),
                );
            }
            EXPR_I32_LT_U => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_LE_U => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ),
                );
            }
            EXPR_I32_GT_S => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                ));
            }
            EXPR_I32_GE_S => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ),
                );
            }
            EXPR_I32_GT_U => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                ));
            }
            EXPR_I32_GE_U => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ),
                );
            }
            EXPR_F32_COPY_SIGN => {
                let lhs_without_sign = AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_float32_to_word32::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                            WasmInJSInliningReducer,
                            AssemblerWasmInJSInliningReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float32, f32>::from_op_index(lhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0x7fffffff),
                );
                let rhs_sign = AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_float32_to_word32::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                            WasmInJSInliningReducer,
                            AssemblerWasmInJSInliningReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float32, f32>::from_op_index(rhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0x80000000),
                );
                return V::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_word32_to_float32::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_or(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(lhs_without_sign),
                        ConstOrV::<Word32, u32>::from_v(rhs_sign),
                    )),
                ));
            }
            EXPR_F32_ADD => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_add::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_SUB => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_sub::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_MUL => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_mul::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_DIV => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_div::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_EQ => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_NE => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::float32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(lhs),
                        ConstOrV::<Float32, f32>::from_op_index(rhs),
                    )),
                    ConstOrV::<Word32, u32>::new(0),
                ));
            }
            EXPR_F32_LT => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_LE => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::float32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(lhs),
                        ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ),
                );
            }
            EXPR_F32_GT => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                ));
            }
            EXPR_F32_GE => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::float32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(rhs),
                        ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ),
                );
            }
            EXPR_F32_MIN => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_min::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                ));
            }
            EXPR_F32_MAX => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_max::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                ));
            }
            EXPR_F64_ADD => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_add::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_SUB => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_sub::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_MUL => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_mul::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_DIV => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_div::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_EQ => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_NE => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_op_index(lhs),
                        ConstOrV::<Float64, f64>::from_op_index(rhs),
                    )),
                    ConstOrV::<Word32, u32>::new(0),
                ));
            }
            EXPR_F64_LT => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_LE => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::float64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_op_index(lhs),
                        ConstOrV::<Float64, f64>::from_op_index(rhs),
                    ),
                );
            }
            EXPR_F64_GT => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                ));
            }
            EXPR_F64_GE => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::float64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_op_index(rhs),
                        ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ),
                );
            }
            EXPR_F64_MIN => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_min::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_MAX => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_max::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_REF_EQ => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_op_index(lhs),
                    V::<MaybeObject>::from_op_index(rhs),
                ));
            }
            // We currently don't support operations that:
            // - could trap,
            // - call a builtin,
            // - need the instance,
            // - require later Int64Lowering (which is currently only compatible with
            //   the Wasm pipeline).
            EXPR_I64_ADD | EXPR_I64_SUB | EXPR_I64_MUL | EXPR_I64_AND | EXPR_I64_IOR | EXPR_I64_XOR | EXPR_I64_SHL
            | EXPR_I64_SHR_S | EXPR_I64_SHR_U | EXPR_I64_ROR | EXPR_I64_ROL | EXPR_I64_EQ | EXPR_I64_NE
            | EXPR_I64_LT_S | EXPR_I64_LE_S | EXPR_I64_LT_U | EXPR_I64_LE_U | EXPR_I64_GT_S | EXPR_I64_GE_S
            | EXPR_I64_GT_U | EXPR_I64_GE_U | EXPR_F64_COPY_SIGN | EXPR_I32_DIV_S | EXPR_I32_DIV_U | EXPR_I32_REM_S
            | EXPR_I32_REM_U | EXPR_I64_DIV_S | EXPR_I64_DIV_U | EXPR_I64_REM_S | EXPR_I64_REM_U => {
                // Not supported, but we are aware of it. Bailout below.
            }
            _ => {
                // Fuzzers should alert us when we forget ops, but it's not security
                // critical, so we just bailout below as well.
            }
        }
        Self::bailout(this, decoder);
        V::invalid()
    }

    #[inline]
    pub unsafe fn i32_const(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, result: *mut Value, value: i32) {
        (*result).op =
            V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value,
            ));
    }

    #[inline]
    pub unsafe fn i64_const(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, result: *mut Value, value: isize) {
        (*result).op =
            V::<Any>::from_v::<Word64>(AssemblerOpInterfaceWasmInJSInliningReducer::word64_constant_isize::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                WasmInJSInliningReducer,
                AssemblerWasmInJSInliningReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value));
    }

    #[inline]
    pub unsafe fn f32_const(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, result: *mut Value, value: f32) {
        (*result).op =
            V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_constant_f32_2::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                WasmInJSInliningReducer,
                AssemblerWasmInJSInliningReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value));
    }

    #[inline]
    pub unsafe fn f64_const(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, result: *mut Value, value: f64) {
        (*result).op =
            V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_constant_f64_2::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                WasmInJSInliningReducer,
                AssemblerWasmInJSInliningReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value));
    }

    #[inline]
    pub unsafe fn ref_null(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        type_: ValueType,
        result: *mut Value,
    ) {
        (*result).op =
            V::<Any>::from_v::<HeapObject>(AssemblerOpInterfaceWasmInJSInliningReducer::null_2::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), type_));
    }

    #[inline]
    pub unsafe fn ref_func(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        function_index: u32,
        result: *mut Value,
    ) {
        (*result).op = V::<Any>::from_v::<WasmFuncRef>(AssemblerOpInterfaceWasmInJSInliningReducer::wasm_ref_func::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            (*this).trusted_instance_data,
            function_index,
        ));
    }

    #[inline]
    pub unsafe fn ref_as_non_null(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        arg: Value,
        result: *mut Value,
    ) {
        (*result).op = V::<Any>::from_v::<Object>(
            AssemblerOpInterfaceWasmInJSInliningReducer::assert_not_null_eager_frame_state::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                arg.get::<Object>(),
                OptionalV::<EagerFrameState>::from_v((*this).frame_state),
                arg.base.type_,
                trap_id::TRAP_NULL_DEREFERENCE,
            ),
        );
    }

    #[inline]
    pub unsafe fn local_get(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        result: *mut Value,
        imm: IndexImmediate,
    ) {
        (*result).op =
            V::<Any>::from_op_index(*ZoneVector::<OpIndex>::index_mut(&raw mut (*this).locals, imm.index as usize));
    }

    #[inline]
    pub unsafe fn local_set(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        value: Value,
        imm: IndexImmediate,
    ) {
        *ZoneVector::<OpIndex>::index_mut(&raw mut (*this).locals, imm.index as usize) = value.op.base;
    }

    #[inline]
    pub unsafe fn local_tee(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        value: Value,
        result: *mut Value,
        imm: IndexImmediate,
    ) {
        (*result).op = value.op;
        let from = &raw mut (*result).op as *const OpIndex;
        let to = ZoneVector::<OpIndex>::index_mut(&raw mut (*this).locals, imm.index as usize);
        *to = *from;
    }

    #[inline]
    pub unsafe fn global_get(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        result: *mut Value,
        imm: GlobalIndexImmediate,
    ) {
        let shared = (*vector::<WasmGlobal, allocator<WasmGlobal>>::index(
            &raw const (*(*(decoder as *mut WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>))
                .module)
                .globals,
            imm.base.index as usize,
        ))
        .shared;
        if *SharedFlag::to_bool(&raw const shared) {
            Self::bailout(this, decoder);
            return;
        }
        (*result).op =
            AssemblerOpInterfaceWasmInJSInliningReducer::global_get::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*this).trusted_instance_data, imm.global
            );
    }

    #[inline]
    pub unsafe fn global_set(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        value: *const Value,
        imm: GlobalIndexImmediate,
    ) {
        let shared = (*vector::<WasmGlobal, allocator<WasmGlobal>>::index(
            &raw const (*(*(decoder as *mut WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>))
                .module)
                .globals,
            imm.base.index as usize,
        ))
        .shared;
        if *SharedFlag::to_bool(&raw const shared) {
            Self::bailout(this, decoder);
            return;
        }
        AssemblerOpInterfaceWasmInJSInliningReducer::global_set::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            (*this).trusted_instance_data,
            (*value).op,
            imm.global,
        );
    }

    #[inline]
    pub unsafe fn forward(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, from: Value, to: *mut Value) {
        (*to).op = from.op;
    }

    #[inline]
    pub unsafe fn do_return(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, drop_values: u32) {
        let return_count = FunctionSig::return_count(
            (*(decoder as *mut WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>)).sig,
        );
        if return_count == 1 {
            (*this).result.result = OptionalV::<Any>::from_v(
                (*WasmFullDecoderAssembler::stack_value(decoder, (return_count as u32).wrapping_add(drop_values))).op,
            );
        } else if return_count == 0 {
            // A void function doesn't produce a result. The surrounding JS-to-Wasm
            // wrapper (outside this inlined Wasm body) is responsible for producing
            // the JavaScript `undefined` value.
        } else {
            // We currently don't support wrapper inlining with multi-value returns,
            // so this should never be hit.
            unreachable!();
        }
        (*this).result.success = true;
    }

    #[inline]
    pub unsafe fn trap(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, reason: TrapReason) {
        AssemblerOpInterfaceWasmInJSInliningReducer::wasm_trap_eager_frame_state::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            WasmInJSInliningReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            OptionalV::<EagerFrameState>::from_v((*this).frame_state),
            get_trap_id_for_trap(reason),
        );
        // Once we support control-flow in the inlinee, we can't just set the
        // result here, since other blocks / instructions could follow.
        // TODO(dlehmann,353475584): Handle it similar to the
        // `TurboshaftGraphBuildingInterface` for Wasm-in-Wasm inlining. That is,
        // have a `return_block` and `return_phis` passed in by the caller
        // and terminator instructions adding phi values and jumping to said block.
        (*this).result.success = true;
    }

    #[inline]
    pub unsafe fn assert_null_typecheck(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        obj: *const Value,
        result: *mut Value,
    ) {
        AssemblerOpInterfaceWasmInJSInliningReducer::trap_if_not_eager_frame_state(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::is_null(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                (*obj).get::<Object>(),
                (*obj).base.type_,
            )),
            OptionalV::<EagerFrameState>::from_v((*this).frame_state),
            trap_id::TRAP_ILLEGAL_CAST,
        );
        Self::forward(this, decoder, *obj, result);
    }

    #[inline]
    pub unsafe fn assert_not_null_typecheck(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        obj: Value,
        result: *mut Value,
    ) {
        (*result).op = V::<Any>::from_v::<Object>(
            AssemblerOpInterfaceWasmInJSInliningReducer::assert_not_null_eager_frame_state::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                obj.get::<Object>(),
                OptionalV::<EagerFrameState>::from_v((*this).frame_state),
                obj.base.type_,
                trap_id::TRAP_ILLEGAL_CAST,
            ),
        );
    }

    #[inline]
    pub unsafe fn struct_get(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        struct_object: Value,
        field: *const FieldImmediate,
        is_signed: bool,
        result: *mut Value,
    ) {
        (*result).op = AssemblerOpInterfaceWasmInJSInliningReducer::struct_get_eager_frame_state(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            struct_object.get::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
            OptionalV::<EagerFrameState>::from_v((*this).frame_state),
            (*field).struct_imm.struct_type,
            (*field).struct_imm.base.index,
            (*field).field_imm.index as i32,
            is_signed,
            if struct_object.base.type_.base.is_nullable() {
                CheckForNull::WithNullCheck
            } else {
                CheckForNull::WithoutNullCheck
            },
            optional::<u8>::new_2(),
        );
    }

    #[inline]
    pub unsafe fn struct_set(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        struct_object: Value,
        field: *const FieldImmediate,
        field_value: Value,
    ) {
        AssemblerOpInterfaceWasmInJSInliningReducer::struct_set_eager_frame_state(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            struct_object.get::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
            OptionalV::<EagerFrameState>::from_v((*this).frame_state),
            field_value.op,
            (*field).struct_imm.struct_type,
            (*field).struct_imm.base.index,
            (*field).field_imm.index as i32,
            if struct_object.base.type_.base.is_nullable() {
                CheckForNull::WithNullCheck
            } else {
                CheckForNull::WithoutNullCheck
            },
            optional::<u8>::new_2(),
            field_immediate_to_write_barrier(field),
            StructSetOpKind::Assign,
        );
    }

    #[inline]
    pub unsafe fn array_get(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        array_obj: Value,
        imm: *const ArrayIndexImmediate,
        index: *const Value,
        is_signed: bool,
        result: *mut Value,
    ) {
        let array_value = array_obj.get::<Union<WasmArray, WasmNull>>();
        AssemblerOpInterfaceWasmInJSInliningReducer::wasm_bounds_check_array::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array_value,
            (*index).get::<Word32>(),
            array_obj.base.type_,
            OptionalV::<EagerFrameState>::from_v((*this).frame_state),
        );
        (*result).op = AssemblerOpInterfaceWasmInJSInliningReducer::array_get::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array_value,
            (*index).get::<Word32>(),
            (*imm).array_type,
            is_signed,
            optional::<u8>::new_2(),
            ArrayIndexImmediate::heap_type(imm).base.is_shared(),
        );
    }

    #[inline]
    pub unsafe fn array_set(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        array_obj: Value,
        imm: *const ArrayIndexImmediate,
        index: *const Value,
        value: *const Value,
    ) {
        let array_value = array_obj.get::<Union<WasmArray, WasmNull>>();
        AssemblerOpInterfaceWasmInJSInliningReducer::wasm_bounds_check_array::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array_value,
            (*index).get::<Word32>(),
            array_obj.base.type_,
            OptionalV::<EagerFrameState>::from_v((*this).frame_state),
        );
        AssemblerOpInterfaceWasmInJSInliningReducer::array_set::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array_value,
            (*index).get::<Word32>(),
            (*value).op,
            (*(*imm).array_type).element_type(),
            (*(*imm).array_type).base.is_shared(),
            optional::<u8>::new_2(),
            array_index_immediate_to_write_barrier(imm),
            ArraySetOpKind::Assign,
        );
    }

    #[inline]
    pub unsafe fn array_len(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        array_obj: Value,
        result: *mut Value,
    ) {
        (*result).op =
            V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::array_length_eager_frame_state::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                array_obj.get::<Union<WasmArray, WasmNull>>(),
                OptionalV::<EagerFrameState>::from_v((*this).frame_state),
                if array_obj.base.type_.base.is_nullable() {
                    CheckForNull::WithNullCheck
                } else {
                    CheckForNull::WithoutNullCheck
                },
                array_obj.base.type_.base.is_shared(),
            ));
    }

    /// Unlike standalone Wasm compilation (which is isolate-independent and
    /// therefore emits runtime loads via `__ rtt_canon(managed_object_maps(),
    /// ...)`), Wasm-in-JS inlining compiles for a specific
    /// `WasmTrustedInstanceData` known at compile time, so we can embed the RTT
    /// `Map` directly as a `HeapConstant`.
    #[inline]
    pub unsafe fn rtt_canon(this: *mut Self, ref_index: ModuleTypeIndex) -> V<Map> {
        if AssemblerWasmInJSInliningReducer::generating_unreachable_operations(Self::asm(this)) {
            return V::invalid();
        }
        let rtt_map = cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            WasmTrustedInstanceData::managed_object_maps(
                PipelineData::wasm_instance(AssemblerWasmInJSInliningReducer::data(Self::asm(this))).arrow().arrow(),
            )
            .arrow() as *const TaggedArrayBase<FixedArray, Object>,
            ref_index.base.index,
        ));
        AssemblerOpInterfaceWasmInJSInliningReducer::heap_constant::<
            Map,
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            WasmInJSInliningReducer,
            AssemblerWasmInJSInliningReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            JSHeapBroker::canonical_persistent_handle::<Map>(
                PipelineData::broker(AssemblerWasmInJSInliningReducer::data(Self::asm(this))),
                rtt_map,
            ),
        )
    }

    /// TODO(dlehmann): This and other decoder interface method implementations
    /// share a lot of code with the regular Wasm pipeline in
    /// `turboshaft-graph-interface.cc`. Think of a way to DRY, e.g., by moving
    /// functionality into Turboshaft `Assembler::wasm*()` methods or introducing a
    /// new, common reducer.
    #[inline]
    pub unsafe fn ref_cast(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        object: *const Value,
        result: *mut Value,
    ) {
        let target = (*result).base.type_;
        if *SharedFlag::to_bool(&target.base.is_shared()) {
            Self::bailout(this, decoder);
            return;
        }
        if V8_FLAGS.wasm_assume_ref_cast_succeeds.to_bool() {
            // TODO(14108): Implement type guards.
            Self::forward(this, decoder, *object, result);
            return;
        }
        let rtt = Self::rtt_canon(this, target.ref_index());
        let config = WasmTypeCheckConfig {
            from: (*object).base.type_,
            to: target,
            exactness: get_exactness(
                (*(decoder as *mut WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>)).module,
                target.heap_type(),
            ),
        };
        (*result).op = V::<Any>::from_v::<Object>(
            AssemblerOpInterfaceWasmInJSInliningReducer::wasm_type_cast_eager_frame_state::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                (*object).get::<Object>(),
                OptionalV::<Map>::from_v(rtt),
                OptionalV::<EagerFrameState>::from_v((*this).frame_state),
                config,
            ),
        );
    }

    #[inline]
    pub unsafe fn ref_cast_abstract(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        object: *const Value,
        type_: HeapType,
        result: *mut Value,
        null_succeeds: bool,
    ) {
        if V8_FLAGS.wasm_assume_ref_cast_succeeds.to_bool() {
            // TODO(14108): Implement type guards.
            Self::forward(this, decoder, *object, result);
            return;
        }
        // TODO(jkummerow): {type} is redundant.
        let config = WasmTypeCheckConfig {
            from: (*object).base.type_,
            to: ValueType::ref_maybe_null(
                type_,
                if null_succeeds { Nullability::Nullable } else { Nullability::NonNullable },
            ),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let rtt = V::<Map>::from_op_index(OpIndex::invalid());
        (*result).op = V::<Any>::from_v::<Object>(
            AssemblerOpInterfaceWasmInJSInliningReducer::wasm_type_cast_eager_frame_state::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                (*object).get::<Object>(),
                OptionalV::<Map>::from_v(rtt),
                OptionalV::<EagerFrameState>::from_v((*this).frame_state),
                config,
            ),
        );
    }

    /// TODO(dlehmann,353475584): Support linear memory in the inlinee.
    #[inline]
    pub unsafe fn load_mem(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut LoadType,
        p3: *mut MemoryAccessImmediate,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        // TODO(dlehmann,353475584): Support linear memory in the inlinee.
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn store_mem(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut StoreType,
        p3: *mut MemoryAccessImmediate,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn current_memory_pages(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryIndexImmediate,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn memory_grow(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    /// TODO(dlehmann,353475584): Support control-flow in the inlinee.
    #[inline]
    pub unsafe fn block(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut *mut ControlBase<Value>) {
        // TODO(dlehmann,353475584): Support control-flow in the inlinee.
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn loop_(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut *mut ControlBase<Value>) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn if_(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut ControlBase<Value>,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn else_(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut *mut ControlBase<Value>) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_or_ret(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut u32) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_if(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut Value, p3: *mut u32) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_table(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut BranchTableImmediate,
        p3: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn fall_thru_to(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut *mut ControlBase<Value>,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn pop_control(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut *mut ControlBase<Value>,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn select(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    /// TODO(dlehmann,353475584): Support exceptions in the inlinee.
    #[inline]
    pub unsafe fn try_(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut *mut ControlBase<Value>) {
        // TODO(dlehmann,353475584): Support exceptions in the inlinee.
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn throw(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut TagIndexImmediate,
        p3: *mut *mut rt::c_void,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn rethrow(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut *mut ControlBase<Value>) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn catch_exception(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut TagIndexImmediate,
        p3: *mut *mut ControlBase<Value>,
        p4: *mut Vector<Value>,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn delegate(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut u32,
        p3: *mut *mut ControlBase<Value>,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn catch_all(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut *mut ControlBase<Value>) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn try_table(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut *mut ControlBase<Value>) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn catch_case(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut *mut ControlBase<Value>,
        p3: *mut CatchCase,
        p4: *mut Vector<Value>,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn throw_ref(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut *mut Value) {
        Self::bailout(this, decoder);
    }

    /// TODO(dlehmann,353475584): Support non-leaf functions as the inlinee (i.e.,
    /// calls).
    #[inline]
    pub unsafe fn call_direct(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut CallFunctionImmediate,
        p3: *mut *mut rt::c_void,
        p4: *mut *mut Value,
    ) {
        // TODO(dlehmann,353475584): Support non-leaf functions as the inlinee (i.e.,
        // calls).
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn return_call(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut CallFunctionImmediate,
        p3: *mut *mut rt::c_void,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn call_indirect(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut CallIndirectImmediate,
        p4: *mut *mut rt::c_void,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn return_call_indirect(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut CallIndirectImmediate,
        p4: *mut *mut rt::c_void,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn call_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *const FunctionSig,
        p4: *mut *mut rt::c_void,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn return_call_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *const FunctionSig,
        p4: *mut *mut rt::c_void,
    ) {
        Self::bailout(this, decoder);
    }

    /// Continuations / stack switching:
    #[inline]
    pub unsafe fn cont_new(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ContIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        // Continuations / stack switching:
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn cont_bind(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ContIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut rt::c_void,
        p5: *mut ContIndexImmediate,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn resume(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ContIndexImmediate,
        p3: *mut Vector<HandlerCase>,
        p4: *mut Value,
        p5: *mut *mut rt::c_void,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn begin_effect_handlers(this: *mut Self, decoder: *mut WasmFullDecoderAssembler) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn end_effect_handlers(this: *mut Self, decoder: *mut WasmFullDecoderAssembler) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn resume_handler(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *const HandlerCase,
        p3: *mut i32,
        p4: *mut *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn resume_throw(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ContIndexImmediate,
        p3: *mut TagIndexImmediate,
        p4: *mut Vector<HandlerCase>,
        p5: *mut Value,
        p6: *mut *mut rt::c_void,
        p7: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn resume_throw_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ContIndexImmediate,
        p3: *mut Vector<HandlerCase>,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn switch(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut TagIndexImmediate,
        p3: *mut ContIndexImmediate,
        p4: *mut Value,
        p5: *mut *mut rt::c_void,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn suspend(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut TagIndexImmediate,
        p3: *mut *mut rt::c_void,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn atomic_op(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut WasmOpcode,
        p3: *mut *mut rt::c_void,
        p4: *mut usize,
        p5: *mut MemoryAccessImmediate,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn atomic_fence(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut MemoryOrderImmediate) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn publish(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut Value) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn pause(this: *mut Self, decoder: *mut WasmFullDecoderAssembler) { Self::bailout(this, decoder); }

    #[inline]
    pub unsafe fn struct_atomic_rmw(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut FieldImmediate,
        p5: *mut Value,
        p6: *mut AtomicMemoryOrder,
        p7: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn struct_atomic_compare_exchange(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut FieldImmediate,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut AtomicMemoryOrder,
        p8: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn struct_wait(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut FieldImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_wait(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut ArrayIndexImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut Value,
        p8: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn waitqueue_notify(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn waitqueue_new(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut *mut Value) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_atomic_rmw(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut ArrayIndexImmediate,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut AtomicMemoryOrder,
        p8: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_atomic_compare_exchange(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut ArrayIndexImmediate,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut Value,
        p8: *mut AtomicMemoryOrder,
        p9: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    /// Bulk memory:
    #[inline]
    pub unsafe fn memory_init(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryInitImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        // Bulk memory:
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn memory_copy(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryCopyImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn memory_fill(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn data_drop(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut IndexImmediate) {
        Self::bailout(this, decoder);
    }

    /// Tables:
    #[inline]
    pub unsafe fn table_get(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
        p4: *mut TableIndexImmediate,
    ) {
        // Tables:
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn table_set(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut TableIndexImmediate,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn table_init(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut TableInitImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn table_copy(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut TableCopyImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn table_grow(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut TableIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn table_fill(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut TableIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn table_size(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut TableIndexImmediate,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn elem_drop(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *mut IndexImmediate) {
        Self::bailout(this, decoder);
    }

    /// Wasm GC / structs and arrays:
    #[inline]
    pub unsafe fn struct_new(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut StructIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut rt::c_void,
        p5: *mut *mut Value,
    ) {
        // Wasm GC / structs and arrays:
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn struct_new_default(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut StructIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_new(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ArrayIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_new_default(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ArrayIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn struct_atomic_get<T: Copy>(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut FieldImmediate,
        p4: T,
        p5: *mut AtomicMemoryOrder,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn struct_atomic_set(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut FieldImmediate,
        p4: *mut Value,
        p5: *mut AtomicMemoryOrder,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_atomic_get<T: Copy>(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut ArrayIndexImmediate,
        p4: *mut Value,
        p5: T,
        p6: *mut AtomicMemoryOrder,
        p7: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_atomic_set(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut ArrayIndexImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut AtomicMemoryOrder,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_copy(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut ArrayIndexImmediate,
        p7: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_fill(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ArrayIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_new_fixed(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ArrayIndexImmediate,
        p3: *mut IndexImmediate,
        p4: *mut *mut rt::c_void,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_new_segment(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ArrayIndexImmediate,
        p3: *mut IndexImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn array_init_segment(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ArrayIndexImmediate,
        p3: *mut IndexImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ref_i31(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn i31_get_s(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn i31_get_u(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ref_get_desc(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut ModuleTypeIndex,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ref_test(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut *mut Value,
        p5: *mut bool,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ref_test_abstract(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut HeapType,
        p4: *mut *mut Value,
        p5: *mut bool,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ref_cast_desc_eq(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_on_null(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut u32,
        p4: *mut bool,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_on_non_null(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
        p4: *mut u32,
        p5: *mut bool,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut *mut Value,
        p5: *mut u32,
        p6: *mut bool,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_desc_eq(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
        p6: *mut u32,
        p7: *mut bool,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_abstract(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut HeapType,
        p4: *mut *mut Value,
        p5: *mut u32,
        p6: *mut bool,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_fail(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut *mut Value,
        p5: *mut u32,
        p6: *mut bool,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_desc_eq_fail(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
        p6: *mut u32,
        p7: *mut bool,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_fail_abstract(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut HeapType,
        p4: *mut *mut Value,
        p5: *mut u32,
        p6: *mut bool,
    ) {
        Self::bailout(this, decoder);
    }

    /// SIMD:
    #[inline]
    pub unsafe fn s128_const(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Simd128Immediate,
        p3: *mut *mut Value,
    ) {
        // SIMD:
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn simd_op(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut WasmOpcode,
        p3: *mut *mut rt::c_void,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn simd_lane_op(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut WasmOpcode,
        p3: *mut SimdLaneImmediate,
        p4: *mut ConstVector<Value>,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn simd8x16_shuffle_op(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Simd128Immediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn load_transform(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut LoadType,
        p3: *mut LoadTransformationKind,
        p4: *mut MemoryAccessImmediate,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn load_lane(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut LoadType,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut MemoryAccessImmediate,
        p6: *mut u8,
        p7: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn store_lane(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut StoreType,
        p3: *mut MemoryAccessImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut u8,
    ) {
        Self::bailout(this, decoder);
    }

    /// Strings:
    #[inline]
    pub unsafe fn string_new_wtf8(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Utf8Variant,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        // Strings:
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_new_wtf8_array(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Utf8Variant,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_new_wtf16(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_new_wtf16_array(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_const(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut StringConstImmediate,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_measure_wtf8(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Utf8Variant,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_measure_wtf16(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_encode_wtf8(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Utf8Variant,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_encode_wtf8_array(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Utf8Variant,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_encode_wtf16(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_encode_wtf16_array(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_concat(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_eq(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_is_usv_sequence(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_as_wtf8(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf8_advance(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf8_encode(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Utf8Variant,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut Value,
        p8: *mut *mut Value,
        p9: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf8_slice(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_as_wtf16(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf16_get_code_unit(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf16_encode(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf16_slice(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_as_iter(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_iter_next(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_iter_advance(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_iter_rewind(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_view_iter_slice(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_compare(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_from_code_point(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn string_hash(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    /// Misc. proposals:
    #[inline]
    pub unsafe fn trace_instruction(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, p2: *const u32) {
        // Misc. proposals:
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn wide_op2(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn wide_op4(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut *mut Value,
        p8: *mut *mut Value,
    ) {
        Self::bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn set_current_wasm_source_position(this: *mut Self, decoder: *mut WasmFullDecoderAssembler) {
        WasmInJSInliningReducer::set_current_wasm_source_position(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            SourcePosition::new(WasmFullDecoderAssembler::position(decoder), (*this).inlining_id),
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmInJSInliningReducer { (*this).asm }
}

rt::forward!(WasmInJsInliningInterface as UnOp<Value, ControlBase<Value>>: un_op(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, opcode: WasmOpcode, value: Value, result: *mut Value) = Self::un_op);
rt::forward!(WasmInJsInliningInterface as BinOp<Value, ControlBase<Value>>: bin_op(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, opcode: WasmOpcode, lhs: Value, rhs: Value, result: *mut Value) = Self::bin_op);
rt::forward!(WasmInJsInliningInterface as Trap<NoValidationTag, { DecodingMode::FunctionBody as u32 }, Value, ControlBase<Value>>: trap(this: *mut Self, decoder: *mut WasmFullDecoderAssembler, reason: TrapReason) = Self::trap);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/wasm_in_js_inlining_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
