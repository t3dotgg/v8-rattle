// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-in-js-inlining-reducer-inl.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::is64;
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::ostream::{ostream, shl, shl_2, shl_ptr};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_3, check_eq, check_implies, check_le, unreachable, v8_fatal};
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::template_meta_programming::list::List1AssemblerOpInterface;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::source_position::{NOT_INLINED_STATIC, SourcePosition};
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::frame_states::{
    FrameStateFunctionInfo, FrameStateInfo, FrameStateType, JSToWasmFrameStateFunctionInfo, OutputFrameStateCombine,
};
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_inlining::JSInliner;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer, AssemblerWasmInJSInliningReducer,
    EmitProjectionReducer, GraphEmitter, StackBottom,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataBuilder;
use crate::src::compiler::turboshaft::index::{
    Any, AnyFrameState, CallTarget, ConstOrV, EagerFrameState, LazyFrameState, OpIndex, OptionalV, V, Word32,
};
use crate::src::compiler::turboshaft::operations::{
    ArraySetOpKind, CallOp, OpEffects, OperationT, ProcessWasmArgumentOp, StructSetOpKind, SupportedOperations,
    TSCallDescriptor,
};
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmBodyInliningResult, WasmInlinedFunctionData, WasmWrapperTSGraphBuilder,
};
use crate::src::compiler::wasm_compiler_definitions::{
    CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig, get_exactness, get_trap_id_for_trap,
};
use crate::src::copies::lib::ostream::{endl_plain, shl_string_2};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::{Union, Union3};
use crate::src::roots::roots::RootIndex;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::decoder::{Decoder, NoValidationTag};
use crate::src::wasm::function_body_decoder::{FunctionBody, LoadTransformationKind};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, BranchTableImmediate, CallFunctionImmediate, CallIndirectImmediate, CatchCase,
    ContIndexImmediate, ControlBase, DecodingMode, FieldImmediate, GlobalIndexImmediate, HandlerCase, IndexImmediate,
    MemoryAccessImmediate, MemoryCopyImmediate, MemoryIndexImmediate, MemoryInitImmediate, MemoryOrderImmediate,
    NewWithArgs, NewWithArgsPtrrtcvoid, NewWithArgsValueType, Simd128Immediate, SimdLaneImmediate,
    StringConstImmediate, StructIndexImmediate, TableCopyImmediate, TableIndexImmediate, TableInitImmediate,
    TagIndexImmediate, ValueBaseNoValidationTag, WasmDecoder, WasmFullDecoderAssembler,
};
use crate::src::wasm::turboshaft_graph_interface::{
    array_index_immediate_to_write_barrier, field_immediate_to_write_barrier,
};
use crate::src::wasm::value_type::{
    CanonicalSig, HeapType, IndependentHeapType, LoadType, ModuleTypeIndex, Nullability, StoreType, ValueType,
};
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_linkage::WASM_INSTANCE_DATA_PARAMETER_INDEX;
use crate::src::wasm::wasm_objects::{WasmArray, WasmCustomMap, WasmNull, WasmStruct, WasmTrustedInstanceData};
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
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(WasmInJSInliningReducer, base: SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>>);

