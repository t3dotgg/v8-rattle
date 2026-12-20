// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-in-js-inlining-reducer-inl.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::Is64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{
    Vector_HandlerCase, Vector_const_OpIndex, base_Vector_Value_2efc9, base_Vector_const_Value_91c72,
};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::{FunctionSig, Signature_CanonicalValueType};
use crate::src::codegen::source_position::{SourcePosition, SourcePosition_kNotInlined_};
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::frame_states::{
    FrameStateFunctionInfo, FrameStateInfo, FrameStateType, OutputFrameStateCombine, frame_state_type,
};
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_inlining::JSInliner;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_531a, Assembler_GraphVisitor_242c, GraphEmitter_2384,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_6ba4;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Builder;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, OpIndex, OptionalV_Any, OptionalV_EagerFrameState,
    OptionalV_LazyFrameState, OptionalV_Map, V_Any, V_AnyFrameState, V_CallTarget, V_Context, V_EagerFrameState,
    V_LazyFrameState, V_Map, V_MaybeObject, V_Object, V_Union_WasmArray_WasmNull, V_WasmTrustedInstanceData, V_Word32,
    V_bf85,
};
use crate::src::compiler::turboshaft::operations::{
    CallOp, OpEffects, Operation, ProcessWasmArgumentOp, SupportedOperations, TSCallDescriptor, array_set_op_kind,
    struct_set_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable_SourcePosition;
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer_a98b;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_a5ea;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmBodyInliningResult, WasmInlinedFunctionData, WasmWrapperTSGraphBuilder_7f7d,
};
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName_compilation_zone;
use crate::src::compiler::wasm_compiler_definitions::{
    GetExactness, GetTrapIdForTrap, WasmTypeCheckConfig, kMayBeSubtype, kWithNullCheck, kWithoutNullCheck,
};
use crate::src::copies::base::logging::{CmpEQImpl_bedd, CmpEQImpl_u32_usize};
use crate::src::copies::lib::__optional::optional::{optional_AtomicMemoryOrder, optional_WasmInlinedFunctionData};
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_065ab,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_55c31,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_cf692,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d5e32,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_e0e96, endl_i8_char_traits_i8,
    op_shl_StdoutStream_7d60, op_shl_StdoutStream_string_0, op_shl_StdoutStream_u32_0,
};
use crate::src::copies::lib::__vector::vector::{vector_WasmFunction, vector_WasmGlobal};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{Handle_BytecodeArray, Handle_SharedFunctionInfo};
use crate::src::objects::casting::Cast_Map_Object_Tagged;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::roots::roots::root_index;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_body_decoder::{FunctionBody, LoadTransformationKind};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, BranchTableImmediate, CallFunctionImmediate, CallIndirectImmediate, CatchCase,
    ContIndexImmediate, FieldImmediate, GlobalIndexImmediate, HandlerCase, IndexImmediate, MemoryAccessImmediate,
    MemoryCopyImmediate, MemoryIndexImmediate, MemoryInitImmediate, MemoryOrderImmediate, Simd128Immediate,
    SimdLaneImmediate, StringConstImmediate, StructIndexImmediate, TableCopyImmediate, TableIndexImmediate,
    TableInitImmediate, TagIndexImmediate, ValueBase_NoValidationTag, WasmDecoder_NoValidationTag,
    WasmFullDecoder_NoValidationTag_6328, wasm_ControlBase_Value_NoValidationTag_db012,
};
use crate::src::wasm::turboshaft_graph_interface::{ArrayIndexImmediateToWriteBarrier, FieldImmediateToWriteBarrier};
use crate::src::wasm::value_type::{
    CanonicalSig, HeapType, IndependentHeapType, LoadType, ModuleTypeIndex, StoreType, ValueType, kNonNullable,
    kNullable,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_linkage::kWasmInstanceDataParameterIndex;
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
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
use crate::src::zone::zone_containers::ZoneVector_OpIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInJSInliningReducer_25a5 {
    pub base: SimplifiedOptimizationReducer_a98b,
    // Caller frame state set by REDUCE_INPUT_GRAPH(Call), consumed by the
    // immediately following REDUCE(Call) within the same ReduceInputGraphCall
    // invocation (crbug.com/493307329).
    pub pending_caller_frame_state_: OptionalV_EagerFrameState,
    pub current_wasm_source_position_: SourcePosition,
}

impl WasmInJSInliningReducer_25a5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOptimizationReducer_a98b::ctor(this as *mut SimplifiedOptimizationReducer_a98b);
        (*this).pending_caller_frame_state_ = OptionalV_EagerFrameState::new();
        (*this).current_wasm_source_position_ = SourcePosition::Unknown();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOptimizationReducer_a98b::dtor(this as *mut SimplifiedOptimizationReducer_a98b);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_242c {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_242c
    }

    // Strip ProcessWasmArgumentOp, returning just the unwrapped value so the op
    // never survives to the instruction selector. The eager frame state is
    // recovered by REDUCE_INPUT_GRAPH(Call) which has direct access to the input
    // graph CallOp and its arguments.
    #[inline]
    pub unsafe fn ReduceProcessWasmArgument(
        this: *mut Self,
        value: V_Object,
        frame_state: V_EagerFrameState,
    ) -> V_Object {
        // TODO(493307329): It would be cleaner to let the ProcessWasmArgument
        // actually perform the argument conversion, and get rid of the weird logic
        // in REDUCE_INPUT_GRAPH(Call). The ProcessWasmArgument should lower to the
        // actual argument conversion (the FromJS() logic) and then the reducer for
        // the call wouldn't do the argument conversion, but only the result
        // conversion.
        value
    }

    // Intercept the input-graph CallOp to find ProcessWasmArgumentOp arguments
    // and extract the caller frame state (crbug.com/493307329). This runs before
    // inputs are mapped, so we can inspect the input graph directly.
    // The stash is consumed by REDUCE(Call) within the same invocation chain,
    // so no interleaving or multi-call confusion is possible.
    #[inline]
    pub unsafe fn ReduceInputGraphCall(this: *mut Self, ig_index: OpIndex, op: *const CallOp) -> OpIndex {
        if !(*(*op).descriptor).js_wasm_call_parameters.is_null() {
            let range_1 = CallOp::arguments(op);
            for arg in rt::values(range_1.begin(), range_1.end()) {
                if Operation::Is_ProcessWasmArgumentOp(Graph::Get_const(
                    Assembler_GraphVisitor_242c::input_graph(Self::Asm(this)),
                    arg,
                )) {
                    (*this).pending_caller_frame_state_ = OptionalV_EagerFrameState::new_EagerFrameState(
                        GraphVisitor_6ba4::MapToNewGraph_0_EagerFrameState(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4,
                            ProcessWasmArgumentOp::frame_state(Operation::Cast_ProcessWasmArgumentOp_const(
                                Graph::Get_const(Assembler_GraphVisitor_242c::input_graph(Self::Asm(this)), arg),
                            )),
                            -1,
                        ),
                    );
                    break;
                }
            }
        }
        UniformReducerAdapter_a5ea::ReduceInputGraphCall(this as *mut UniformReducerAdapter_a5ea, ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceCall(
        this: *mut Self,
        callee: V_CallTarget,
        frame_state: OptionalV_LazyFrameState,
        arguments: Vector_const_OpIndex,
        descriptor: *const TSCallDescriptor,
        effects: OpEffects,
    ) -> V_Any {
        // Consume the caller frame state stashed by REDUCE_INPUT_GRAPH(Call).
        let caller_frame_state = (*this).pending_caller_frame_state_;
        (*this).pending_caller_frame_state_ = OptionalV_EagerFrameState::new();
        if !(*descriptor).js_wasm_call_parameters.is_null() {
            rt::check!((*v8_flags.p()).turbolev.to_bool(), V8_Fatal, c"v8_flags.turbolev");
            rt::check!(
                (*v8_flags.p()).wasm_in_js_inlining_wrapper.to_bool(),
                V8_Fatal,
                c"v8_flags.wasm_in_js_inlining_wrapper"
            );
            rt::check!(frame_state.base.has_value(), V8_Fatal, c"frame_state.has_value()");
            let native_module = JSWasmCallParameters::native_module((*descriptor).js_wasm_call_parameters);
            let module = NativeModule::module(native_module);
            let _cmp =
                CmpEQImpl_bedd(PipelineData::wasm_module(Assembler_GraphVisitor_242c::data(Self::Asm(this))), module);
            rt::check!(_cmp, V8_Fatal, c"Asm(). data()->wasm_module() == module");
            let func_idx = JSWasmCallParameters::function_index((*descriptor).js_wasm_call_parameters) as u32;
            let js_context = V_Context::Cast(*arguments.op_index(arguments.size().wrapping_sub(1)));
            // Prepare data for the Wasm-in-JS body inlining, if enabled.
            let mut inlined_function_data = optional_WasmInlinedFunctionData::new();
            if (*v8_flags.p()).wasm_in_js_inlining_body.to_bool() {
                let origin = Assembler_GraphVisitor_242c::current_operation_origin(Self::Asm(this));
                rt::check!(origin.base.valid(), V8_Fatal, c"origin.valid()");
                let call_pos = *GrowingOpIndexSidetable_SourcePosition::op_index_const(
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
                optional_WasmInlinedFunctionData::op_assign_WasmInlinedFunctionData_0(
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
            let func: *const WasmFunction =
                vector_WasmFunction::op_index_const(&raw const (*module).functions, func_idx as usize);
            let sig_id = WasmModule::canonical_sig_id(module, (*func).sig_index);
            let sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_id);
            let kInliningIntoJs: bool = true;
            let mut builder = rt::room!(WasmWrapperTSGraphBuilder_7f7d);
            WasmWrapperTSGraphBuilder_7f7d::ctor(
                &raw mut builder,
                Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)),
                Self::Asm(this),
                sig,
                kInliningIntoJs,
                inlined_function_data,
            );
            let continuation_frame_state =
                Self::CreateJSWasmCallBuiltinContinuationFrameState(this, js_context, frame_state.value(), sig);
            rt::check!(
                Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) <= 0
                    || caller_frame_state.base.has_value(),
                V8_Fatal,
                c"sig->parameter_count() > 0 implies caller_frame_state.has_value()"
            );
            let result = WasmWrapperTSGraphBuilder_7f7d::BuildJSToWasmWrapper(
                &raw mut builder,
                JSWasmCallParameters::internal_function((*descriptor).js_wasm_call_parameters),
                js_context,
                arguments,
                OptionalV_LazyFrameState::new_LazyFrameState(continuation_frame_state),
                (*descriptor).lazy_deopt_on_throw,
                caller_frame_state,
            );
            let _cmp = CmpEQImpl_bool_bool(
                !result.base.valid(),
                Assembler_GraphVisitor_242c::generating_unreachable_operations(Self::Asm(this)),
            );
            rt::check!(_cmp, V8_Fatal, c"!result.valid() == Asm(). generating_unreachable_operations()");
            return result;
        }
        // Do not inline this particular call (because of a bailout or because it
        // is not a Wasm call to begin with.)
        V_Any::new_OpIndex(UniformReducerAdapter_a5ea::ReduceCall_V_CallTarget_aee2(
            this as *mut UniformReducerAdapter_a5ea,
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
        GraphEmitter_2384::GetSourcePositionFor(this as *mut GraphEmitter_2384, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: ValueBase_NoValidationTag,
    pub op: V_Any,
}

impl Value {
    #[inline]
    pub unsafe fn get_Object(self) -> V_Object { V_Object::Cast_Any(self.op) }

    #[inline]
    pub unsafe fn get_Union_WasmArray_WasmNull(self) -> V_Union_WasmArray_WasmNull {
        V_Union_WasmArray_WasmNull::Cast_Any(self.op)
    }

    #[inline]
    pub unsafe fn get_89e0(self) -> V_bf85 { V_bf85::Cast_Any(self.op) }

    #[inline]
    pub unsafe fn get_Word32(self) -> V_Word32 { V_Word32::Cast_Any(self.op) }

    #[inline]
    pub unsafe fn new_u8_ptr_ref_7b5e(args: *const u8, args_2: IndependentHeapType) -> Self {
        Self { base: ValueBase_NoValidationTag::new(args, args_2.base.to_ValueType()), op: V_Any::Invalid() }
    }

    #[inline]
    pub unsafe fn new_u8_ptr_ref_ValueType_ref(args: *const u8, args_2: ValueType) -> Self {
        Self { base: ValueBase_NoValidationTag::new(args, args_2), op: V_Any::Invalid() }
    }

    #[inline]
    pub unsafe fn detail_new_u8_ptr_ref_ValueType_u8_ptr_ref_ValueType_ref_212_798b3(
        args: *const u8,
        args_2: ValueType,
    ) -> Self {
        Self { base: ValueBase_NoValidationTag::new(args, args_2), op: V_Any::Invalid() }
    }

    #[inline]
    pub unsafe fn detail_new_u8_ptr_ref_ValueType_u8_ptr_ref_ValueType_ref_212_e6540(
        args: *const u8,
        args_2: ValueType,
    ) -> Self {
        Self { base: ValueBase_NoValidationTag::new(args, args_2), op: V_Any::Invalid() }
    }

    #[inline]
    pub unsafe fn new_mutrtcvoid_8c40(args: *mut *mut rt::c_void, args_2: IndependentHeapType) -> Self {
        Self {
            base: ValueBase_NoValidationTag::new(std::ptr::null::<u8>(), args_2.base.to_ValueType()),
            op: V_Any::Invalid(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInJsInliningInterface_f3d6 {
    pub asm_: *mut Assembler_GraphVisitor_242c,
    // Since we don't have support for blocks and control-flow yet, this is
    // essentially a stripped-down version of `ssa_env_` from
    // `TurboshaftGraphBuildingInterface`.
    pub locals_: ZoneVector_OpIndex,
    // The arguments passed to the to-be-inlined function, _excluding_ the
    // Wasm instance.
    pub arguments_: Vector_const_OpIndex,
    pub trusted_instance_data_: V_WasmTrustedInstanceData,
    pub frame_state_: V_EagerFrameState,
    pub inlining_id_: i32,
    // Populated only after decoding finished successfully, i.e., didn't bail out.
    pub result_: WasmBodyInliningResult,
}

impl WasmInJsInliningInterface_f3d6 {
    #[inline]
    pub unsafe fn new(
        assembler: *mut Assembler_GraphVisitor_242c,
        arguments: Vector_const_OpIndex,
        trusted_instance_data: V_WasmTrustedInstanceData,
        frame_state: V_EagerFrameState,
        inlining_id: i32,
    ) -> Self {
        Self {
            asm_: assembler,
            locals_: ZoneVector_OpIndex::new(Assembler_GraphVisitor_242c::phase_zone(assembler)),
            arguments_: arguments,
            trusted_instance_data_: trusted_instance_data,
            frame_state_: frame_state,
            inlining_id_: inlining_id,
            result_: WasmBodyInliningResult::Failed(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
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
        ZoneVector_OpIndex::resize(
            &raw mut (*this).locals_,
            WasmDecoder_NoValidationTag::num_locals(decoder as *const WasmDecoder_NoValidationTag) as usize,
        );
        let _cmp =
            CmpLEImpl_usize_usize((*this).arguments_.size(), ZoneVector_OpIndex::size(&raw const (*this).locals_));
        rt::check!(_cmp, V8_Fatal, c"arguments_.size() <= locals_.size()");
        let mut i: usize = 0;
        while i < (*this).arguments_.size() {
            let type_ = FunctionSig::GetParam((*decoder).base.sig_, i);
            let mut arg = V_Any::new_OpIndex(*(*this).arguments_.op_index(i));
            if type_.base.is_ref() {
                arg = V_Any::new_Object(AssemblerOpInterface_531a::AnnotateWasmType_Object(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    V_Object::Cast_Any(arg),
                    type_,
                ));
            }
            *ZoneVector_OpIndex::op_index(&raw mut (*this).locals_, i) = arg.base;
            i = i.wrapping_add(1);
        }
        // Initialize the non-parameter locals.
        let mut index = FunctionSig::parameter_count((*decoder).base.sig_) as u32;
        let _cmp = CmpEQImpl_u32_usize(index, (*this).arguments_.size());
        rt::check!(_cmp, V8_Fatal, c"index == arguments_.size()");
        while index < WasmDecoder_NoValidationTag::num_locals(decoder as *const WasmDecoder_NoValidationTag) {
            let type_ = WasmDecoder_NoValidationTag::local_type(decoder as *const WasmDecoder_NoValidationTag, index);
            let mut op = V_Any::new();
            if !type_.base.is_defaultable() {
                op = V_Any::new_HeapObject(AssemblerOpInterface_531a::RootConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    root_index::kOptimizedOut,
                ));
            } else {
                op = AssemblerOpInterface_531a::WasmDefaultValue(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    type_,
                );
            }
            while index < WasmDecoder_NoValidationTag::num_locals(decoder as *const WasmDecoder_NoValidationTag)
                && WasmDecoder_NoValidationTag::local_type(decoder as *const WasmDecoder_NoValidationTag, index)
                    .op_eq(type_)
            {
                *ZoneVector_OpIndex::op_index(&raw mut (*this).locals_, index as usize) = op.base;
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
        (*result).op = V_Any::new_OpIndex(Self::UnOpImpl(this, decoder, opcode, value.op.base, value.base.type_));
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
            kExprI32Eqz => {
                return AssemblerOpInterface_531a::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(arg),
                    ConstOrV_Word32_u32::new(0),
                )
                .base;
            }
            kExprF32Abs => {
                return AssemblerOpInterface_531a::Float32Abs(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(arg),
                )
                .base;
            }
            kExprF32Neg => {
                return AssemblerOpInterface_531a::Float32Negate(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(arg),
                )
                .base;
            }
            kExprF32Sqrt => {
                return AssemblerOpInterface_531a::Float32Sqrt(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(arg),
                )
                .base;
            }
            kExprF64Abs => {
                return AssemblerOpInterface_531a::Float64Abs(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(arg),
                )
                .base;
            }
            kExprF64Neg => {
                return AssemblerOpInterface_531a::Float64Negate(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(arg),
                )
                .base;
            }
            kExprF64Sqrt => {
                return AssemblerOpInterface_531a::Float64Sqrt(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(arg),
                )
                .base;
            }
            kExprF64SConvertI32 => {
                return AssemblerOpInterface_531a::ChangeInt32ToFloat64(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(arg),
                )
                .base;
            }
            kExprF64UConvertI32 => {
                return AssemblerOpInterface_531a::ChangeUint32ToFloat64(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(arg),
                )
                .base;
            }
            kExprF32SConvertI32 => {
                return AssemblerOpInterface_531a::ChangeInt32ToFloat32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(arg),
                )
                .base;
            }
            kExprF32UConvertI32 => {
                return AssemblerOpInterface_531a::ChangeUint32ToFloat32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(arg),
                )
                .base;
            }
            kExprF32ConvertF64 => {
                return AssemblerOpInterface_531a::TruncateFloat64ToFloat32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(arg),
                )
                .base;
            }
            kExprF64ConvertF32 => {
                return AssemblerOpInterface_531a::ChangeFloat32ToFloat64(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(arg),
                )
                .base;
            }
            kExprF32ReinterpretI32 => {
                return AssemblerOpInterface_531a::BitcastWord32ToFloat32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(arg),
                )
                .base;
            }
            kExprI32ReinterpretF32 => {
                return AssemblerOpInterface_531a::BitcastFloat32ToWord32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(arg),
                )
                .base;
            }
            kExprI32Clz => {
                return AssemblerOpInterface_531a::Word32CountLeadingZeros(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(arg),
                )
                .base;
            }
            kExprI32SExtendI8 => {
                return AssemblerOpInterface_531a::Word32SignExtend8(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(arg),
                )
                .base;
            }
            kExprI32SExtendI16 => {
                return AssemblerOpInterface_531a::Word32SignExtend16(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(arg),
                )
                .base;
            }
            kExprRefIsNull => {
                return AssemblerOpInterface_531a::IsNull(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    V_Object::new_OpIndex(arg),
                    input_type,
                )
                .base;
            }
            kExprRefAsNonNull => {
                // We abuse ref.as_non_null opcode (which is ordinarily a binary op and
                // not otherwise used in this switch) as a sentinel for the negation of
                // ref.is_null. See `function-body-decoder-impl.h`
                return AssemblerOpInterface_531a::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::IsNull(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        V_Object::new_OpIndex(arg),
                        input_type,
                    )),
                    ConstOrV_Word32_u32::new(0),
                )
                .base;
            }
            kExprAnyConvertExtern => {
                return AssemblerOpInterface_531a::AnyConvertExtern(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    V_Object::new_OpIndex(arg),
                    input_type.base.is_shared(),
                    input_type.base.is_nullable(),
                )
                .base;
            }
            kExprExternConvertAny => {
                return AssemblerOpInterface_531a::ExternConvertAny(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    V_Object::new_OpIndex(arg),
                    input_type.base.is_nullable(),
                )
                .base;
            }
            kExprI32ConvertI64
            | kExprI64SConvertI32
            | kExprI64UConvertI32
            | kExprF64ReinterpretI64
            | kExprI64ReinterpretF64
            | kExprI64Clz
            | kExprI64Eqz
            | kExprI64SExtendI8
            | kExprI64SExtendI16
            | kExprI64SExtendI32
            | kExprI32SConvertF32
            | kExprI32UConvertF32
            | kExprI32SConvertF64
            | kExprI32UConvertF64
            | kExprI64SConvertF32
            | kExprI64UConvertF32
            | kExprI64SConvertF64
            | kExprI64UConvertF64
            | kExprI32SConvertSatF32
            | kExprI32UConvertSatF32
            | kExprI32SConvertSatF64
            | kExprI32UConvertSatF64
            | kExprI64SConvertSatF32
            | kExprI64UConvertSatF32
            | kExprI64SConvertSatF64
            | kExprI64UConvertSatF64
            | kExprI32Ctz
            | kExprI32Popcnt
            | kExprF32Floor
            | kExprF32Ceil
            | kExprF32Trunc
            | kExprF32NearestInt
            | kExprF64Floor
            | kExprF64Ceil
            | kExprF64Trunc
            | kExprF64NearestInt
            | kExprI64Ctz
            | kExprI64Popcnt
            | kExprF32SConvertI64
            | kExprF32UConvertI64
            | kExprF64SConvertI64
            | kExprF64UConvertI64 => {
                // Not supported, but we are aware of it. Bailout below.
            }
            _ => {}
        }
        Self::Bailout(this, decoder);
        V_Any::Invalid().base
    }

    #[inline]
    pub unsafe fn BinOpImpl(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        opcode: WasmOpcode,
        lhs: OpIndex,
        rhs: OpIndex,
    ) -> V_Any {
        match opcode {
            kExprI32Add => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32Add(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32Sub => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32Sub(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32Mul => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32Mul(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32And => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32BitwiseAnd(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32Ior => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32BitwiseOr(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32Xor => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32BitwiseXor(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32Shl => {
                // If possible, the bitwise-and gets optimized away later.
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32ShiftLeft(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_OpIndex(rhs),
                        ConstOrV_Word32_u32::new(0x1f),
                    )),
                ));
            }
            kExprI32ShrS => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32ShiftRightArithmetic(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_OpIndex(rhs),
                        ConstOrV_Word32_u32::new(0x1f),
                    )),
                ));
            }
            kExprI32ShrU => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32ShiftRightLogical(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_OpIndex(rhs),
                        ConstOrV_Word32_u32::new(0x1f),
                    )),
                ));
            }
            kExprI32Ror => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32RotateRight(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_OpIndex(rhs),
                        ConstOrV_Word32_u32::new(0x1f),
                    )),
                ));
            }
            kExprI32Rol => {
                if SupportedOperations::word32_rol() {
                    return V_Any::new_Word32(AssemblerOpInterface_531a::Word32RotateLeft(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_OpIndex(lhs),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32BitwiseAnd(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_OpIndex(rhs),
                            ConstOrV_Word32_u32::new(0x1f),
                        )),
                    ));
                } else {
                    return V_Any::new_Word32(AssemblerOpInterface_531a::Word32RotateRight(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_OpIndex(lhs),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32Sub(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new(32),
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32BitwiseAnd(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_OpIndex(rhs),
                                ConstOrV_Word32_u32::new(0x1f),
                            )),
                        )),
                    ));
                }
            }
            kExprI32Eq => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32Ne => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_OpIndex(lhs),
                        ConstOrV_Word32_u32::new_OpIndex(rhs),
                    )),
                    ConstOrV_Word32_u32::new(0),
                ));
            }
            kExprI32LtS => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Int32LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32LeS => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Int32LessThanOrEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32LtU => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Uint32LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32LeU => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Uint32LessThanOrEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                ));
            }
            kExprI32GtS => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Int32LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                ));
            }
            kExprI32GeS => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Int32LessThanOrEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                ));
            }
            kExprI32GtU => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Uint32LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                ));
            }
            kExprI32GeU => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Uint32LessThanOrEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(rhs),
                    ConstOrV_Word32_u32::new_OpIndex(lhs),
                ));
            }
            kExprF32CopySign => {
                let lhs_without_sign = AssemblerOpInterface_531a::Word32BitwiseAnd(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::BitcastFloat32ToWord32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Float32_f32::new_OpIndex(lhs),
                    )),
                    ConstOrV_Word32_u32::new(0x7fffffff),
                );
                let rhs_sign = AssemblerOpInterface_531a::Word32BitwiseAnd(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::BitcastFloat32ToWord32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Float32_f32::new_OpIndex(rhs),
                    )),
                    ConstOrV_Word32_u32::new(0x80000000),
                );
                return V_Any::new_Float32(AssemblerOpInterface_531a::BitcastWord32ToFloat32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32BitwiseOr(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(lhs_without_sign),
                        ConstOrV_Word32_u32::new_Word32(rhs_sign),
                    )),
                ));
            }
            kExprF32Add => {
                return V_Any::new_Float32(AssemblerOpInterface_531a::Float32Add(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                ));
            }
            kExprF32Sub => {
                return V_Any::new_Float32(AssemblerOpInterface_531a::Float32Sub(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                ));
            }
            kExprF32Mul => {
                return V_Any::new_Float32(AssemblerOpInterface_531a::Float32Mul(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                ));
            }
            kExprF32Div => {
                return V_Any::new_Float32(AssemblerOpInterface_531a::Float32Div(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                ));
            }
            kExprF32Eq => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                ));
            }
            kExprF32Ne => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Float32Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Float32_f32::new_OpIndex(lhs),
                        ConstOrV_Float32_f32::new_OpIndex(rhs),
                    )),
                    ConstOrV_Word32_u32::new(0),
                ));
            }
            kExprF32Lt => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float32LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                ));
            }
            kExprF32Le => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float32LessThanOrEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                ));
            }
            kExprF32Gt => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float32LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                ));
            }
            kExprF32Ge => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float32LessThanOrEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                ));
            }
            kExprF32Min => {
                return V_Any::new_Float32(AssemblerOpInterface_531a::Float32Min(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                ));
            }
            kExprF32Max => {
                return V_Any::new_Float32(AssemblerOpInterface_531a::Float32Max(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(rhs),
                    ConstOrV_Float32_f32::new_OpIndex(lhs),
                ));
            }
            kExprF64Add => {
                return V_Any::new_Float64(AssemblerOpInterface_531a::Float64Add(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                ));
            }
            kExprF64Sub => {
                return V_Any::new_Float64(AssemblerOpInterface_531a::Float64Sub(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                ));
            }
            kExprF64Mul => {
                return V_Any::new_Float64(AssemblerOpInterface_531a::Float64Mul(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                ));
            }
            kExprF64Div => {
                return V_Any::new_Float64(AssemblerOpInterface_531a::Float64Div(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                ));
            }
            kExprF64Eq => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float64Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                ));
            }
            kExprF64Ne => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Float64Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Float64_f64::new_OpIndex(lhs),
                        ConstOrV_Float64_f64::new_OpIndex(rhs),
                    )),
                    ConstOrV_Word32_u32::new(0),
                ));
            }
            kExprF64Lt => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float64LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                ));
            }
            kExprF64Le => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float64LessThanOrEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                ));
            }
            kExprF64Gt => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float64LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                ));
            }
            kExprF64Ge => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::Float64LessThanOrEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                ));
            }
            kExprF64Min => {
                return V_Any::new_Float64(AssemblerOpInterface_531a::Float64Min(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                ));
            }
            kExprF64Max => {
                return V_Any::new_Float64(AssemblerOpInterface_531a::Float64Max(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(lhs),
                    ConstOrV_Float64_f64::new_OpIndex(rhs),
                ));
            }
            kExprRefEq => {
                return V_Any::new_Word32(AssemblerOpInterface_531a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_OpIndex(lhs),
                    V_MaybeObject::new_OpIndex(rhs),
                ));
            }
            kExprI64Add | kExprI64Sub | kExprI64Mul | kExprI64And | kExprI64Ior | kExprI64Xor | kExprI64Shl
            | kExprI64ShrS | kExprI64ShrU | kExprI64Ror | kExprI64Rol | kExprI64Eq | kExprI64Ne | kExprI64LtS
            | kExprI64LeS | kExprI64LtU | kExprI64LeU | kExprI64GtS | kExprI64GeS | kExprI64GtU | kExprI64GeU
            | kExprF64CopySign | kExprI32DivS | kExprI32DivU | kExprI32RemS | kExprI32RemU | kExprI64DivS
            | kExprI64DivU | kExprI64RemS | kExprI64RemU => {
                // Not supported, but we are aware of it. Bailout below.
            }
            _ => {}
        }
        Self::Bailout(this, decoder);
        V_Any::Invalid()
    }

    #[inline]
    pub unsafe fn I32Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        value: i32,
    ) {
        (*result).op = V_Any::new_Word32(AssemblerOpInterface_531a::Word32Constant(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            value,
        ));
    }

    #[inline]
    pub unsafe fn I64Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        value: isize,
    ) {
        (*result).op = V_Any::new_Word64(AssemblerOpInterface_531a::Word64Constant(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            value,
        ));
    }

    #[inline]
    pub unsafe fn F32Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        value: f32,
    ) {
        (*result).op = V_Any::new_Float32(AssemblerOpInterface_531a::Float32Constant(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            value,
        ));
    }

    #[inline]
    pub unsafe fn F64Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        value: f64,
    ) {
        (*result).op = V_Any::new_Float64(AssemblerOpInterface_531a::Float64Constant(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            value,
        ));
    }

    #[inline]
    pub unsafe fn RefNull(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        type_: ValueType,
        result: *mut Value,
    ) {
        (*result).op = V_Any::new_HeapObject(AssemblerOpInterface_531a::Null(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            type_,
        ));
    }

    #[inline]
    pub unsafe fn RefFunc(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        function_index: u32,
        result: *mut Value,
    ) {
        (*result).op = V_Any::new_WasmFuncRef(AssemblerOpInterface_531a::WasmRefFunc(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            (*this).trusted_instance_data_,
            function_index,
        ));
    }

    #[inline]
    pub unsafe fn RefAsNonNull(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        arg: Value,
        result: *mut Value,
    ) {
        (*result).op = V_Any::new_Object(AssemblerOpInterface_531a::AssertNotNull(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            arg.get_Object(),
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
            arg.base.type_,
            trap_id::kTrapNullDereference,
        ));
    }

    #[inline]
    pub unsafe fn LocalGet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        result: *mut Value,
        imm: IndexImmediate,
    ) {
        (*result).op = V_Any::new_OpIndex(*ZoneVector_OpIndex::op_index(&raw mut (*this).locals_, imm.index as usize));
    }

    #[inline]
    pub unsafe fn LocalSet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        value: Value,
        imm: IndexImmediate,
    ) {
        *ZoneVector_OpIndex::op_index(&raw mut (*this).locals_, imm.index as usize) = value.op.base;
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
        let to_2 = ZoneVector_OpIndex::op_index(&raw mut (*this).locals_, imm.index as usize);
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
        if *SharedFlag::to_bool_ref(&raw const shared) {
            Self::Bailout(this, decoder);
            return;
        }
        (*result).op = AssemblerOpInterface_531a::GlobalGet(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            (*this).trusted_instance_data_,
            imm.global,
        );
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
        if *SharedFlag::to_bool_ref(&raw const shared) {
            Self::Bailout(this, decoder);
            return;
        }
        AssemblerOpInterface_531a::GlobalSet(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            (*this).trusted_instance_data_,
            (*value).op,
            imm.global,
        );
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
        let return_count = FunctionSig::return_count((*decoder).base.sig_);
        if return_count == 1 {
            (*this).result_.result = OptionalV_Any::new_Any(
                (*WasmFullDecoder_NoValidationTag_6328::stack_value(
                    decoder,
                    (return_count as u32).wrapping_add(drop_values),
                ))
                .op,
            );
        } else if return_count != 0 {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        (*this).result_.success = true;
    }

    #[inline]
    pub unsafe fn Trap(this: *mut Self, decoder: *mut WasmFullDecoder_NoValidationTag_6328, reason: TrapReason) {
        AssemblerOpInterface_531a::WasmTrap(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
            GetTrapIdForTrap(reason),
        );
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
        AssemblerOpInterface_531a::TrapIfNot(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::IsNull(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                (*obj).get_Object(),
                (*obj).base.type_,
            )),
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
            trap_id::kTrapIllegalCast,
        );
        Self::Forward(this, decoder, *obj, result);
    }

    #[inline]
    pub unsafe fn AssertNotNullTypecheck(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        obj: Value,
        result: *mut Value,
    ) {
        (*result).op = V_Any::new_Object(AssemblerOpInterface_531a::AssertNotNull(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            obj.get_Object(),
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
            obj.base.type_,
            trap_id::kTrapIllegalCast,
        ));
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
        (*result).op = AssemblerOpInterface_531a::StructGet(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            struct_object.get_89e0(),
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
            (*field).struct_imm.struct_type,
            (*field).struct_imm.base.index,
            (*field).field_imm.index as i32,
            is_signed,
            if struct_object.base.type_.base.is_nullable() { kWithNullCheck } else { kWithoutNullCheck },
            optional_AtomicMemoryOrder::new(),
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
        AssemblerOpInterface_531a::StructSet(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            struct_object.get_89e0(),
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
            field_value.op,
            (*field).struct_imm.struct_type,
            (*field).struct_imm.base.index,
            (*field).field_imm.index as i32,
            if struct_object.base.type_.base.is_nullable() { kWithNullCheck } else { kWithoutNullCheck },
            optional_AtomicMemoryOrder::new(),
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
        let array_value: V_Union_WasmArray_WasmNull = array_obj.get_Union_WasmArray_WasmNull();
        AssemblerOpInterface_531a::WasmBoundsCheckArray(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            array_value,
            (*index).get_Word32(),
            array_obj.base.type_,
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
        );
        (*result).op = AssemblerOpInterface_531a::ArrayGet(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            array_value,
            (*index).get_Word32(),
            (*imm).array_type,
            is_signed,
            optional_AtomicMemoryOrder::new(),
            ArrayIndexImmediate::heap_type(imm).base.is_shared(),
        );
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
        let array_value: V_Union_WasmArray_WasmNull = array_obj.get_Union_WasmArray_WasmNull();
        AssemblerOpInterface_531a::WasmBoundsCheckArray(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            array_value,
            (*index).get_Word32(),
            array_obj.base.type_,
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
        );
        AssemblerOpInterface_531a::ArraySet(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            array_value,
            (*index).get_Word32(),
            (*value).op,
            (*(*imm).array_type).element_type(),
            (*(*imm).array_type).base.is_shared(),
            optional_AtomicMemoryOrder::new(),
            ArrayIndexImmediateToWriteBarrier(imm),
            array_set_op_kind::kAssign,
        );
    }

    #[inline]
    pub unsafe fn ArrayLen(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        array_obj: Value,
        result: *mut Value,
    ) {
        (*result).op = V_Any::new_Word32(AssemblerOpInterface_531a::ArrayLength(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            array_obj.get_Union_WasmArray_WasmNull(),
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
            if array_obj.base.type_.base.is_nullable() { kWithNullCheck } else { kWithoutNullCheck },
            array_obj.base.type_.base.is_shared(),
        ));
    }

    // Unlike standalone Wasm compilation (which is isolate-independent and
    // therefore emits runtime loads via `__ RttCanon(managed_object_maps(),
    // ...)`), Wasm-in-JS inlining compiles for a specific
    // `WasmTrustedInstanceData` known at compile time, so we can embed the RTT
    // `Map` directly as a `HeapConstant`.
    #[inline]
    pub unsafe fn RttCanon(this: *mut Self, ref_index: ModuleTypeIndex) -> V_Map {
        if Assembler_GraphVisitor_242c::generating_unreachable_operations(Self::Asm(this)) {
            return V_Map::Invalid();
        }
        let rtt_map = Cast_Map_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::managed_object_maps(
                    PipelineData::wasm_instance(Assembler_GraphVisitor_242c::data(Self::Asm(this)))
                        .op_arrow()
                        .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                ref_index.base.index,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface_531a::HeapConstant_Map(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            JSHeapBroker::CanonicalPersistentHandle_Map(
                PipelineData::broker(Assembler_GraphVisitor_242c::data(Self::Asm(this))),
                rtt_map,
            ),
        )
    }

    // TODO(dlehmann): This and other decoder interface method implementations
    // share a lot of code with the regular Wasm pipeline in
    // `turboshaft-graph-interface.cc`. Think of a way to DRY, e.g., by moving
    // functionality into Turboshaft `Assembler::Wasm*()` methods or introducing a
    // new, common reducer.
    #[inline]
    pub unsafe fn RefCast(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        object: *const Value,
        result: *mut Value,
    ) {
        let target = (*result).base.type_;
        if *SharedFlag::to_bool_ref(&target.base.is_shared()) {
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
        (*result).op = V_Any::new_Object(AssemblerOpInterface_531a::WasmTypeCast(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            (*object).get_Object(),
            OptionalV_Map::new_Map(rtt),
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
            config,
        ));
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
        let config = WasmTypeCheckConfig {
            from: (*object).base.type_,
            to: ValueType::RefMaybeNull(type_, if null_succeeds { kNullable } else { kNonNullable }),
            exactness: kMayBeSubtype,
        };
        let rtt = V_Map::new_OpIndex(OpIndex::Invalid());
        (*result).op = V_Any::new_Object(AssemblerOpInterface_531a::WasmTypeCast(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            (*object).get_Object(),
            OptionalV_Map::new_Map(rtt),
            OptionalV_EagerFrameState::new_EagerFrameState((*this).frame_state_),
            config,
        ));
    }

    #[inline]
    pub unsafe fn LoadMem_LoadType_ref_045c(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut LoadType,
        p3: *mut MemoryAccessImmediate,
        p4: *mut Value,
        p5: *mut *mut Value,
    ) {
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

    #[inline]
    pub unsafe fn Block_b2f6(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Loop_adc0(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn If_Value_ref_8495(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Else_e3d1(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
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
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn PopControl_8b46(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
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

    #[inline]
    pub unsafe fn Try_8d2e(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
    ) {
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
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn CatchException_6c36(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut TagIndexImmediate,
        p3: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
        p4: *mut base_Vector_Value_2efc9,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn Delegate_u32_ref_7868(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut u32,
        p3: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn CatchAll_780c(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn TryTable_483d(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn CatchCase_d1fa(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut *mut wasm_ControlBase_Value_NoValidationTag_db012,
        p3: *mut CatchCase,
        p4: *mut base_Vector_Value_2efc9,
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

    #[inline]
    pub unsafe fn CallDirect_3eb6(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut CallFunctionImmediate,
        p3: *mut *mut rt::c_void,
        p4: *mut *mut Value,
    ) {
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
        p3: *mut *const FunctionSig,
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
        p3: *mut *const FunctionSig,
        p4: *mut *mut rt::c_void,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ContNew_ad99(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut ContIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut Value,
    ) {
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
        p3: *mut Vector_HandlerCase,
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
        p4: *mut Vector_HandlerCase,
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
        p3: *mut Vector_HandlerCase,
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

    #[inline]
    pub unsafe fn MemoryInit_2387(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut MemoryInitImmediate,
        p3: *mut Value,
        p4: *mut Value,
        p5: *mut Value,
    ) {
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

    #[inline]
    pub unsafe fn TableGet_Value_ref_e859(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut *mut Value,
        p4: *mut TableIndexImmediate,
    ) {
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

    #[inline]
    pub unsafe fn StructNew_ffce(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut StructIndexImmediate,
        p3: *mut Value,
        p4: *mut *mut rt::c_void,
        p5: *mut *mut Value,
    ) {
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
    pub unsafe fn StructAtomicGet_Value_ref_7baa(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut FieldImmediate,
        p4: *mut bool,
        p5: *mut AtomicMemoryOrder,
        p6: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn StructAtomicGet_Value_ref_40f0(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut FieldImmediate,
        p4: *const bool,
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
    pub unsafe fn ArrayAtomicGet_Value_ref_5229(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut ArrayIndexImmediate,
        p4: *mut Value,
        p5: *mut bool,
        p6: *mut AtomicMemoryOrder,
        p7: *mut *mut Value,
    ) {
        Self::Bailout(this, decoder);
    }

    #[inline]
    pub unsafe fn ArrayAtomicGet_Value_ref_5b46(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Value,
        p3: *mut ArrayIndexImmediate,
        p4: *mut Value,
        p5: *const bool,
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
    pub unsafe fn BrOnNull_Value_ref_4d0b(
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
    pub unsafe fn BrOnNull_Value_ref_u32_ref_bool_Value_ptr(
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

    #[inline]
    pub unsafe fn S128Const_f9d5(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *mut Simd128Immediate,
        p3: *mut *mut Value,
    ) {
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
        p4: *mut base_Vector_const_Value_91c72,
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

    #[inline]
    pub unsafe fn TraceInstruction_u32_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_6328,
        p2: *const u32,
    ) {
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

impl WasmInJSInliningReducer_25a5 {
    pub unsafe fn TryInlineWasmBody(
        this: *mut Self,
        inlined_data: *const WasmInlinedFunctionData,
        arguments: Vector_const_OpIndex,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> WasmBodyInliningResult {
        let native_module = (*inlined_data).native_module;
        let func_idx = (*inlined_data).function_index;
        let mut frame_state = (*inlined_data).js_caller_frame_state;
        let module = NativeModule::module(native_module);
        let func: *const WasmFunction =
            vector_WasmFunction::op_index_const(&raw const (*module).functions, func_idx as usize);
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8(
                        op_shl_StdoutStream_7d60(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                op_shl_StdoutStream_string_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
                                        op_shl_StdoutStream_u32_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_cf692(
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
                )
            };
        }
        // TODO(353475584): Support 32-bit platforms by using `Int64LoweringReducer`
        // in the JS pipeline.
        if !Is64() {
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::large_temp!(t_3, StdoutStream);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_e0e96(
                            t_3.live(),
                            c"- not inlining: 32-bit platforms are not supported".as_ptr() as *const [i8; 51],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            return WasmBodyInliningResult::Failed();
        }
        if func_idx < (*module).num_imported_functions {
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::large_temp!(t_4, StdoutStream);
                    StdoutStream::ctor(t_4.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_065ab(
                            t_4.live(),
                            c"- not inlining: call to an imported function".as_ptr() as *const [i8; 45],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            return WasmBodyInliningResult::Failed();
        }
        let has_current_catch_block: bool =
            !Assembler_GraphVisitor_242c::current_catch_block(Self::Asm(this)).is_null();
        if *LazyDeoptOnThrow::to_bool_ref(&raw const lazy_deopt_on_throw) {
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::large_temp!(t_5, StdoutStream);
                    StdoutStream::ctor(t_5.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_55c31(
                            t_5.live(),
                            c"- not inlining: call marked with LazyDeoptOnThrow{true}".as_ptr() as *const [i8; 56],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            return WasmBodyInliningResult::Failed();
        }
        if has_current_catch_block {
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::large_temp!(t_6, StdoutStream);
                    StdoutStream::ctor(t_6.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_065ab(
                            t_6.live(),
                            c"- not inlining: a current catch block is set".as_ptr() as *const [i8; 45],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            return WasmBodyInliningResult::Failed();
        }
        let module_bytes = NativeModule::wire_bytes(native_module);
        let start: *const u8 = module_bytes.begin().offset((*func).code.offset() as isize);
        let end: *const u8 = module_bytes.begin().offset((*func).code.end_offset() as isize);
        let func_body = FunctionBody::new((*func).sig, (*func).code.offset(), start, end);
        let mut env = CompilationEnv::ForModule(native_module);
        let _env = rt::guard(&raw mut env);
        let mut detected = WasmDetectedFeatures::new();
        let mut arguments_without_instance: Vector_const_OpIndex = arguments.SubVectorFrom(1);
        let mut trusted_instance_data =
            V_WasmTrustedInstanceData::new_OpIndex(*arguments.op_index(kWasmInstanceDataParameterIndex as usize));
        let inlinee_body_and_rest = Assembler_GraphVisitor_242c::NewBlock(Self::Asm(this));
        AssemblerOpInterface_531a::Goto(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            inlinee_body_and_rest,
        );
        // First pass: Decode Wasm body to see if we could inline or would bail out.
        // Emit into an unreachable block. We are not interested in the operations at
        // this point, only in the decoder status afterwards.
        let unreachable = Assembler_GraphVisitor_242c::NewBlock(Self::Asm(this));
        Assembler_GraphVisitor_242c::Bind(Self::Asm(this), unreachable, SourceLocation::CurrentIfDebug());
        {
            rt::large!(can_inline_decoder, WasmFullDecoder_NoValidationTag_6328);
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
            WasmFullDecoder_NoValidationTag_6328::Decode(can_inline_decoder);
            // The function was already validated, so decoding can only fail if we
            // bailed out due to an unsupported instruction.
            if !Decoder::ok(can_inline_decoder as *const Decoder) {
                if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                    {
                        rt::large_temp!(t_7, StdoutStream);
                        StdoutStream::ctor(t_7.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_string_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                    t_7.live(),
                                    c"- not inlining: ".as_ptr() as *const [i8; 17],
                                ),
                                WasmError::message(Decoder::error(can_inline_decoder as *const Decoder)),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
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
            Handle_BytecodeArray::new(),
            (*inlined_data).call_pos,
        );
        Assembler_GraphVisitor_242c::Bind(Self::Asm(this), inlinee_body_and_rest, SourceLocation::CurrentIfDebug());
        rt::large!(emitting_decoder, WasmFullDecoder_NoValidationTag_6328);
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
        WasmFullDecoder_NoValidationTag_6328::Decode(emitting_decoder);
        PipelineData::set_wasm_in_js_inlined_any_body(Assembler_GraphVisitor_242c::data(Self::Asm(this)));
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::large_temp!(t_8, StdoutStream);
                StdoutStream::ctor(t_8.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d5e32(
                        t_8.live(),
                        c"- inlining Wasm function".as_ptr() as *const [i8; 25],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        WasmInJsInliningInterface_f3d6::result(WasmFullDecoder_NoValidationTag_6328::interface(emitting_decoder))
    }

    pub unsafe fn CreateWasmInlinedIntoJSFrameState(
        this: *mut Self,
        js_context: V_Context,
        outer_frame_state: V_LazyFrameState,
        shared_function_info: SharedFunctionInfoRef,
    ) -> V_EagerFrameState {
        // Wasm functions don't have JavaScript parameters or locals.
        // The only important part of the `FrameState` is the `SharedFunctionInfo`
        // and `FrameStateType`.
        let kParameterCount: u16 = 0;
        let kMaxArguments: u16 = 0;
        let kLocalCount: i32 = 0;
        let frame_type: FrameStateType = frame_state_type::kWasmInlinedIntoJS;
        let mut bytecode_array_handle = Handle_BytecodeArray::new();
        let zone = ZoneWithName_compilation_zone::to_Zone_ptr(PipelineData::compilation_zone(
            Assembler_GraphVisitor_242c::data(Self::Asm(this)),
        ));
        let mut frame_state_function_info = Zone::New_7a1b(
            zone,
            &raw const frame_type,
            &raw const kParameterCount,
            &raw const kMaxArguments,
            &raw const kLocalCount,
            &mut SharedFunctionInfoRef::object(&raw const shared_function_info),
            &raw mut bytecode_array_handle,
        ) as *const FrameStateFunctionInfo;
        let frame_state_info = Zone::New_FrameStateInfo_a9ab(
            zone,
            &mut BytecodeOffset::None_(),
            &mut OutputFrameStateCombine::Ignore(),
            &raw mut frame_state_function_info,
        ) as *const FrameStateInfo;
        // We are adding several dummy inputs to the `FrameState` here to satisfy
        // invariants in, e.g. the `InstructionSelector`, even though we never
        // actually deopt to an inlined Wasm function.
        // This `FrameState` is just required for accurate stack traces.
        rt::large!(builder, FrameStateData_Builder);
        FrameStateData_Builder::ctor(builder);
        let _builder = rt::guard(builder);
        FrameStateData_Builder::AddParentFrameState(builder, V_AnyFrameState::new_LazyFrameState(outer_frame_state));
        // Closure.
        FrameStateData_Builder::AddInput(
            builder,
            MachineType::AnyTagged(),
            AssemblerOpInterface_531a::LoadRoot_0(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            )
            .base,
        );
        FrameStateData_Builder::AddInput(builder, MachineType::AnyTagged(), js_context.base);
        // Dummy param, probably for accumulator in Ignition.
        FrameStateData_Builder::AddUnusedRegister(builder);
        let kInlined: bool = true;
        AssemblerOpInterface_531a::FrameState_EagerFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            FrameStateData_Builder::Inputs(builder),
            kInlined,
            FrameStateData_Builder::AllocateFrameStateData(builder, frame_state_info, zone),
        )
    }

    pub unsafe fn CreateJSWasmCallBuiltinContinuationFrameState(
        this: *mut Self,
        js_context: V_Context,
        outer_frame_state: V_LazyFrameState,
        mut signature: *const CanonicalSig,
    ) -> V_LazyFrameState {
        let kParameterCount: u16 = 0;
        let kLocalCount: i32 = 0;
        let frame_type: FrameStateType = frame_state_type::kJSToWasmBuiltinContinuation;
        let mut shared = Handle_SharedFunctionInfo::new();
        let zone = ZoneWithName_compilation_zone::to_Zone_ptr(PipelineData::compilation_zone(
            Assembler_GraphVisitor_242c::data(Self::Asm(this)),
        ));
        let mut frame_state_function_info = Zone::New_444e(
            zone,
            &raw const frame_type,
            &raw const kParameterCount,
            &raw const kLocalCount,
            &raw mut shared,
            &raw mut signature,
        ) as *const FrameStateFunctionInfo;
        let frame_state_info = Zone::New_FrameStateInfo_a9ab(
            zone,
            &mut Builtins::GetContinuationBytecodeOffset(builtin::JSToWasmLazyDeoptContinuation),
            &mut OutputFrameStateCombine::Ignore(),
            &raw mut frame_state_function_info,
        ) as *const FrameStateInfo;
        rt::large!(builder, FrameStateData_Builder);
        FrameStateData_Builder::ctor(builder);
        let _builder = rt::guard(builder);
        FrameStateData_Builder::AddParentFrameState(builder, V_AnyFrameState::new_LazyFrameState(outer_frame_state));
        // Closure
        FrameStateData_Builder::AddInput(
            builder,
            MachineType::AnyTagged(),
            AssemblerOpInterface_531a::LoadRoot_0(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            )
            .base,
        );
        FrameStateData_Builder::AddInput(builder, MachineType::AnyTagged(), js_context.base);
        let kInlined: bool = true;
        AssemblerOpInterface_531a::FrameState_LazyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            FrameStateData_Builder::Inputs(builder),
            kInlined,
            FrameStateData_Builder::AllocateFrameStateData(builder, frame_state_info, zone),
        )
    }
}
