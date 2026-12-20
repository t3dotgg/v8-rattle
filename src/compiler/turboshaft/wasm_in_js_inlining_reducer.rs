// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-in-js-inlining-reducer-inl.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_internal::Is64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_7d60, op_shl_StdoutStream_string_0, op_shl_i8_array_ref, op_shl_u32_ref,
};
use crate::lib::__vector::vector::{vector_WasmFunction, vector_WasmGlobal};
use crate::lib::string::string;
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_usize, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position::{SourcePosition, SourcePosition_kNotInlined_};
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::frame_states::{
    FrameStateFunctionInfo, FrameStateInfo, JSToWasmFrameStateFunctionInfo, OutputFrameStateCombine, frame_state_type,
};
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_inlining::JSInliner;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_GraphVisitor_242c, EmitProjectionReducer, GraphEmitter_2384, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Builder;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, EagerFrameState, FloatWithBits,
    LazyFrameState, OpIndex, OptionalV, V, V_AnyFrameState, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    CallOp, OpEffects, Operation, OperationT, ProcessWasmArgumentOp, SupportedOperations, TSCallDescriptor,
    array_set_op_kind, struct_set_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_0d5c;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmBodyInliningResult, WasmInlinedFunctionData, WasmWrapperTSGraphBuilder,
};
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::wasm_compiler_definitions::{
    GetExactness, GetTrapIdForTrap, WasmTypeCheckConfig, kMayBeSubtype, kWithNullCheck, kWithoutNullCheck,
};
use crate::src::copies::base::logging::CmpEQImpl_bedd;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::union::{MaybeObject, Union_WasmStruct_01ff, internal_Union_e13b5};
use crate::src::roots::roots::root_index;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::decoder::{Decoder, Decoder_NoValidationTag};
use crate::src::wasm::function_body_decoder::{FunctionBody, LoadTransformationKind};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, BranchTableImmediate, CallFunctionImmediate, CallIndirectImmediate, CatchCase,
    ContIndexImmediate, FieldImmediate, GlobalIndexImmediate, HandlerCase, IndexImmediate, MemoryAccessImmediate,
    MemoryCopyImmediate, MemoryIndexImmediate, MemoryInitImmediate, MemoryOrderImmediate, Simd128Immediate,
    SimdLaneImmediate, StringConstImmediate, StructIndexImmediate, TableCopyImmediate, TableIndexImmediate,
    TableInitImmediate, TagIndexImmediate, ValueBase_NoValidationTag, WasmDecoder,
    WasmFullDecoder_NoValidationTag_6328, wasm_ControlBase_e00a7,
};
use crate::src::wasm::turboshaft_graph_interface::{ArrayIndexImmediateToWriteBarrier, FieldImmediateToWriteBarrier};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, HeapType, IndependentHeapType, LoadType, ModuleTypeIndex, StoreType, ValueType,
    kNonNullable, kNullable,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_linkage::kWasmInstanceDataParameterIndex;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::{WasmArray, WasmFuncRef, WasmNull, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{
    TrapReason, WasmOpcode, kExprAnyConvertExtern, kExprExternConvertAny, kExprF32Abs, kExprF32Add, kExprF32Ceil,
    kExprF32ConvertF64, kExprF32CopySign, kExprF32Div, kExprF32Eq, kExprF32Floor, kExprF32Ge, kExprF32Gt, kExprF32Le,
    kExprF32Lt, kExprF32Max, kExprF32Min, kExprF32Mul, kExprF32Ne, kExprF32NearestInt, kExprF32Neg,
    kExprF32ReinterpretI32, kExprF32SConvertI32, kExprF32SConvertI64, kExprF32Sqrt, kExprF32Sub, kExprF32Trunc,
    kExprF32UConvertI32, kExprF32UConvertI64, kExprF64Abs, kExprF64Add, kExprF64Ceil, kExprF64ConvertF32,
    kExprF64CopySign, kExprF64Div, kExprF64Eq, kExprF64Floor, kExprF64Ge, kExprF64Gt, kExprF64Le, kExprF64Lt,
    kExprF64Max, kExprF64Min, kExprF64Mul, kExprF64Ne, kExprF64NearestInt, kExprF64Neg, kExprF64ReinterpretI64,
    kExprF64SConvertI32, kExprF64SConvertI64, kExprF64Sqrt, kExprF64Sub, kExprF64Trunc, kExprF64UConvertI32,
    kExprF64UConvertI64, kExprI32Add, kExprI32And, kExprI32Clz, kExprI32ConvertI64, kExprI32Ctz, kExprI32DivS,
    kExprI32DivU, kExprI32Eq, kExprI32Eqz, kExprI32GeS, kExprI32GeU, kExprI32GtS, kExprI32GtU, kExprI32Ior,
    kExprI32LeS, kExprI32LeU, kExprI32LtS, kExprI32LtU, kExprI32Mul, kExprI32Ne, kExprI32Popcnt,
    kExprI32ReinterpretF32, kExprI32RemS, kExprI32RemU, kExprI32Rol, kExprI32Ror, kExprI32SConvertF32,
    kExprI32SConvertF64, kExprI32SConvertSatF32, kExprI32SConvertSatF64, kExprI32SExtendI16, kExprI32SExtendI8,
    kExprI32Shl, kExprI32ShrS, kExprI32ShrU, kExprI32Sub, kExprI32UConvertF32, kExprI32UConvertF64,
    kExprI32UConvertSatF32, kExprI32UConvertSatF64, kExprI32Xor, kExprI64Add, kExprI64And, kExprI64Clz, kExprI64Ctz,
    kExprI64DivS, kExprI64DivU, kExprI64Eq, kExprI64Eqz, kExprI64GeS, kExprI64GeU, kExprI64GtS, kExprI64GtU,
    kExprI64Ior, kExprI64LeS, kExprI64LeU, kExprI64LtS, kExprI64LtU, kExprI64Mul, kExprI64Ne, kExprI64Popcnt,
    kExprI64ReinterpretF64, kExprI64RemS, kExprI64RemU, kExprI64Rol, kExprI64Ror, kExprI64SConvertF32,
    kExprI64SConvertF64, kExprI64SConvertI32, kExprI64SConvertSatF32, kExprI64SConvertSatF64, kExprI64SExtendI16,
    kExprI64SExtendI32, kExprI64SExtendI8, kExprI64Shl, kExprI64ShrS, kExprI64ShrU, kExprI64Sub, kExprI64UConvertF32,
    kExprI64UConvertF64, kExprI64UConvertI32, kExprI64UConvertSatF32, kExprI64UConvertSatF64, kExprI64Xor,
    kExprRefAsNonNull, kExprRefEq, kExprRefIsNull,
};
use crate::src::wasm::wasm_result::WasmError;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInJSInliningReducer_25a5 {
    pub base: SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_0d5c>>,
    /// Caller frame state set by REDUCE_INPUT_GRAPH(Call), consumed by the
    /// immediately following REDUCE(Call) within the same ReduceInputGraphCall
    /// invocation (crbug.com/493307329).
    pub pending_caller_frame_state_: OptionalV<EagerFrameState>,
    pub current_wasm_source_position_: SourcePosition,
}

impl WasmInJSInliningReducer_25a5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_0d5c>>::turboshaft_ctor_41710(
            this as *mut SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_0d5c>>,
        );
        (*this).pending_caller_frame_state_ = OptionalV::<EagerFrameState>::new();
        (*this).current_wasm_source_position_ = SourcePosition::Unknown();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_0d5c>>::turboshaft_dtor_778f5(
            this as *mut SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_0d5c>>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_242c {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_242c
    }

    /// Strip ProcessWasmArgumentOp, returning just the unwrapped value so the op
    /// never survives to the instruction selector. The eager frame state is
    /// recovered by REDUCE_INPUT_GRAPH(Call) which has direct access to the input
    /// graph CallOp and its arguments.
    #[inline]
    pub unsafe fn ReduceProcessWasmArgument(
        this: *mut Self,
        value: V<Object>,
        frame_state: V<EagerFrameState>,
    ) -> V<Object> {
        // TODO(493307329): It would be cleaner to let the ProcessWasmArgument
        // actually perform the argument conversion, and get rid of the weird logic
        // in REDUCE_INPUT_GRAPH(Call). The ProcessWasmArgument should lower to the
        // actual argument conversion (the FromJS() logic) and then the reducer for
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
    pub unsafe fn ReduceInputGraphCall(this: *mut Self, ig_index: OpIndex, op: *const CallOp) -> OpIndex {
        if !(*(*op).descriptor).js_wasm_call_parameters.is_null() {
            let range_1 = CallOp::arguments(op);
            for arg in rt::values(range_1.begin(), range_1.end()) {
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ProcessWasmArgumentOp>::turboshaft_opcode_d6c26 },
                >(Graph::Get_const(Assembler_GraphVisitor_242c::input_graph(Self::Asm(this)), arg))
                {
                    (*this).pending_caller_frame_state_ = OptionalV::<EagerFrameState>::new_T::<EagerFrameState>(
                        GraphVisitor::<Self>::turboshaft_MapToNewGraph_T_i32_263_08e55::<EagerFrameState>(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4,
                            ProcessWasmArgumentOp::frame_state(Operation::Cast_const::<ProcessWasmArgumentOp>(
                                Graph::Get_const(Assembler_GraphVisitor_242c::input_graph(Self::Asm(this)), arg),
                            )),
                            -1,
                        ),
                    );
                    break;
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_0d5c>::turboshaft_ReduceInputGraphCall_OpIndex_CallOp_ref_d8798(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceCall(
        this: *mut Self,
        callee: V<CallTarget>,
        frame_state: OptionalV<LazyFrameState>,
        arguments: base_Vector_d161b<OpIndex>,
        descriptor: *const TSCallDescriptor,
        effects: OpEffects,
    ) -> V<Any> {
        // Consume the caller frame state stashed by REDUCE_INPUT_GRAPH(Call).
        let caller_frame_state = (*this).pending_caller_frame_state_;
        (*this).pending_caller_frame_state_ = OptionalV::<EagerFrameState>::new();
        if !(*descriptor).js_wasm_call_parameters.is_null() {
            // The only way we attach this metadata is in the Turbolev frontend when
            // JS-to-Wasm wrapper inlining is enabled.
            rt::check!((*v8_flags.p()).turbolev.to_bool(), V8_Fatal, c"v8_flags.turbolev");
            rt::check!(
                (*v8_flags.p()).wasm_in_js_inlining_wrapper.to_bool(),
                V8_Fatal,
                c"v8_flags.wasm_in_js_inlining_wrapper"
            );
            // We need a `FrameState` for building correct stack traces when inlining
            // potentially trapping Wasm operations.
            rt::check!(frame_state.base.has_value(), V8_Fatal, c"frame_state.has_value()");
            let native_module = JSWasmCallParameters::native_module((*descriptor).js_wasm_call_parameters);
            let module = NativeModule::module(native_module);
            // The `WasmModule` on the `PipelineData` (set by the Turbolev frontend)
            // and the one from the `NativeModule` should be the same.
            let _cmp =
                CmpEQImpl_bedd(PipelineData::wasm_module(Assembler_GraphVisitor_242c::data(Self::Asm(this))), module);
            rt::check!(_cmp, V8_Fatal, c"Asm(). data()->wasm_module() == module");
            let func_idx = JSWasmCallParameters::function_index((*descriptor).js_wasm_call_parameters) as u32;
            let js_context = V::<Context>::Cast(*arguments.op_index(arguments.size().wrapping_sub(1)));
            // Prepare data for the Wasm-in-JS body inlining, if enabled.
            let mut inlined_function_data = __Cr_optional_15d95::<WasmInlinedFunctionData>::__Cr_new_0c043();
            if (*v8_flags.p()).wasm_in_js_inlining_body.to_bool() {
                let origin = Assembler_GraphVisitor_242c::current_operation_origin(Self::Asm(this));
                rt::check!(origin.base.valid(), V8_Fatal, c"origin.valid()");
                let call_pos = *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_const_67144(
                    Graph::source_positions_const(Assembler_GraphVisitor_242c::input_graph(Self::Asm(this))),
                    origin.base,
                );
                rt::check!(call_pos.IsKnown(), V8_Fatal, c"call_pos.IsKnown()");
                let wasm_inlined_frame_state = Self::CreateWasmInlinedIntoJSFrameState(
                    this,
                    js_context,
                    frame_state.value(),
                    JSWasmCallParameters::shared_fct_info((*descriptor).js_wasm_call_parameters),
                );
                __Cr_optional_15d95::<WasmInlinedFunctionData>::__Cr_op_assign_T_444_0ee33(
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
            // The Wasm-in-JS body inlining may still bailout in `TryInlineWasmBody`.
            let func = vector_WasmFunction::op_index_const(&raw const (*module).functions, func_idx as usize);
            let sig_id = WasmModule::canonical_sig_id(module, (*func).sig_index);
            let sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_id);
            let kInliningIntoJs = true;
            rt::local!(builder, WasmWrapperTSGraphBuilder<Assembler_GraphVisitor_242c>);
            WasmWrapperTSGraphBuilder::<Assembler_GraphVisitor_242c>::ctor(
                builder,
                Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)),
                Self::Asm(this),
                sig,
                kInliningIntoJs,
                inlined_function_data,
            );
            let continuation_frame_state =
                Self::CreateJSWasmCallBuiltinContinuationFrameState(this, js_context, frame_state.value(), sig);
            // When inlining into JS, pass the caller frame state (a pre-call Maglev
            // checkpoint) so that we can deopt if a parameter conversion fails
            // (crbug.com/493307329). For numeric types, this enables eager deopt
            // guards that eagerly deopt if we fall off the conversion fastpath, e.g.,
            // not Smi or HeapNumber. In particular, we do not call builtins that
            // could transitively cause a lazy deopt via valueOf/Symbol.toPrimitive.
            rt::check!(
                Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) <= 0
                    || caller_frame_state.base.has_value(),
                V8_Fatal,
                c"sig->parameter_count() > 0 implies caller_frame_state.has_value()"
            );
            let result = WasmWrapperTSGraphBuilder::<Assembler_GraphVisitor_242c>::turboshaft_BuildJSToWasmWrapper_Handle_WasmInternalFunction_V_Context_Vector_co_be7fe(builder, JSWasmCallParameters::internal_function((*descriptor).js_wasm_call_parameters), js_context, arguments, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(continuation_frame_state), (*descriptor).lazy_deopt_on_throw, caller_frame_state);
            // The wrapper inlining will always succeed and produce a JS value, except
            // if the wrapper or body inlining _unconditionally_ produced a trap /
            // type error and we are thus in unreachable code.
            let _cmp = CmpEQImpl_bool_bool(
                !result.base.valid(),
                Assembler_GraphVisitor_242c::generating_unreachable_operations(Self::Asm(this)),
            );
            rt::check!(_cmp, V8_Fatal, c"!result.valid() == Asm(). generating_unreachable_operations()");
            return result;
        }
        // Do not inline this particular call (because of a bailout or because it
        // is not a Wasm call to begin with.)
        V::<Any>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_0d5c>::ReduceCall_V_CallTarget_aee2(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>,
            callee,
            frame_state,
            arguments,
            descriptor,
            effects,
        ))
    }

    #[inline]
    pub unsafe fn set_current_wasm_source_position(this: *mut Self, pos: SourcePosition) {
        (*this).current_wasm_source_position_ = pos;
    }

    #[inline]
    pub unsafe fn GetSourcePositionFor(this: *mut Self, index: OpIndex) -> SourcePosition {
        if (*this).current_wasm_source_position_.IsKnown() {
            return (*this).current_wasm_source_position_;
        }
        GraphEmitter_2384::turboshaft_GetSourcePositionFor_OpIndex_fa773(this as *mut GraphEmitter_2384, index)
    }

    pub unsafe fn TryInlineWasmBody(
        this: *mut Self,
        inlined_data: *const WasmInlinedFunctionData,
        arguments: base_Vector_d161b<OpIndex>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> WasmBodyInliningResult {
        let native_module = (*inlined_data).native_module;
        let func_idx = (*inlined_data).function_index;
        let mut frame_state = (*inlined_data).js_caller_frame_state;
        let module = NativeModule::module(native_module);
        let func = vector_WasmFunction::op_index_const(&raw const (*module).functions, func_idx as usize);
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 14>(
                        op_shl_StdoutStream_7d60(
                            op_shl_i8_array_ref::<StdoutStream, 12>(
                                op_shl_StdoutStream_string_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 28>(
                                                t_1.live(),
                                                c"Considering Wasm function [".as_ptr() as *const [i8; 28],
                                            ),
                                            func_idx,
                                        ),
                                        c"] ".as_ptr() as *const [i8; 3],
                                    ),
                                    {
                                        JSInliner::WasmFunctionNameForTrace(t_2.p(), native_module, func_idx as i32);
                                        t_2.live()
                                    },
                                ),
                                c" of module ".as_ptr() as *const [i8; 12],
                            ),
                            module,
                        ),
                        c" for inlining".as_ptr() as *const [i8; 14],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        // TODO(353475584): Support 32-bit platforms by using `Int64LoweringReducer`
        // in the JS pipeline.
        if !Is64() {
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_3, StdoutStream);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 51>(
                            t_3.live(),
                            c"- not inlining: 32-bit platforms are not supported".as_ptr() as *const [i8; 51],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return WasmBodyInliningResult::Failed();
        }
        if func_idx < (*module).num_imported_functions {
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_4, StdoutStream);
                    StdoutStream::ctor(t_4.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 45>(
                            t_4.live(),
                            c"- not inlining: call to an imported function".as_ptr() as *const [i8; 45],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return WasmBodyInliningResult::Failed();
        }
        let has_current_catch_block = !Assembler_GraphVisitor_242c::current_catch_block(Self::Asm(this)).is_null();
        if *StrongAlias::<LazyDeoptOnThrowTag, bool>::to_bool_ref(&raw const lazy_deopt_on_throw) {
            // Maglev either emits a catch block or uses lazy deopt on throw, but never
            // both.
            // TODO(mliedtke,dlehmann): Support lazy deopts in Wasm in order to allow
            // inlining calls that have LazyDeoptOnThrow{true}.
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_5, StdoutStream);
                    StdoutStream::ctor(t_5.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 56>(
                            t_5.live(),
                            c"- not inlining: call marked with LazyDeoptOnThrow{true}".as_ptr() as *const [i8; 56],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return WasmBodyInliningResult::Failed();
        }
        if has_current_catch_block {
            // TODO(dlehmann): Currently, we never inline into try-blocks due to Wasm
            // traps ignoring catch handlers in the inlined JS frame.
            // Relax this in the future (but this would be an extension over the old
            // Turbofan inlining, so it's not in the MVP.)
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_6, StdoutStream);
                    StdoutStream::ctor(t_6.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 45>(
                            t_6.live(),
                            c"- not inlining: a current catch block is set".as_ptr() as *const [i8; 45],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return WasmBodyInliningResult::Failed();
        }
        let module_bytes = NativeModule::wire_bytes(native_module);
        let start = module_bytes.begin().offset((*func).code.offset() as isize);
        let end = module_bytes.begin().offset((*func).code.end_offset() as isize);
        let func_body = FunctionBody::new((*func).sig, (*func).code.offset(), start, end);
        let mut env = CompilationEnv::ForModule(native_module);
        let _env = rt::guard(&raw mut env);
        let mut detected = WasmDetectedFeatures::new();
        // JS-to-Wasm wrapper inlining doesn't support multi-value at the moment,
        // so we should never reach here with more than 1 return value.
        let mut arguments_without_instance = arguments.SubVectorFrom(1);
        let mut trusted_instance_data =
            V::<WasmTrustedInstanceData>::new_OpIndex(*arguments.op_index(kWasmInstanceDataParameterIndex as usize));
        let inlinee_body_and_rest = Assembler_GraphVisitor_242c::NewBlock(Self::Asm(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Goto_Block_ptr_0197c(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            inlinee_body_and_rest,
        );
        // First pass: Decode Wasm body to see if we could inline or would bail out.
        // Emit into an unreachable block. We are not interested in the operations at
        // this point, only in the decoder status afterwards.
        let unreachable = Assembler_GraphVisitor_242c::NewBlock(Self::Asm(this));
        Assembler_GraphVisitor_242c::Bind(Self::Asm(this), unreachable, SourceLocation::CurrentIfDebug());
        {
            rt::local!(can_inline_decoder, WasmFullDecoder_NoValidationTag_6328);
            WasmFullDecoder_NoValidationTag_6328::ctor_b52a(
                can_inline_decoder,
                Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)),
                env.module,
                env.enabled_features,
                &raw mut detected,
                &raw const func_body,
                Self::Asm(this),
                &raw mut arguments_without_instance,
                &raw mut trusted_instance_data,
                &raw mut frame_state,
                SourcePosition_kNotInlined_.p(),
            );
            let _can_inline_decoder = rt::guard(can_inline_decoder);
            WasmFullDecoder_NoValidationTag_6328::wasm_Decode_0117a(can_inline_decoder);
            // The function was already validated, so decoding can only fail if we
            // bailed out due to an unsupported instruction.
            if !Decoder::ok(can_inline_decoder as *const Decoder) {
                if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                    {
                        rt::temp!(t_7, StdoutStream);
                        StdoutStream::ctor(t_7.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_string_0(
                                op_shl_i8_array_ref::<StdoutStream, 17>(
                                    t_7.live(),
                                    c"- not inlining: ".as_ptr() as *const [i8; 17],
                                ),
                                WasmError::message(Decoder::error(can_inline_decoder as *const Decoder)),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                Assembler_GraphVisitor_242c::Bind(
                    Self::Asm(this),
                    inlinee_body_and_rest,
                    SourceLocation::CurrentIfDebug(),
                );
                return WasmBodyInliningResult::Failed();
            }
        }
        // The inlining succeeded, register the inlined Wasm function in the
        // compilation info.
        let mut inlining_id = OptimizedCompilationInfo::AddInlinedFunction(
            PipelineData::info(Assembler_GraphVisitor_242c::data(Self::Asm(this))),
            (*inlined_data).shared_fct_info,
            Handle::<BytecodeArray>::new(),
            (*inlined_data).call_pos,
        );
        // Second pass: Actually emit the inlinee instructions now.
        Assembler_GraphVisitor_242c::Bind(Self::Asm(this), inlinee_body_and_rest, SourceLocation::CurrentIfDebug());
        rt::local!(emitting_decoder, WasmFullDecoder_NoValidationTag_6328);
        WasmFullDecoder_NoValidationTag_6328::ctor_277d(
            emitting_decoder,
            Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)),
            env.module,
            env.enabled_features,
            &raw mut detected,
            &raw const func_body,
            Self::Asm(this),
            &raw mut arguments_without_instance,
            &raw mut trusted_instance_data,
            &raw mut frame_state,
            &raw mut inlining_id,
        );
        let _emitting_decoder = rt::guard(emitting_decoder);
        WasmFullDecoder_NoValidationTag_6328::wasm_Decode_0117a(emitting_decoder);
        PipelineData::set_wasm_in_js_inlined_any_body(Assembler_GraphVisitor_242c::data(Self::Asm(this)));
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_8, StdoutStream);
                StdoutStream::ctor(t_8.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 25>(
                        t_8.live(),
                        c"- inlining Wasm function".as_ptr() as *const [i8; 25],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        WasmInJsInliningInterface_f3d6::result(WasmFullDecoder_NoValidationTag_6328::interface(emitting_decoder))
    }

    pub unsafe fn CreateWasmInlinedIntoJSFrameState(
        this: *mut Self,
        js_context: V<Context>,
        outer_frame_state: V<LazyFrameState>,
        shared_function_info: SharedFunctionInfoRef,
    ) -> V<EagerFrameState> {
        // Wasm functions don't have JavaScript parameters or locals.
        // The only important part of the `FrameState` is the `SharedFunctionInfo`
        // and `FrameStateType`.
        let kParameterCount: u16 = 0;
        let kMaxArguments: u16 = 0;
        let kLocalCount: i32 = 0;
        let frame_type = frame_state_type::kWasmInlinedIntoJS;
        let bytecode_array_handle = Handle::<BytecodeArray>::new();
        let zone = ZoneWithName::to_Zone_ptr(PipelineData::compilation_zone(Assembler_GraphVisitor_242c::data(
            Self::Asm(this),
        )));
        let frame_state_function_info = Zone::internal_New_T_102_41a51::<FrameStateFunctionInfo>(
            zone,
            FrameStateFunctionInfo::new(
                frame_type,
                kParameterCount,
                kMaxArguments,
                kLocalCount,
                SharedFunctionInfoRef::object(&raw const shared_function_info),
                MaybeHandle::<BytecodeArray>::new_T_39::<BytecodeArray>(bytecode_array_handle),
                0,
                u32::MAX,
            ),
        ) as *const FrameStateFunctionInfo;
        let frame_state_info = Zone::internal_New_T_102_41a51::<FrameStateInfo>(
            zone,
            FrameStateInfo::new(BytecodeOffset::None_(), OutputFrameStateCombine::Ignore(), frame_state_function_info),
        ) as *const FrameStateInfo;
        // We are adding several dummy inputs to the `FrameState` here to satisfy
        // invariants in, e.g. the `InstructionSelector`, even though we never
        // actually deopt to an inlined Wasm function.
        // This `FrameState` is just required for accurate stack traces.
        rt::local!(builder, FrameStateData_Builder);
        FrameStateData_Builder::ctor(builder);
        let _builder = rt::guard(builder);
        FrameStateData_Builder::AddParentFrameState(
            builder,
            V_AnyFrameState::new_T::<LazyFrameState>(outer_frame_state),
        );
        // Closure.
        FrameStateData_Builder::AddInput(
            builder,
            MachineType::AnyTagged(),
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Undefined, 0>(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            )
            .base,
        );
        FrameStateData_Builder::AddInput(builder, MachineType::AnyTagged(), js_context.base);
        // Dummy param, probably for accumulator in Ignition.
        FrameStateData_Builder::AddUnusedRegister(builder);
        let kInlined = true;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_FrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_e3d35::<EagerFrameState>(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, FrameStateData_Builder::Inputs(builder), kInlined, FrameStateData_Builder::AllocateFrameStateData(builder, frame_state_info, zone))
    }

    pub unsafe fn CreateJSWasmCallBuiltinContinuationFrameState(
        this: *mut Self,
        js_context: V<Context>,
        outer_frame_state: V<LazyFrameState>,
        signature: *const CanonicalSig,
    ) -> V<LazyFrameState> {
        let kParameterCount: u16 = 0;
        let kLocalCount: i32 = 0;
        let frame_type = frame_state_type::kJSToWasmBuiltinContinuation;
        let shared = Handle::<SharedFunctionInfo>::new();
        let zone = ZoneWithName::to_Zone_ptr(PipelineData::compilation_zone(Assembler_GraphVisitor_242c::data(
            Self::Asm(this),
        )));
        let frame_state_function_info = Zone::internal_New_T_102_41a51::<JSToWasmFrameStateFunctionInfo>(
            zone,
            JSToWasmFrameStateFunctionInfo::new(frame_type, kParameterCount, kLocalCount, shared, signature),
        ) as *const FrameStateFunctionInfo;
        let frame_state_info = Zone::internal_New_T_102_41a51::<FrameStateInfo>(
            zone,
            FrameStateInfo::new(
                Builtins::GetContinuationBytecodeOffset(builtin::JSToWasmLazyDeoptContinuation),
                OutputFrameStateCombine::Ignore(),
                frame_state_function_info,
            ),
        ) as *const FrameStateInfo;
        rt::local!(builder, FrameStateData_Builder);
        FrameStateData_Builder::ctor(builder);
        let _builder = rt::guard(builder);
        FrameStateData_Builder::AddParentFrameState(
            builder,
            V_AnyFrameState::new_T::<LazyFrameState>(outer_frame_state),
        );
        // Closure
        FrameStateData_Builder::AddInput(
            builder,
            MachineType::AnyTagged(),
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Undefined, 0>(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            )
            .base,
        );
        FrameStateData_Builder::AddInput(builder, MachineType::AnyTagged(), js_context.base);
        let kInlined = true;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_FrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_e3d35::<LazyFrameState>(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, FrameStateData_Builder::Inputs(builder), kInlined, FrameStateData_Builder::AllocateFrameStateData(builder, frame_state_info, zone))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: ValueBase_NoValidationTag,
    pub op: V<Any>,
}

impl Value {
    #[inline]
    pub unsafe fn get<T: Copy>(self) -> V<T> { V::<T>::Cast_T::<Any>(self.op) }

    #[inline]
    pub unsafe fn new(args: *const u8, args_2: ValueType) -> Self {
        Self { base: ValueBase_NoValidationTag::new(args, args_2), op: V::<Any>::Invalid() }
    }

    #[inline]
    pub unsafe fn new_u8_ptr_ref_7b5e(args: *const u8, args_2: IndependentHeapType) -> Self {
        Self { base: ValueBase_NoValidationTag::new(args, args_2.base.to_ValueType()), op: V::<Any>::Invalid() }
    }

    #[inline]
    pub unsafe fn new_mutrtcvoid_8c40(args: *mut *mut rt::c_void, args_2: IndependentHeapType) -> Self {
        Self {
            base: ValueBase_NoValidationTag::new(std::ptr::null::<u8>(), args_2.base.to_ValueType()),
            op: V::<Any>::Invalid(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInJsInliningInterface_f3d6 {
    pub asm_: *mut Assembler_GraphVisitor_242c,
    /// Since we don't have support for blocks and control-flow yet, this is
    /// essentially a stripped-down version of `ssa_env_` from
    /// `TurboshaftGraphBuildingInterface`.
    pub locals_: ZoneVector<OpIndex>,
    /// The arguments passed to the to-be-inlined function, _excluding_ the
    /// Wasm instance.
    pub arguments_: base_Vector_d161b<OpIndex>,
    pub trusted_instance_data_: V<WasmTrustedInstanceData>,
    pub frame_state_: V<EagerFrameState>,
    pub inlining_id_: i32,
    /// Populated only after decoding finished successfully, i.e., didn't bail out.
    pub result_: WasmBodyInliningResult,
}

impl WasmInJsInliningInterface_f3d6 {
    #[inline]
    pub unsafe fn new(
        assembler: *mut Assembler_GraphVisitor_242c,
        arguments: base_Vector_d161b<OpIndex>,
        trusted_instance_data: V<WasmTrustedInstanceData>,
        frame_state: V<EagerFrameState>,
        inlining_id: i32,
    ) -> Self {
        Self {
            asm_: assembler,
            locals_: ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_242c::phase_zone(assembler)),
            arguments_: arguments,
            trusted_instance_data_: trusted_instance_data,
            frame_state_: frame_state,
            inlining_id_: inlining_id,
            result_: WasmBodyInliningResult::Failed(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // End of inlining the Wasm function, so unset the Wasm source position.
        WasmInJSInliningReducer_25a5::set_current_wasm_source_position(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base,
            SourcePosition::Unknown(),
        );
    }

    #[inline]
    pub unsafe fn result(this: *const Self) -> WasmBodyInliningResult { (*this).result_ }

    #[inline]
    pub unsafe fn Bailout(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328) {
        Decoder::errorf_const_i8_ptr(
            decoder as *mut Decoder,
            c"unsupported operation: %s".as_ptr(),
            WasmFullDecoder_NoValidationTag_6328::SafeOpcodeNameAt(decoder, Decoder::pc(decoder as *const Decoder)),
        );
    }

    #[inline]
    pub unsafe fn StartFunction(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328) {
        // Make sure we have a source positions for generated code before the first
        // Wasm opcode, e.g., initializing locals.
        Self::set_current_wasm_source_position(this, decoder);
        ZoneVector::<OpIndex>::internal_resize_usize_cbf54(
            &raw mut (*this).locals_,
            WasmDecoder::<Decoder_NoValidationTag, 0>::num_locals(
                decoder as *const WasmDecoder<Decoder_NoValidationTag, 0>,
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
        let _cmp =
            CmpLEImpl_usize_usize((*this).arguments_.size(), ZoneVector::<OpIndex>::size(&raw const (*this).locals_));
        rt::check!(_cmp, V8_Fatal, c"arguments_.size() <= locals_.size()");
        let mut i: usize = 0;
        while i < (*this).arguments_.size() {
            let type_ = Signature::<ValueType>::GetParam((*decoder).base.sig_, i);
            let mut arg = V::<Any>::new_OpIndex(*(*this).arguments_.op_index(i));
            if type_.base.is_ref() {
                arg = V::<Any>::new_T::<Object>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::AnnotateWasmType_Object(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        V::<Object>::Cast_T::<Any>(arg),
                        type_,
                    ),
                );
            }
            *ZoneVector::<OpIndex>::op_index(&raw mut (*this).locals_, i) = arg.base;
            i = i.wrapping_add(1);
        }
        // Initialize the non-parameter locals.
        let mut index = Signature::<ValueType>::parameter_count((*decoder).base.sig_) as u32;
        let _cmp = CmpEQImpl_usize(index, (*this).arguments_.size());
        rt::check!(_cmp, V8_Fatal, c"index == arguments_.size()");
        while index
            < WasmDecoder::<Decoder_NoValidationTag, 0>::num_locals(
                decoder as *const WasmDecoder<Decoder_NoValidationTag, 0>,
            )
        {
            let type_ = WasmDecoder::<Decoder_NoValidationTag, 0>::local_type(
                decoder as *const WasmDecoder<Decoder_NoValidationTag, 0>,
                index,
            );
            let op: V<Any> = if !type_.base.is_defaultable() {
                V::<Any>::new_T::<HeapObject>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_RootConstant_RootIndex_7f25f(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        root_index::kOptimizedOut,
                    ),
                )
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmDefaultValue_ValueType_d4b08(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    type_,
                )
            };
            while index
                < WasmDecoder::<Decoder_NoValidationTag, 0>::num_locals(
                    decoder as *const WasmDecoder<Decoder_NoValidationTag, 0>,
                )
                && WasmDecoder::<Decoder_NoValidationTag, 0>::local_type(
                    decoder as *const WasmDecoder<Decoder_NoValidationTag, 0>,
                    index,
                )
                .op_eq(type_)
            {
                *ZoneVector::<OpIndex>::op_index(&raw mut (*this).locals_, index as usize) = op.base;
                index = index.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn NextInstruction(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328, p2: WasmOpcode) {
        Self::set_current_wasm_source_position(this, decoder);
    }

    #[inline]
    pub unsafe fn UnOp(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        opcode: WasmOpcode,
        value: Value,
        result: *mut Value,
    ) {
        (*result).op = V::<Any>::new_OpIndex(Self::UnOpImpl(this, decoder, opcode, value.op.base, value.base.type_));
    }

    #[inline]
    pub unsafe fn BinOp(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        opcode: WasmOpcode,
        lhs: Value,
        rhs: Value,
        result: *mut Value,
    ) {
        (*result).op = Self::BinOpImpl(this, decoder, opcode, lhs.op.base, rhs.op.base);
    }

    #[inline]
    pub unsafe fn UnOpImpl(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        opcode: WasmOpcode,
        arg: OpIndex,
        input_type: ValueType,
    ) -> OpIndex {
        match opcode {
            kExprI32Eqz => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(arg), ConstOrV_Word32_u32::new(0)).base,
            kExprF32Abs => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Abs_ConstOrV_Float32_f32_bab9b(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(arg)).base,
            kExprF32Neg => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Negate_ConstOrV_Float32_f32_8de5c(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(arg)).base,
            kExprF32Sqrt => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Sqrt_ConstOrV_Float32_f32_5561d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(arg)).base,
            kExprF64Abs => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Abs_ConstOrV_Float64_f64_3dd17(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(arg)).base,
            kExprF64Neg => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Negate_ConstOrV_Float64_f64_82166(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(arg)).base,
            kExprF64Sqrt => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Sqrt_ConstOrV_Float64_f64_5f58d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(arg)).base,
            kExprF64SConvertI32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_18fe8(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(arg)).base,
            kExprF64UConvertI32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_4e801(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(arg)).base,
            kExprF32SConvertI32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ChangeInt32ToFloat32_ConstOrV_Word32_u32_71783(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(arg)).base,
            kExprF32UConvertI32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ChangeUint32ToFloat32_ConstOrV_Word32_u32_b2e4f(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(arg)).base,
            kExprF32ConvertF64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_36629(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(arg)).base,
            kExprF64ConvertF32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ChangeFloat32ToFloat64_ConstOrV_Float32_f32_3cc62(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(arg)).base,
            kExprF32ReinterpretI32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_BitcastWord32ToFloat32_ConstOrV_Word32_u32_dc94d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(arg)).base,
            kExprI32ReinterpretF32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_BitcastFloat32ToWord32_ConstOrV_Float32_f32_7e23d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(arg)).base,
            kExprI32Clz => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32CountLeadingZeros_ConstOrV_Word32_u32_67874(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(arg)).base,
            kExprI32SExtendI8 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32SignExtend8_ConstOrV_Word32_u32_c6540(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(arg)).base,
            kExprI32SExtendI16 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32SignExtend16_ConstOrV_Word32_u32_4d7a1(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(arg)).base,
            kExprRefIsNull => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsNull_V_Object_ValueType_5b95f(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(arg), input_type).base,
            kExprRefAsNonNull => {
                // We abuse ref.as_non_null opcode (which is ordinarily a binary op and
                // not otherwise used in this switch) as a sentinel for the negation of
                // ref.is_null. See `function-body-decoder-impl.h`
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsNull_V_Object_ValueType_5b95f(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(arg), input_type)), ConstOrV_Word32_u32::new(0)).base;
            }
            kExprAnyConvertExtern => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_AnyConvertExtern_V_Object_SharedFlag_bool_302c3(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(arg), input_type.base.is_shared(), input_type.base.is_nullable()).base,
            kExprExternConvertAny => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ExternConvertAny_V_Object_bool_eb294(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(arg), input_type.base.is_nullable()).base,
            // We currently don't support operations that:
            // - could trap,
            // - call a builtin,
            // - need the instance,
            // - require later Int64Lowering (which is currently only compatible with
            //   the Wasm pipeline).
            kExprI32ConvertI64 | kExprI64SConvertI32 | kExprI64UConvertI32 | kExprF64ReinterpretI64 | kExprI64ReinterpretF64 | kExprI64Clz | kExprI64Eqz | kExprI64SExtendI8 | kExprI64SExtendI16 | kExprI64SExtendI32 | kExprI32SConvertF32 | kExprI32UConvertF32 | kExprI32SConvertF64 | kExprI32UConvertF64 | kExprI64SConvertF32 | kExprI64UConvertF32 | kExprI64SConvertF64 | kExprI64UConvertF64 | kExprI32SConvertSatF32 | kExprI32UConvertSatF32 | kExprI32SConvertSatF64 | kExprI32UConvertSatF64 | kExprI64SConvertSatF32 | kExprI64UConvertSatF32 | kExprI64SConvertSatF64 | kExprI64UConvertSatF64 | kExprI32Ctz | kExprI32Popcnt | kExprF32Floor | kExprF32Ceil | kExprF32Trunc | kExprF32NearestInt | kExprF64Floor | kExprF64Ceil | kExprF64Trunc | kExprF64NearestInt | kExprI64Ctz | kExprI64Popcnt | kExprF32SConvertI64 | kExprF32UConvertI64 | kExprF64SConvertI64 | kExprF64UConvertI64 => {
                // Not supported, but we are aware of it. Bailout below.
            }
            _ => {
                // Fuzzers should alert us when we forget ops, but it's not security
                // critical, so we just bailout below as well.
            }
        }
        Self::Bailout(this, decoder);
        V::<Any>::Invalid().base
    }

    #[inline]
    pub unsafe fn BinOpImpl(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        opcode: WasmOpcode,
        lhs: OpIndex,
        rhs: OpIndex,
    ) -> V<Any> {
        match opcode {
            kExprI32Add => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_cf6c4(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32Sub => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8b077(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32Mul => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_5cc3a(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32And => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fbe72(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32Ior => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4de8c(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32Xor => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseXor_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0cf38(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32Shl => {
                // If possible, the bitwise-and gets optimized away later.
                return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_65d89(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fbe72(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::new(0x1f)))));
            }
            kExprI32ShrS => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32ShiftRightArithmetic_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2decc(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fbe72(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::new(0x1f))))),
            kExprI32ShrU => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bb06d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fbe72(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::new(0x1f))))),
            kExprI32Ror => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32RotateRight_ConstOrV_Word32_u32_ConstOrV_Word32_u32_546a0(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fbe72(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::new(0x1f))))),
            kExprI32Rol => {
                if SupportedOperations::word32_rol() {
                    return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32RotateLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f671e(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fbe72(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::new(0x1f)))));
                } else {
                    return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32RotateRight_ConstOrV_Word32_u32_ConstOrV_Word32_u32_546a0(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8b077(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fbe72(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::new(0x1f)))))));
                }
            }
            kExprI32Eq => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32Ne => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))), ConstOrV_Word32_u32::new(0))),
            kExprI32LtS => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_48777(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32LeS => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_45f64(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32LtU => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_94b6d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32LeU => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1902b(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs))),
            kExprI32GtS => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_48777(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs))),
            kExprI32GeS => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_45f64(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs))),
            kExprI32GtU => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_94b6d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs))),
            kExprI32GeU => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1902b(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs))),
            kExprF32CopySign => {
                let lhs_without_sign = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fbe72(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_BitcastFloat32ToWord32_ConstOrV_Float32_f32_7e23d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs))), ConstOrV_Word32_u32::new(0x7fffffff));
                let rhs_sign = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fbe72(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_BitcastFloat32ToWord32_ConstOrV_Float32_f32_7e23d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs))), ConstOrV_Word32_u32::new(0x80000000));
                return V::<Any>::new_T::<FloatWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_BitcastWord32ToFloat32_ConstOrV_Word32_u32_dc94d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4de8c(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(lhs_without_sign), ConstOrV_Word32_u32::new_Word32(rhs_sign)))));
            }
            kExprF32Add => return V::<Any>::new_T::<FloatWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_86d3c(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs))),
            kExprF32Sub => return V::<Any>::new_T::<FloatWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Sub_ConstOrV_Float32_f32_ConstOrV_Float32_f32_27daa(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs))),
            kExprF32Mul => return V::<Any>::new_T::<FloatWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Mul_ConstOrV_Float32_f32_ConstOrV_Float32_f32_09f7f(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs))),
            kExprF32Div => return V::<Any>::new_T::<FloatWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Div_ConstOrV_Float32_f32_ConstOrV_Float32_f32_d0342(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs))),
            kExprF32Eq => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Equal_ConstOrV_Float32_f32_ConstOrV_Float32_f32_fb0bd(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs))),
            kExprF32Ne => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Equal_ConstOrV_Float32_f32_ConstOrV_Float32_f32_fb0bd(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs))), ConstOrV_Word32_u32::new(0))),
            kExprF32Lt => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_aa43f(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs))),
            kExprF32Le => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32LessThanOrEqual_ConstOrV_Float32_f32_ConstOrV_Float32_f32_b3b0b(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs))),
            kExprF32Gt => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_aa43f(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs))),
            kExprF32Ge => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32LessThanOrEqual_ConstOrV_Float32_f32_ConstOrV_Float32_f32_b3b0b(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs))),
            kExprF32Min => return V::<Any>::new_T::<FloatWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Min_ConstOrV_Float32_f32_ConstOrV_Float32_f32_0345c(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs))),
            kExprF32Max => return V::<Any>::new_T::<FloatWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Max_ConstOrV_Float32_f32_ConstOrV_Float32_f32_75c77(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs))),
            kExprF64Add => return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_d6636(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))),
            kExprF64Sub => return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a5fea(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))),
            kExprF64Mul => return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Mul_ConstOrV_Float64_f64_ConstOrV_Float64_f64_d5531(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))),
            kExprF64Div => return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Div_ConstOrV_Float64_f64_ConstOrV_Float64_f64_9de5c(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))),
            kExprF64Eq => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_7af3d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))),
            kExprF64Ne => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_7af3d(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))), ConstOrV_Word32_u32::new(0))),
            kExprF64Lt => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_efbf4(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))),
            kExprF64Le => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_49217(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))),
            kExprF64Gt => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_efbf4(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs))),
            kExprF64Ge => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_49217(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs))),
            kExprF64Min => return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Min_ConstOrV_Float64_f64_ConstOrV_Float64_f64_fc0fe(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))),
            kExprF64Max => return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Max_ConstOrV_Float64_f64_ConstOrV_Float64_f64_ee4da(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs))),
            kExprRefEq => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_7d2cc(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(lhs), V::<MaybeObject>::new_OpIndex(rhs))),
            // We currently don't support operations that:
            // - could trap,
            // - call a builtin,
            // - need the instance,
            // - require later Int64Lowering (which is currently only compatible with
            //   the Wasm pipeline).
            kExprI64Add | kExprI64Sub | kExprI64Mul | kExprI64And | kExprI64Ior | kExprI64Xor | kExprI64Shl | kExprI64ShrS | kExprI64ShrU | kExprI64Ror | kExprI64Rol | kExprI64Eq | kExprI64Ne | kExprI64LtS | kExprI64LeS | kExprI64LtU | kExprI64LeU | kExprI64GtS | kExprI64GeS | kExprI64GtU | kExprI64GeU | kExprF64CopySign | kExprI32DivS | kExprI32DivU | kExprI32RemS | kExprI32RemU | kExprI64DivS | kExprI64DivU | kExprI64RemS | kExprI64RemU => {
                // Not supported, but we are aware of it. Bailout below.
            }
            _ => {
                // Fuzzers should alert us when we forget ops, but it's not security
                // critical, so we just bailout below as well.
            }
        }
        Self::Bailout(this, decoder);
        V::<Any>::Invalid()
    }

    #[inline]
    pub unsafe fn I32Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        value: i32,
    ) {
        (*result).op = V::<Any>::new_T::<WordWithBits<32>>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Constant_i32_de6fa(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                value,
            ),
        );
    }

    #[inline]
    pub unsafe fn I64Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        value: isize,
    ) {
        (*result).op = V::<Any>::new_T::<WordWithBits<64>>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word64Constant_isize_c441b(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                value,
            ),
        );
    }

    #[inline]
    pub unsafe fn F32Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        value: f32,
    ) {
        (*result).op = V::<Any>::new_T::<FloatWithBits<32>>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float32Constant_f32_7b4d3(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                value,
            ),
        );
    }

    #[inline]
    pub unsafe fn F64Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        value: f64,
    ) {
        (*result).op = V::<Any>::new_T::<FloatWithBits<64>>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Constant_f64_a1125(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                value,
            ),
        );
    }

    #[inline]
    pub unsafe fn RefNull(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        type_: ValueType,
        result: *mut Value,
    ) {
        (*result).op = V::<Any>::new_T::<HeapObject>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Null_ValueType_dd717(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                type_,
            ),
        );
    }

    #[inline]
    pub unsafe fn RefFunc(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        function_index: u32,
        result: *mut Value,
    ) {
        (*result).op = V::<Any>::new_T::<WasmFuncRef>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmRefFunc_V_WasmTrustedInstanceData_u32_7e8ab(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, (*this).trusted_instance_data_, function_index));
    }

    #[inline]
    pub unsafe fn RefAsNonNull(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        arg: Value,
        result: *mut Value,
    ) {
        (*result).op = V::<Any>::new_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_AssertNotNull_V_Object_OptionalV_EagerFrameState_ValueType_Tr_213b8(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, arg.get::<Object>(), OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_), arg.base.type_, trap_id::kTrapNullDereference));
    }

    #[inline]
    pub unsafe fn LocalGet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        imm: IndexImmediate,
    ) {
        (*result).op =
            V::<Any>::new_OpIndex(*ZoneVector::<OpIndex>::op_index(&raw mut (*this).locals_, imm.index as usize));
    }

    #[inline]
    pub unsafe fn LocalSet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        value: Value,
        imm: IndexImmediate,
    ) {
        *ZoneVector::<OpIndex>::op_index(&raw mut (*this).locals_, imm.index as usize) = value.op.base;
    }

    #[inline]
    pub unsafe fn LocalTee(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        value: Value,
        result: *mut Value,
        imm: IndexImmediate,
    ) {
        (*result).op = value.op;
        let from_1 = &raw mut (*result).op as *const OpIndex;
        let to_2 = ZoneVector::<OpIndex>::op_index(&raw mut (*this).locals_, imm.index as usize);
        *to_2 = *from_1;
    }

    #[inline]
    pub unsafe fn GlobalGet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        imm: GlobalIndexImmediate,
    ) {
        let shared = (*vector_WasmGlobal::op_index_const(
            &raw const (*(*decoder).base.module_).globals,
            imm.base.index as usize,
        ))
        .shared;
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
            Self::Bailout(this, decoder);
            return;
        }
        (*result).op = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_GlobalGet_V_WasmTrustedInstanceData_WasmGlobal_ptr_6764e(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, (*this).trusted_instance_data_, imm.global);
    }

    #[inline]
    pub unsafe fn GlobalSet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        value: *const Value,
        imm: GlobalIndexImmediate,
    ) {
        let shared = (*vector_WasmGlobal::op_index_const(
            &raw const (*(*decoder).base.module_).globals,
            imm.base.index as usize,
        ))
        .shared;
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
            Self::Bailout(this, decoder);
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_GlobalSet_V_WasmTrustedInstanceData_V_Any_WasmGlobal_ptr_fad3a(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, (*this).trusted_instance_data_, (*value).op, imm.global);
    }

    #[inline]
    pub unsafe fn Forward(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        from: Value,
        to: *mut Value,
    ) {
        (*to).op = from.op;
    }

    #[inline]
    pub unsafe fn DoReturn(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328, drop_values: u32) {
        let return_count = Signature::<ValueType>::return_count((*decoder).base.sig_);
        if return_count == 1 {
            (*this).result_.result = OptionalV::<Any>::new_T::<Any>(
                (*WasmFullDecoder_NoValidationTag_6328::stack_value(
                    decoder,
                    (return_count as u32).wrapping_add(drop_values),
                ))
                .op,
            );
        } else if return_count == 0 {
            // A void function doesn't produce a result. The surrounding JS-to-Wasm
            // wrapper (outside this inlined Wasm body) is responsible for producing
            // the JavaScript `undefined` value.
        } else {
            // We currently don't support wrapper inlining with multi-value returns,
            // so this should never be hit.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        (*this).result_.success = true;
    }

    #[inline]
    pub unsafe fn Trap(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328, reason: TrapReason) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmTrap_OptionalV_EagerFrameState_TrapId_79778(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_), GetTrapIdForTrap(reason));
        // Once we support control-flow in the inlinee, we can't just set the
        // result here, since other blocks / instructions could follow.
        // TODO(dlehmann,353475584): Handle it similar to the
        // `TurboshaftGraphBuildingInterface` for Wasm-in-Wasm inlining. That is,
        // have a `return_block_` and `return_phis_` passed in by the caller
        // and terminator instructions adding phi values and jumping to said block.
        (*this).result_.success = true;
    }

    #[inline]
    pub unsafe fn AssertNullTypecheck(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        obj: *const Value,
        result: *mut Value,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_6378b(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsNull_V_Object_ValueType_5b95f(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, (*obj).get::<Object>(), (*obj).base.type_)), OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_), trap_id::kTrapIllegalCast);
        Self::Forward(this, decoder, *obj, result);
    }

    #[inline]
    pub unsafe fn AssertNotNullTypecheck(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        obj: Value,
        result: *mut Value,
    ) {
        (*result).op = V::<Any>::new_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_AssertNotNull_V_Object_OptionalV_EagerFrameState_ValueType_Tr_213b8(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, obj.get::<Object>(), OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_), obj.base.type_, trap_id::kTrapIllegalCast));
    }

    #[inline]
    pub unsafe fn StructGet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        struct_object: Value,
        field: *const FieldImmediate,
        is_signed: bool,
        result: *mut Value,
    ) {
        (*result).op = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::StructGet_OptionalV_EagerFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            struct_object.get::<Union_WasmStruct_01ff>(),
            OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_),
            (*field).struct_imm.struct_type,
            (*field).struct_imm.base.index,
            (*field).field_imm.index as i32,
            is_signed,
            if struct_object.base.type_.base.is_nullable() { kWithNullCheck } else { kWithoutNullCheck },
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
    }

    #[inline]
    pub unsafe fn StructSet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        struct_object: Value,
        field: *const FieldImmediate,
        field_value: Value,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::StructSet_OptionalV_EagerFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            struct_object.get::<Union_WasmStruct_01ff>(),
            OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_),
            field_value.op,
            (*field).struct_imm.struct_type,
            (*field).struct_imm.base.index,
            (*field).field_imm.index as i32,
            if struct_object.base.type_.base.is_nullable() { kWithNullCheck } else { kWithoutNullCheck },
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            FieldImmediateToWriteBarrier(field),
            struct_set_op_kind::kAssign,
        );
    }

    #[inline]
    pub unsafe fn ArrayGet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        array_obj: Value,
        imm: *const ArrayIndexImmediate,
        index: *const Value,
        is_signed: bool,
        result: *mut Value,
    ) {
        let array_value = array_obj.get::<internal_Union_e13b5<WasmArray, WasmNull>>();
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmBoundsCheckArray_V_Union_WasmArray_WasmNull_V_Word32_ValueType_O_47888(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, array_value, (*index).get::<WordWithBits<32>>(), array_obj.base.type_, OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_));
        (*result).op = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ArrayGet_V_Union_WasmArray_WasmNull_V_Word32_ArrayType_p_df4f7(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, array_value, (*index).get::<WordWithBits<32>>(), (*imm).array_type, is_signed, __Cr_optional_15d95::<u8>::__Cr_new_7944d(), ArrayIndexImmediate::heap_type(imm).base.is_shared());
    }

    #[inline]
    pub unsafe fn ArraySet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        array_obj: Value,
        imm: *const ArrayIndexImmediate,
        index: *const Value,
        value: *const Value,
    ) {
        let array_value = array_obj.get::<internal_Union_e13b5<WasmArray, WasmNull>>();
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmBoundsCheckArray_V_Union_WasmArray_WasmNull_V_Word32_ValueType_O_47888(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, array_value, (*index).get::<WordWithBits<32>>(), array_obj.base.type_, OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ArraySet_V_Union_WasmArray_WasmNull_V_Word32_V_Any_Value_b90ce(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, array_value, (*index).get::<WordWithBits<32>>(), (*value).op, (*(*imm).array_type).element_type(), (*(*imm).array_type).base.is_shared(), __Cr_optional_15d95::<u8>::__Cr_new_7944d(), ArrayIndexImmediateToWriteBarrier(imm), array_set_op_kind::kAssign);
    }

    #[inline]
    pub unsafe fn ArrayLen(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        array_obj: Value,
        result: *mut Value,
    ) {
        (*result).op = V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ArrayLength_V_Union_WasmArray_WasmNull_OptionalV_EagerFrame_e0b9f(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, array_obj.get::<internal_Union_e13b5<WasmArray, WasmNull>>(), OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_), if array_obj.base.type_.base.is_nullable() { kWithNullCheck } else { kWithoutNullCheck }, array_obj.base.type_.base.is_shared()));
    }

    /// Unlike standalone Wasm compilation (which is isolate-independent and
    /// therefore emits runtime loads via `__ RttCanon(managed_object_maps(),
    /// ...)`), Wasm-in-JS inlining compiles for a specific
    /// `WasmTrustedInstanceData` known at compile time, so we can embed the RTT
    /// `Map` directly as a `HeapConstant`.
    #[inline]
    pub unsafe fn RttCanon(this: *mut Self, ref_index: ModuleTypeIndex) -> V<Map> {
        if Assembler_GraphVisitor_242c::generating_unreachable_operations(Self::Asm(this)) {
            return V::<Map>::Invalid();
        }
        let rtt_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                WasmTrustedInstanceData::managed_object_maps(
                    PipelineData::wasm_instance(Assembler_GraphVisitor_242c::data(Self::Asm(this)))
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                ref_index.base.index,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_HeapConstant_T_2471_e085f::<Map>(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<Map>(
                PipelineData::broker(Assembler_GraphVisitor_242c::data(Self::Asm(this))),
                rtt_map,
            ),
        )
    }

    /// TODO(dlehmann): This and other decoder interface method implementations
    /// share a lot of code with the regular Wasm pipeline in
    /// `turboshaft-graph-interface.cc`. Think of a way to DRY, e.g., by moving
    /// functionality into Turboshaft `Assembler::Wasm*()` methods or introducing a
    /// new, common reducer.
    #[inline]
    pub unsafe fn RefCast(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        object: *const Value,
        result: *mut Value,
    ) {
        let target = (*result).base.type_;
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&target.base.is_shared()) {
            Self::Bailout(this, decoder);
            return;
        }
        if (*v8_flags.p()).wasm_assume_ref_cast_succeeds.to_bool() {
            // TODO(14108): Implement type guards.
            Self::Forward(this, decoder, *object, result);
            return;
        }
        let rtt = Self::RttCanon(this, target.ref_index());
        let config = WasmTypeCheckConfig {
            from: (*object).base.type_,
            to: target,
            exactness: GetExactness((*decoder).base.module_, target.heap_type()),
        };
        (*result).op = V::<Any>::new_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmTypeCast_V_Object_OptionalV_Map_OptionalV_EagerFrameStat_8c373(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, (*object).get::<Object>(), OptionalV::<Map>::new_T::<Map>(rtt), OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_), config));
    }

    #[inline]
    pub unsafe fn RefCastAbstract(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        object: *const Value,
        type_: HeapType,
        result: *mut Value,
        null_succeeds: bool,
    ) {
        if (*v8_flags.p()).wasm_assume_ref_cast_succeeds.to_bool() {
            // TODO(14108): Implement type guards.
            Self::Forward(this, decoder, *object, result);
            return;
        }
        // TODO(jkummerow): {type} is redundant.
        let config = WasmTypeCheckConfig {
            from: (*object).base.type_,
            to: ValueType::RefMaybeNull(type_, if null_succeeds { kNullable } else { kNonNullable }),
            exactness: kMayBeSubtype,
        };
        let rtt = V::<Map>::new_OpIndex(OpIndex::Invalid());
        (*result).op = V::<Any>::new_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmTypeCast_V_Object_OptionalV_Map_OptionalV_EagerFrameStat_8c373(&raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, (*object).get::<Object>(), OptionalV::<Map>::new_T::<Map>(rtt), OptionalV::<EagerFrameState>::new_T::<EagerFrameState>((*this).frame_state_), config));
    }

    /// TODO(dlehmann,353475584): Support linear memory in the inlinee.
    #[inline]
    pub unsafe fn LoadMem_LoadType_ref_045c(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut LoadType,
        p3: *mut MemoryAccessImmediate,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        // TODO(dlehmann,353475584): Support linear memory in the inlinee.
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StoreMem_StoreType_ref_2a9b(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut StoreType,
        p3: *mut MemoryAccessImmediate,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn CurrentMemoryPages_a83c(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryIndexImmediate,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn MemoryGrow_c8df(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    /// TODO(dlehmann,353475584): Support control-flow in the inlinee.
    #[inline]
    pub unsafe fn Block_b2f6(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        // TODO(dlehmann,353475584): Support control-flow in the inlinee.
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Loop_adc0(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn If_Value_ref_8495(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Else_e3d1(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrOrRet_u32_ref(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328, p2: *mut u32) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrIf_Value_ref_u32_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut u32,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrTable_195d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut BranchTableImmediate,
        p3: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn FallThruTo_7bb0(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn PopControl_8b46(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Select_Value_ref_3e7b(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    /// TODO(dlehmann,353475584): Support exceptions in the inlinee.
    #[inline]
    pub unsafe fn Try_8d2e(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        // TODO(dlehmann,353475584): Support exceptions in the inlinee.
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Throw_TagIndexImmediate_ref_mutrtcvoid(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TagIndexImmediate,
        p3: *mut *mut rt::c_void,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Rethrow_f037(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn CatchException_6c36(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TagIndexImmediate,
        p3: *mut *mut wasm_ControlBase_e00a7<Value>,
        p4: *mut base_Vector_02473<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Delegate_u32_ref_7868(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut u32,
        p3: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn CatchAll_780c(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn TryTable_483d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn CatchCase_d1fa(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_e00a7<Value>,
        p3: *mut CatchCase,
        p4: *mut base_Vector_02473<Value>,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ThrowRef_Value_ptr(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    /// TODO(dlehmann,353475584): Support non-leaf functions as the inlinee (i.e.,
    /// calls).
    #[inline]
    pub unsafe fn CallDirect_3eb6(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut CallFunctionImmediate,
        p3: *mut *mut rt::c_void,
        p4: *mut *mut Value,
    ) {
        // TODO(dlehmann,353475584): Support non-leaf functions as the inlinee (i.e.,
        // calls).
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ReturnCall_32fb(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut CallFunctionImmediate,
        p3: *mut *mut rt::c_void,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn CallIndirect_Value_ref_4320(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut CallIndirectImmediate,
        p4: *mut *mut rt::c_void,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ReturnCallIndirect_Value_ref_8203(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut CallIndirectImmediate,
        p4: *mut *mut rt::c_void,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn CallRef_Value_ref_0a7b(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *const Signature<ValueType>,
        p4: *mut *mut rt::c_void,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ReturnCallRef_Value_ref_4389(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *const Signature<ValueType>,
        p4: *mut *mut rt::c_void,
    ) {
        Self::Bailout(this, decoder);
    }

    /// Continuations / stack switching:
    #[inline]
    pub unsafe fn ContNew_ad99(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ContIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        // Continuations / stack switching:
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ContBind_0661(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ContIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut rt::c_void,
        p5: *mut ContIndexImmediate,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Resume_8d9d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ContIndexImmediate,
        p3: *mut base_Vector_02473<HandlerCase>,
        p4: *mut Value,
        p5: *mut *mut rt::c_void,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BeginEffectHandlers(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn EndEffectHandlers(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ResumeHandler_HandlerCase_ref_cff6(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *const HandlerCase,
        p3: *mut i32,
        p4: *mut *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ResumeThrow_4674(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ContIndexImmediate,
        p3: *mut TagIndexImmediate,
        p4: *mut base_Vector_02473<HandlerCase>,
        p5: *mut Value,
        p6: *mut *mut rt::c_void,
        p7: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ResumeThrowRef_01c4(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ContIndexImmediate,
        p3: *mut base_Vector_02473<HandlerCase>,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Switch_d1c4(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TagIndexImmediate,
        p3: *mut ContIndexImmediate,
        p4: *mut Value,
        p5: *mut *mut rt::c_void,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Suspend_1779(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TagIndexImmediate,
        p3: *mut *mut rt::c_void,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn AtomicOp_WasmOpcode_ref_f69d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut WasmOpcode,
        p3: *mut *mut rt::c_void,
        p4: *mut usize,
        p5: *mut MemoryAccessImmediate,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn AtomicFence_MemoryOrderImmediate_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryOrderImmediate,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Publish_Value_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Pause(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StructAtomicRMW_WasmOpcode_ref_d34e(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut FieldImmediate,
        p5: *mut Value,
        p6: *mut AtomicMemoryOrder,
        p7: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StructAtomicCompareExchange_WasmOpcode_ref_58d7(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut FieldImmediate,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut AtomicMemoryOrder,
        p8: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StructWait_Value_ref_3885(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut FieldImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayWait_Value_ref_b12c(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut ArrayIndexImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut Value,
        p8: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn WaitqueueNotify_Value_ref_d333(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn WaitqueueNew_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayAtomicRMW_WasmOpcode_ref_dbb9(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut ArrayIndexImmediate,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut AtomicMemoryOrder,
        p8: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayAtomicCompareExchange_WasmOpcode_ref_1666(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut ArrayIndexImmediate,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut Value,
        p8: *mut AtomicMemoryOrder,
        p9: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    /// Bulk memory:
    #[inline]
    pub unsafe fn MemoryInit_2387(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryInitImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        // Bulk memory:
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn MemoryCopy_486f(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryCopyImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn MemoryFill_a8bd(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn DataDrop_IndexImmediate_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut IndexImmediate,
    ) {
        Self::Bailout(this, decoder);
    }

    /// Tables:
    #[inline]
    pub unsafe fn TableGet_Value_ref_e859(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
        p4: *mut TableIndexImmediate,
    ) {
        // Tables:
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn TableSet_Value_ref_e8ce(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut TableIndexImmediate,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn TableInit_f385(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TableInitImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn TableCopy_2d1d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TableCopyImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn TableGrow_d86b(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TableIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn TableFill_5d41(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TableIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn TableSize_0fcc(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TableIndexImmediate,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ElemDrop_IndexImmediate_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut IndexImmediate,
    ) {
        Self::Bailout(this, decoder);
    }

    /// Wasm GC / structs and arrays:
    #[inline]
    pub unsafe fn StructNew_ffce(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut StructIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut rt::c_void,
        p5: *mut *mut Value,
    ) {
        // Wasm GC / structs and arrays:
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StructNewDefault_d1c2(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut StructIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayNew_318d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ArrayIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayNewDefault_878f(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ArrayIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StructAtomicGet<T: Copy>(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut FieldImmediate,
        p4: T,
        p5: *mut AtomicMemoryOrder,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StructAtomicSet_Value_ref_8d6d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut FieldImmediate,
        p4: *mut Value,
        p5: *mut AtomicMemoryOrder,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayAtomicGet<T: Copy>(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut ArrayIndexImmediate,
        p4: *mut Value,
        p5: T,
        p6: *mut AtomicMemoryOrder,
        p7: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayAtomicSet_Value_ref_270e(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut ArrayIndexImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut AtomicMemoryOrder,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayCopy_Value_ref_d49f(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut ArrayIndexImmediate,
        p7: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayFill_31e9(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ArrayIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayNewFixed_0e56(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ArrayIndexImmediate,
        p3: *mut IndexImmediate,
        p4: *mut *mut rt::c_void,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayNewSegment_2571(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ArrayIndexImmediate,
        p3: *mut IndexImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayInitSegment_537b(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ArrayIndexImmediate,
        p3: *mut IndexImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn RefI31_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn I31GetS_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn I31GetU_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn RefGetDesc_1f48(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ModuleTypeIndex,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn RefTest_HeapType_ref_e998(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut *mut Value,
        p5: *mut bool,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn RefTestAbstract_Value_ref_532a(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut HeapType,
        p4: *mut *mut Value,
        p5: *mut bool,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn RefCastDescEq_Value_ref_1a7d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrOnNull(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut u32,
        p4: *mut bool,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrOnNonNull_Value_ref_974a(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
        p4: *mut u32,
        p5: *mut bool,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrOnCast_HeapType_ref_712d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut *mut Value,
        p5: *mut u32,
        p6: *mut bool,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrOnCastDescEq_HeapType_ref_c4a2(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
        p6: *mut u32,
        p7: *mut bool,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrOnCastAbstract_Value_ref_272a(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut HeapType,
        p4: *mut *mut Value,
        p5: *mut u32,
        p6: *mut bool,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrOnCastFail_HeapType_ref_3174(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut *mut Value,
        p5: *mut u32,
        p6: *mut bool,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrOnCastDescEqFail_HeapType_ref_365d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut HeapType,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
        p6: *mut u32,
        p7: *mut bool,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn BrOnCastFailAbstract_Value_ref_ff2f(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut HeapType,
        p4: *mut *mut Value,
        p5: *mut u32,
        p6: *mut bool,
    ) {
        Self::Bailout(this, decoder);
    }

    /// SIMD:
    #[inline]
    pub unsafe fn S128Const_f9d5(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Simd128Immediate,
        p3: *mut *mut Value,
    ) {
        // SIMD:
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn SimdOp_WasmOpcode_ref_8c1d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut WasmOpcode,
        p3: *mut *mut rt::c_void,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn SimdLaneOp_WasmOpcode_ref_f3d2(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut WasmOpcode,
        p3: *mut SimdLaneImmediate,
        p4: *mut base_Vector_d161b<Value>,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Simd8x16ShuffleOp_e132(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Simd128Immediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn LoadTransform_LoadType_ref_4eeb(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut LoadType,
        p3: *mut LoadTransformationKind,
        p4: *mut MemoryAccessImmediate,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn LoadLane_LoadType_ref_5734(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut LoadType,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut MemoryAccessImmediate,
        p6: *mut u8,
        p7: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StoreLane_StoreType_ref_7c55(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut StoreType,
        p3: *mut MemoryAccessImmediate,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut u8,
    ) {
        Self::Bailout(this, decoder);
    }

    /// Strings:
    #[inline]
    pub unsafe fn StringNewWtf8_74d7(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Utf8Variant,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        // Strings:
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringNewWtf8Array_Utf8Variant_ref_87b3(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Utf8Variant,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringNewWtf16_0a80(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringNewWtf16Array_Value_ref_85d0(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringConst_f356(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut StringConstImmediate,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringMeasureWtf8_Utf8Variant_ref_d81e(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Utf8Variant,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringMeasureWtf16_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringEncodeWtf8_d819(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Utf8Variant,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringEncodeWtf8Array_Utf8Variant_ref_e86f(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Utf8Variant,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringEncodeWtf16_bfe8(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringEncodeWtf16Array_Value_ref_ed11(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringConcat_Value_ref_8062(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringEq_Value_ref_6691(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringIsUSVSequence_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringAsWtf8_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewWtf8Advance_Value_ref_0eec(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewWtf8Encode_84a3(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Utf8Variant,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut Value,
        p8: *mut *mut Value,
        p9: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewWtf8Slice_Value_ref_5235(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringAsWtf16_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewWtf16GetCodeUnit_Value_ref_137e(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewWtf16Encode_e2e1(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryIndexImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewWtf16Slice_Value_ref_826e(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringAsIter_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewIterNext_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewIterAdvance_Value_ref_1162(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewIterRewind_Value_ref_80d5(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringViewIterSlice_Value_ref_d0c7(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringCompare_Value_ref_63a9(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringFromCodePoint_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StringHash_Value_ref_Value_ptr_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    /// Misc. proposals:
    #[inline]
    pub unsafe fn TraceInstruction_u32_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *const u32,
    ) {
        // Misc. proposals:
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn WideOp2_WasmOpcode_ref_1dc5(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut *mut Value,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn WideOp4_WasmOpcode_ref_3d18(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut WasmOpcode,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
        p6: *mut Value,
        p7: *mut *mut Value,
        p8: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn set_current_wasm_source_position(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
    ) {
        WasmInJSInliningReducer_25a5::set_current_wasm_source_position(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base,
            SourcePosition::new(WasmFullDecoder_NoValidationTag_6328::position(decoder), (*this).inlining_id_),
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_242c { (*this).asm_ }
}