impl WasmInJSInliningReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
        >::construct(self);
        self.m().pending_caller_frame_state = OptionalV::<EagerFrameState>::new();
        self.m().current_wasm_source_position = SourcePosition::unknown();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        SimplifiedOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmInJSInliningReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    /// Strip ProcessWasmArgumentOp, returning just the unwrapped value so the op
    /// never survives to the instruction selector. The eager frame state is
    /// recovered by REDUCE_INPUT_GRAPH(Call) which has direct access to the input
    /// graph CallOp and its arguments.
    #[inline]
    pub unsafe fn reduce_process_wasm_argument(&self, value: V<Object>, frame_state: V<EagerFrameState>) -> V<Object> {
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
    pub unsafe fn reduce_input_graph_call(&self, ig_index: OpIndex, op: Ptr<CallOp>) -> OpIndex {
        // DCHECK(!pending_caller_frame_state.has_value());
        if !op.descriptor.js_wasm_call_parameters.is_null() {
            let range = op.arguments();
            for arg in rt::values(range.begin(), range.end()) {
                if self.asm().input_graph().get(arg).is::<{ OperationT::<ProcessWasmArgumentOp>::OPCODE as u8 }>() {
                    self.m().pending_caller_frame_state = OptionalV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                            .map_to_new_graph_v::<false, _, AssemblerWasmInJSInliningReducer>(
                                (*self.asm().input_graph().get(arg)).cast::<ProcessWasmArgumentOp>().frame_state(),
                                -1,
                            ),
                    );
                    break;
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_input_graph_call_wasm_in_js_inlining_reducer(self, ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_call(
        &self,
        callee: V<CallTarget>,
        frame_state: OptionalV<LazyFrameState>,
        arguments: Vector<OpIndex>,
        descriptor: Ptr<TSCallDescriptor>,
        effects: OpEffects,
    ) -> V<Any> {
        // Consume the caller frame state stashed by REDUCE_INPUT_GRAPH(Call).
        let caller_frame_state = self.pending_caller_frame_state;
        self.m().pending_caller_frame_state = OptionalV::<EagerFrameState>::new();
        if !descriptor.js_wasm_call_parameters.is_null() {
            // The only way we attach this metadata is in the Turbolev frontend when
            // JS-to-Wasm wrapper inlining is enabled.
            check_3!(V8_FLAGS.turbolev, c"v8_flags.turbolev");
            check_3!(V8_FLAGS.wasm_in_js_inlining_wrapper, c"v8_flags.wasm_in_js_inlining_wrapper");
            // We need a `FrameState` for building correct stack traces when inlining
            // potentially trapping Wasm operations.
            check!(frame_state.has_value(), c"frame_state.has_value()");
            let native_module = descriptor.js_wasm_call_parameters.native_module();
            let module = native_module.module();
            // The `WasmModule` on the `PipelineData` (set by the Turbolev frontend)
            // and the one from the `NativeModule` should be the same.
            check_eq!(self.asm().data().wasm_module(), module, c"Asm(). data()->wasm_module() == module");
            let func_idx = descriptor.js_wasm_call_parameters.function_index() as u32;
            let js_context = V::<Context>::cast_op_index(*arguments.index(arguments.size().wrapping_sub(1)));
            // Prepare data for the Wasm-in-JS body inlining, if enabled.
            let inlined_function_data = optional_3::<WasmInlinedFunctionData>::new();
            if V8_FLAGS.wasm_in_js_inlining_body.to_value() {
                let origin = self.asm().current_operation_origin();
                check!(origin.valid(), c"origin.valid()");
                let call_pos = *self.asm().input_graph().source_positions().index(origin.base);
                check!(call_pos.is_known(), c"call_pos.IsKnown()");
                let wasm_inlined_frame_state = self.create_wasm_inlined_into_js_frame_state(
                    js_context,
                    frame_state.value(),
                    descriptor.js_wasm_call_parameters.shared_fct_info(),
                );
                inlined_function_data.assign_value_4::<WasmInlinedFunctionData>(Ptr::to(
                    &mut WasmInlinedFunctionData {
                        native_module,
                        function_index: func_idx,
                        js_caller_frame_state: wasm_inlined_frame_state,
                        shared_fct_info: descriptor.js_wasm_call_parameters.shared_fct_info().object(),
                        call_pos,
                    },
                ));
            }
            // The JS-to-Wasm wrapper is always inlined at this point, because the
            // bailouts for that have already happened in `turbolev-graph-builder.cc`.
            // The Wasm-in-JS body inlining may still bailout in `try_inline_wasm_body`.
            let func = module.functions.index(func_idx as usize);
            let sig_id = module.canonical_sig_id(func.sig_index);
            let sig = get_type_canonicalizer().lookup_function_signature(sig_id);
            let inlining_into_js = true;
            rt::local!(
                builder = WasmWrapperTSGraphBuilder::<AssemblerWasmInJSInliningReducer>::construct(
                    self.asm().phase_zone(),
                    self.asm(),
                    sig,
                    inlining_into_js,
                    inlined_function_data
                )
            );
            let continuation_frame_state =
                self.create_js_wasm_call_builtin_continuation_frame_state(js_context, frame_state.value(), sig);
            // When inlining into JS, pass the caller frame state (a pre-call Maglev
            // checkpoint) so that we can deopt if a parameter conversion fails
            // (crbug.com/493307329). For numeric types, this enables eager deopt
            // guards that eagerly deopt if we fall off the conversion fastpath, e.g.,
            // not Smi or HeapNumber. In particular, we do not call builtins that
            // could transitively cause a lazy deopt via valueOf/Symbol.toPrimitive.
            check_implies!(
                sig.parameter_count() > 0,
                caller_frame_state.has_value(),
                c"sig->parameter_count() > 0 implies caller_frame_state.has_value()"
            );
            let result = builder.build_js_to_wasm_wrapper_with_inlined_internal_function(
                descriptor.js_wasm_call_parameters.internal_function(),
                js_context,
                arguments,
                OptionalV::from_v(continuation_frame_state),
                descriptor.lazy_deopt_on_throw,
                caller_frame_state,
            );
            // The wrapper inlining will always succeed and produce a JS value, except
            // if the wrapper or body inlining _unconditionally_ produced a trap /
            // type error and we are thus in unreachable code.
            check_eq!(
                !result.valid(),
                self.asm().generating_unreachable_operations(),
                c"!result.valid() == Asm(). generating_unreachable_operations()"
            );
            return result;
        }
        // Do not inline this particular call (because of a bailout or because it
        // is not a Wasm call to begin with.)
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_call(
                self,
                callee,
                frame_state,
                arguments,
                descriptor,
                effects,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_current_wasm_source_position(&self, pos: SourcePosition) {
        self.m().current_wasm_source_position = pos;
    }

    #[inline]
    pub unsafe fn get_source_position_for(&self, index: OpIndex) -> SourcePosition {
        if self.current_wasm_source_position.is_known() {
            return self.current_wasm_source_position;
        }
        GraphEmitter::<StackBottom<AssemblerWasmInJSInliningReducer, List1AssemblerOpInterface>>::get_source_position_for(self, index)
    }

    pub unsafe fn try_inline_wasm_body(
        &self,
        inlined_data: Ptr<WasmInlinedFunctionData>,
        arguments: Vector<OpIndex>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> WasmBodyInliningResult {
        let native_module = inlined_data.native_module;
        let func_idx = inlined_data.function_index;
        let mut frame_state = inlined_data.js_caller_frame_state;
        let module = native_module.module();
        let func = module.functions.index(func_idx as usize);
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            let a = shl::<_, 3>(
                shl_2(shl::<_, 28>(t, Ptr::new(rt::literal(b"Considering Wasm function [\0"))), func_idx),
                Ptr::new(rt::literal(b"] \0")),
            );
            rt::object!(string, t_2 = JSInliner::wasm_function_name_for_trace(native_module, func_idx as i32));
            shl::<_, 14>(
                shl_ptr(shl::<_, 12>(shl_string_2(a, t_2), Ptr::new(rt::literal(b" of module \0"))), module),
                Ptr::new(rt::literal(b" for inlining\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        // TODO(353475584): Support 32-bit platforms by using `Int64LoweringReducer`
        // in the JS pipeline.
        if !is64() {
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 51>(t, Ptr::new(rt::literal(b"- not inlining: 32-bit platforms are not supported\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            return WasmBodyInliningResult::failed();
        }
        if func_idx < module.num_imported_functions {
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 45>(t, Ptr::new(rt::literal(b"- not inlining: call to an imported function\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            return WasmBodyInliningResult::failed();
        }
        // DCHECK_LT(func_idx - module->num_imported_functions, module->num_declared_functions);
        let has_current_catch_block = !self.asm().current_catch_block().is_null();
        if *lazy_deopt_on_throw.to_ref() {
            // Maglev either emits a catch block or uses lazy deopt on throw, but never
            // both.
            // DCHECK(!has_current_catch_block);
            // TODO(mliedtke,dlehmann): Support lazy deopts in Wasm in order to allow
            // inlining calls that have LazyDeoptOnThrow{true}.
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 56>(t, Ptr::new(rt::literal(b"- not inlining: call marked with LazyDeoptOnThrow{true}\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            return WasmBodyInliningResult::failed();
        }
        if has_current_catch_block {
            // TODO(dlehmann): Currently, we never inline into try-blocks due to Wasm
            // traps ignoring catch handlers in the inlined JS frame.
            // Relax this in the future (but this would be an extension over the old
            // Turbofan inlining, so it's not in the MVP.)
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 45>(t, Ptr::new(rt::literal(b"- not inlining: a current catch block is set\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            return WasmBodyInliningResult::failed();
        }
        let module_bytes = native_module.wire_bytes();
        let start = module_bytes.begin().offset(func.code.offset() as isize);
        let end = module_bytes.begin().offset(func.code.end_offset() as isize);
        let func_body = FunctionBody::new(func.sig, func.code.offset(), start, end);
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        let mut detected = WasmDetectedFeatures::new();
        // JS-to-Wasm wrapper inlining doesn't support multi-value at the moment,
        // so we should never reach here with more than 1 return value.
        // DCHECK_LE(func.sig->return_count(), 1);
        let mut arguments_without_instance = arguments.sub_vector_from(1);
        let mut trusted_instance_data =
            V::<WasmTrustedInstanceData>::from_op_index(*arguments.index(WASM_INSTANCE_DATA_PARAMETER_INDEX as usize));
        let inlinee_body_and_rest = self.asm().new_block();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .goto(inlinee_body_and_rest);
        // First pass: Decode Wasm body to see if we could inline or would bail out.
        // Emit into an unreachable block. We are not interested in the operations at
        // this point, only in the decoder status afterwards.
        let unreachable = self.asm().new_block();
        self.asm().bind(unreachable);
        {
            rt::object!(
                can_inline_decoder = WasmFullDecoderAssembler::construct(
                    self.asm().phase_zone(),
                    env.module,
                    env.enabled_features,
                    detected.p(),
                    func_body.p(),
                    self.asm(),
                    arguments_without_instance.p(),
                    trusted_instance_data.p(),
                    frame_state.p(),
                    NOT_INLINED_STATIC.p()
                )
            );
            can_inline_decoder.decode();
            // The function was already validated, so decoding can only fail if we
            // bailed out due to an unsupported instruction.
            if !Decoder::ok(&*can_inline_decoder) {
                if V8_FLAGS.trace_turbo_inlining.to_value() {
                    rt::object!(t = StdoutStream::construct());
                    shl_string_2(
                        shl::<_, 17>(t, Ptr::new(rt::literal(b"- not inlining: \0"))),
                        Decoder::error(&*can_inline_decoder).message(),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                self.asm().bind(inlinee_body_and_rest);
                return WasmBodyInliningResult::failed();
            }
            // DCHECK(can_inline_decoder.interface().result().success);
        }
        // The inlining succeeded, register the inlined Wasm function in the
        // compilation info.
        let mut inlining_id = self.asm().data().info().add_inlined_function(
            inlined_data.shared_fct_info,
            Handle_2::new(),
            inlined_data.call_pos,
        );
        // Second pass: Actually emit the inlinee instructions now.
        self.asm().bind(inlinee_body_and_rest);
        rt::object!(
            emitting_decoder = WasmFullDecoderAssembler::construct(
                self.asm().phase_zone(),
                env.module,
                env.enabled_features,
                detected.p(),
                func_body.p(),
                self.asm(),
                arguments_without_instance.p(),
                trusted_instance_data.p(),
                frame_state.p(),
                inlining_id.p()
            )
        );
        emitting_decoder.decode();
        // DCHECK(emitting_decoder.ok());
        // DCHECK(emitting_decoder.interface().result().success);
        self.asm().data().set_wasm_in_js_inlined_any_body();
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 25>(t, Ptr::new(rt::literal(b"- inlining Wasm function\0")))
                .cast::<ostream>()
                .shl(Some(endl_plain));
        }
        emitting_decoder.interface().result()
    }

    pub unsafe fn create_wasm_inlined_into_js_frame_state(
        &self,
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
        let bytecode_array_handle = Handle_2::<BytecodeArray>::new();
        let zone = self.asm().data().compilation_zone().to_zone_ptr();
        let frame_state_function_info = zone.make(FrameStateFunctionInfo::new(
            frame_type,
            parameter_count,
            max_arguments,
            local_count,
            shared_function_info.object(),
            MaybeHandle::from_handle(bytecode_array_handle),
            0,
            u32::MAX,
        ));
        let frame_state_info = zone.make(FrameStateInfo::new(
            BytecodeOffset::none(),
            OutputFrameStateCombine::ignore(),
            frame_state_function_info,
        ));
        // We are adding several dummy inputs to the `FrameState` here to satisfy
        // invariants in, e.g. the `InstructionSelector`, even though we never
        // actually deopt to an inlined Wasm function.
        // This `FrameState` is just required for accurate stack traces.
        rt::object!(builder = FrameStateDataBuilder::construct());
        builder.add_parent_frame_state(V::<AnyFrameState>::from_v_lazy_frame_state(outer_frame_state));
        // Closure.
        builder.add_input(
            MachineType::AnyTagged(),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>()
                .base,
        );
        builder.add_input(MachineType::AnyTagged(), js_context.base);
        // Dummy param, probably for accumulator in Ignition.
        builder.add_unused_register();
        let inlined = true;
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .frame_state_eager_frame_state(
                builder.inputs(),
                inlined,
                builder.allocate_frame_state_data(frame_state_info, zone),
            )
    }

    pub unsafe fn create_js_wasm_call_builtin_continuation_frame_state(
        &self,
        js_context: V<Context>,
        outer_frame_state: V<LazyFrameState>,
        signature: Ptr<CanonicalSig>,
    ) -> V<LazyFrameState> {
        let parameter_count: u16 = 0;
        let local_count: i32 = 0;
        let frame_type = FrameStateType::JSToWasmBuiltinContinuation;
        let shared = Handle_2::<SharedFunctionInfo>::new();
        let zone = self.asm().data().compilation_zone().to_zone_ptr();
        let frame_state_function_info = zone
            .make(JSToWasmFrameStateFunctionInfo::new(frame_type, parameter_count, local_count, shared, signature))
            .cast::<FrameStateFunctionInfo>();
        let frame_state_info = zone.make(FrameStateInfo::new(
            Builtins::GetContinuationBytecodeOffset(builtin::JSToWasmLazyDeoptContinuation),
            OutputFrameStateCombine::ignore(),
            frame_state_function_info,
        ));
        rt::object!(builder = FrameStateDataBuilder::construct());
        builder.add_parent_frame_state(V::<AnyFrameState>::from_v_lazy_frame_state(outer_frame_state));
        // Closure
        builder.add_input(
            MachineType::AnyTagged(),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>()
                .base,
        );
        builder.add_input(MachineType::AnyTagged(), js_context.base);
        let inlined = true;
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .frame_state_lazy_frame_state(
                builder.inputs(),
                inlined,
                builder.allocate_frame_state_data(frame_state_info, zone),
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: ValueBaseNoValidationTag,
    pub op: V<Any>,
}

rt::derives!(Value, base: ValueBaseNoValidationTag);

impl Value {
    #[inline]
    pub unsafe fn get<T: Copy>(self) -> V<T> { V::cast(self.op) }

    #[inline]
    pub unsafe fn new(args: Ptr<u8>, args_2: ValueType) -> Self {
        Self { base: ValueBaseNoValidationTag::new(args, args_2), op: V::invalid() }
    }

    #[inline]
    pub unsafe fn new_str(args: Ptr<u8>, args_2: IndependentHeapType) -> Self {
        Self { base: ValueBaseNoValidationTag::new(args, args_2.to_value_type()), op: V::invalid() }
    }

    #[inline]
    pub unsafe fn new_ptrrtcvoid(args: Ptr<Ptr<rt::c_void>>, args_2: IndependentHeapType) -> Self {
        Self { base: ValueBaseNoValidationTag::new(Ptr::null(), args_2.to_value_type()), op: V::invalid() }
    }
}

rt::forward!(Value as NewWithArgs: new(args: Ptr<u8>, args_2: IndependentHeapType) -> Self = Self::new_str);

impl<T: Copy> NewWithArgsValueType<Ptr<Ptr<u8>>, T> for Value {
    #[inline(always)]
    unsafe fn new(args: Ptr<u8>, args_2: ValueType) -> Self { Value::new(args, args_2) }
}

rt::forward!(Value as NewWithArgsPtrrtcvoid: new(args: Ptr<Ptr<rt::c_void>>, args_2: IndependentHeapType) -> Self = Self::new_ptrrtcvoid);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInJsInliningInterface {
    pub asm: Ptr<AssemblerWasmInJSInliningReducer>,
    /// Since we don't have support for blocks and control-flow yet, this is
    /// essentially a stripped-down version of `ssa_env` from
    /// `TurboshaftGraphBuildingInterface`.
    pub locals: ZoneVector<OpIndex>,
    /// The arguments passed to the to-be-inlined function, _excluding_ the
    /// Wasm instance.
    pub arguments: Vector<OpIndex>,
    pub trusted_instance_data: V<WasmTrustedInstanceData>,
    pub frame_state: V<EagerFrameState>,
    pub inlining_id: i32,
    /// Populated only after decoding finished successfully, i.e., didn't bail out.
    pub result: WasmBodyInliningResult,
}

impl WasmInJsInliningInterface {
    #[inline]
    pub unsafe fn new(
        assembler: Ptr<AssemblerWasmInJSInliningReducer>,
        arguments: Vector<OpIndex>,
        trusted_instance_data: V<WasmTrustedInstanceData>,
        frame_state: V<EagerFrameState>,
        inlining_id: i32,
    ) -> Self {
        Self {
            asm: assembler,
            locals: ZoneVector::new(assembler.phase_zone()),
            arguments,
            trusted_instance_data,
            frame_state,
            inlining_id,
            result: WasmBodyInliningResult::failed(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // End of inlining the Wasm function, so unset the Wasm source position.
        rt::base_after!(self.asm(), AssemblerData, WasmInJSInliningReducer)
            .set_current_wasm_source_position(SourcePosition::unknown());
    }

    #[inline]
    pub unsafe fn result(&self) -> WasmBodyInliningResult { self.result }

    #[inline]
    pub unsafe fn bailout(&self, decoder: Ptr<WasmFullDecoderAssembler>) {
        Decoder::errorf_with_arg::<Ptr<i8>>(
            &*decoder,
            c"unsupported operation: %s".p(),
            decoder.safe_opcode_name_at(Decoder::pc(&*decoder)),
        );
    }

    #[inline]
    pub unsafe fn start_function(&self, decoder: Ptr<WasmFullDecoderAssembler>) {
        // Make sure we have a source positions for generated code before the first
        // Wasm opcode, e.g., initializing locals.
        self.set_current_wasm_source_position(decoder);
        self.locals.resize(
            WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(&*decoder) as usize,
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
        check_le!(self.arguments.size(), self.locals.size(), c"arguments_.size() <= locals_.size()");
        let mut i: usize = 0;
        while i < self.arguments.size() {
            let type_ = decoder.sig.get_param(i);
            let mut arg = V::<Any>::from_op_index(*self.arguments.index(i));
            if type_.is_ref() {
                arg = V::<Any>::from_v_object(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .annotate_wasm_type(V::<Object>::cast(arg), type_),
                );
            }
            *self.locals.index_mut(i).m() = arg.base;
            i += 1;
        }
        // Initialize the non-parameter locals.
        let mut index = decoder.sig.parameter_count() as u32;
        let _cmp = index as usize == self.arguments.size();
        rt::check!(_cmp, v8_fatal, c"index == arguments_.size()");
        while index < WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(&*decoder) {
            let type_ =
                WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::local_type(&*decoder, index);
            let op: V<Any> = if !type_.is_defaultable() {
                V::<Any>::from_v_heap_object(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .root_constant_with_index(RootIndex::OptimizedOut),
                )
            } else {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .wasm_default_value(type_)
            };
            while index < WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(&*decoder)
                && WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::local_type(&*decoder, index)
                    .eq(type_)
            {
                *self.locals.index_mut(index as usize).m() = op.base;
                index += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn next_instruction(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: WasmOpcode) {
        self.set_current_wasm_source_position(decoder);
    }

    #[inline]
    pub unsafe fn un_op(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        opcode: WasmOpcode,
        value: Value,
        result: Ptr<Value>,
    ) {
        result.m().op = V::<Any>::from_op_index(self.un_op_impl(decoder, opcode, value.op.base, value.type_));
    }

    #[inline]
    pub unsafe fn bin_op(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        opcode: WasmOpcode,
        lhs: Value,
        rhs: Value,
        result: Ptr<Value>,
    ) {
        result.m().op = self.bin_op_impl(decoder, opcode, lhs.op.base, rhs.op.base);
    }

    #[inline]
    pub unsafe fn un_op_impl(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        opcode: WasmOpcode,
        arg: OpIndex,
        input_type: ValueType,
    ) -> OpIndex {
        match opcode {
            EXPR_I32_EQZ => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .word32_equal(ConstOrV::from_op_index(arg), <ConstOrV<Word32, u32>>::new(0))
                    .base;
            }
            EXPR_F32_ABS => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .float32_abs(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F32_NEG => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .float32_negate(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F32_SQRT => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .float32_sqrt(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F64_ABS => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .float64_abs(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F64_NEG => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .float64_negate(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F64_SQRT => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .float64_sqrt(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F64_S_CONVERT_I32 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .change_int32_to_float64(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F64_U_CONVERT_I32 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .change_uint32_to_float64(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F32_S_CONVERT_I32 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .change_int32_to_float32(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F32_U_CONVERT_I32 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .change_uint32_to_float32(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F32_CONVERT_F64 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .truncate_float64_to_float32(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F64_CONVERT_F32 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .change_float32_to_float64(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_F32_REINTERPRET_I32 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .bitcast_word32_to_float32(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_I32_REINTERPRET_F32 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .bitcast_float32_to_word32(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_I32_CLZ => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .word32_count_leading_zeros(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_I32_S_EXTEND_I8 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .word32_sign_extend8(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_I32_S_EXTEND_I16 => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .word32_sign_extend16(ConstOrV::from_op_index(arg))
                    .base;
            }
            EXPR_REF_IS_NULL => {
                return (*rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer))
                    .is_null(V::from_op_index(arg), input_type)
                    .base;
            }
            EXPR_REF_AS_NON_NULL => {
                // We abuse ref.as_non_null opcode (which is ordinarily a binary op and
                // not otherwise used in this switch) as a sentinel for the negation of
                // ref.is_null. See `function-body-decoder-impl.h`
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .word32_equal(
                        ConstOrV::from_v(
                            (*rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer))
                                .is_null(V::from_op_index(arg), input_type),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    )
                    .base;
            }
            EXPR_ANY_CONVERT_EXTERN => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .any_convert_extern(V::from_op_index(arg), input_type.is_shared(), input_type.is_nullable())
                    .base;
            }
            EXPR_EXTERN_CONVERT_ANY => {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .extern_convert_any(V::from_op_index(arg), input_type.is_nullable())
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
                // DCHECK_WITH_MSG(false, "unhandled unary op");
            }
        }
        self.bailout(decoder);
        V::<Any>::invalid().base
    }

    #[inline]
    pub unsafe fn bin_op_impl(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        opcode: WasmOpcode,
        lhs: OpIndex,
        rhs: OpIndex,
    ) -> V<Any> {
        match opcode {
            EXPR_I32_ADD => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_add(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_SUB => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_sub(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_MUL => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_mul(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_AND => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_bitwise_and(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_IOR => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_bitwise_or(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_XOR => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_bitwise_xor(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_SHL => {
                // If possible, the bitwise-and gets optimized away later.
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_shift_left(
                            ConstOrV::from_op_index(lhs),
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .word32_bitwise_and(
                                        ConstOrV::from_op_index(rhs),
                                        <ConstOrV<Word32, u32>>::new(0x1f),
                                    ),
                            ),
                        ),
                );
            }
            EXPR_I32_SHR_S => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_shift_right_arithmetic(
                            ConstOrV::from_op_index(lhs),
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .word32_bitwise_and(
                                        ConstOrV::from_op_index(rhs),
                                        <ConstOrV<Word32, u32>>::new(0x1f),
                                    ),
                            ),
                        ),
                );
            }
            EXPR_I32_SHR_U => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_shift_right_logical(
                            ConstOrV::from_op_index(lhs),
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .word32_bitwise_and(
                                        ConstOrV::from_op_index(rhs),
                                        <ConstOrV<Word32, u32>>::new(0x1f),
                                    ),
                            ),
                        ),
                );
            }
            EXPR_I32_ROR => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_rotate_right(
                            ConstOrV::from_op_index(lhs),
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .word32_bitwise_and(
                                        ConstOrV::from_op_index(rhs),
                                        <ConstOrV<Word32, u32>>::new(0x1f),
                                    ),
                            ),
                        ),
                );
            }
            EXPR_I32_ROL => {
                if SupportedOperations::word32_rol() {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .word32_rotate_left(
                                ConstOrV::from_op_index(lhs),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmInJSInliningReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_op_index(rhs),
                                        <ConstOrV<Word32, u32>>::new(0x1f),
                                    ),
                                ),
                            ),
                    );
                } else {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .word32_rotate_right(
                                ConstOrV::from_op_index(lhs),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmInJSInliningReducer
                                    )
                                    .word32_sub(
                                        <ConstOrV<Word32, u32>>::new(32),
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceWasmInJSInliningReducer
                                            )
                                            .word32_bitwise_and(
                                                ConstOrV::from_op_index(rhs),
                                                <ConstOrV<Word32, u32>>::new(0x1f),
                                            ),
                                        ),
                                    ),
                                ),
                            ),
                    );
                }
            }
            EXPR_I32_EQ => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_NE => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_equal(
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .word32_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                            ),
                            <ConstOrV<Word32, u32>>::new(0),
                        ),
                );
            }
            EXPR_I32_LT_S => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .int32_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_LE_S => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .int32_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_LT_U => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .uint32_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_LE_U => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .uint32_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_I32_GT_S => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .int32_less_than(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_I32_GE_S => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .int32_less_than_or_equal(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_I32_GT_U => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .uint32_less_than(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_I32_GE_U => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .uint32_less_than_or_equal(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_F32_COPY_SIGN => {
                let lhs_without_sign =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_bitwise_and(
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .bitcast_float32_to_word32(ConstOrV::from_op_index(lhs)),
                            ),
                            <ConstOrV<Word32, u32>>::new(0x7fffffff),
                        );
                let rhs_sign = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .word32_bitwise_and(
                        ConstOrV::from_v(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                .bitcast_float32_to_word32(ConstOrV::from_op_index(rhs)),
                        ),
                        <ConstOrV<Word32, u32>>::new(0x80000000),
                    );
                return V::from_v_float32(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .bitcast_word32_to_float32(ConstOrV::from_v(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                .word32_bitwise_or(ConstOrV::from_v(lhs_without_sign), ConstOrV::from_v(rhs_sign)),
                        )),
                );
            }
            EXPR_F32_ADD => {
                return V::from_v_float32(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_add(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F32_SUB => {
                return V::from_v_float32(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_sub(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F32_MUL => {
                return V::from_v_float32(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_mul(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F32_DIV => {
                return V::from_v_float32(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_div(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F32_EQ => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F32_NE => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_equal(
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .float32_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                            ),
                            <ConstOrV<Word32, u32>>::new(0),
                        ),
                );
            }
            EXPR_F32_LT => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F32_LE => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F32_GT => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_less_than(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_F32_GE => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_less_than_or_equal(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_F32_MIN => {
                return V::from_v_float32(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_min(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_F32_MAX => {
                return V::from_v_float32(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float32_max(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_F64_ADD => {
                return V::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_add(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F64_SUB => {
                return V::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_sub(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F64_MUL => {
                return V::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_mul(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F64_DIV => {
                return V::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_div(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F64_EQ => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F64_NE => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .word32_equal(
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .float64_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                            ),
                            <ConstOrV<Word32, u32>>::new(0),
                        ),
                );
            }
            EXPR_F64_LT => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F64_LE => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F64_GT => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_less_than(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_F64_GE => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_less_than_or_equal(ConstOrV::from_op_index(rhs), ConstOrV::from_op_index(lhs)),
                );
            }
            EXPR_F64_MIN => {
                return V::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_min(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_F64_MAX => {
                return V::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .float64_max(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
                );
            }
            EXPR_REF_EQ => {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .tagged_equal(V::from_op_index(lhs), V::from_op_index(rhs)),
                );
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
                // DCHECK_WITH_MSG(false, "unhandled binary op");
            }
        }
        self.bailout(decoder);
        V::invalid()
    }

    #[inline]
    pub unsafe fn i32_const(&self, decoder: Ptr<WasmFullDecoderAssembler>, result: Ptr<Value>, value: i32) {
        result.m().op = V::<Any>::from_v_word32_word_with_bits(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .word32_constant_i32(value),
        );
    }

    #[inline]
    pub unsafe fn i64_const(&self, decoder: Ptr<WasmFullDecoderAssembler>, result: Ptr<Value>, value: isize) {
        result.m().op = V::<Any>::from_v_word64_word_with_bits(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .word64_constant_isize(value),
        );
    }

    #[inline]
    pub unsafe fn f32_const(&self, decoder: Ptr<WasmFullDecoderAssembler>, result: Ptr<Value>, value: f32) {
        result.m().op = V::<Any>::from_v_float32(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .float32_constant_f32(value),
        );
    }

    #[inline]
    pub unsafe fn f64_const(&self, decoder: Ptr<WasmFullDecoderAssembler>, result: Ptr<Value>, value: f64) {
        result.m().op = V::<Any>::from_v_float64(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .float64_constant_f64(value),
        );
    }

    #[inline]
    pub unsafe fn ref_null(&self, decoder: Ptr<WasmFullDecoderAssembler>, type_: ValueType, result: Ptr<Value>) {
        result.m().op = V::<Any>::from_v_heap_object(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer).null(type_),
        );
    }

    #[inline]
    pub unsafe fn ref_func(&self, decoder: Ptr<WasmFullDecoderAssembler>, function_index: u32, result: Ptr<Value>) {
        result.m().op = V::<Any>::from_v_wasm_func_ref(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .wasm_ref_func(self.trusted_instance_data, function_index),
        );
    }

    #[inline]
    pub unsafe fn ref_as_non_null(&self, decoder: Ptr<WasmFullDecoderAssembler>, arg: Value, result: Ptr<Value>) {
        result.m().op = V::<Any>::from_v_object(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .assert_not_null_eager_frame_state(
                    arg.get::<Object>(),
                    OptionalV::from_v(self.frame_state),
                    arg.type_,
                    trap_id::TRAP_NULL_DEREFERENCE,
                ),
        );
    }

    #[inline]
    pub unsafe fn local_get(&self, decoder: Ptr<WasmFullDecoderAssembler>, result: Ptr<Value>, imm: IndexImmediate) {
        result.m().op = V::<Any>::from_op_index(*self.locals.index_mut(imm.index as usize));
    }

    #[inline]
    pub unsafe fn local_set(&self, decoder: Ptr<WasmFullDecoderAssembler>, value: Value, imm: IndexImmediate) {
        *self.locals.index_mut(imm.index as usize).m() = value.op.base;
    }

    #[inline]
    pub unsafe fn local_tee(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        value: Value,
        result: Ptr<Value>,
        imm: IndexImmediate,
    ) {
        result.m().op = value.op;
        let from = result.op.p().cast::<OpIndex>();
        let to = self.locals.index_mut(imm.index as usize);
        *to.m() = *from;
    }

    #[inline]
    pub unsafe fn global_get(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        result: Ptr<Value>,
        imm: GlobalIndexImmediate,
    ) {
        let shared = decoder.module.globals.index(imm.index as usize).shared;
        if *shared.to_ref() {
            self.bailout(decoder);
            return;
        }
        result.m().op = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .global_get(self.trusted_instance_data, imm.global);
    }

    #[inline]
    pub unsafe fn global_set(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        value: Ptr<Value>,
        imm: GlobalIndexImmediate,
    ) {
        let shared = decoder.module.globals.index(imm.index as usize).shared;
        if *shared.to_ref() {
            self.bailout(decoder);
            return;
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer).global_set(
            self.trusted_instance_data,
            value.op,
            imm.global,
        );
    }

    #[inline]
    pub unsafe fn forward(&self, decoder: Ptr<WasmFullDecoderAssembler>, from: Value, to: Ptr<Value>) {
        to.m().op = from.op;
    }

    #[inline]
    pub unsafe fn do_return(&self, decoder: Ptr<WasmFullDecoderAssembler>, drop_values: u32) {
        let return_count = decoder.sig.return_count();
        if return_count == 1 {
            self.m().result.result =
                OptionalV::from_v(decoder.stack_value((return_count as u32).wrapping_add(drop_values)).op);
        } else if return_count == 0 {
            // A void function doesn't produce a result. The surrounding JS-to-Wasm
            // wrapper (outside this inlined Wasm body) is responsible for producing
            // the JavaScript `undefined` value.
        } else {
            // We currently don't support wrapper inlining with multi-value returns,
            // so this should never be hit.
            unreachable!();
        }
        self.m().result.success = true;
    }

    #[inline]
    pub unsafe fn trap(&self, decoder: Ptr<WasmFullDecoderAssembler>, reason: TrapReason) {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .wasm_trap_eager_frame_state(OptionalV::from_v(self.frame_state), get_trap_id_for_trap(reason));
        // Once we support control-flow in the inlinee, we can't just set the
        // result here, since other blocks / instructions could follow.
        // TODO(dlehmann,353475584): Handle it similar to the
        // `TurboshaftGraphBuildingInterface` for Wasm-in-Wasm inlining. That is,
        // have a `return_block` and `return_phis` passed in by the caller
        // and terminator instructions adding phi values and jumping to said block.
        self.m().result.success = true;
    }

    #[inline]
    pub unsafe fn assert_null_typecheck(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        obj: Ptr<Value>,
        result: Ptr<Value>,
    ) {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .trap_if_not_eager_frame_state(
                ConstOrV::from_v(
                    (*rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer))
                        .is_null(obj.get::<Object>(), obj.type_),
                ),
                OptionalV::from_v(self.frame_state),
                trap_id::TRAP_ILLEGAL_CAST,
            );
        self.forward(decoder, *obj, result);
    }

    #[inline]
    pub unsafe fn assert_not_null_typecheck(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        obj: Value,
        result: Ptr<Value>,
    ) {
        result.m().op = V::<Any>::from_v_object(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .assert_not_null_eager_frame_state(
                    obj.get::<Object>(),
                    OptionalV::from_v(self.frame_state),
                    obj.type_,
                    trap_id::TRAP_ILLEGAL_CAST,
                ),
        );
    }

    #[inline]
    pub unsafe fn struct_get(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        struct_object: Value,
        field: Ptr<FieldImmediate>,
        is_signed: bool,
        result: Ptr<Value>,
    ) {
        result.m().op = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .struct_get_eager_frame_state(
                struct_object.get::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
                OptionalV::from_v(self.frame_state),
                field.struct_imm.struct_type,
                field.struct_imm.index,
                field.field_imm.index as i32,
                is_signed,
                if struct_object.type_.is_nullable() {
                    CheckForNull::WithNullCheck
                } else {
                    CheckForNull::WithoutNullCheck
                },
                optional_2::new(),
            );
    }

    #[inline]
    pub unsafe fn struct_set(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        struct_object: Value,
        field: Ptr<FieldImmediate>,
        field_value: Value,
    ) {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .struct_set_eager_frame_state(
                struct_object.get::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
                OptionalV::from_v(self.frame_state),
                field_value.op,
                field.struct_imm.struct_type,
                field.struct_imm.index,
                field.field_imm.index as i32,
                if struct_object.type_.is_nullable() {
                    CheckForNull::WithNullCheck
                } else {
                    CheckForNull::WithoutNullCheck
                },
                optional_2::new(),
                field_immediate_to_write_barrier(field),
                StructSetOpKind::Assign,
            );
    }

    #[inline]
    pub unsafe fn array_get(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        array_obj: Value,
        imm: Ptr<ArrayIndexImmediate>,
        index: Ptr<Value>,
        is_signed: bool,
        result: Ptr<Value>,
    ) {
        let array_value = array_obj.get::<Union<WasmArray, WasmNull>>();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .wasm_bounds_check_array(
                array_value,
                index.get::<Word32>(),
                array_obj.type_,
                OptionalV::from_v(self.frame_state),
            );
        result.m().op = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .array_get(
                array_value,
                index.get::<Word32>(),
                imm.array_type,
                is_signed,
                optional_2::new(),
                imm.heap_type().is_shared(),
            );
    }

    #[inline]
    pub unsafe fn array_set(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        array_obj: Value,
        imm: Ptr<ArrayIndexImmediate>,
        index: Ptr<Value>,
        value: Ptr<Value>,
    ) {
        let array_value = array_obj.get::<Union<WasmArray, WasmNull>>();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .wasm_bounds_check_array(
                array_value,
                index.get::<Word32>(),
                array_obj.type_,
                OptionalV::from_v(self.frame_state),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer).array_set(
            array_value,
            index.get::<Word32>(),
            value.op,
            imm.array_type.element_type(),
            imm.array_type.is_shared(),
            optional_2::new(),
            array_index_immediate_to_write_barrier(imm),
            ArraySetOpKind::Assign,
        );
    }

    #[inline]
    pub unsafe fn array_len(&self, decoder: Ptr<WasmFullDecoderAssembler>, array_obj: Value, result: Ptr<Value>) {
        result.m().op = V::<Any>::from_v_word32_word_with_bits(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .array_length_eager_frame_state(
                    array_obj.get::<Union<WasmArray, WasmNull>>(),
                    OptionalV::from_v(self.frame_state),
                    if array_obj.type_.is_nullable() {
                        CheckForNull::WithNullCheck
                    } else {
                        CheckForNull::WithoutNullCheck
                    },
                    array_obj.type_.is_shared(),
                ),
        );
    }

    /// Unlike standalone Wasm compilation (which is isolate-independent and
    /// therefore emits runtime loads via `__ rtt_canon(managed_object_maps(),
    /// ...)`), Wasm-in-JS inlining compiles for a specific
    /// `WasmTrustedInstanceData` known at compile time, so we can embed the RTT
    /// `Map` directly as a `HeapConstant`.
    #[inline]
    pub unsafe fn rtt_canon(&self, ref_index: ModuleTypeIndex) -> V<Map> {
        if self.asm().generating_unreachable_operations() {
            return V::invalid();
        }
        let rtt_map = cast::<Map, Object, _, Tagged<Map>>(
            self.asm().data().wasm_instance().managed_object_maps().get(ref_index.index),
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .heap_constant(self.asm().data().broker().canonical_persistent_handle::<Map, _, Handle_2<Map>>(rtt_map))
    }

    /// TODO(dlehmann): This and other decoder interface method implementations
    /// share a lot of code with the regular Wasm pipeline in
    /// `turboshaft-graph-interface.cc`. Think of a way to DRY, e.g., by moving
    /// functionality into Turboshaft `Assembler::wasm*()` methods or introducing a
    /// new, common reducer.
    #[inline]
    pub unsafe fn ref_cast(&self, decoder: Ptr<WasmFullDecoderAssembler>, object: Ptr<Value>, result: Ptr<Value>) {
        let target = result.type_;
        if *target.is_shared().to_ref() {
            self.bailout(decoder);
            return;
        }
        if V8_FLAGS.wasm_assume_ref_cast_succeeds.to_value() {
            // TODO(14108): Implement type guards.
            self.forward(decoder, *object, result);
            return;
        }
        let rtt = self.rtt_canon(target.ref_index());
        let config = WasmTypeCheckConfig {
            from: object.type_,
            to: target,
            exactness: get_exactness(decoder.module, target.heap_type()),
        };
        result.m().op = V::<Any>::from_v_object(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .wasm_type_cast_eager_frame_state(
                    object.get::<Object>(),
                    OptionalV::from_v(rtt),
                    OptionalV::from_v(self.frame_state),
                    config,
                ),
        );
    }

    #[inline]
    pub unsafe fn ref_cast_abstract(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        object: Ptr<Value>,
        type_: HeapType,
        result: Ptr<Value>,
        null_succeeds: bool,
    ) {
        if V8_FLAGS.wasm_assume_ref_cast_succeeds.to_value() {
            // TODO(14108): Implement type guards.
            self.forward(decoder, *object, result);
            return;
        }
        // TODO(jkummerow): {type} is redundant.
        // DCHECK_IMPLIES(null_succeeds, result->type.is_nullable());
        // DCHECK_EQ(type, result->type.heap_type());
        let config = WasmTypeCheckConfig {
            from: object.type_,
            to: ValueType::ref_maybe_null(
                type_,
                if null_succeeds { Nullability::Nullable } else { Nullability::NonNullable },
            ),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let rtt = V::<Map>::from_op_index(OpIndex::invalid());
        result.m().op = V::<Any>::from_v_object(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .wasm_type_cast_eager_frame_state(
                    object.get::<Object>(),
                    OptionalV::from_v(rtt),
                    OptionalV::from_v(self.frame_state),
                    config,
                ),
        );
    }

    /// TODO(dlehmann,353475584): Support linear memory in the inlinee.
    #[inline]
    pub unsafe fn load_mem(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<LoadType>,
        p3: Ptr<MemoryAccessImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        // TODO(dlehmann,353475584): Support linear memory in the inlinee.
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn store_mem(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<StoreType>,
        p3: Ptr<MemoryAccessImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn current_memory_pages(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryIndexImmediate>,
        p3: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn memory_grow(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    /// TODO(dlehmann,353475584): Support control-flow in the inlinee.
    #[inline]
    pub unsafe fn block(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<ControlBase<Value>>>) {
        // TODO(dlehmann,353475584): Support control-flow in the inlinee.
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn loop_(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<ControlBase<Value>>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn if_(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>, p3: Ptr<Ptr<ControlBase<Value>>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn else_(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<ControlBase<Value>>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_or_ret(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<u32>) { self.bailout(decoder); }

    #[inline]
    pub unsafe fn br_if(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>, p3: Ptr<u32>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_table(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<BranchTableImmediate>,
        p3: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn fall_thru_to(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<ControlBase<Value>>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn pop_control(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<ControlBase<Value>>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn select(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    /// TODO(dlehmann,353475584): Support exceptions in the inlinee.
    #[inline]
    pub unsafe fn try_(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<ControlBase<Value>>>) {
        // TODO(dlehmann,353475584): Support exceptions in the inlinee.
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn throw(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<TagIndexImmediate>,
        p3: Ptr<Ptr<rt::c_void>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn rethrow(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<ControlBase<Value>>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn catch_exception(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<TagIndexImmediate>,
        p3: Ptr<Ptr<ControlBase<Value>>>,
        p4: Ptr<Vector<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn delegate(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<u32>,
        p3: Ptr<Ptr<ControlBase<Value>>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn catch_all(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<ControlBase<Value>>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn try_table(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<ControlBase<Value>>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn catch_case(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Ptr<ControlBase<Value>>>,
        p3: Ptr<CatchCase>,
        p4: Ptr<Vector<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn throw_ref(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<Value>>) {
        self.bailout(decoder);
    }

    /// TODO(dlehmann,353475584): Support non-leaf functions as the inlinee (i.e.,
    /// calls).
    #[inline]
    pub unsafe fn call_direct(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<CallFunctionImmediate>,
        p3: Ptr<Ptr<rt::c_void>>,
        p4: Ptr<Ptr<Value>>,
    ) {
        // TODO(dlehmann,353475584): Support non-leaf functions as the inlinee (i.e.,
        // calls).
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn return_call(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<CallFunctionImmediate>,
        p3: Ptr<Ptr<rt::c_void>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn call_indirect(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<CallIndirectImmediate>,
        p4: Ptr<Ptr<rt::c_void>>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn return_call_indirect(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<CallIndirectImmediate>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn call_ref(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Ptr<FunctionSig>>,
        p4: Ptr<Ptr<rt::c_void>>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn return_call_ref(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Ptr<FunctionSig>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        self.bailout(decoder);
    }

    /// Continuations / stack switching:
    #[inline]
    pub unsafe fn cont_new(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ContIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        // Continuations / stack switching:
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn cont_bind(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ContIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<rt::c_void>>,
        p5: Ptr<ContIndexImmediate>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn resume(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ContIndexImmediate>,
        p3: Ptr<Vector<HandlerCase>>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<rt::c_void>>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn begin_effect_handlers(&self, decoder: Ptr<WasmFullDecoderAssembler>) { self.bailout(decoder); }

    #[inline]
    pub unsafe fn end_effect_handlers(&self, decoder: Ptr<WasmFullDecoderAssembler>) { self.bailout(decoder); }

    #[inline]
    pub unsafe fn resume_handler(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<HandlerCase>,
        p3: Ptr<i32>,
        p4: Ptr<Ptr<Value>>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn resume_throw(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ContIndexImmediate>,
        p3: Ptr<TagIndexImmediate>,
        p4: Ptr<Vector<HandlerCase>>,
        p5: Ptr<Value>,
        p6: Ptr<Ptr<rt::c_void>>,
        p7: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn resume_throw_ref(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ContIndexImmediate>,
        p3: Ptr<Vector<HandlerCase>>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn switch(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<TagIndexImmediate>,
        p3: Ptr<ContIndexImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<rt::c_void>>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn suspend(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<TagIndexImmediate>,
        p3: Ptr<Ptr<rt::c_void>>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn atomic_op(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<WasmOpcode>,
        p3: Ptr<Ptr<rt::c_void>>,
        p4: Ptr<usize>,
        p5: Ptr<MemoryAccessImmediate>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn atomic_fence(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<MemoryOrderImmediate>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn publish(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>) { self.bailout(decoder); }

    #[inline]
    pub unsafe fn pause(&self, decoder: Ptr<WasmFullDecoderAssembler>) { self.bailout(decoder); }

    #[inline]
    pub unsafe fn struct_atomic_rmw(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<WasmOpcode>,
        p3: Ptr<Value>,
        p4: Ptr<FieldImmediate>,
        p5: Ptr<Value>,
        p6: Ptr<AtomicMemoryOrder>,
        p7: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn struct_atomic_compare_exchange(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<WasmOpcode>,
        p3: Ptr<Value>,
        p4: Ptr<FieldImmediate>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
        p7: Ptr<AtomicMemoryOrder>,
        p8: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn struct_wait(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<FieldImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
        p7: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_wait(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<ArrayIndexImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
        p7: Ptr<Value>,
        p8: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn waitqueue_notify(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn waitqueue_new(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Ptr<Value>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_atomic_rmw(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<WasmOpcode>,
        p3: Ptr<Value>,
        p4: Ptr<ArrayIndexImmediate>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
        p7: Ptr<AtomicMemoryOrder>,
        p8: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_atomic_compare_exchange(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<WasmOpcode>,
        p3: Ptr<Value>,
        p4: Ptr<ArrayIndexImmediate>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
        p7: Ptr<Value>,
        p8: Ptr<AtomicMemoryOrder>,
        p9: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    /// Bulk memory:
    #[inline]
    pub unsafe fn memory_init(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryInitImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
    ) {
        // Bulk memory:
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn memory_copy(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryCopyImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn memory_fill(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn data_drop(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<IndexImmediate>) {
        self.bailout(decoder);
    }

    /// Tables:
    #[inline]
    pub unsafe fn table_get(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Ptr<Value>>,
        p4: Ptr<TableIndexImmediate>,
    ) {
        // Tables:
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn table_set(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<TableIndexImmediate>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn table_init(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<TableInitImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn table_copy(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<TableCopyImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn table_grow(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<TableIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn table_fill(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<TableIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn table_size(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<TableIndexImmediate>,
        p3: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn elem_drop(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<IndexImmediate>) {
        self.bailout(decoder);
    }

    /// Wasm GC / structs and arrays:
    #[inline]
    pub unsafe fn struct_new(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<StructIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<rt::c_void>>,
        p5: Ptr<Ptr<Value>>,
    ) {
        // Wasm GC / structs and arrays:
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn struct_new_default(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<StructIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_new(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ArrayIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_new_default(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ArrayIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn struct_atomic_get(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<FieldImmediate>,
        p4: Ptr<bool>,
        p5: Ptr<AtomicMemoryOrder>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn struct_atomic_set(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<FieldImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<AtomicMemoryOrder>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_atomic_get(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<ArrayIndexImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<bool>,
        p6: Ptr<AtomicMemoryOrder>,
        p7: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_atomic_set(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<ArrayIndexImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<AtomicMemoryOrder>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_copy(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<ArrayIndexImmediate>,
        p7: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_fill(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ArrayIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_new_fixed(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ArrayIndexImmediate>,
        p3: Ptr<IndexImmediate>,
        p4: Ptr<Ptr<rt::c_void>>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_new_segment(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ArrayIndexImmediate>,
        p3: Ptr<IndexImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn array_init_segment(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ArrayIndexImmediate>,
        p3: Ptr<IndexImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
        p7: Ptr<Value>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn ref_i31(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>, p3: Ptr<Ptr<Value>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn i31_get_s(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>, p3: Ptr<Ptr<Value>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn i31_get_u(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>, p3: Ptr<Ptr<Value>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn ref_get_desc(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<ModuleTypeIndex>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn ref_test(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<HeapType>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
        p5: Ptr<bool>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn ref_test_abstract(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<HeapType>,
        p4: Ptr<Ptr<Value>>,
        p5: Ptr<bool>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn ref_cast_desc_eq(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_on_null(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<u32>,
        p4: Ptr<bool>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_on_non_null(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Ptr<Value>>,
        p4: Ptr<u32>,
        p5: Ptr<bool>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<HeapType>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
        p5: Ptr<u32>,
        p6: Ptr<bool>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_desc_eq(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<HeapType>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
        p6: Ptr<u32>,
        p7: Ptr<bool>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_abstract(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<HeapType>,
        p4: Ptr<Ptr<Value>>,
        p5: Ptr<u32>,
        p6: Ptr<bool>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_fail(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<HeapType>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
        p5: Ptr<u32>,
        p6: Ptr<bool>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_desc_eq_fail(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<HeapType>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
        p6: Ptr<u32>,
        p7: Ptr<bool>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn br_on_cast_fail_abstract(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<HeapType>,
        p4: Ptr<Ptr<Value>>,
        p5: Ptr<u32>,
        p6: Ptr<bool>,
    ) {
        self.bailout(decoder);
    }

    /// SIMD:
    #[inline]
    pub unsafe fn s128_const(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Simd128Immediate>,
        p3: Ptr<Ptr<Value>>,
    ) {
        // SIMD:
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn simd_op(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<WasmOpcode>,
        p3: Ptr<Ptr<rt::c_void>>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn simd_lane_op(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<WasmOpcode>,
        p3: Ptr<SimdLaneImmediate>,
        p4: Ptr<Vector<Value>>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn simd8x16_shuffle_op(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Simd128Immediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn load_transform(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<LoadType>,
        p3: Ptr<LoadTransformationKind>,
        p4: Ptr<MemoryAccessImmediate>,
        p5: Ptr<Value>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn load_lane(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<LoadType>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<MemoryAccessImmediate>,
        p6: Ptr<u8>,
        p7: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn store_lane(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<StoreType>,
        p3: Ptr<MemoryAccessImmediate>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<u8>,
    ) {
        self.bailout(decoder);
    }

    /// Strings:
    #[inline]
    pub unsafe fn string_new_wtf8(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryIndexImmediate>,
        p3: Ptr<Utf8Variant>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Ptr<Value>>,
    ) {
        // Strings:
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_new_wtf8_array(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Utf8Variant>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_new_wtf16(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_new_wtf16_array(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_const(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<StringConstImmediate>,
        p3: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_measure_wtf8(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Utf8Variant>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_measure_wtf16(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_encode_wtf8(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryIndexImmediate>,
        p3: Ptr<Utf8Variant>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_encode_wtf8_array(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Utf8Variant>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_encode_wtf16(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_encode_wtf16_array(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_concat(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_eq(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_is_usv_sequence(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_as_wtf8(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>, p3: Ptr<Ptr<Value>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf8_advance(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf8_encode(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryIndexImmediate>,
        p3: Ptr<Utf8Variant>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
        p7: Ptr<Value>,
        p8: Ptr<Ptr<Value>>,
        p9: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf8_slice(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_as_wtf16(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>, p3: Ptr<Ptr<Value>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf16_get_code_unit(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf16_encode(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<MemoryIndexImmediate>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
        p7: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_wtf16_slice(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_as_iter(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>, p3: Ptr<Ptr<Value>>) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_iter_next(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_iter_advance(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_iter_rewind(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_view_iter_slice(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_compare(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Value>,
        p4: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_from_code_point(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<Value>,
        p3: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn string_hash(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<Value>, p3: Ptr<Ptr<Value>>) {
        self.bailout(decoder);
    }

    /// Misc. proposals:
    #[inline]
    pub unsafe fn trace_instruction(&self, decoder: Ptr<WasmFullDecoderAssembler>, p2: Ptr<u32>) {
        // Misc. proposals:
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn wide_op2(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<WasmOpcode>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Ptr<Value>>,
        p6: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn wide_op4(
        &self,
        decoder: Ptr<WasmFullDecoderAssembler>,
        p2: Ptr<WasmOpcode>,
        p3: Ptr<Value>,
        p4: Ptr<Value>,
        p5: Ptr<Value>,
        p6: Ptr<Value>,
        p7: Ptr<Ptr<Value>>,
        p8: Ptr<Ptr<Value>>,
    ) {
        self.bailout(decoder);
    }

    #[inline]
    pub unsafe fn set_current_wasm_source_position(&self, decoder: Ptr<WasmFullDecoderAssembler>) {
        rt::base_after!(self.asm(), AssemblerData, WasmInJSInliningReducer)
            .set_current_wasm_source_position(SourcePosition::new(decoder.position(), self.inlining_id));
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmInJSInliningReducer> { self.asm }
}
