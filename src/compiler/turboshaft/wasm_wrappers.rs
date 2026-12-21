// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-wrappers-inl.h, src/compiler/turboshaft/wasm-wrappers.cc, src/compiler/turboshaft/wasm-wrappers.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{CppHeapPointerTagRange, is64};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::tuple::TupleV;
use crate::lib::utility::pair;
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check_3, check_eq, check_ge_2, unimplemented, unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1AssemblerOpInterface;
use crate::src::base::vector::{Vector, vector_of, vector_of_2};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallTrampolineDescriptor, FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2,
    IterableToFixedArrayForWasmDescriptor, StaticCallInterfaceDescriptor, WasmFXReturnDescriptor,
    WasmFloat32ToNumberDescriptor, WasmFloat64ToTaggedDescriptor,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{
    BranchHint, CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, DOUBLE_ALIGNMENT, PLACEHOLDER_DISPATCH_HANDLE_STATIC,
    STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES, SYSTEM_POINTER_SIZE, StubCallMode, TAGGED_SIZE,
    WEAK_HEAP_OBJECT_MASK, js_parameter_count,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::FastApiCallFunction;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterface,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterfaceWasmInJSInliningReducer,
    AssemblerWasmInJSInliningReducer, Bind_2, CatchScopeImpl, ConditionWithHint, ControlFlowHelperIfState,
    ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer,
    ControlFlowHelperIfStateWasmInJSInliningReducer, EmitProjectionReducer, Goto, GotoIfNotWithAssembler,
    GotoIfWithAssembler, GotoIfWithAssemblerTuple, GotoTuple_2, GraphEmitter, Label, LabelBase, LabelBaseLikelyness,
    LabelBase_2, LoadRoot, ReduceIfReachableChange, ReduceIfReachableComparison, ReduceIfReachableConstant,
    ReduceIfReachableConvertUntaggedToJsPrimitive, ReduceIfReachableLoad, ReduceIfReachableLoadExternalPointer,
    ReduceIfReachableOverflowCheckedBinop, ReduceIfReachableProjection, ReduceIfReachableShift, ReduceIfReachableStore,
    ReduceIfReachableTaggedBitcast, ReduceIfReachableTruncateJsPrimitiveToWord32OrDeopt, ReduceIfReachableWordBinop,
    ReducerBase, ScopedVar, SetVariable, StackBottom,
};
use crate::src::compiler::turboshaft::define_assembler_macros::{goto, goto_3, goto_if, goto_if_3, goto_if_not};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, ConstOrV, EagerFrameState, Float32, Float64, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV,
    Tuple, V, Word, Word32, Word32Pair, Word64,
};
use crate::src::compiler::turboshaft::operations::{
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FastApiCallOp, FastApiCallParameters, LoadOpKind, OpEffects,
    SupportedOperations, TSCallDescriptor,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_16, INLINE_SIZE_8};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::TypedFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    WasmAllocateJSArrayDescriptor, WasmInt32ToHeapNumberDescriptor, WasmInternalFunctionCreateExternalDescriptor,
    WasmRethrowExplicitContextDescriptor, WasmTaggedNonSmiToInt32Descriptor, WasmTaggedToFloat64Descriptor,
};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::casting::cast;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_js_bound_function_heap_object};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedSmi};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSCallable, MaybeObject, Number};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::{
    TRUSTED_POINTER_NULL_TAG, WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG,
    WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG, WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
};
use crate::src::utils::boxed_float;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend, WrapperCompilationInfo};
use crate::src::wasm::stacks::{
    StackMemory, get_buffer_size_and_alignment_for, iterate_wasm_fx_arg_buffer_canonical_value_type,
};
use crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, RefTypeKind, WASM_EXTERN_REF, WASM_SHARED_EXTERN_REF, generic_kind, numeric_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    CWasmEntryParameters, INT31_MAX_VALUE, INT31_MIN_VALUE, MINIMUM_SUPERTYPE_ARRAY_SIZE,
};
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmFunctionData, WasmImportData,
    WasmInstanceObject, WasmInternalFunction, WasmNull, WasmSuspenderObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::wasm::wasm_subtyping::is_subtype_of;
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInlinedFunctionData {
    pub native_module: Ptr<NativeModule>,
    pub function_index: u32,
    pub js_caller_frame_state: V<EagerFrameState>,
    pub shared_fct_info: Handle_2<SharedFunctionInfo>,
    pub call_pos: SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBodyInliningResult {
    pub success: bool,
    pub result: OptionalV<Any>,
}

impl WasmBodyInliningResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { success: false, result: OptionalV::nullopt() } }

    #[inline]
    pub unsafe fn failed() -> Self { Self { success: false, result: OptionalV::nullopt() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder<Assembler> {
    pub base: WasmGraphBuilderBase<Assembler>,
    pub is_inlining_into_js: bool,
    pub sig: Ptr<CanonicalSig>,
    pub inlined_function_data: optional_3<WasmInlinedFunctionData>,
}

rt::derives!([Assembler: Copy] WasmWrapperTSGraphBuilder<Assembler>, base: WasmGraphBuilderBase<Assembler>);

impl<Assembler: Copy> WasmWrapperTSGraphBuilder<Assembler> {
    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        assembler: Ptr<Assembler>,
        sig: Ptr<CanonicalSig>,
        is_inlining_into_js: bool,
        inlined_function_data: optional_3<WasmInlinedFunctionData>,
    ) {
        *self.p().cast::<WasmGraphBuilderBase<Assembler>>().m() = WasmGraphBuilderBase::new(zone, assembler);
        self.m().is_inlining_into_js = is_inlining_into_js;
        self.m().sig = sig;
        self.m().inlined_function_data = inlined_function_data;
        // DCHECK_IMPLIES(is_inlining_into_js, __ data()->isolate());
        // DCHECK_IMPLIES(inlined_function_data, __ data()->isolate());
    }

    #[inline]
    pub unsafe fn get_target_for_builtin_call(&self, builtin: Builtin) -> V<Word64>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableConstant<usize> + ReduceIfReachableConstant<TaggedSmi>,
    {
        WasmGraphBuilderBase::<Assembler>::get_target_for_builtin_call::<List1AssemblerOpInterface>(
            self,
            builtin,
            StubCallMode::CallBuiltinPointer,
        )
    }

    /// Generate a call to the AllocateJSArray builtin.
    #[inline]
    pub unsafe fn build_call_allocate_js_array(&self, array_length: V<Number>, context: V<Object>) -> V<JSArray>
    where
        Self: CallBuiltinNumber<Number, Object, WasmAllocateJSArrayDescriptor, V<Number>, V<Object>>,
    {
        // Since we don't check that args will fit in an array,
        // we make sure this is true based on statically known limits.
        V::from_op_index(<Self as CallBuiltinNumber<
            Number,
            Object,
            WasmAllocateJSArrayDescriptor,
            V<Number>,
            V<Object>,
        >>::call_builtin(
            self,
            builtin::WasmAllocateJSArray,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            array_length,
            context,
        ))
    }

    #[inline]
    pub unsafe fn heap_number_to_float64(&self, input: V<HeapNumber>) -> V<Float64>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableLoadExternalPointer
                + ReduceIfReachableShift<Word, V<Word>>
                + ReduceIfReachableConstant<usize>
                + ReduceIfReachableLoad,
    {
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .load_field::<Float64>(V::from_v_heap_number(input), Ptr::to(&mut AccessBuilder::for_heap_number_value()))
    }

    /// Jumps to `done` with the Smi value equal to `input` if `input` is in i31
    /// range, otherwise falls through.
    #[inline]
    pub unsafe fn canonicalize_heap_number(&self, input: V<HeapNumber>, done: Ptr<Label<LabelBase<false, Object>>>)
    where
        Label<LabelBase_2<false>>: Construct<Assembler>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableLoadExternalPointer
                + ReduceIfReachableShift<Word, V<Word>>
                + ReduceIfReachableConstant<usize>
                + ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, V<Float64>>
                + ReduceIfReachableConstant<boxed_float::Float64>
                + ReduceIfReachableComparison<V<Float64>, FloatRepresentation>
                + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, V<Word32>>
                + ControlFlowHelperBindIf<Assembler>
                + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
                + ReduceIfReachableShift<Word32, V<Word32>>
                + ReduceIfReachableTaggedBitcast
                + ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>
                + ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>
                + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>>
                + ReduceIfReachableLoad,
        LabelBase_2<false>: GotoIfNotWithAssembler<Assembler> + GotoIfWithAssemblerTuple<Assembler> + Bind_2<Assembler>,
        LabelBase<false, Object>: Goto<Assembler, Object>,
    {
        rt::object!(
            Label<LabelBase_2<false>>,
            not_i31 = <Label<LabelBase_2<false>> as Construct<Assembler>>::construct(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .load_heap_number_value(input);
        // Check if value is integral.
        let int_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .truncate_float64_to_int32_overflow_undefined_2(ConstOrV::from_v(float_value));
        let is_integral = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .float64_equal(
            ConstOrV::from_v(float_value),
            ConstOrV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .change_int32_to_float64(ConstOrV::from_v(int_value)),
            ),
        );
        goto_if_not!(
            self,
            ConditionWithHint::new(is_integral, BranchHint::None),
            not_i31,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        );
        // Check if value is -0.
        {
            let mut state = rt::room::<
                ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>,
            >();
            if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindIf<Assembler>>::control_flow_helper_bind_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).word32_equal(<ConstOrV<Word32, u32>>::from_v(int_value), <ConstOrV<Word32, u32>>::new(0)), BranchHint::None), state.p()) {
                let is_minus_zero = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).int32_less_than(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).float64_extract_high_word32(ConstOrV::from_v(float_value))), <ConstOrV<Word32, u32>>::new(0));
                goto_if!(self, ConditionWithHint::new(is_minus_zero, BranchHint::None), not_i31, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).control_flow_helper_goto::<Object, TupleV<V<Object>>>(done, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, Smi>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).tag_smi(<ConstOrV<Word32, u32>>::from_v(int_value)))));
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
            }
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>>::control_flow_helper_end_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
        }
        // Check i31 range.
        goto_if_not!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .int32_less_than_or_equal(
                    <ConstOrV<Word32, u32>>::new(INT31_MIN_VALUE as u32),
                    ConstOrV::from_v(int_value)
                ),
                BranchHint::None
            ),
            not_i31,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        );
        goto_if_not!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .int32_less_than_or_equal(
                    ConstOrV::from_v(int_value),
                    <ConstOrV<Word32, u32>>::new(INT31_MAX_VALUE as u32)
                ),
                BranchHint::None
            ),
            not_i31,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        );
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .control_flow_helper_goto::<Object, TupleV<V<Object>>>(
            done,
            Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, Smi>(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .tag_smi(<ConstOrV<Word32, u32>>::from_v(int_value)),
            )),
        );
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .control_flow_helper_bind_label(not_i31, SourceLocation::current_if_debug())
        .parts();
    }

    /// If the object is shared, jumps to `done` with `input`, otherwise falls back
    /// to `fallback`.
    #[inline]
    pub unsafe fn ensure_object_sharedness(
        &self,
        input: V<HeapObject>,
        done: Ptr<Label<LabelBase<false, Object>>>,
        fallback: Ptr<Label<LabelBase_2<false>>>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, V<Word64>>
                + ReduceIfReachableTaggedBitcast
                + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
                + ReduceIfReachableConstant<usize>
                + ReduceIfReachableWordBinop<Word64, V<Word64>>
                + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
                + ReduceIfReachableLoad,
        LabelBase<false, Object>: GotoIfWithAssembler<Assembler, Object> + Goto<Assembler, Object>,
        LabelBase_2<false>: GotoIfWithAssemblerTuple<Assembler>,
    {
        // Bail out for read-only objects.
        let lower32 = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .truncate_word_ptr_to_word32(ConstOrV::from_v(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .bitcast_tagged_to_word_ptr(V::from_v_heap_object(input)),
        ));
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .control_flow_helper_goto_if::<Object, TupleV<V<Object>>>(
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .uint32_less_than(
                    ConstOrV::from_v(lower32),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterface<
                                ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>,
                            >
                        )
                        .word32_constant(CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as u32),
                    ),
                ),
                BranchHint::None,
            ),
            done,
            Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(input)),
        );
        // Bail out for already-shared objects.
        let flags = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .load_page_flags(input);
        let page_flags = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .word_ptr_bitwise_and(
            ConstOrV::from_v(flags),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(MemoryChunk::IN_SHARED_HEAP.to_mask_type()),
        );
        // If it isn't shared yet, use the runtime function.
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .word_ptr_equal(
                    ConstOrV::<Word64, usize, optional_2<usize>>::from_v(page_flags),
                    ConstOrV::<Word64, usize, optional_2<usize>>::new(0)
                ),
                BranchHint::False
            ),
            fallback,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        );
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .control_flow_helper_goto::<Object, TupleV<V<Object>>>(
            done,
            Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(input)),
        );
    }

    #[inline]
    pub unsafe fn unwrap_custom_map(&self, wrapper: V<Object>) -> V<WasmCustomMap>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableLoad,
    {
        let custom_map = V::<WasmCustomMap>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .load(
                wrapper.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMapWrapper, wrapped) as i32,
            ),
        );
        custom_map
    }

    /// {input} must already be non-i31.
    #[inline]
    pub unsafe fn build_check_indexed_struct_or_array(
        &self,
        mut input: V<Object>,
        type_: CanonicalValueType,
        done: Ptr<Label<LabelBase<false, Object>>>,
        type_error: Ptr<Label<LabelBase_2<false>>>,
    ) where
        LabelBase_2<false>: GotoIfNotWithAssembler<Assembler> + GotoTuple_2<Assembler>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableComparison<V<Word32>, WordRepresentation>
                + ReduceIfReachableConstant<usize>
                + ReduceIfReachableLoadExternalPointer
                + ReduceIfReachableShift<Word, V<Word>>
                + LoadRoot<WeakFixedArray, { RootIndex::WasmCanonicalRtts as u16 }>
                + ReduceIfReachableTaggedBitcast
                + ReduceIfReachableWordBinop<Word64, V<Word64>>
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + ReduceIfReachableShift<Word32, V<Word32>>
                + ReduceIfReachableLoad,
        LabelBase<false, Object>: GotoIfWithAssembler<Assembler, Object>,
    {
        let type_canonicalizer = get_type_canonicalizer();
        let is_descriptor =
            V8_FLAGS.wasm_merged_descriptors.to_value() && type_canonicalizer.is_descriptor(type_.ref_index());
        if is_descriptor {
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>,
                        >
                    )
                    .has_instance_type(
                        input,
                        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                        SharedFlag::new(false)
                    ),
                    BranchHint::None
                ),
                type_error,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            );
            input = V::<Object>::from_v_wasm_custom_map(self.unwrap_custom_map(input));
        }
        let object_map = self.load_map(input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts = <AssemblerOpInterface<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>,
        > as LoadRoot<WeakFixedArray, { RootIndex::WasmCanonicalRtts as u16 }>>::load_root(
            &rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            ),
        );
        let cached_map = V::<Object>::cast(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .load_field::<Any>(
                V::<Object>::from_v_weak_fixed_array(canonical_rtts),
                Ptr::to(&mut AccessBuilder::for_weak_fixed_array_slot(type_.ref_index().index as i32)),
            ),
        );
        let supertype_rtt = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .bitcast_word_ptr_to_tagged::<Map>(ConstOrV::from_v(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .word_ptr_bitwise_and(
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>,
                        >
                    )
                    .bitcast_tagged_to_word_ptr(cached_map),
                ),
                ConstOrV::<Word64, usize, optional_2<usize>>::new(!WEAK_HEAP_OBJECT_MASK),
            ),
        ));
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .control_flow_helper_goto_if::<Object, TupleV<V<Object>>>(
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .tagged_equal(V::from_v_map(object_map), V::from_v_map(supertype_rtt)),
                BranchHint::None,
            ),
            done,
            Ptr::to(&mut TupleV::from_value(input)),
        );
        if type_.is_exact() {
            goto_3!(
                self,
                type_error,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            );
            return;
        }
        if !is_descriptor {
            let instance_type = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .load_instance_type_field(object_map);
            let expected_instance_type: InstanceType = match type_.ref_type_kind() {
                RefTypeKind::Struct => instance_types::WASM_STRUCT_TYPE,
                RefTypeKind::Array => instance_types::WASM_ARRAY_TYPE,
                RefTypeKind::Cont | RefTypeKind::Function | RefTypeKind::Other => unreachable!(),
            };
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>,
                        >
                    )
                    .word32_equal(
                        ConstOrV::from_v(instance_type),
                        <ConstOrV<Word32, u32>>::new(expected_instance_type as u32)
                    ),
                    BranchHint::None
                ),
                type_error,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            );
        }
        let rtt_depth = type_canonicalizer.get_subtyping_depth_slow(type_.ref_index());
        let type_info = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .load_wasm_type_info(object_map);
        if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
            let supertypes_length = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .untag_smi(V::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .load(
                    type_info.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_signed(),
                    offset_of!(WasmTypeInfo, supertypes_length) as i32,
                ),
            ));
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>,
                        >
                    )
                    .uint32_less_than(
                        <ConstOrV<Word32, u32>>::new(rtt_depth as u32),
                        ConstOrV::from_v(supertypes_length)
                    ),
                    BranchHint::None
                ),
                type_error,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            );
        }
        let maybe_match = V::<Object>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .load(
                type_info.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTypeInfo::SUPERTYPES_OFFSET + TAGGED_SIZE * rtt_depth as i32,
            ),
        );
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .control_flow_helper_goto_if::<Object, TupleV<V<Object>>>(
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .tagged_equal(V::from_v_object(maybe_match), V::from_v_map(supertype_rtt)),
                BranchHint::None,
            ),
            done,
            Ptr::to(&mut TupleV::from_value(input)),
        );
        goto_3!(
            self,
            type_error,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        );
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float32<T: Copy>(
        &self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Float32>
    where
        ScopedVar<Float32, Assembler>: rt::Destroy,
        VariableReducer<T>: SetVariable,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableConstant<boxed_float::Float32>
                + ControlFlowHelperBindIf<Assembler>
                + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
                + ReduceIfReachableConstant<usize>
                + ReduceIfReachableWordBinop<Word32, V<Word32>>
                + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, V<Word32>>
                + ReduceIfReachableShift<Word32, V<Word32>>
                + ReduceIfReachableTaggedBitcast
                + ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>
                + ControlFlowHelperBindElse<Assembler>
                + ReduceIfReachableLoadExternalPointer
                + ReduceIfReachableShift<Word, V<Word>>
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + LoadRoot<Map, { RootIndex::HeapNumberMap as u16 }>
                + DeoptimizeIfNot
                + ReduceIfReachableChange<Float64, FloatRepresentation, FloatRepresentation, V<Float64>>
                + ReduceIfReachableConstant<boxed_float::Float64>
                + ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>
                + ReduceIfReachableLoad,
        Self: CallBuiltinNumber<Object, Context, WasmTaggedToFloat64Descriptor, V<Object>, V<Context>>,
    {
        check_eq!(
            self.is_inlining_into_js,
            caller_frame_state.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float32, Assembler>, result = ScopedVar::<Float32, Assembler>::construct::<WasmWrapperTSGraphBuilder<Assembler>, ConstOrV<Float32, f32>, T, T, List1AssemblerOpInterface>(self.p(), <ConstOrV<Float32, f32>>::from_v(V::<Float32>::invalid())));
        {
            let mut state = rt::room::<
                ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>,
            >();
            if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindIf<Assembler>>::control_flow_helper_bind_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).is_smi(value), BranchHint::None), state.p()) {
                // TODO(dlehmann,wasm-runtime): If `change_int32_to_float32(x)` is exactly
                // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                // could `TruncateFloat64ToFloat32(build_change_tagged_to_float64(x))` and
                // get rid of this separate function, but I am not 100% sure whether that
                // is a valid optimization so we conservatively keep it.
                result.assign::<ConstOrV<Float32, f32>, T, List1AssemblerOpInterface>(<ConstOrV<Float32, f32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).change_int32_to_float32(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).untag_smi(V::cast(value))))));
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
            }
            if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindElse<Assembler>>::control_flow_helper_bind_else(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p()) {
                // A a shared wasm object could flow here, but we don't need to mark it as
                // shared for TSAN purposes, because we already did so when it flowed into
                // JS.
                let map = self.load_map(value);
                // TODO(thibaudm): Handle map packing.
                let is_heap_number = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).is_heap_number_map_2(V::from_v_map(map));
                if caller_frame_state.valid() {
                    // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                    // are not Smi or HeapNumber to avoid calling conversion builtins
                    // that may throw (crbug.com/498709150).
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as DeoptimizeIfNot>::deoptimize_if_not(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, Ptr::to(&mut FeedbackSource::new()));
                    result.assign::<ConstOrV<Float32, f32>, T, List1AssemblerOpInterface>(<ConstOrV<Float32, f32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).truncate_float64_to_float32(ConstOrV::from_v(self.heap_number_to_float64(V::cast(value))))));
                } else {
                    let mut state = rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>>();
                    if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindIf<Assembler>>::control_flow_helper_bind_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), ConditionWithHint::new(is_heap_number, BranchHint::True), state.p()) {
                        result.assign::<ConstOrV<Float32, f32>, T, List1AssemblerOpInterface>(<ConstOrV<Float32, f32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).truncate_float64_to_float32(ConstOrV::from_v(self.heap_number_to_float64(V::cast(value))))));
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
                    }
                    if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindElse<Assembler>>::control_flow_helper_bind_else(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p()) {
                        result.assign::<ConstOrV<Float32, f32>, T, List1AssemblerOpInterface>(<ConstOrV<Float32, f32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).truncate_float64_to_float32(ConstOrV::from_op_index(<Self as CallBuiltinNumber<Object, Context, WasmTaggedToFloat64Descriptor, V<Object>, V<Context>>>::call_builtin(self, builtin::WasmTaggedToFloat64, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), value, context)))));
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
                    }
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>>::control_flow_helper_end_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
                }
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
            }
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>>::control_flow_helper_end_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
        }
        result.to_v::<T>()
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float64<T: Copy>(
        &self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Float64>
    where
        ScopedVar<Float64, Assembler>: rt::Destroy,
        VariableReducer<T>: SetVariable,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableConstant<boxed_float::Float64>
                + ControlFlowHelperBindIf<Assembler>
                + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
                + ReduceIfReachableConstant<usize>
                + ReduceIfReachableWordBinop<Word32, V<Word32>>
                + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, V<Word32>>
                + ReduceIfReachableShift<Word32, V<Word32>>
                + ReduceIfReachableTaggedBitcast
                + ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>
                + ControlFlowHelperBindElse<Assembler>
                + ReduceIfReachableLoadExternalPointer
                + ReduceIfReachableShift<Word, V<Word>>
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + LoadRoot<Map, { RootIndex::HeapNumberMap as u16 }>
                + DeoptimizeIfNot
                + ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>
                + ReduceIfReachableLoad,
        Self: CallBuiltinNumber<Object, Context, WasmTaggedToFloat64Descriptor, V<Object>, V<Context>>,
    {
        check_eq!(
            self.is_inlining_into_js,
            caller_frame_state.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float64, Assembler>, result = ScopedVar::<Float64, Assembler>::construct::<WasmWrapperTSGraphBuilder<Assembler>, ConstOrV<Float64, f64>, T, T, List1AssemblerOpInterface>(self.p(), <ConstOrV<Float64, f64>>::from_v(V::<Float64>::invalid())));
        {
            let mut state = rt::room::<
                ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>,
            >();
            if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindIf<Assembler>>::control_flow_helper_bind_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).is_smi(value), BranchHint::None), state.p()) {
                result.assign::<ConstOrV<Float64, f64>, T, List1AssemblerOpInterface>(<ConstOrV<Float64, f64>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).change_int32_to_float64(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).untag_smi(V::cast(value))))));
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
            }
            if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindElse<Assembler>>::control_flow_helper_bind_else(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p()) {
                // A a shared wasm object could flow here, but we don't need to mark it as
                // shared for TSAN purposes, because we already did so when it flowed into
                // JS.
                let map = self.load_map(value);
                // TODO(thibaudm): Handle map packing.
                let is_heap_number = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).is_heap_number_map_2(V::from_v_map(map));
                if caller_frame_state.valid() {
                    // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                    // are not Smi or HeapNumber to avoid calling conversion builtins
                    // that may throw (crbug.com/498709150).
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as DeoptimizeIfNot>::deoptimize_if_not(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, Ptr::to(&mut FeedbackSource::new()));
                    result.assign::<ConstOrV<Float64, f64>, T, List1AssemblerOpInterface>(<ConstOrV<Float64, f64>>::from_v(self.heap_number_to_float64(V::cast(value))));
                } else {
                    let mut state = rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>>();
                    if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindIf<Assembler>>::control_flow_helper_bind_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), ConditionWithHint::new(is_heap_number, BranchHint::True), state.p()) {
                        result.assign::<ConstOrV<Float64, f64>, T, List1AssemblerOpInterface>(<ConstOrV<Float64, f64>>::from_v(self.heap_number_to_float64(V::cast(value))));
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
                    }
                    if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindElse<Assembler>>::control_flow_helper_bind_else(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p()) {
                        result.assign::<ConstOrV<Float64, f64>, T, List1AssemblerOpInterface>(<ConstOrV<Float64, f64>>::from_op_index(<Self as CallBuiltinNumber<Object, Context, WasmTaggedToFloat64Descriptor, V<Object>, V<Context>>>::call_builtin(self, builtin::WasmTaggedToFloat64, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), value, context)));
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
                    }
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>>::control_flow_helper_end_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
                }
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
            }
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>>::control_flow_helper_end_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
        }
        result.to_v::<T>()
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_int32<T: Copy>(
        &self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Word32>
    where
        ScopedVar<Word32, Assembler>: rt::Destroy,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableTruncateJsPrimitiveToWord32OrDeopt
                + ReduceIfReachableConstant<usize>
                + ControlFlowHelperBindIf<Assembler>
                + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
                + ReduceIfReachableWordBinop<Word32, V<Word32>>
                + ReduceIfReachableShift<Word32, V<Word32>>
                + ReduceIfReachableTaggedBitcast
                + ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>
                + ControlFlowHelperBindElse<Assembler>
                + ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>,
        VariableReducer<T>: SetVariable,
        Self: CallBuiltinNumber<Object, Context, WasmTaggedNonSmiToInt32Descriptor, V<Object>, V<Context>>,
    {
        check_eq!(
            self.is_inlining_into_js,
            caller_frame_state.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        if self.is_inlining_into_js {
            // When inlining into JS, emit a "high-level" JS conversion to allow
            // further optimizations. These are lowered in the MachineLoweringPhase
            // in the JS pipeline.
            // Also, this makes sure we eagerly deopt for values that are not Smi or
            // HeapNumber to avoid calling conversion builtins that may throw
            // (crbug.com/498709150).
            return rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .truncate_js_primitive_to_word32_or_deopt(
                V::cast(value),
                caller_frame_state.value(),
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                FeedbackSource::new(),
            );
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        rt::object!(ScopedVar<Word32, Assembler>, result = ScopedVar::<Word32, Assembler>::construct::<WasmWrapperTSGraphBuilder<Assembler>, ConstOrV<Word32, u32>, T, T, List1AssemblerOpInterface>(self.p(), <ConstOrV<Word32, u32>>::from_v(V::<Word32>::invalid())));
        {
            let mut state = rt::room::<
                ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>,
            >();
            if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindIf<Assembler>>::control_flow_helper_bind_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).is_smi(value), BranchHint::True), state.p()) {
                result.assign::<ConstOrV<Word32, u32>, T, List1AssemblerOpInterface>(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).untag_smi(V::cast(value))));
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
            }
            if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindElse<Assembler>>::control_flow_helper_bind_else(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p()) {
                result.assign::<ConstOrV<Word32, u32>, T, List1AssemblerOpInterface>(<ConstOrV<Word32, u32>>::from_op_index(<Self as CallBuiltinNumber<Object, Context, WasmTaggedNonSmiToInt32Descriptor, V<Object>, V<Context>>>::call_builtin(self, builtin::WasmTaggedNonSmiToInt32, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), value, context)));
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
            }
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>>::control_flow_helper_end_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
        }
        result.to_v::<T>()
    }

    #[inline]
    pub unsafe fn get_bigint_to_i64_call_descriptor(&self, needs_frame_state: bool) -> Ptr<CallDescriptor> {
        get_wasm_engine().call_descriptors().get_bigint_to_i64_descriptor(needs_frame_state)
    }

    #[inline]
    pub unsafe fn load_map(&self, object: V<Object>) -> V<Map>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableLoadExternalPointer
                + ReduceIfReachableShift<Word, V<Word>>
                + ReduceIfReachableConstant<usize>
                + ReduceIfReachableLoad,
    {
        // TODO(thibaudm): Handle map packing.
        let map_word = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .load_map_field(object, SharedFlag::new(false));
        map_word
    }

    #[inline]
    pub unsafe fn load_shared_function_info(&self, js_function: V<Object>) -> V<SharedFunctionInfo>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableLoadExternalPointer
                + ReduceIfReachableShift<Word, V<Word>>
                + ReduceIfReachableConstant<usize>
                + ReduceIfReachableLoad,
    {
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .load_field::<SharedFunctionInfo>(
            js_function,
            Ptr::to(&mut AccessBuilder::for_js_function_shared_function_info()),
        )
    }

    pub unsafe fn build_change_int32_to_number<T: Copy>(&self, value: V<Word32>) -> V<Number>
    where
        ScopedVar<Number, Assembler>: rt::Destroy,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            ReduceIfReachableConvertUntaggedToJsPrimitive
                + ReduceIfReachableOverflowCheckedBinop<Word32, V<Word32>>
                + ReduceIfReachableConstant<usize>
                + ControlFlowHelperBindIfNot<Assembler, List1AssemblerOpInterface>
                + ReduceIfReachableTaggedBitcast
                + ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>
                + ControlFlowHelperBindElse<Assembler>
                + ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>
                + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>>
                + ReduceIfReachableProjection,
        VariableReducer<T>: SetVariable,
        Self: CallBuiltin,
    {
        // When inlining into JS, emit a "high-level" JS conversion to allow
        // further optimizations. These are lowered in the MachineLoweringPhase
        // in the JS pipeline.
        if self.is_inlining_into_js {
            return rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .convert_int32_to_number(value);
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        // DCHECK(smi_values_are31_bits());
        // Double value to test if value can be a Smi, and if so, to convert it.
        let add = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .int32_add_check_overflow(ConstOrV::from_v(value), ConstOrV::from_v(value));
        let ovf = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
        )
        .projection::<1, Word32Pair, 32>(add);
        rt::object!(ScopedVar<Number, Assembler>, result = ScopedVar::<Number, Assembler>::construct::<WasmWrapperTSGraphBuilder<Assembler>, V<Number>, T, T, List1AssemblerOpInterface>(self.p(), V::<Number>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room::<
                ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>,
            >();
            if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindIfNot<Assembler, List1AssemblerOpInterface>>::control_flow_helper_bind_if_not(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), ConditionWithHint::new(ovf, BranchHint::False), state.p()) {
                // If it didn't overflow, the result is {2 * value} as pointer-sized
                // value.
                result.assign::<V<Number>, T, List1AssemblerOpInterface>(V::<Number>::from_v_smi(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).bitcast_word32_to_smi(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>).projection::<0, Word32Pair, 32>(add))));
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
            }
            if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperBindElse<Assembler>>::control_flow_helper_bind_else(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p()) {
                // Otherwise, call builtin, to convert to a HeapNumber.
                result.assign::<V<Number>, T, List1AssemblerOpInterface>(V::<Number>::from_op_index(<Self as CallBuiltin>::call_builtin(self, builtin::WasmInt32ToHeapNumber, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), value)));
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperFinishIfBlock<Assembler, List1AssemblerOpInterface>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
            }
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>> as ControlFlowHelperEndIf<Assembler, List1AssemblerOpInterface>>::control_flow_helper_end_if(&rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>), state.p());
        }
        result.to_v::<T>()
    }

    pub unsafe fn convert_wasm_results_to_js(&self, returns: Vector<OpIndex>, js_context: V<Context>) -> V<Object>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>:
            LoadRoot<Undefined, { RootIndex::UndefinedValue as u16 }>
                + ReduceIfReachableConstant<TaggedSmi>
                + ReduceIfReachableLoad
                + ReduceIfReachableStore,
        Self: ToJs + CallBuiltinNumber<Number, Object, WasmAllocateJSArrayDescriptor, V<Number>, V<Object>>,
    {
        if self.sig.return_count() == 0 {
            V::<Object>::from_v_undefined(<AssemblerOpInterface<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>,
            > as LoadRoot<Undefined, { RootIndex::UndefinedValue as u16 }>>::load_root(
                &rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                ),
            ))
        } else if self.sig.return_count() == 1 {
            <Self as ToJs>::to_js(self, *returns.index(0), self.sig.get_return(0), js_context)
        } else {
            // We currently cannot inline Wasm functions with multi-return.
            // DCHECK(!is_inlining_into_js);
            let return_count = self.sig.return_count() as i32;
            let size = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
            )
            .smi_constant(Smi::from_int(return_count));
            let jsval = V::<Object>::from_v_js_array(
                self.build_call_allocate_js_array(V::from_v_smi(size), V::from_v_context(js_context)),
            );
            let fixed_array = V::<FixedArray>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .load(
                    jsval.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(JSObject, elements) as i32,
                ),
            );
            for i in 0..return_count {
                let value = <Self as ToJs>::to_js(
                    self,
                    *returns.index(i as usize),
                    self.sig.get_return(i as usize),
                    js_context,
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1AssemblerOpInterface>>>>
                )
                .store_fixed_array_element_i32(
                    fixed_array,
                    i,
                    value,
                    WriteBarrierKind::FullWriteBarrier,
                    false,
                );
            }
            jsval
        }
    }
}

impl WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn call_builtin<Descriptor: Copy, T: Copy, U: Copy>(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<T>,
        args_2: V<U>,
    ) -> OpIndex
    where
        Descriptor: New,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.asm().graph_zone(),
            Ptr::to(&mut <Descriptor as New>::new()).cast(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let call_target = self.get_target_for_builtin_call(name);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .call(
                V::from_v_word64_word_with_bits(call_target),
                initializer_list::of(&[args.base, args_2.base]),
                ts_call_descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base
    }

    #[inline]
    pub unsafe fn call_builtin_operator_property<Descriptor: Copy>(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: OpIndex,
    ) -> OpIndex
    where
        Descriptor: New_2,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.asm().graph_zone(),
            Ptr::to(&mut <Descriptor as New_2>::new()).cast(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let call_target = self.get_target_for_builtin_call(name);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .call(
                V::from_v_word64_word_with_bits(call_target),
                initializer_list::of(&[args]),
                ts_call_descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base
    }

    #[inline]
    pub unsafe fn call_builtin_graph_visitor(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<Word32>,
    ) -> OpIndex {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.asm().graph_zone(),
            Ptr::to(&mut WasmInt32ToHeapNumberDescriptor::new()).cast(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let call_target = self.get_target_for_builtin_call(name);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .call(
                V::from_v_word64_word_with_bits(call_target),
                initializer_list::of(&[args.base]),
                ts_call_descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base
    }

    /// Checks that the object is shared or not according to `type`. If not, jumps
    /// to `type_error`. Assumes the object cannot be allocated in read-only space.
    #[inline]
    pub unsafe fn check_wasm_object_sharedness(
        &self,
        input: V<HeapObject>,
        type_: CanonicalValueType,
        type_error: Ptr<Label<LabelBase_2<false>>>,
    ) {
        if V8_FLAGS.wasm_shared.to_value() {
            let flags = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .load_page_flags(input);
            let page_flags = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .word_ptr_bitwise_and(
                    ConstOrV::from_v(flags),
                    ConstOrV::<Word64, usize, optional_2<usize>>::new(MemoryChunk::IN_SHARED_HEAP.to_mask_type()),
                );
            if *type_.is_shared().to_ref() {
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .word_ptr_equal(
                                ConstOrV::from_v(page_flags),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(0)
                            ),
                        BranchHint::None
                    ),
                    type_error,
                    AssemblerOpInterfaceWasmInJSInliningReducer
                );
            } else {
                goto_if_not!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .word_ptr_equal(
                                ConstOrV::from_v(page_flags),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(0)
                            ),
                        BranchHint::None
                    ),
                    type_error,
                    AssemblerOpInterfaceWasmInJSInliningReducer
                );
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !self.asm().data().isolate().is_null() {}
        }
    }

    #[inline]
    pub unsafe fn build_change_bigint_to_int64(
        &self,
        input: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OpIndex {
        check_eq!(
            self.is_inlining_into_js,
            caller_frame_state.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that are
        // not BigInt to avoid calling ToBigInt, which could trigger user JS via
        // valueOf/Symbol.toPrimitive (same rationale as for i32/f32/f64).
        // Once the eager check passes, the BigIntToI64 builtin cannot throw:
        // ToBigInt short-circuits for BigInt inputs, and BigIntToRawBytes does
        // modular truncation (ToBigInt64) which never fails.
        // (crbug.com/498709150, crbug.com/504030766).
        if caller_frame_state.valid() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .deoptimize_if_not_deoptimize_reason(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .object_is_bigint(input),
                    caller_frame_state.value(),
                    DeoptimizeReason::NotABigInt,
                    Ptr::to(&mut FeedbackSource::new()),
                );
        }
        let target: OpIndex = if is64() {
            self.get_target_for_builtin_call(builtin::BigIntToI64).base
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            self.get_target_for_builtin_call(builtin::BigIntToI32Pair).base
        };
        // When inlining (caller_frame_state valid), the eager deopt above
        // guarantees the input is a BigInt, so the builtin cannot throw.
        // No frame state or lazy deopt needed for the call.
        // When not inlining, no frame state is available either.
        let call_descriptor = self.get_bigint_to_i64_call_descriptor(/* needs_frame_state= */ false);
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            if caller_frame_state.valid() { CanThrow::new(false) } else { CanThrow::new(true) },
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .call_lazy_frame_state::<AnyOrNone>(
                V::from_op_index(target),
                OptionalV::new(),
                vector_of_2(call_args.p()).to_vector(),
                ts_call_descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base
    }

    /// Converts a JS value to the appropriate Wasm value.
    /// If {caller_frame_state} is valid (i.e., when inlining JS-to-Wasm wrappers):
    /// - For i32/f32/f64: Eager deopt guard ensures the value is Smi or
    ///   HeapNumber, making the conversion trivially inlineable without calling
    ///   any builtin. (crbug.com/493307329)
    /// - For BigInt->i64: Eager deopt guard ensures the value is a BigInt,
    ///   preventing ToBigInt from running user JS (valueOf). Once the guard
    ///   passes, the BigIntToI64 builtin cannot throw (ToBigInt short-circuits
    ///   for BigInt inputs, and the conversion is modular truncation).
    ///   (crbug.com/498709150)
    #[inline]
    pub unsafe fn from_js(
        &self,
        input: V<Object>,
        context: V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex {
        if type_.is_numeric() {
            match type_.numeric_kind() {
                numeric_kind::I32 => {
                    return OptionalOpIndex::from_op_index(
                        self.build_change_tagged_to_int32::<WasmInJSInliningReducer>(
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::I64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::from_op_index(self.build_change_bigint_to_int64(
                        input,
                        context,
                        caller_frame_state,
                    ));
                }
                numeric_kind::F32 => {
                    return OptionalOpIndex::from_op_index(
                        self.build_change_tagged_to_float32::<WasmInJSInliningReducer>(
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::F64 => {
                    return OptionalOpIndex::from_op_index(
                        self.build_change_tagged_to_float64::<WasmInJSInliningReducer>(
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        // When inlining JS-to-Wasm wrappers, can_inline_js_to_wasm_call() only
        // allows nullable, non-shared externref, so none of the paths below
        // that call runtime functions (which can throw) are reachable.
        // If can_inline_js_to_wasm_call() is ever extended to allow more reference
        // types, the throwing paths would need a frame state to support
        // lazy deopt on throw.
        // DCHECK_IMPLIES(caller_frame_state.valid(), type == wasm::WASM_EXTERN_REF);
        if WASM_EXTERN_REF.eq_canonical_value_type(type_) {
            return OptionalOpIndex::from_op_index(input.base);
        }
        let mut want_extern = false;
        let mut want_any = false;
        let mut want_eq = false;
        let mut want_i31 = false;
        let mut want_struct = false;
        let mut want_array = false;
        let mut want_string = false;
        let mut want_none = false;
        let mut want_func = false;
        if type_.is_abstract_ref() {
            match type_.generic_kind() {
                generic_kind::EXTERN => {
                    want_extern = true;
                }
                generic_kind::STRING => {
                    want_string = true;
                }
                generic_kind::STRUCT => {
                    want_struct = true;
                }
                generic_kind::ARRAY => {
                    want_array = true;
                }
                generic_kind::I31 => {
                    want_i31 = true;
                }
                generic_kind::EQ => {
                    want_eq = true;
                }
                generic_kind::ANY => {
                    want_any = true;
                }
                generic_kind::NO_EXTERN | generic_kind::NO_FUNC | generic_kind::NONE => {
                    want_none = true;
                }
                generic_kind::FUNC => {
                    want_func = true;
                }
                generic_kind::VOID
                | generic_kind::TOP
                | generic_kind::BOTTOM
                | generic_kind::EXTERN_STRING
                | generic_kind::EXN
                | generic_kind::NO_EXN
                | generic_kind::NO_CONT
                | generic_kind::CONT
                | generic_kind::WAITQUEUE
                | generic_kind::NO_WAITQUEUE
                | generic_kind::STRING_VIEW_WTF8
                | generic_kind::STRING_VIEW_WTF16
                | generic_kind::STRING_VIEW_ITER => {
                    // If this is reached, then is_js_compatible_signature() is too
                    // permissive.
                    unreachable!();
                }
                _ => {}
            }
        }
        // Make sure ValueType fits in a Smi, for Runtime::WasmJSToWasmObject.
        // TODO(548685083): Add fast paths for function/continuation types?
        // TODO(manoskouk, jkummerow): Also implement descriptor support.
        if want_func
            || (type_.has_index()
                && ((!matches!(type_.ref_type_kind(), RefTypeKind::Struct)
                    && !matches!(type_.ref_type_kind(), RefTypeKind::Array))
                    || get_type_canonicalizer().has_descriptor(type_.ref_index())))
        {
            let mut t = rt::room!([OpIndex; 2]);
            *t.p().cast::<OpIndex>().m() = input.base;
            *t.p().cast::<OpIndex>().add(1).m() =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .smi_constant(Smi::from_int(type_.raw_bit_field() as i32))
                    .base;
            let inputs = initializer_list::<OpIndex>::of(t.p().raw());
            return OptionalOpIndex::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .wasm_call_runtime(
                        self.asm().phase_zone(),
                        FunctionId::WasmJSToWasmObject,
                        inputs,
                        context,
                        CanThrow::new(true),
                    ),
            );
        }
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct_assembler_ptr_4(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            type_error = Label::<LabelBase_2<false>>::construct_assembler_ptr(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            runtime = Label::<LabelBase_2<false>>::construct_assembler_ptr(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            process_smi = Label::<LabelBase_2<false>>::construct_assembler_ptr(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            process_heap_number = Label::<LabelBase_2<false>>::construct_assembler_ptr(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            unwrap_custom_map = Label::<LabelBase_2<false>>::construct_assembler_ptr(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            check_sharedness = Label::<LabelBase<false, HeapObject>>::construct_assembler_ptr_4(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .is_smi(input),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                if want_extern {
                    goto!(self, done, input, AssemblerOpInterfaceWasmInJSInliningReducer);
                } else if want_any || want_eq || want_i31 {
                    goto!(self, done, input, AssemblerOpInterfaceWasmInJSInliningReducer);
                } else {
                    goto_3!(self, type_error, AssemblerOpInterfaceWasmInJSInliningReducer);
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_end_if(state.p());
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.is_nullable() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_goto_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .tagged_equal(
                                V::from_v_object(input),
                                V::from_v_null(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmInJSInliningReducer
                                    )
                                    .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                                ),
                            ),
                        BranchHint::None,
                    ),
                    done,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value(if type_.use_wasm_null() {
                        V::<Object>::from_v_wasm_null(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                .load_root::<{ RootIndex::WasmNull as u16 }, WasmNull>(),
                        )
                    } else {
                        input
                    })),
                );
        } else if want_any || want_extern {
            goto_if!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .tagged_equal(
                            V::<MaybeObject>::from_v_object(input),
                            V::<MaybeObject>::from_v_null(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .load_root::<{ RootIndex::NullValue as u16 }, Null>()
                            )
                        ),
                    BranchHint::False
                ),
                type_error,
                AssemblerOpInterfaceWasmInJSInliningReducer
            );
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            goto_3!(self, type_error, AssemblerOpInterfaceWasmInJSInliningReducer);
        } else if want_extern {
            goto!(self, check_sharedness, V::<HeapObject>::cast(input), AssemblerOpInterfaceWasmInJSInliningReducer);
        } else if type_.has_index() {
            self.build_check_indexed_struct_or_array(input, type_, done, type_error);
        } else {
            let map = self.load_map(input);
            let instance_type = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .load_instance_type_field(map);
            if want_string {
                let is_str = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .uint32_less_than(
                        ConstOrV::from_v(instance_type),
                        <ConstOrV<Word32, u32>>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                    );
                goto_if_3!(
                    self,
                    ConditionWithHint::new(is_str, BranchHint::True),
                    done,
                    input,
                    AssemblerOpInterfaceWasmInJSInliningReducer
                );
            }
            if want_struct || want_eq {
                goto_if_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .word32_equal(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(instance_types::WASM_STRUCT_TYPE as u32)
                            ),
                        BranchHint::None
                    ),
                    check_sharedness,
                    V::<HeapObject>::cast(input),
                    AssemblerOpInterfaceWasmInJSInliningReducer
                );
            }
            if want_array || want_eq {
                goto_if_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .word32_equal(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(instance_types::WASM_ARRAY_TYPE as u32)
                            ),
                        BranchHint::None
                    ),
                    check_sharedness,
                    V::<HeapObject>::cast(input),
                    AssemblerOpInterfaceWasmInJSInliningReducer
                );
            }
            if want_any || want_eq || want_i31 {
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .word32_equal(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(instance_types::HEAP_NUMBER_TYPE as u32)
                            ),
                        BranchHint::None
                    ),
                    process_heap_number,
                    AssemblerOpInterfaceWasmInJSInliningReducer
                );
            }
            if V8_FLAGS.wasm_merged_descriptors.to_value() && (want_any || want_eq || want_struct) {
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .word32_equal(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32)
                            ),
                        BranchHint::None
                    ),
                    unwrap_custom_map,
                    AssemblerOpInterfaceWasmInJSInliningReducer
                );
            }
            if want_any {
                goto!(
                    self,
                    check_sharedness,
                    V::<HeapObject>::cast(input),
                    AssemblerOpInterfaceWasmInJSInliningReducer
                );
            } else {
                goto_3!(self, type_error, AssemblerOpInterfaceWasmInJSInliningReducer);
            }
        }
        let is_bound_698 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .control_flow_helper_bind_label(process_heap_number, SourceLocation::current_if_debug())
            .parts()
            .0;
        if is_bound_698 {
            self.canonicalize_heap_number(V::cast(input), done);
            if want_any {
                goto!(
                    self,
                    check_sharedness,
                    V::<HeapObject>::cast(input),
                    AssemblerOpInterfaceWasmInJSInliningReducer
                );
            } else {
                goto_3!(self, type_error, AssemblerOpInterfaceWasmInJSInliningReducer);
            }
        }
        let is_bound_707 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .control_flow_helper_bind_label(unwrap_custom_map, SourceLocation::current_if_debug())
            .parts()
            .0;
        if is_bound_707 {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_goto(
                    check_sharedness,
                    Ptr::to(&mut TupleV::<V<HeapObject>>::from_value_2::<_, WasmCustomMap>(
                        self.unwrap_custom_map(input),
                    )),
                );
        }
        let (is_bound_711, heap_obj) =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_bind(check_sharedness, SourceLocation::current_if_debug())
                .parts();
        if is_bound_711 {
            if want_any || want_extern {
                if V8_FLAGS.wasm_shared.to_value() && *type_.is_shared().to_ref() {
                    self.ensure_object_sharedness(heap_obj, done, runtime);
                } else {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .control_flow_helper_goto(
                            done,
                            Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(heap_obj)),
                        );
                }
            } else {
                self.check_wasm_object_sharedness(heap_obj, type_, type_error);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(heap_obj)),
                    );
            }
        }
        let is_bound_724 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .control_flow_helper_bind_label(runtime, SourceLocation::current_if_debug())
            .parts()
            .0;
        if is_bound_724 {
            let mut t_2 = rt::room!([OpIndex; 2]);
            *t_2.p().cast::<OpIndex>().m() = input.base;
            *t_2.p().cast::<OpIndex>().add(1).m() =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .smi_constant(Smi::from_int(type_.raw_bit_field() as i32))
                    .base;
            let inputs = initializer_list::<OpIndex>::of(t_2.p().raw());
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_goto(
                    done,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .wasm_call_runtime(
                                self.asm().phase_zone(),
                                FunctionId::WasmJSToWasmObject,
                                inputs,
                                context,
                                CanThrow::new(true),
                            ),
                    )),
                );
        }
        let is_bound_733 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .control_flow_helper_bind_label(type_error, SourceLocation::current_if_debug())
            .parts()
            .0;
        if is_bound_733 {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer).wasm_call_runtime(
                self.asm().phase_zone(),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                context,
                CanThrow::new(true),
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer).unreachable();
        }
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        OptionalOpIndex::from_op_index(result.base)
    }

    pub unsafe fn build_to_js_function_ref(&self, ret_: V<WasmFuncRef>, context: V<Context>) -> V<Object> {
        let internal = self.load_internal_function_from_func_ref::<List1AssemblerOpInterface>(
            ret_,
            LoadOpKind::tagged_base().immutable(),
        );
        let maybe_external = V::<Object>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer).load(
                internal.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmInternalFunction, external) as i32,
            ),
        );
        rt::object!(ScopedVar<Object, AssemblerWasmInJSInliningReducer>, result = ScopedVar::<Object, AssemblerWasmInJSInliningReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>, V<Object>, WasmInJSInliningReducer, WasmInJSInliningReducer, List1AssemblerOpInterface>(self.p(), V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .tagged_equal(
                                V::<MaybeObject>::from_v_object(maybe_external),
                                V::<MaybeObject>::from_v_undefined(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmInJSInliningReducer
                                    )
                                    .load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>(),
                                ),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<V<Object>, WasmInJSInliningReducer, List1AssemblerOpInterface>(
                    V::<Object>::from_op_index(
                        self.call_builtin::<WasmInternalFunctionCreateExternalDescriptor, _, _>(
                            builtin::WasmInternalFunctionCreateExternal,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            internal,
                            context,
                        ),
                    ),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_bind_else(state.p())
            {
                result.assign::<V<Object>, WasmInJSInliningReducer, List1AssemblerOpInterface>(maybe_external);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_end_if(state.p());
        }
        result.to_v::<WasmInJSInliningReducer>()
    }

    pub unsafe fn to_js(&self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> {
        if type_.is_numeric() {
            match type_.numeric_kind() {
                numeric_kind::I32 => {
                    return V::from_v_number(
                        self.build_change_int32_to_number::<WasmInJSInliningReducer>(V::from_op_index(ret_)),
                    );
                }
                numeric_kind::I64 => {
                    return V::from_v_bigint(
                        self.build_change_int64_to_bigint(V::from_op_index(ret_), StubCallMode::CallBuiltinPointer),
                    );
                }
                numeric_kind::F32 => {
                    return V::from_op_index(self.call_builtin_operator_property::<WasmFloat32ToNumberDescriptor>(
                        builtin::WasmFloat32ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::F64 => {
                    return V::from_op_index(self.call_builtin_operator_property::<WasmFloat64ToTaggedDescriptor>(
                        builtin::WasmFloat64ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        if matches!(type_.ref_type_kind(), RefTypeKind::Function) {
            // Function reference. Extract the external function.
            if type_.is_nullable() {
                rt::object!(ScopedVar<Object, AssemblerWasmInJSInliningReducer>, result = ScopedVar::<Object, AssemblerWasmInJSInliningReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>, V<Object>, WasmInJSInliningReducer, WasmInJSInliningReducer, List1AssemblerOpInterface>(self.p(), V::<Object>::from_op_index(OpIndex::invalid())));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .tagged_equal(
                                        V::<MaybeObject>::from_op_index(ret_),
                                        V::<MaybeObject>::from_v_wasm_null(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceWasmInJSInliningReducer
                                            )
                                            .load_root::<{ RootIndex::WasmNull as u16 }, WasmNull>(),
                                        ),
                                    ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        result.assign::<V<Object>, WasmInJSInliningReducer, List1AssemblerOpInterface>(
                            V::<Object>::from_v_null(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                    .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                            ),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        result.assign::<V<Object>, WasmInJSInliningReducer, List1AssemblerOpInterface>(
                            self.build_to_js_function_ref(V::cast_op_index(ret_), context),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .control_flow_helper_end_if(state.p());
                }
                return result.to_v::<WasmInJSInliningReducer>();
            } else {
                // Non-nullable funcref.
                return self.build_to_js_function_ref(V::cast_op_index(ret_), context);
            }
        }
        // Always null.
        if type_.is_none_type() {
            return V::from_v_null(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
            );
        }
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct_assembler_ptr_4(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            runtime = Label::<LabelBase_2<false>>::construct_assembler_ptr(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let is_abs = type_.is_abstract_ref();
        let is_any = is_abs && type_.generic_kind() == generic_kind::ANY;
        let is_eq = is_abs && type_.generic_kind() == generic_kind::EQ;
        let is_i31 = is_abs && type_.generic_kind() == generic_kind::I31;
        let is_struct = is_abs && type_.generic_kind() == generic_kind::STRUCT;
        let is_extern = is_abs && type_.generic_kind() == generic_kind::EXTERN;
        let can_be_smi = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string = is_subtype_of(type_, WASM_SHARED_EXTERN_REF.to_canonical_value_type())
            || (*type_.is_shared().to_ref() && is_any);
        let must_be_descriptor = type_.has_index() && get_type_canonicalizer().is_descriptor(type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_goto_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .is_smi(V::from_op_index(ret_)),
                        BranchHint::None,
                    ),
                    done,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_)),
                );
        }
        if type_.is_nullable() && type_.use_wasm_null() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_goto_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .tagged_equal(
                                V::from_op_index(ret_),
                                V::from_v_wasm_null(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmInJSInliningReducer
                                    )
                                    .load_root::<{ RootIndex::WasmNull as u16 }, WasmNull>(),
                                ),
                            ),
                        BranchHint::None,
                    ),
                    done,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, Null>(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                    )),
                );
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .load_instance_type_field(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .load_map_field(V::from_op_index(ret_), SharedFlag::new(false)),
            );
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .uint32_less_than(
                    ConstOrV::from_v(instance_type),
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .word32_constant_i32(instance_types::FIRST_NONSTRING_TYPE as i32),
                    ),
                );
            goto_if!(
                self,
                ConditionWithHint::new(is_string, BranchHint::None),
                runtime,
                AssemblerOpInterfaceWasmInJSInliningReducer
            );
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if V8_FLAGS.wasm_merged_descriptors.to_value() && can_be_descriptor {
            if !must_be_descriptor {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .control_flow_helper_goto_if_not(
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                .word32_equal(
                                    ConstOrV::from_v(instance_type),
                                    <ConstOrV<Word32, u32>>::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32),
                                ),
                            BranchHint::None,
                        ),
                        done,
                        Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_)),
                    );
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V::<HeapObject>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer).load(
                    ret_,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(WasmCustomMap, js_wrapper) as i32,
                ),
            );
            // The wrapper is lazily created on first use.
            let no_wrapper = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .tagged_equal(
                    V::from_v_heap_object(maybe_wrapper),
                    V::from_v_null(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                            .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                    ),
                );
            goto_if!(
                self,
                ConditionWithHint::new(no_wrapper, BranchHint::False),
                runtime,
                AssemblerOpInterfaceWasmInJSInliningReducer
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_goto(
                    done,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(maybe_wrapper)),
                );
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                .control_flow_helper_goto(done, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_)));
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .control_flow_helper_bind_label(runtime, SourceLocation::current_if_debug())
            .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .control_flow_helper_goto(
                done,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .wasm_call_runtime(
                            self.asm().phase_zone(),
                            FunctionId::WasmWasmToJSObject,
                            initializer_list::of(&[ret_]),
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                                .no_context_constant(),
                            CanThrow::new(true),
                        ),
                )),
            );
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    pub unsafe fn build_call_wasm_from_wrapper(
        &self,
        zone: Ptr<Zone>,
        sig: Ptr<CanonicalSig>,
        callee: V<Word32>,
        args: Vector<OpIndex>,
        returns: Vector<OpIndex>,
        frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) {
        let needs_frame_state = frame_state.valid();
        // If we have a current_catch_block() there is a catch handler, the reduction
        // was triggered from AssembleOutputGraphCheckException, and we don't need to
        // lazy-deoptimize. Otherwise we use the LazyDeoptOnThrow value from the call
        // descriptor of the Call we are inlining.
        // DCHECK_IMPLIES(lazy_deopt_on_throw, !__ current_catch_block());
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor::<CanonicalValueType>(
                self.asm().graph_zone(),
                sig.cast(),
                WasmCallKind::WasmIndirectFunction,
                needs_frame_state,
            ),
            CanThrow::new(true),
            lazy_deopt_on_throw,
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let call = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
            .call_lazy_frame_state::<AnyOrNone>(
                V::from_v_word32_word_with_bits(callee),
                frame_state,
                vector_of(args).to_vector(),
                descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base;
        if sig.return_count() == 1 {
            *returns.index(0).m() = call;
        } else if sig.return_count() > 1 {
            let mut i: u32 = 0;
            while (i as usize) < sig.return_count() {
                let type_ = sig.get_return(i as usize);
                *returns.index(i as usize).m() =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .projection_any(V::from_op_index(call), i as u16, self.representation_for(type_.base))
                        .base;
                i = i.wrapping_add(1);
            }
        }
    }

    /// Overload for the inlined JS-to-Wasm wrapper.
    /// Returns the result of the Wasm function converted to a JS value.
    pub unsafe fn build_js_to_wasm_wrapper_with_inlined_internal_function(
        &self,
        inlined_internal_function: Handle_2<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: Vector<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // DCHECK_NOT_NULL(__ data()->isolate());
        // All parameters are set if and only if we are inlining the wrapper.
        // DCHECK_EQ(is_inlining_into_js, !inlined_internal_function.is_null());
        // DCHECK_EQ(is_inlining_into_js, js_context.valid());
        // DCHECK_EQ(is_inlining_into_js, lazy_frame_state.valid());
        // DCHECK_IMPLIES(!is_inlining_into_js, arguments.empty());
        // DCHECK_IMPLIES(!is_inlining_into_js, !lazy_deopt_on_throw);
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count = self.sig.parameter_count() as i32;
        check_eq!(
            (self.is_inlining_into_js && wasm_param_count > 0),
            caller_frame_state.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        self.asm().bind(self.asm().new_block());
        let mut js_closure = V::<JSFunction>::from_op_index(OpIndex::invalid());
        rt::object!(SmallVector<OpIndex, 16>, params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_param_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let param_offset: i32 = 1; // Skip the JS receiver.
        if self.is_inlining_into_js {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
            check_ge_2!(
                arguments.size(),
                wasm_param_count.wrapping_add(param_offset),
                c"arguments.size() >= wasm_param_count + param_offset"
            );
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *params.index_mut(i as usize).m() = *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .parameter_register_representation(
                        Linkage::JS_CALL_CLOSURE_PARAM_INDEX,
                        RegisterRepresentation::tagged(),
                        Ptr::null(),
                    ),
            );
            js_context = V::<Context>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .parameter_register_representation(
                        Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)),
                        RegisterRepresentation::tagged(),
                        Ptr::null(),
                    ),
            );
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *params.index_mut(i as usize).m() =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                        .parameter_register_representation(
                            i + param_offset,
                            RegisterRepresentation::tagged(),
                            Ptr::null(),
                        );
            }
        }
        if !is_js_compatible_signature(self.sig) {
            // Throw a type_error. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer).wasm_call_runtime(
                self.asm().phase_zone(),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                js_context,
                CanThrow::new(true),
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer).unreachable();
            return V::from_op_index(OpIndex::invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !self.is_inlining_into_js {
            // DCHECK(js_closure.valid());
            let sfi = self.load_shared_function_info(V::from_v_js_function(js_closure));
            let function_data = V::<WasmFunctionData>::cast(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .load_trusted_pointer(
                        V::from_v_shared_function_info(sfi),
                        LoadOpKind::tagged_base().immutable(),
                        CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                        offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                    ),
            );
            internal = OptionalV::from_v(V::<WasmInternalFunction>::cast(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .load_protected_pointer_field(
                        V::<Object>::from_v_wasm_function_data(function_data),
                        LoadOpKind::tagged_base().immutable(),
                        offset_of!(WasmFunctionData, protected_internal) as i32,
                    ),
            ));
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(args_count as usize, rt::zeroed!(allocator<OpIndex>)));
        for i in 0..wasm_param_count {
            let arg = self.from_js(
                V::from_op_index(*params.index_mut(i as usize)),
                js_context,
                self.sig.get_param(i as usize),
                caller_frame_state,
            );
            if !arg.has_value() {
                // DCHECK(__ generating_unreachable_operations());
                return V::from_op_index(OpIndex::invalid());
            }
            *args.index_mut((i + 1) as usize).m() = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(self.sig.return_count(), rt::zeroed!(allocator<OpIndex>)));
        let mut inlining_result = WasmBodyInliningResult::new();
        if self.inlined_function_data.base.has_value_2() {
            check_3!(V8_FLAGS.wasm_in_js_inlining_body, c"v8_flags.wasm_in_js_inlining_body");
            *args.index_mut(0).m() =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmInJSInliningReducer)
                    .wasm_instance_data()
                    .base;
            inlining_result = rt::base_after!(self.asm(), AssemblerData, WasmInJSInliningReducer).try_inline_wasm_body(
                self.inlined_function_data.value_mut_2(),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(args).to_vector(),
                lazy_deopt_on_throw,
            );
            // If the body inlining traps unconditionally (e.g., due to an
            // unreachable) no need to produce/convert a result.
            if self.asm().generating_unreachable_operations() {
                // DCHECK(inlining_result.success);
                return V::from_op_index(OpIndex::invalid());
            } else if inlining_result.result.valid() {
                // DCHECK(inlining_result.success);
                // DCHECK_EQ(returns.size(), 1);
                *returns.index_mut(0).m() = inlining_result.result.value().base;
            }
        }
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            // DCHECK_EQ(is_inlining_into_js, !internal.has_value());
            let pair { first: target, second: implicit_arg } = if self.is_inlining_into_js {
                self.build_function_target_and_implicit_arg_direct_handle(DirectHandle::from_handle(
                    inlined_internal_function,
                ))
            } else {
                self.build_function_target_and_implicit_arg::<List1AssemblerOpInterface>(internal.value())
            };
            *args.index_mut(0).m() = implicit_arg.base;
            self.build_call_wasm_from_wrapper(
                self.asm().phase_zone(),
                self.sig,
                target,
                vector_of::<_, _, SmallVector<OpIndex, 16>>(args),
                vector_of::<_, _, SmallVector<OpIndex, 1>>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v_object(
            self.convert_wasm_results_to_js(vector_of::<_, _, SmallVector<OpIndex, 1>>(returns), js_context),
        )
    }
}

impl WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> {
    #[inline]
    pub unsafe fn call_builtin_context(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: OpIndex,
        args_2: V<Smi>,
        args_3: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.asm().graph_zone(),
            Ptr::to(&mut IterableToFixedArrayForWasmDescriptor::new()).cast(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let call_target = self.get_target_for_builtin_call(name);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call(
            V::from_v_word64_word_with_bits(call_target),
            initializer_list::of(&[args, args_2.base, args_3.base]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn call_builtin_select_lowering_reducer(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<Word32>,
    ) -> OpIndex {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.asm().graph_zone(),
            Ptr::to(&mut WasmInt32ToHeapNumberDescriptor::new()).cast(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let call_target = self.get_target_for_builtin_call(name);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call(
            V::from_v_word64_word_with_bits(call_target),
            initializer_list::of(&[args.base]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn check_wasm_object_sharedness(
        &self,
        input: V<HeapObject>,
        type_: CanonicalValueType,
        type_error: Ptr<Label<LabelBase_2<false>>>,
    ) {
        if V8_FLAGS.wasm_shared.to_value() {
            let flags = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load_page_flags(input);
            let page_flags = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .word_ptr_bitwise_and(
                ConstOrV::from_v(flags),
                ConstOrV::<Word64, usize, optional_2<usize>>::new(MemoryChunk::IN_SHARED_HEAP.to_mask_type()),
            );
            if *type_.is_shared().to_ref() {
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .word_ptr_equal(
                            ConstOrV::from_v(page_flags),
                            ConstOrV::<Word64, usize, optional_2<usize>>::new(0)
                        ),
                        BranchHint::None
                    ),
                    type_error,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                );
            } else {
                goto_if_not!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .word_ptr_equal(
                            ConstOrV::from_v(page_flags),
                            ConstOrV::<Word64, usize, optional_2<usize>>::new(0)
                        ),
                        BranchHint::None
                    ),
                    type_error,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                );
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !self.asm().data().isolate().is_null() {}
        }
    }

    #[inline]
    pub unsafe fn build_change_bigint_to_int64(
        &self,
        input: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OpIndex {
        check_eq!(
            self.is_inlining_into_js,
            caller_frame_state.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that are
        // not BigInt to avoid calling ToBigInt, which could trigger user JS via
        // valueOf/Symbol.toPrimitive (same rationale as for i32/f32/f64).
        // Once the eager check passes, the BigIntToI64 builtin cannot throw:
        // ToBigInt short-circuits for BigInt inputs, and BigIntToRawBytes does
        // modular truncation (ToBigInt64) which never fails.
        // (crbug.com/498709150, crbug.com/504030766).
        if caller_frame_state.valid() {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .object_is_bigint(input),
                caller_frame_state.value(),
                DeoptimizeReason::NotABigInt,
                Ptr::to(&mut FeedbackSource::new()),
            );
        }
        let target: OpIndex = if is64() {
            self.get_target_for_builtin_call(builtin::BigIntToI64).base
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            self.get_target_for_builtin_call(builtin::BigIntToI32Pair).base
        };
        // When inlining (caller_frame_state valid), the eager deopt above
        // guarantees the input is a BigInt, so the builtin cannot throw.
        // No frame state or lazy deopt needed for the call.
        // When not inlining, no frame state is available either.
        let call_descriptor = self.get_bigint_to_i64_call_descriptor(/* needs_frame_state= */ false);
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            if caller_frame_state.valid() { CanThrow::new(false) } else { CanThrow::new(true) },
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call_lazy_frame_state::<AnyOrNone>(
            V::from_op_index(target),
            OptionalV::new(),
            vector_of_2(call_args.p()).to_vector(),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn from_js(
        &self,
        input: V<Object>,
        context: V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex {
        if type_.is_numeric() {
            match type_.numeric_kind() {
                numeric_kind::I32 => {
                    return OptionalOpIndex::from_op_index(
                        self.build_change_tagged_to_int32::<EmitProjectionReducer<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        >>(input, context, caller_frame_state)
                            .base,
                    );
                }
                numeric_kind::I64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::from_op_index(self.build_change_bigint_to_int64(
                        input,
                        context,
                        caller_frame_state,
                    ));
                }
                numeric_kind::F32 => {
                    return OptionalOpIndex::from_op_index(
                        self.build_change_tagged_to_float32::<EmitProjectionReducer<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        >>(input, context, caller_frame_state)
                            .base,
                    );
                }
                numeric_kind::F64 => {
                    return OptionalOpIndex::from_op_index(
                        self.build_change_tagged_to_float64::<EmitProjectionReducer<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        >>(input, context, caller_frame_state)
                            .base,
                    );
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        // When inlining JS-to-Wasm wrappers, can_inline_js_to_wasm_call() only
        // allows nullable, non-shared externref, so none of the paths below
        // that call runtime functions (which can throw) are reachable.
        // If can_inline_js_to_wasm_call() is ever extended to allow more reference
        // types, the throwing paths would need a frame state to support
        // lazy deopt on throw.
        // DCHECK_IMPLIES(caller_frame_state.valid(), type == wasm::WASM_EXTERN_REF);
        if WASM_EXTERN_REF.eq_canonical_value_type(type_) {
            return OptionalOpIndex::from_op_index(input.base);
        }
        let mut want_extern = false;
        let mut want_any = false;
        let mut want_eq = false;
        let mut want_i31 = false;
        let mut want_struct = false;
        let mut want_array = false;
        let mut want_string = false;
        let mut want_none = false;
        let mut want_func = false;
        if type_.is_abstract_ref() {
            match type_.generic_kind() {
                generic_kind::EXTERN => {
                    want_extern = true;
                }
                generic_kind::STRING => {
                    want_string = true;
                }
                generic_kind::STRUCT => {
                    want_struct = true;
                }
                generic_kind::ARRAY => {
                    want_array = true;
                }
                generic_kind::I31 => {
                    want_i31 = true;
                }
                generic_kind::EQ => {
                    want_eq = true;
                }
                generic_kind::ANY => {
                    want_any = true;
                }
                generic_kind::NO_EXTERN | generic_kind::NO_FUNC | generic_kind::NONE => {
                    want_none = true;
                }
                generic_kind::FUNC => {
                    want_func = true;
                }
                generic_kind::VOID
                | generic_kind::TOP
                | generic_kind::BOTTOM
                | generic_kind::EXTERN_STRING
                | generic_kind::EXN
                | generic_kind::NO_EXN
                | generic_kind::NO_CONT
                | generic_kind::CONT
                | generic_kind::WAITQUEUE
                | generic_kind::NO_WAITQUEUE
                | generic_kind::STRING_VIEW_WTF8
                | generic_kind::STRING_VIEW_WTF16
                | generic_kind::STRING_VIEW_ITER => {
                    // If this is reached, then is_js_compatible_signature() is too
                    // permissive.
                    unreachable!();
                }
                _ => {}
            }
        }
        // Make sure ValueType fits in a Smi, for Runtime::WasmJSToWasmObject.
        // TODO(548685083): Add fast paths for function/continuation types?
        // TODO(manoskouk, jkummerow): Also implement descriptor support.
        if want_func
            || (type_.has_index()
                && ((!matches!(type_.ref_type_kind(), RefTypeKind::Struct)
                    && !matches!(type_.ref_type_kind(), RefTypeKind::Array))
                    || get_type_canonicalizer().has_descriptor(type_.ref_index())))
        {
            let mut t = rt::room!([OpIndex; 2]);
            *t.p().cast::<OpIndex>().m() = input.base;
            *t.p().cast::<OpIndex>().add(1).m() = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .smi_constant(Smi::from_int(type_.raw_bit_field() as i32))
            .base;
            let inputs = initializer_list::<OpIndex>::of(t.p().raw());
            return OptionalOpIndex::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .wasm_call_runtime(
                    self.asm().phase_zone(),
                    FunctionId::WasmJSToWasmObject,
                    inputs,
                    context,
                    CanThrow::new(true),
                ),
            );
        }
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct_assembler_ptr_5(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            type_error = Label::<LabelBase_2<false>>::construct_assembler_ptr_4(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            runtime = Label::<LabelBase_2<false>>::construct_assembler_ptr_4(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            process_smi = Label::<LabelBase_2<false>>::construct_assembler_ptr_4(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            process_heap_number = Label::<LabelBase_2<false>>::construct_assembler_ptr_4(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            unwrap_custom_map = Label::<LabelBase_2<false>>::construct_assembler_ptr_4(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            check_sharedness = Label::<LabelBase<false, HeapObject>>::construct_assembler_ptr_5(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .is_smi(input),
                    BranchHint::None,
                ),
                state.p(),
            ) {
                if want_extern {
                    goto!(self, done, input, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer);
                } else if want_any || want_eq || want_i31 {
                    goto!(self, done, input, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer);
                } else {
                    goto_3!(self, type_error, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer);
                }
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.is_nullable() {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .tagged_equal(
                        V::from_v_object(input),
                        V::from_v_null(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                        ),
                    ),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleV::<V<Object>>::from_value(if type_.use_wasm_null() {
                    V::<Object>::from_v_wasm_null(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .load_root::<{ RootIndex::WasmNull as u16 }, WasmNull>(),
                    )
                } else {
                    input
                })),
            );
        } else if want_any || want_extern {
            goto_if!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .tagged_equal(
                        V::<MaybeObject>::from_v_object(input),
                        V::<MaybeObject>::from_v_null(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .load_root::<{ RootIndex::NullValue as u16 }, Null>()
                        )
                    ),
                    BranchHint::False
                ),
                type_error,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            );
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            goto_3!(self, type_error, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer);
        } else if want_extern {
            goto!(
                self,
                check_sharedness,
                V::<HeapObject>::cast(input),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            );
        } else if type_.has_index() {
            self.build_check_indexed_struct_or_array(input, type_, done, type_error);
        } else {
            let map = self.load_map(input);
            let instance_type = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load_instance_type_field(map);
            if want_string {
                let is_str = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .uint32_less_than(
                    ConstOrV::from_v(instance_type),
                    <ConstOrV<Word32, u32>>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                goto_if_3!(
                    self,
                    ConditionWithHint::new(is_str, BranchHint::True),
                    done,
                    input,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                );
            }
            if want_struct || want_eq {
                goto_if_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(instance_type),
                            <ConstOrV<Word32, u32>>::new(instance_types::WASM_STRUCT_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    check_sharedness,
                    V::<HeapObject>::cast(input),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                );
            }
            if want_array || want_eq {
                goto_if_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(instance_type),
                            <ConstOrV<Word32, u32>>::new(instance_types::WASM_ARRAY_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    check_sharedness,
                    V::<HeapObject>::cast(input),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                );
            }
            if want_any || want_eq || want_i31 {
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(instance_type),
                            <ConstOrV<Word32, u32>>::new(instance_types::HEAP_NUMBER_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    process_heap_number,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                );
            }
            if V8_FLAGS.wasm_merged_descriptors.to_value() && (want_any || want_eq || want_struct) {
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(instance_type),
                            <ConstOrV<Word32, u32>>::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    unwrap_custom_map,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                );
            }
            if want_any {
                goto!(
                    self,
                    check_sharedness,
                    V::<HeapObject>::cast(input),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                );
            } else {
                goto_3!(self, type_error, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer);
            }
        }
        let is_bound_698 = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind_label(process_heap_number, SourceLocation::current_if_debug())
        .parts()
        .0;
        if is_bound_698 {
            self.canonicalize_heap_number(V::cast(input), done);
            if want_any {
                goto!(
                    self,
                    check_sharedness,
                    V::<HeapObject>::cast(input),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                );
            } else {
                goto_3!(self, type_error, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer);
            }
        }
        let is_bound_707 = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind_label(unwrap_custom_map, SourceLocation::current_if_debug())
        .parts()
        .0;
        if is_bound_707 {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_goto(
                check_sharedness,
                Ptr::to(&mut TupleV::<V<HeapObject>>::from_value_2::<_, WasmCustomMap>(self.unwrap_custom_map(input))),
            );
        }
        let (is_bound_711, heap_obj) = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind(check_sharedness, SourceLocation::current_if_debug())
        .parts();
        if is_bound_711 {
            if want_any || want_extern {
                if V8_FLAGS.wasm_shared.to_value() && *type_.is_shared().to_ref() {
                    self.ensure_object_sharedness(heap_obj, done, runtime);
                } else {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(heap_obj)),
                    );
                }
            } else {
                self.check_wasm_object_sharedness(heap_obj, type_, type_error);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_goto(
                    done,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(heap_obj)),
                );
            }
        }
        let is_bound_724 = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind_label(runtime, SourceLocation::current_if_debug())
        .parts()
        .0;
        if is_bound_724 {
            let mut t_2 = rt::room!([OpIndex; 2]);
            *t_2.p().cast::<OpIndex>().m() = input.base;
            *t_2.p().cast::<OpIndex>().add(1).m() = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .smi_constant(Smi::from_int(type_.raw_bit_field() as i32))
            .base;
            let inputs = initializer_list::<OpIndex>::of(t_2.p().raw());
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_goto(
                done,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .wasm_call_runtime(
                        self.asm().phase_zone(),
                        FunctionId::WasmJSToWasmObject,
                        inputs,
                        context,
                        CanThrow::new(true),
                    ),
                )),
            );
        }
        let is_bound_733 = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind_label(type_error, SourceLocation::current_if_debug())
        .parts()
        .0;
        if is_bound_733 {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .wasm_call_runtime(
                self.asm().phase_zone(),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                context,
                CanThrow::new(true),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .unreachable();
        }
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        OptionalOpIndex::from_op_index(result.base)
    }

    #[inline]
    pub unsafe fn add_argument_nodes(
        &self,
        args: Vector<OpIndex>,
        mut pos: i32,
        wasm_params: Ptr<SmallVector<OpIndex, 16>>,
        sig: Ptr<CanonicalSig>,
        context: V<Context>,
    ) -> i32 {
        // Convert wasm numbers to JS values.
        let mut i: usize = 0;
        while i < wasm_params.size() {
            *args.index(pos as usize).m() = self.to_js(*wasm_params.index_mut(i), sig.get_param(i), context).base;
            pos = pos.wrapping_add(1);
            i += 1;
        }
        pos
    }

    #[inline]
    pub unsafe fn build_receiver_node(
        &self,
        callable_node: V<JSFunction>,
        callee_context: V<Context>,
        undefined_node: V<Undefined>,
    ) -> V<Object> {
        // Check function strict bit.
        let shared_function_info = self.load_shared_function_info(V::from_v_js_function(callable_node));
        let flags = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load(
            shared_function_info.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            offset_of!(SharedFunctionInfo, flags) as i32,
        );
        let strict_check = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .word32_bitwise_and(
            ConstOrV::from_op_index(flags),
            ConstOrV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .word32_constant(<BitField<bool, 5, 1>>::MASK_BOOL | <BitField<bool, 6, 1>>::MASK_BOOL),
            ),
        )
        .base;
        // Load global receiver if sloppy else use undefined.
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, strict_d = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(self.p(), V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new_op_index(strict_check, BranchHint::None), state.p())
            {
                strict_d.assign::<V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(V::<Object>::from_v_undefined(undefined_node));
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                let context_map = self.load_map(V::from_v_context(callee_context));
                let callee_native_context = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load_field::<NativeContext>(
                    V::from_v_map(context_map),
                    Ptr::to(&mut AccessBuilder::for_map_native_context()),
                );
                strict_d.assign::<V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer).load_field::<Object>(V::from_v_native_context(callee_native_context), Ptr::to(&mut AccessBuilder::for_context_slot_known_pointer(ContextField::GLOBAL_PROXY_INDEX as usize))));
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        strict_d.to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>()
    }

    #[inline]
    pub unsafe fn load_context_from_js_function(&self, js_function: V<JSFunction>) -> V<Context> {
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_field::<Context>(
            V::from_v_js_function(js_function),
            Ptr::to(&mut AccessBuilder::for_js_function_context()),
        )
    }

    #[inline]
    pub unsafe fn build_suspend(
        &self,
        value: V<Object>,
        import_data: V<Object>,
        suspender: V<Object>,
        old_sp: Ptr<V<Word64>>,
        old_limit: V<Word64>,
    ) -> V<Object> {
        // If value is a promise, suspend to the js-to-wasm prompt, and resume later
        // with the promise's resolved value.
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(self.p(), value));
        rt::object!(ScopedVar<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, old_sp_var = ScopedVar::<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, ConstOrV<Word64, usize, optional_2<usize>>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(self.p(), ConstOrV::<Word64, usize, optional_2<usize>>::from_v(*old_sp)));
        let native_context = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load(
            import_data.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmImportData, native_context) as i32,
        );
        let promise_ctor = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_fixed_array_element(V::from_op_index(native_context), ContextField::PROMISE_FUNCTION_INDEX as i32)
        .base;
        let promise_resolve = self.get_builtin_pointer_target::<List1AssemblerOpInterface>(builtin::PromiseResolve);
        let resolve_call_desc = get_builtin_call_descriptor(builtin::PromiseResolve, self.asm().graph_zone());
        rt::object!(SmallVector<OpIndex, 16>, resolve_args = <SmallVector<OpIndex, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(initializer_list::of(&[promise_ctor, value.base, native_context]), rt::zeroed!(allocator<OpIndex>)));
        let promise = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call_lazy_frame_state::<AnyOrNone>(
            V::from_op_index(promise_resolve),
            OptionalV::from_index_op_index(OpIndex::invalid()),
            vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(resolve_args).to_vector(),
            resolve_call_desc,
            OpEffects::new().can_call_anything(),
        )
        .base;
        let on_fulfilled = V::<Object>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load(
                suspender.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmSuspenderObject, resume) as i32,
            ),
        );
        let on_rejected = V::<Object>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load(
                suspender.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmSuspenderObject, reject) as i32,
            ),
        );
        let promise_then = self.get_builtin_pointer_target::<List1AssemblerOpInterface>(builtin::PerformPromiseThen);
        let then_call_desc = get_builtin_call_descriptor(builtin::PerformPromiseThen, self.asm().graph_zone());
        let isolate = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .isolate_field(IsolateFieldId::IsolateAddress),
        );
        let promise_hook_flags = V::<Word32>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load(
                isolate.base,
                Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                MemoryRepresentation::uint32(),
                Isolate::promise_hook_flags_offset(),
            ),
        );
        // LINT.IfChange(PromiseHookFlags)
        let hook_mask =
            <BitField<bool, 1, 1>>::MASK_BOOL | <BitField<bool, 2, 1>>::MASK_BOOL | <BitField<bool, 3, 1>>::MASK_BOOL;
        // LINT.ThenChange(../../codegen/code-stub-assembler.cc:PromiseHookFlags)
        let needs_hook = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .word32_bitwise_and(ConstOrV::from_v(promise_hook_flags), <ConstOrV<Word32, u32>>::new(hook_mask));
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, var_throwaway = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(self.p(), V::<Object>::from_v_undefined(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer).undefined_constant())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new(needs_hook, BranchHint::False), state.p())
            {
                var_throwaway.assign::<V<Object>, EmitProjectionReducer<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                >, List1AssemblerOpInterface>(V::<Object>::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .wasm_call_runtime(
                        self.asm().graph_zone(),
                        FunctionId::WasmSuspended,
                        initializer_list::of(&[promise, suspender.base]),
                        V::from_op_index(native_context),
                        CanThrow::new(true),
                    ),
                ));
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(initializer_list::of(&[promise, on_fulfilled.base, on_rejected.base, var_throwaway.to_op_index::<List1AssemblerOpInterface>(), native_context]), rt::zeroed!(allocator<OpIndex>)));
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call_lazy_frame_state::<AnyOrNone>(
            V::from_op_index(promise_then),
            OptionalV::from_index_op_index(OpIndex::invalid()),
            vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(args).to_vector(),
            then_call_desc,
            OpEffects::new().can_call_anything(),
        );
        let suspend = self.get_target_for_builtin_call(builtin::WasmSuspend).base;
        let suspend_call_descriptor = get_builtin_call_descriptor(builtin::WasmSuspend, self.asm().graph_zone());
        self.build_switch_back_from_central_stack::<List1AssemblerOpInterface>(*old_sp, old_limit);
        let resolved = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call_object(
            V::from_op_index(suspend),
            initializer_list::of(&[suspender.base]),
            suspend_call_descriptor,
            OpEffects::new().can_call_anything(),
        );
        old_sp_var.assign::<ConstOrV<Word64, usize, optional_2<usize>>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(self.build_switch_to_the_central_stack::<List1AssemblerOpInterface>(old_limit)));
        result.assign::<V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(resolved);
        *old_sp.m() = old_sp_var
            .to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>();
        result.to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>()
    }

    #[inline]
    pub unsafe fn build_multi_return_fixed_array_from_iterable(
        &self,
        iterable: OpIndex,
        context: V<Context>,
    ) -> V<FixedArray> {
        let length = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .smi_constant(Smi::from_intptr(self.sig.return_count() as isize));
        V::from_op_index(self.call_builtin_context(
            builtin::IterableToFixedArrayForWasm,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            iterable,
            length,
            context,
        ))
    }

    #[inline]
    pub unsafe fn safe_store(&self, offset: i32, type_: CanonicalValueType, base: OpIndex, mut value: OpIndex) {
        let alignment: i32 = rt::rem(offset, type_.value_kind_full_size());
        let mut rep = MemoryRepresentation::from_machine_representation(type_.machine_representation());
        if rep.is_compressible_tagged() {
            // We are storing tagged value to off-heap location, so we need to store
            // it as a full word otherwise we will not be able to decompress it.
            rep = MemoryRepresentation::uint_ptr();
            value = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .bitcast_tagged_to_word_ptr(V::from_op_index(value))
            .base;
        }
        let store_kind: LoadOpKind = if alignment == 0 || SupportedOperations::is_unaligned_store_supported(rep) {
            LoadOpKind::raw_aligned()
        } else {
            LoadOpKind::raw_unaligned()
        };
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .store(
            base,
            value,
            store_kind,
            rep,
            WriteBarrierKind::NoWriteBarrier,
            offset,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn build_load_call_target_from_exported_function_data(
        &self,
        function_data: V<WasmFunctionData>,
    ) -> V<Word64> {
        // TODO(sroettger): this code should do a signature check, but it's only
        // used for CAPI.
        let internal = V::<WasmInternalFunction>::cast(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load_protected_pointer_field(
                V::<Object>::from_v_wasm_function_data(function_data),
                LoadOpKind::tagged_base().immutable(),
                offset_of!(WasmFunctionData, protected_internal) as i32,
            ),
        );
        let code_pointer = V::<Word32>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load(
                internal.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::uint32(),
                offset_of!(WasmInternalFunction, call_target) as i32,
            ),
        );
        let entry_size_log2: usize = 4;
        V::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load_optional_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .external_constant(ExternalReference::wasm_code_pointer_table()),
                OptionalOpIndex::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .change_uint32_to_uint_ptr(code_pointer)
                    .base,
                ),
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uint_ptr(),
                0,
                entry_size_log2 as u8,
            ),
        )
    }

    #[inline]
    pub unsafe fn safe_load(&self, base: OpIndex, offset: i32, type_: CanonicalValueType) -> OpIndex {
        let alignment: i32 = rt::rem(offset, type_.value_kind_full_size());
        let mut rep = MemoryRepresentation::from_machine_representation(type_.machine_representation());
        if rep.is_compressible_tagged() {
            // We are loading tagged value from off-heap location, so we need to load
            // it as a full word otherwise we will not be able to decompress it.
            rep = MemoryRepresentation::uint_ptr();
        }
        let load_kind: LoadOpKind = if alignment == 0 || SupportedOperations::is_unaligned_load_supported(rep) {
            LoadOpKind::raw_aligned()
        } else {
            LoadOpKind::raw_unaligned()
        };
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load(base, load_kind, rep, offset)
    }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn abort_if_not(&self, condition: V<Word32>, abort_reason: AbortReason) {
        if !FlagValues::DEBUG_CODE.to_value() {
            return;
        }
        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
        if rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind_if_not(ConditionWithHint::new(condition, BranchHint::None), state.p())
        {
            let message_id = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .number_constant_f64(abort_reason as i32 as f64);
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .wasm_call_runtime(
                self.asm().phase_zone(),
                FunctionId::Abort,
                initializer_list::of(&[message_id.base]),
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .no_context_constant(),
                CanThrow::new(true),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_end_if(state.p());
    }

    pub unsafe fn build_to_js_function_ref(&self, ret_: V<WasmFuncRef>, context: V<Context>) -> V<Object> {
        let internal = self.load_internal_function_from_func_ref::<List1AssemblerOpInterface>(
            ret_,
            LoadOpKind::tagged_base().immutable(),
        );
        let maybe_external = V::<Object>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load(
                internal.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmInternalFunction, external) as i32,
            ),
        );
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(self.p(), V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .tagged_equal(
                        V::<MaybeObject>::from_v_object(maybe_external),
                        V::<MaybeObject>::from_v_undefined(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>(),
                        ),
                    ),
                    BranchHint::None,
                ),
                state.p(),
            ) {
                result.assign::<V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(V::<Object>::from_op_index(self.call_builtin_builtin::<WasmInternalFunctionCreateExternalDescriptor, _, _>(builtin::WasmInternalFunctionCreateExternal, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), internal, context)));
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                result.assign::<V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(maybe_external);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        result.to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>()
    }

    pub unsafe fn to_js(&self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> {
        if type_.is_numeric() {
            match type_.numeric_kind() {
                numeric_kind::I32 => {
                    return V::from_v_number(self.build_change_int32_to_number::<EmitProjectionReducer<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    >>(V::from_op_index(ret_)));
                }
                numeric_kind::I64 => {
                    return V::from_v_bigint(
                        self.build_change_int64_to_bigint(V::from_op_index(ret_), StubCallMode::CallBuiltinPointer),
                    );
                }
                numeric_kind::F32 => {
                    return V::from_op_index(self.call_builtin::<WasmFloat32ToNumberDescriptor>(
                        builtin::WasmFloat32ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::F64 => {
                    return V::from_op_index(self.call_builtin::<WasmFloat64ToTaggedDescriptor>(
                        builtin::WasmFloat64ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        if matches!(type_.ref_type_kind(), RefTypeKind::Function) {
            // Function reference. Extract the external function.
            if type_.is_nullable() {
                rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1AssemblerOpInterface>(self.p(), V::<Object>::from_op_index(OpIndex::invalid())));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                    if rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .control_flow_helper_bind_if(
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .tagged_equal(
                                V::<MaybeObject>::from_op_index(ret_),
                                V::<MaybeObject>::from_v_wasm_null(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                                    )
                                    .load_root::<{ RootIndex::WasmNull as u16 }, WasmNull>(),
                                ),
                            ),
                            BranchHint::None,
                        ),
                        state.p(),
                    ) {
                        result.assign::<V<Object>, EmitProjectionReducer<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        >, List1AssemblerOpInterface>(V::<Object>::from_v_null(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                        ));
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .control_flow_helper_bind_else(state.p())
                    {
                        result.assign::<V<Object>, EmitProjectionReducer<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        >, List1AssemblerOpInterface>(
                            self.build_to_js_function_ref(V::cast_op_index(ret_), context)
                        );
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .control_flow_helper_end_if(state.p());
                }
                return result.to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>();
            } else {
                // Non-nullable funcref.
                return self.build_to_js_function_ref(V::cast_op_index(ret_), context);
            }
        }
        // Always null.
        if type_.is_none_type() {
            return V::from_v_null(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
            );
        }
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct_assembler_ptr_5(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            runtime = Label::<LabelBase_2<false>>::construct_assembler_ptr_4(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let is_abs = type_.is_abstract_ref();
        let is_any = is_abs && type_.generic_kind() == generic_kind::ANY;
        let is_eq = is_abs && type_.generic_kind() == generic_kind::EQ;
        let is_i31 = is_abs && type_.generic_kind() == generic_kind::I31;
        let is_struct = is_abs && type_.generic_kind() == generic_kind::STRUCT;
        let is_extern = is_abs && type_.generic_kind() == generic_kind::EXTERN;
        let can_be_smi = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string = is_subtype_of(type_, WASM_SHARED_EXTERN_REF.to_canonical_value_type())
            || (*type_.is_shared().to_ref() && is_any);
        let must_be_descriptor = type_.has_index() && get_type_canonicalizer().is_descriptor(type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .is_smi(V::from_op_index(ret_)),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_)),
            );
        }
        if type_.is_nullable() && type_.use_wasm_null() {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .tagged_equal(
                        V::from_op_index(ret_),
                        V::from_v_wasm_null(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .load_root::<{ RootIndex::WasmNull as u16 }, WasmNull>(),
                        ),
                    ),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, Null>(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                )),
            );
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_instance_type_field(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load_map_field(V::from_op_index(ret_), SharedFlag::new(false)),
        );
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .uint32_less_than(
                ConstOrV::from_v(instance_type),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .word32_constant_i32(instance_types::FIRST_NONSTRING_TYPE as i32),
                ),
            );
            goto_if!(
                self,
                ConditionWithHint::new(is_string, BranchHint::None),
                runtime,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            );
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if V8_FLAGS.wasm_merged_descriptors.to_value() && can_be_descriptor {
            if !must_be_descriptor {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_goto_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(instance_type),
                            <ConstOrV<Word32, u32>>::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_)),
                );
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V::<HeapObject>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load(
                    ret_,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(WasmCustomMap, js_wrapper) as i32,
                ),
            );
            // The wrapper is lazily created on first use.
            let no_wrapper = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .tagged_equal(
                V::from_v_heap_object(maybe_wrapper),
                V::from_v_null(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                ),
            );
            goto_if!(
                self,
                ConditionWithHint::new(no_wrapper, BranchHint::False),
                runtime,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_goto(
                done,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(maybe_wrapper)),
            );
        } else {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_goto(done, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_)));
        }
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind_label(runtime, SourceLocation::current_if_debug())
        .parts();
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_goto(
            done,
            Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, OpIndex>(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .wasm_call_runtime(
                    self.asm().phase_zone(),
                    FunctionId::WasmWasmToJSObject,
                    initializer_list::of(&[ret_]),
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .no_context_constant(),
                    CanThrow::new(true),
                ),
            )),
        );
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }

    pub unsafe fn build_call_wasm_from_wrapper(
        &self,
        zone: Ptr<Zone>,
        sig: Ptr<CanonicalSig>,
        callee: V<Word32>,
        args: Vector<OpIndex>,
        returns: Vector<OpIndex>,
        frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) {
        let needs_frame_state = frame_state.valid();
        // If we have a current_catch_block() there is a catch handler, the reduction
        // was triggered from AssembleOutputGraphCheckException, and we don't need to
        // lazy-deoptimize. Otherwise we use the LazyDeoptOnThrow value from the call
        // descriptor of the Call we are inlining.
        // DCHECK_IMPLIES(lazy_deopt_on_throw, !__ current_catch_block());
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor::<CanonicalValueType>(
                self.asm().graph_zone(),
                sig.cast(),
                WasmCallKind::WasmIndirectFunction,
                needs_frame_state,
            ),
            CanThrow::new(true),
            lazy_deopt_on_throw,
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let call = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call_lazy_frame_state::<AnyOrNone>(
            V::from_v_word32_word_with_bits(callee),
            frame_state,
            vector_of(args).to_vector(),
            descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base;
        if sig.return_count() == 1 {
            *returns.index(0).m() = call;
        } else if sig.return_count() > 1 {
            let mut i: u32 = 0;
            while (i as usize) < sig.return_count() {
                let type_ = sig.get_return(i as usize);
                *returns.index(i as usize).m() = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .projection_any(V::from_op_index(call), i as u16, self.representation_for(type_.base))
                .base;
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn build_js_to_wasm_wrapper_with_inlined_internal_function(
        &self,
        inlined_internal_function: Handle_2<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: Vector<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // DCHECK_NOT_NULL(__ data()->isolate());
        // All parameters are set if and only if we are inlining the wrapper.
        // DCHECK_EQ(is_inlining_into_js, !inlined_internal_function.is_null());
        // DCHECK_EQ(is_inlining_into_js, js_context.valid());
        // DCHECK_EQ(is_inlining_into_js, lazy_frame_state.valid());
        // DCHECK_IMPLIES(!is_inlining_into_js, arguments.empty());
        // DCHECK_IMPLIES(!is_inlining_into_js, !lazy_deopt_on_throw);
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count = self.sig.parameter_count() as i32;
        check_eq!(
            (self.is_inlining_into_js && wasm_param_count > 0),
            caller_frame_state.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        self.asm().bind(self.asm().new_block());
        let mut js_closure = V::<JSFunction>::from_op_index(OpIndex::invalid());
        rt::object!(SmallVector<OpIndex, 16>, params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_param_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let param_offset: i32 = 1; // Skip the JS receiver.
        if self.is_inlining_into_js {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
            check_ge_2!(
                arguments.size(),
                wasm_param_count.wrapping_add(param_offset),
                c"arguments.size() >= wasm_param_count + param_offset"
            );
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *params.index_mut(i as usize).m() = *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .parameter_register_representation(
                    Linkage::JS_CALL_CLOSURE_PARAM_INDEX,
                    RegisterRepresentation::tagged(),
                    Ptr::null(),
                ),
            );
            js_context = V::<Context>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .parameter_register_representation(
                    Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)),
                    RegisterRepresentation::tagged(),
                    Ptr::null(),
                ),
            );
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *params.index_mut(i as usize).m() = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .parameter_register_representation(
                    i + param_offset,
                    RegisterRepresentation::tagged(),
                    Ptr::null(),
                );
            }
        }
        if !is_js_compatible_signature(self.sig) {
            // Throw a type_error. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .wasm_call_runtime(
                self.asm().phase_zone(),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                js_context,
                CanThrow::new(true),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .unreachable();
            return V::from_op_index(OpIndex::invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !self.is_inlining_into_js {
            // DCHECK(js_closure.valid());
            let sfi = self.load_shared_function_info(V::from_v_js_function(js_closure));
            let function_data = V::<WasmFunctionData>::cast(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load_trusted_pointer(
                    V::from_v_shared_function_info(sfi),
                    LoadOpKind::tagged_base().immutable(),
                    CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                    offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                ),
            );
            internal = OptionalV::from_v(V::<WasmInternalFunction>::cast(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load_protected_pointer_field(
                    V::<Object>::from_v_wasm_function_data(function_data),
                    LoadOpKind::tagged_base().immutable(),
                    offset_of!(WasmFunctionData, protected_internal) as i32,
                ),
            ));
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(args_count as usize, rt::zeroed!(allocator<OpIndex>)));
        for i in 0..wasm_param_count {
            let arg = self.from_js(
                V::from_op_index(*params.index_mut(i as usize)),
                js_context,
                self.sig.get_param(i as usize),
                caller_frame_state,
            );
            if !arg.has_value() {
                // DCHECK(__ generating_unreachable_operations());
                return V::from_op_index(OpIndex::invalid());
            }
            *args.index_mut((i + 1) as usize).m() = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(self.sig.return_count(), rt::zeroed!(allocator<OpIndex>)));
        let inlining_result = WasmBodyInliningResult::new();
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            // DCHECK_EQ(is_inlining_into_js, !internal.has_value());
            let pair { first: target, second: implicit_arg } = if self.is_inlining_into_js {
                self.build_function_target_and_implicit_arg_direct_handle(DirectHandle::from_handle(
                    inlined_internal_function,
                ))
            } else {
                self.build_function_target_and_implicit_arg::<List1AssemblerOpInterface>(internal.value())
            };
            *args.index_mut(0).m() = implicit_arg.base;
            self.build_call_wasm_from_wrapper(
                self.asm().phase_zone(),
                self.sig,
                target,
                vector_of::<_, _, SmallVector<OpIndex, 16>>(args),
                vector_of::<_, _, SmallVector<OpIndex, 1>>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v_object(
            self.convert_wasm_results_to_js(vector_of::<_, _, SmallVector<OpIndex, 1>>(returns), js_context),
        )
    }

    /// Overload for the "regular" non-inlined compiled JS-to-Wasm wrapper.
    pub unsafe fn build_js_to_wasm_wrapper(&self) {
        // DCHECK(!is_inlining_into_js);
        let result = self.build_js_to_wasm_wrapper_with_inlined_internal_function(
            Handle_2::new(),
            V::from_op_index(OpIndex::invalid()),
            Vector::new(),
            OptionalV::new(),
            LazyDeoptOnThrow::new(false),
            OptionalV::from_index_op_index(OpIndex::invalid()),
        );
        if result.valid() {
            // Invalid signature.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .return_(result.base);
        }
    }

    pub unsafe fn build_wasm_to_js_wrapper(&self, kind: ImportCallKind, expected_arity: i32, suspend: Suspend) {
        // Wasm-to-JS wrappers need to be isolate-independent (as of now).
        // DCHECK_NULL(__ data()->isolate());
        let wasm_count = self.sig.parameter_count() as i32;
        self.asm().bind(self.asm().new_block());
        rt::object!(SmallVector<OpIndex, 16>, wasm_params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let ref_ = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .parameter_register_representation(0, RegisterRepresentation::tagged(), Ptr::null());
        for i in 0..wasm_count {
            let rep = self.representation_for(self.sig.get_param(i as usize).base);
            *wasm_params.index_mut(i as usize).m() = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .parameter_register_representation(1 + i, rep, Ptr::null());
        }
        let native_context = V::<Context>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load(
                ref_,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmImportData, native_context) as i32,
            ),
        );
        if matches!(kind, ImportCallKind::RuntimeTypeError) {
            // =======================================================================
            // === Runtime type_error =================================================
            // =======================================================================
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .wasm_call_runtime(
                self.zone,
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                native_context,
                CanThrow::new(true),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .unreachable();
            return;
        }
        let pair { first: mut old_sp, second: old_limit } =
            self.build_switch_to_the_central_stack_if_needed::<List1AssemblerOpInterface>();
        let mut suspender = OpIndex::invalid();
        if matches!(suspend, Suspend::Suspend) {
            {
                suspender = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .isolate_field(IsolateFieldId::ActiveSuspender),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::any_uncompressed_tagged(),
                    0,
                );
            }
            if V8_FLAGS.stress_wasm_stack_switching.to_value() {
                let for_stress_testing = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .tagged_equal(
                    V::from_v_object(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .load_tagged_field::<Object>(
                            V::from_op_index(suspender),
                            offset_of!(WasmSuspenderObject, resume) as i32,
                        ),
                    ),
                    V::from_v_undefined(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>(),
                    ),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                if rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_bind_if(ConditionWithHint::new(for_stress_testing, BranchHint::None), state.p())
                {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .wasm_call_runtime(
                        self.asm().phase_zone(),
                        FunctionId::ThrowWasmJSPISuspendError,
                        initializer_list::new(),
                        native_context,
                        CanThrow::new(true),
                    );
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .unreachable();
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_end_if(state.p());
            }
            // If {old_sp} is null, it must be that we were on the central stack
            // before entering the wasm-to-js wrapper, which means that there are JS
            // frames in the current suspender. JS frames cannot be suspended, so
            // trap.
            let active_stack_has_js_frames = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .word_ptr_equal(
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .int_ptr_constant(0),
                ),
                ConstOrV::from_v(old_sp),
            )
            .base;
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                if rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_bind_if(
                    ConditionWithHint::new_op_index(active_stack_has_js_frames, BranchHint::None),
                    state.p(),
                ) {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .wasm_call_runtime(
                        self.asm().phase_zone(),
                        FunctionId::ThrowWasmJSPISuspendError,
                        initializer_list::new(),
                        native_context,
                        CanThrow::new(true),
                    );
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .unreachable();
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_end_if(state.p());
            }
            if V8_FLAGS.wasm_wasmfx.to_value() {
                // Also check that potential inactive WasmFX stacks don't contain host
                // frames.
                let isolate = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .isolate_field(IsolateFieldId::IsolateAddress);
                let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 1, 2>);
                {
                    rt::local!(FixedSizeSignature<MachineType, 1, 0, 1>, mut t_2 = FixedSizeSignature0::<MachineType>::returns(MachineType::Int32()));
                    t_2.params_with_param_type_2(sig.p(), MachineType::Pointer());
                }
                let has_js_frames = self.call_c_initializer_list(
                    sig.p().cast(),
                    ExternalReference::wasm_suspender_has_js_frames(),
                    initializer_list::of(&[isolate]),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                if rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_bind_if(
                    ConditionWithHint::new_op_index(has_js_frames, BranchHint::None),
                    state.p(),
                ) {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .wasm_call_runtime(
                        self.asm().phase_zone(),
                        FunctionId::ThrowWasmJSPISuspendError,
                        initializer_list::new(),
                        native_context,
                        CanThrow::new(true),
                    );
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .unreachable();
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_end_if(state.p());
            }
        }
        let pushed_count = expected_arity.max(wasm_count);
        // Check that the central stack has enough space for the outgoing parameters
        // when they exceed the deoptimization stack limit slack (otherwise the JS
        // callee's entry stack check is sufficient).
        if pushed_count.wrapping_add(1) as isize * SYSTEM_POINTER_SIZE as isize
            > STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES as isize
        {
            let stack_limit = V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .isolate_field(IsolateFieldId::RealJsLimit),
                    Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                    MemoryRepresentation::uint_ptr(),
                    0,
                ),
            );
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_if_not(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .stack_pointer_greater_than(stack_limit, StackCheckKind::Wasm),
                    BranchHint::True,
                ),
                state.p(),
            ) {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .wasm_call_runtime(
                    self.asm().phase_zone(),
                    FunctionId::ThrowStackOverflow,
                    initializer_list::new(),
                    native_context,
                    CanThrow::new(true),
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .unreachable();
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        let undefined_node = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>();
        // 5 extra arguments: receiver, new target, arg count, dispatch handle and
        // context.
        let has_dispatch_handle: bool = if matches!(kind, ImportCallKind::UseCallBuiltin) { false } else { true };
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(pushed_count.wrapping_add(4).wrapping_add(if has_dispatch_handle { 1 } else { 0 }) as usize, rt::zeroed!(allocator<OpIndex>)));
        let _cmp = args.size() < u16::MAX as usize;
        rt::check!(
            _cmp,
            v8_fatal,
            c"args.size() < std::numeric_limits< decltype(compiler::turboshaft::Operation::input_count)>::max()"
        );
        // Position of the first wasm argument in the JS arguments.
        let mut pos: i32 = if matches!(kind, ImportCallKind::UseCallBuiltin) { 3 } else { 1 };
        {
            let a = vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(args);
            rt::object!(SmallVector<OpIndex, 16>, t_2 = <SmallVector<OpIndex, 16>>::construct_copy::<{ INLINE_SIZE_16 }>(wasm_params));
            pos = self.add_argument_nodes(a, pos, t_2, self.sig, native_context);
        }
        for _ in wasm_count..expected_arity {
            *args.index_mut(pos as usize).m() = undefined_node.base;
            pos = pos.wrapping_add(1);
        }
        let callable_node = V::<JSFunction>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load(
                ref_,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmImportData, callable) as i32,
            ),
        );
        let mut call: OpIndex = match kind {
            ImportCallKind::JSFunction => {
                let call_descriptor = Linkage::get_js_call_descriptor_u16(
                    self.asm().graph_zone(),
                    false,
                    pushed_count.wrapping_add(1),
                    js_parameter_count(expected_arity) as u16,
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                );
                let ts_call_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    CanThrow::new(true),
                    LazyDeoptOnThrow::new(false),
                    self.asm().graph_zone(),
                    Ptr::null(),
                );
                let callee_context = self.load_context_from_js_function(callable_node);
                // Determine receiver at runtime.
                *args.index_mut(0).m() = self.build_receiver_node(callable_node, callee_context, undefined_node).base;
                // DCHECK_EQ(pos, pushed_count + 1);
                *args.index_mut(pos as usize).m() = undefined_node.base;
                pos = pos.wrapping_add(1); // new target
                *args.index_mut(pos as usize).m() = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .word32_constant_i32(js_parameter_count(wasm_count))
                .base;
                pos = pos.wrapping_add(1); // argument count
                *args.index_mut(pos as usize).m() = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .word32_constant(*PLACEHOLDER_DISPATCH_HANDLE_STATIC.p().value())
                .base;
                pos = pos.wrapping_add(1);
                *args.index_mut(pos as usize).m() = callee_context.base;
                pos = pos.wrapping_add(1);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .call_lazy_frame_state::<AnyOrNone>(
                    V::from_v_js_function(callable_node),
                    OptionalV::from_index_op_index(OpIndex::invalid()),
                    vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(args).to_vector(),
                    ts_call_descriptor,
                    OpEffects::new().can_call_anything(),
                )
                .base
            }
            ImportCallKind::UseCallBuiltin => {
                // DCHECK_EQ(expected_arity, wasm_count);
                let target = self.get_builtin_pointer_target::<List1AssemblerOpInterface>(builtin::Call_ReceiverIsAny);
                *args.index_mut(0).m() = callable_node.base;
                *args.index_mut(1).m() = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .word32_constant_i32(js_parameter_count(wasm_count))
                .base;
                *args.index_mut(2).m() = undefined_node.base;
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    self.asm().graph_zone(),
                    Ptr::to(&mut CallTrampolineDescriptor::new().base.base),
                    wasm_count.wrapping_add(1),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallBuiltinPointer,
                );
                let ts_call_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    CanThrow::new(true),
                    LazyDeoptOnThrow::new(false),
                    self.asm().graph_zone(),
                    Ptr::null(),
                );
                // The native_context is sufficient here, because all kind of callables
                // which depend on the context provide their own context. The context
                // here is only needed if the target is a constructor to throw a
                // type_error, if the target is a native function, or if the target is a
                // callable JSObject, which can only be constructed by the runtime.
                *args.index_mut(pos as usize).m() = native_context.base;
                pos = pos.wrapping_add(1);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .call_lazy_frame_state::<AnyOrNone>(
                    V::from_op_index(target),
                    OptionalV::from_index_op_index(OpIndex::invalid()),
                    vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(args).to_vector(),
                    ts_call_descriptor,
                    OpEffects::new().can_call_anything(),
                )
                .base
            }
            _ => unimplemented!(),
        };
        // DCHECK(call.valid());
        if matches!(suspend, Suspend::Suspend) {
            // DCHECK_IMPLIES(!suspender.valid(), __ generating_unreachable_operations());
            call = self
                .build_suspend(
                    V::from_op_index(call),
                    V::from_op_index(ref_),
                    V::from_op_index(suspender),
                    old_sp.p(),
                    old_limit,
                )
                .base;
        }
        // Convert the return value(s) back.
        let mut val = OpIndex::new();
        rt::object!(SmallVector<OpIndex, 8>, wasm_values = <SmallVector<OpIndex, 8>>::construct());
        if self.sig.return_count() == 0 {
            val = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .word32_constant_i32(0)
            .base;
        } else if self.sig.return_count() == 1 {
            let from_js_val =
                self.from_js(V::from_op_index(call), native_context, self.sig.get_return(0), OptionalV::new());
            if !from_js_val.has_value() {
                return;
            }
            val = from_js_val.value();
        } else {
            let fixed_array = self.build_multi_return_fixed_array_from_iterable(call, native_context);
            wasm_values.resize_2(self.sig.return_count());
            let mut i: u32 = 0;
            while (i as usize) < self.sig.return_count() {
                let from_js_val = self.from_js(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .load_fixed_array_element(fixed_array, i as i32),
                    native_context,
                    self.sig.get_return(i as usize),
                    OptionalV::new(),
                );
                if !from_js_val.has_value() {
                    // DCHECK(__ generating_unreachable_operations());
                    return;
                }
                *wasm_values.index_mut(i as usize).m() = from_js_val.value();
                i = i.wrapping_add(1);
            }
        }
        self.build_switch_back_from_central_stack::<List1AssemblerOpInterface>(old_sp, old_limit);
        if self.sig.return_count() <= 1 {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .return_(val);
        } else {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .return_word32(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .word32_constant_i32(0),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 8>>(wasm_values).to_vector(),
            );
        }
    }

    pub unsafe fn build_wasm_stack_entry_wrapper(&self) {
        self.asm().bind(self.asm().new_block());
        let stack_metadata = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .parameter_register_representation(0, RegisterRepresentation::word_ptr(), Ptr::null()),
        );
        let mut arg_buffer = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .parameter_register_representation(1, RegisterRepresentation::word_ptr(), Ptr::null()),
        );
        let func_ref = V::<WasmFuncRef>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load(
                stack_metadata.base,
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uncompressed_tagged_pointer(),
                StackMemory::func_ref_offset(),
            ),
        );
        // A a shared wasm object could flow here, but we don't need to mark it as
        // shared for TSAN purposes, because we already did so when it flowed into JS.
        self.abort_if_not(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .has_instance_type(
                V::from_v_wasm_func_ref(func_ref),
                instance_types::WASM_FUNC_REF_TYPE,
                SharedFlag::new(false),
            ),
            AbortReason::UnexpectedInstanceType,
        );
        let pair { first: target, second: instance } = self
            .build_function_target_and_implicit_arg::<List1AssemblerOpInterface>(
                self.load_internal_function_from_func_ref::<List1AssemblerOpInterface>(
                    func_ref,
                    LoadOpKind::tagged_base().immutable(),
                ),
            );
        let mut args =
            self.asm().phase_zone().allocate_vector::<OpIndex>(1usize.wrapping_add(self.sig.parameter_count()));
        *args.index(0).m() = instance.base;
        // Unpack continuation params.
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            self.sig.parameters(),
            FunctionRef::new(Ptr::to(&mut WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
                this_: self.p(),
                args: args.p(),
                arg_buffer: arg_buffer.p(),
            })),
        );
        let mut returns = self.asm().phase_zone().allocate_vector::<OpIndex>(self.sig.return_count());
        self.build_call_wasm_from_wrapper(
            self.asm().phase_zone(),
            self.sig,
            target,
            args,
            returns,
            OptionalV::new(),
            LazyDeoptOnThrow::new(false),
        );
        let pair { first: size, second: alignment } = get_buffer_size_and_alignment_for(self.sig.returns());
        // The stack is not freed immediately on return, so the pointer stays valid
        // until its use in the parent stack.
        let mut result_buffer = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .stack_slot(size, (2 * SYSTEM_POINTER_SIZE).max(alignment), false)
        .base;
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            self.sig.returns(),
            FunctionRef::new(Ptr::to(&mut WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
                this_: self.p(),
                result_buffer: result_buffer.p(),
                returns: returns.p(),
            })),
        );
        self.call_builtin::<WasmFXReturnDescriptor>(
            builtin::WasmFXReturn,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            result_buffer,
        );
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .unreachable();
    }

    pub unsafe fn build_capi_call_wrapper(&self) {
        self.asm().bind(self.asm().new_block());
        rt::object!(SmallVector<OpIndex, 8>, incoming_params = <SmallVector<OpIndex, 8>>::construct());
        // Instance.
        incoming_params.push_back(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .parameter_register_representation(0, RegisterRepresentation::tagged(), Ptr::null()),
        );
        // Wasm parameters.
        let mut i: i32 = 0;
        while i < self.sig.parameter_count() as i32 {
            incoming_params.push_back(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .parameter_register_representation(
                    i + 1,
                    self.representation_for(self.sig.get_param(i as usize).base),
                    Ptr::null(),
                ),
            );
            i += 1;
        }
        // Store arguments on our stack, then align the stack for calling to C.
        let mut param_bytes: i32 = 0;
        let range = self.sig.parameters();
        for type_ in rt::values(range.begin(), range.end()) {
            param_bytes = param_bytes.wrapping_add(type_.value_kind_full_size());
        }
        let mut return_bytes: i32 = 0;
        let range_2 = self.sig.returns();
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            return_bytes = return_bytes.wrapping_add(type_.value_kind_full_size());
        }
        let stack_slot_bytes = param_bytes.max(return_bytes);
        let values = (if stack_slot_bytes == 0 {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .int_ptr_constant(0)
        } else {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .stack_slot(stack_slot_bytes, DOUBLE_ALIGNMENT as i32, false)
        })
        .base;
        let mut offset: i32 = 0;
        {
            let mut i: usize = 0;
            while i < self.sig.parameter_count() {
                let type_ = self.sig.get_param(i);
                // Start from the parameter with index 1 to drop the instance_node.
                self.safe_store(offset, type_, values, *incoming_params.index_mut(i + 1));
                offset = offset.wrapping_add(type_.value_kind_full_size());
                i += 1;
            }
        }
        let function_node = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_tagged_field::<Object>(
            V::from_op_index(*incoming_params.index_mut(0)),
            offset_of!(WasmImportData, callable) as i32,
        );
        let shared = V::<HeapObject>::from_v_shared_function_info(self.load_shared_function_info(function_node));
        let function_data = V::<WasmFunctionData>::cast(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load_trusted_pointer(
                shared,
                LoadOpKind::tagged_base(),
                CppHeapPointerTagRange::new(WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
            ),
        );
        let host_data_foreign = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_tagged_field::<Object>(
            V::<Object>::from_v_wasm_function_data(function_data),
            offset_of!(WasmCapiFunctionData, embedder_data) as i32,
        );
        let c_entry_fp = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .isolate_field(IsolateFieldId::CEntryFP),
        );
        let fp_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .frame_pointer()
        .base;
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .store(
            c_entry_fp.base,
            fp_value,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            WriteBarrierKind::NoWriteBarrier,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let call_target = self.build_load_call_target_from_exported_function_data(function_data);
        // Parameters: Address host_data_foreign, Address arguments.
        let mut host_sig = rt::room!(FixedSizeSignature<MachineType, 1, 2, 3>);
        {
            rt::local!(FixedSizeSignature<MachineType, 1, 0, 1>, mut t = FixedSizeSignature0::<MachineType>::returns(MachineType::Pointer()));
            t.params_with_2_param_types_2(host_sig.p(), MachineType::AnyTagged(), MachineType::Pointer());
        }
        let return_value = self.call_c_op_index(
            host_sig.p().cast(),
            call_target.base,
            initializer_list::of(&[host_data_foreign.base, values]),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_if_not(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .word_ptr_equal(
                        ConstOrV::<Word64, usize, optional_2<usize>>::from_op_index(return_value),
                        ConstOrV::<Word64, usize, optional_2<usize>>::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .int_ptr_constant(0),
                        ),
                    ),
                    BranchHint::None,
                ),
                state.p(),
            ) {
                let interface_descriptor = WasmRethrowExplicitContextDescriptor::new();
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    self.asm().graph_zone(),
                    interface_descriptor.base.base.p(),
                    StaticCallInterfaceDescriptor::<WasmRethrowExplicitContextDescriptor>::get_stack_parameter_count::<
                        5,
                        FirstInvalidRegisterHelper<5, 1>,
                        FirstInvalidRegisterHelper<5, 2>,
                        2,
                        FirstInvalidRegisterHelper<5, 3>,
                        3,
                        FirstInvalidRegisterHelper<5, 4>,
                        4,
                        FirstInvalidRegisterHelper_2<5>,
                        5,
                        (),
                        0,
                        StaticCallInterfaceDescriptor<WasmRethrowExplicitContextDescriptor>,
                        { WasmRethrowExplicitContextDescriptor::MAX_REGISTER_PARAMS },
                    >(),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallBuiltinPointer,
                );
                let ts_call_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    CanThrow::new(true),
                    LazyDeoptOnThrow::new(false),
                    self.asm().graph_zone(),
                    Ptr::null(),
                );
                let rethrow_call_target = self.get_target_for_builtin_call(builtin::WasmRethrowExplicitContext).base;
                let context = V::<Context>::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .load(
                        *incoming_params.index_mut(0),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::tagged_pointer(),
                        offset_of!(WasmImportData, native_context) as i32,
                    ),
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .call(
                    V::from_op_index(rethrow_call_target),
                    initializer_list::of(&[return_value, context.base]),
                    ts_call_descriptor,
                    OpEffects::new().can_call_anything(),
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .unreachable();
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        // DCHECK_LT(sig->return_count(), wasm::V8_MAX_WASM_FUNCTION_RETURNS);
        let return_count = self.sig.return_count();
        if return_count == 0 {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .return_(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .word32_constant_i32(0)
                .base,
            );
        } else {
            rt::object!(SmallVector<OpIndex, 8>, returns = <SmallVector<OpIndex, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(return_count, rt::zeroed!(allocator<OpIndex>)));
            offset = 0;
            for i in 0..return_count {
                let type_ = self.sig.get_return(i);
                let val = self.safe_load(values, offset, type_);
                *returns.index_mut(i).m() = val;
                offset = offset.wrapping_add(type_.value_kind_full_size());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .return_word32(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .word32_constant_i32(0),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 8>>(returns).to_vector(),
            );
        }
    }

    pub unsafe fn build_c_wasm_entry_wrapper(&self) {
        self.asm().bind(self.asm().new_block());
        let code_entry = V::<Word32>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .parameter_register_representation(
                CWasmEntryParameters::CodeEntry as i32,
                RegisterRepresentation::word32(),
                Ptr::null(),
            ),
        );
        let object_ref = V::<Object>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .parameter_register_representation(
                CWasmEntryParameters::ObjectRef as i32,
                RegisterRepresentation::tagged(),
                Ptr::null(),
            ),
        );
        let arg_buffer = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .parameter_register_representation(
                CWasmEntryParameters::ArgumentsBuffer as i32,
                RegisterRepresentation::word_ptr(),
                Ptr::null(),
            ),
        );
        let c_entry_fp = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .parameter_register_representation(
                CWasmEntryParameters::CEntryFp as i32,
                RegisterRepresentation::word_ptr(),
                Ptr::null(),
            ),
        );
        let fp_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .frame_pointer();
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .store(
            fp_value.base,
            c_entry_fp.base,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            WriteBarrierKind::NoWriteBarrier,
            TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let wasm_arg_count = self.sig.parameter_count();
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_arg_count.wrapping_add(1), rt::zeroed!(allocator<OpIndex>))); // +1 for instance.
        let mut pos: usize = 0;
        let instance_data = V::<WasmTrustedInstanceData>::cast(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load_trusted_pointer(
                V::cast(object_ref),
                LoadOpKind::tagged_base().immutable(),
                CppHeapPointerTagRange::new(WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG),
                offset_of!(WasmInstanceObject, trusted_data) as i32,
            ),
        );
        *args.index_mut(pos).m() = instance_data.base;
        pos = pos.wrapping_add(1);
        let mut offset: i32 = 0;
        let range = self.sig.parameters();
        for type_ in rt::values(range.begin(), range.end()) {
            *args.index_mut(pos).m() = self.safe_load(arg_buffer.base, offset, type_);
            pos = pos.wrapping_add(1);
            offset = offset.wrapping_add(type_.value_kind_full_size());
        }
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor::<CanonicalValueType>(
                self.asm().graph_zone(),
                self.sig.cast(),
                WasmCallKind::WasmIndirectFunction,
                false,
            ),
            CanThrow::new(true),
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let catch_block = self.asm().new_block();
        let call: OpIndex = {
            let _scope = rt::scoped(CatchScopeImpl::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::new(
                self.asm(),
                catch_block,
            ));
            let frame_state = OptionalV::<LazyFrameState>::nullopt();
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .call_lazy_frame_state::<AnyOrNone>(
                V::from_v_word32_word_with_bits(code_entry),
                frame_state,
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(args).to_vector(),
                descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base
        };
        // Handle success: store the return value(s).
        let return_count = self.sig.return_count();
        if return_count == 1 {
            self.safe_store(0, self.sig.get_return(0), arg_buffer.base, call);
        } else if return_count > 1 {
            offset = 0;
            for i in 0..return_count {
                let type_ = self.sig.get_return(i);
                let val = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .projection_any(V::from_op_index(call), i as u16, self.representation_for(type_.base))
                .base;
                self.safe_store(offset, type_, arg_buffer.base, val);
                offset = offset.wrapping_add(type_.value_kind_full_size());
            }
        }
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .return_(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .int_ptr_constant(0)
            .base,
        );
        self.asm().bind(catch_block);
        let exception = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .catch_block_begin();
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .return_(exception.base);
    }

    pub unsafe fn build_js_fast_api_call_wrapper(&self, callable: DirectHandle<JSReceiver>) {
        self.asm().bind(self.asm().new_block());
        let import_data = V::<WasmImportData>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .parameter_register_representation(0, RegisterRepresentation::tagged(), Ptr::null()),
        );
        rt::object!(SmallVector<OpIndex, 16>, wasm_params = <SmallVector<OpIndex, 16>>::construct());
        {
            let mut i: usize = 0;
            while i < self.sig.parameter_count() {
                wasm_params.push_back(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .parameter_register_representation(
                        (i + 1) as i32,
                        self.representation_for(self.sig.get_param(i).base),
                        Ptr::null(),
                    ),
                );
                i += 1;
            }
        }
        let native_context = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_tagged_field::<NativeContext>(
            V::<Object>::from_v_wasm_import_data(import_data),
            offset_of!(WasmImportData, native_context) as i32,
        );
        let context_address = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .isolate_field(IsolateFieldId::Context),
        );
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .store_off_heap(
            context_address.base,
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .bitcast_heap_object_to_word_ptr(V::from_v_native_context(native_context))
            .base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
        let callable_node = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_tagged_field::<JSReceiver>(
            V::<Object>::from_v_wasm_import_data(import_data),
            offset_of!(WasmImportData, callable) as i32,
        );
        let target: Tagged<JSFunction>;
        let target_node: V<JSFunction>;
        let receiver_node: V<Object>;
        if is_js_bound_function_heap_object(callable.deref().base) {
            {
                target = cast::<JSFunction, JSCallable, _, Tagged<JSFunction>>(
                    cast::<JSBoundFunction, JSReceiver, _, DirectHandle<JSBoundFunction>>(callable)
                        .bound_target_function(),
                );
            }
            {
                target_node = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load_tagged_field::<JSFunction>(
                    V::<Object>::from_v_js_receiver(callable_node),
                    offset_of!(JSBoundFunction, bound_target_function) as i32,
                );
            }
            receiver_node = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .load_tagged_field::<Object>(
                V::<Object>::from_v_js_receiver(callable_node),
                offset_of!(JSBoundFunction, bound_this) as i32,
            );
        } else {
            target = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(callable.deref());
            target_node = V::<JSFunction>::cast(callable_node);
            receiver_node = V::<Object>::from_v_undefined(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>(),
            );
        }
        let shared = target.shared();
        let api_func_data = shared.api_func_data();
        // !!! Warning !!! This relies on the preceding logic to validate that this
        // overload matches the expected signature, which is generally unsafe in the
        // sandbox attacker model.
        {
            rt::check!(
                V8_FLAGS.wasm_unsafe_fast_api_wrapper.to_value(),
                v8_fatal,
                c"v8_flags.wasm_unsafe_fast_api_wrapper"
            );
        }
        let c_function = api_func_data.get_c_function(0);
        let shared_function_info = self.load_shared_function_info(V::from_v_js_function(target_node));
        let function_template_info = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_tagged_field::<FunctionTemplateInfo>(
            V::from_v_shared_function_info(shared_function_info),
            offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
        );
        let api_data_argument = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_tagged_field::<Object>(
            V::<Object>::from_v_function_template_info(function_template_info),
            offset_of!(FunctionTemplateInfo, callback_data) as i32,
        );
        let call_function = FastApiCallFunction { address: c_function.address, signature: c_function.signature };
        let pair { first: old_sp, second: old_limit } =
            self.build_switch_to_the_central_stack_if_needed::<List1AssemblerOpInterface>();
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct());
        let mut i: u32 = 0;
        while i < c_function.signature.argument_count() {
            if i == 0 {
                args.push_back(receiver_node.base);
            } else {
                args.push_back(*wasm_params.index_mut((i - 1) as usize));
            }
            i += 1;
        }
        let params = FastApiCallParameters::create(call_function, self.asm().graph_zone());
        // It doesn't really matter what we put into {out_reps}, because we have the
        // FastApiCallLoweringReducer in the assembler stack, and it lowers the node
        // on the fly while ignoring the {out_reps} parameter.
        rt::object!(SmallVector<RegisterRepresentation, 2>, out_reps = <SmallVector<RegisterRepresentation, 2>>::construct());
        out_reps.push_back(RegisterRepresentation::word32());
        let return_type = *c_function.signature.return_info();
        out_reps.push_back(RegisterRepresentation::from_c_type_info(
            return_type,
            params.c_signature().get_int64_representation(),
        ));
        let fast_call_result = V::<Tuple<Word32, Any>>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .fast_api_call(
                V::from_op_index(OpIndex::invalid()),
                api_data_argument,
                V::from_v_native_context(native_context),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(args).to_vector(),
                params,
                vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 2>>(out_reps).to_vector(),
            ),
        );
        // Projection<0> indicates parameter conversion errors. For Wasm, we only
        // choose to use Fast API Calls when parameter conversion cannot fail, so
        // we don't need to check for that here.
        if FlagValues::DEBUG_CODE.to_value() {
            let success = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .projection::<0, _, 32>(fast_call_result);
            let failure = FastApiCallOp::FAILURE_VALUE;
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .word32_equal(<ConstOrV<Word32, u32>>::from_v(success), <ConstOrV<Word32, u32>>::new(failure)),
                    BranchHint::False,
                ),
                state.p(),
            ) {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .unreachable();
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        let value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .projection_tuple::<1, _, _, Any>(fast_call_result, *out_reps.back_mut())
        .base;
        self.build_switch_back_from_central_stack::<List1AssemblerOpInterface>(old_sp, old_limit);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .return_(value);
    }

    #[inline]
    pub unsafe fn call_builtin_builtin<Descriptor: Copy, T: Copy, U: Copy>(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<T>,
        args_2: V<U>,
    ) -> OpIndex
    where
        Descriptor: New,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.asm().graph_zone(),
            Ptr::to(&mut <Descriptor as New>::new()).cast(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let call_target = self.get_target_for_builtin_call(name);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call(
            V::from_v_word64_word_with_bits(call_target),
            initializer_list::of(&[args.base, args_2.base]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn call_builtin<Descriptor: Copy>(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: OpIndex,
    ) -> OpIndex
    where
        Descriptor: New_2,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.asm().graph_zone(),
            Ptr::to(&mut <Descriptor as New_2>::new()).cast(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let call_target = self.get_target_for_builtin_call(name);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call(
            V::from_v_word64_word_with_bits(call_target),
            initializer_list::of(&[args]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy, U: Copy, Descriptor: Copy> CallBuiltinNumber<T, U, Descriptor, V<T>, V<U>>
    for WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>
where
    Descriptor: New,
{
    #[inline(always)]
    unsafe fn call_builtin(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<T>,
        args_2: V<U>,
    ) -> OpIndex {
        WasmWrapperTSGraphBuilder::<AssemblerWasmInJSInliningReducer>::call_builtin::<Descriptor, T, U>(
            self, name, properties, args, args_2,
        )
    }
}

rt::forward!(WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer> as CallBuiltin: call_builtin(&self, name: Builtin, properties: Flags<OperatorProperty, u8>, args: V<Word32>) -> OpIndex = Self::call_builtin_graph_visitor);

impl<T: Copy, U: Copy, Descriptor: Copy> CallBuiltinNumber<T, U, Descriptor, V<T>, V<U>>
    for WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
where
    Descriptor: New,
{
    #[inline(always)]
    unsafe fn call_builtin(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<T>,
        args_2: V<U>,
    ) -> OpIndex {
        WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::call_builtin_builtin::<
            Descriptor,
            T,
            U,
        >(self, name, properties, args, args_2)
    }
}

rt::forward!(WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> as CallBuiltin: call_builtin(&self, name: Builtin, properties: Flags<OperatorProperty, u8>, args: V<Word32>) -> OpIndex = Self::call_builtin_select_lowering_reducer);

pub trait CallBuiltinNumber<T, U, Descriptor, Args0, Args1>: Sized {
    unsafe fn call_builtin(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex;
}

pub trait Construct<Reducer>: Sized {
    unsafe fn construct(&self, reducer: Ptr<Reducer>, likelyness: LabelBaseLikelyness, l: SourceLocation);
}

pub trait ControlFlowHelperBindIf<T>: Sized {
    unsafe fn control_flow_helper_bind_if(
        &self,
        condition: ConditionWithHint,
        state: Ptr<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, List1AssemblerOpInterface>>>>>,
    ) -> bool;
}

pub trait DeoptimizeIfNot: Sized {
    unsafe fn deoptimize_if_not(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        reason: DeoptimizeReason,
        feedback: Ptr<FeedbackSource>,
    );
}

pub trait ControlFlowHelperBindIfNot<T, U>: Sized {
    unsafe fn control_flow_helper_bind_if_not(
        &self,
        condition: ConditionWithHint,
        state: Ptr<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    ) -> bool;
}

pub trait ControlFlowHelperBindElse<T>: Sized {
    unsafe fn control_flow_helper_bind_else(
        &self,
        state: Ptr<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, List1AssemblerOpInterface>>>>>,
    ) -> bool;
}

pub trait ControlFlowHelperFinishIfBlock<T, U>: Sized {
    unsafe fn control_flow_helper_finish_if_block(
        &self,
        state: Ptr<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    );
}

pub trait ControlFlowHelperEndIf<T, U>: Sized {
    unsafe fn control_flow_helper_end_if(
        &self,
        state: Ptr<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    );
}

pub trait CallBuiltin: Sized {
    unsafe fn call_builtin(&self, name: Builtin, properties: Flags<OperatorProperty, u8>, args: V<Word32>) -> OpIndex;
}

rt::forward!(WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer> as ToJs: to_js(&self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> = Self::to_js);
rt::forward!(WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> as ToJs: to_js(&self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> = Self::to_js);

pub trait ToJs: Sized {
    unsafe fn to_js(&self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
    pub this_: Ptr<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>>,
    pub args: Ptr<Vector<OpIndex>>,
    pub arg_buffer: Ptr<V<Word64>>,
}

impl WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
    #[inline]
    pub unsafe fn call(&self, index: usize, offset: i32) {
        let type_ = self.this_.sig.get_param(index);
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.is_ref() {
            MemoryRepresentation::any_uncompressed_tagged()
        } else {
            MemoryRepresentation::from_machine_type(type_.machine_type())
        };
        *self.args.index(index.wrapping_add(1)).m() = rt::base_after!(
            self.this_.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_off_heap_i32(self.arg_buffer.base, offset, rep);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
    pub this_: Ptr<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>>,
    pub result_buffer: Ptr<OpIndex>,
    pub returns: Ptr<Vector<OpIndex>>,
}

impl WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
    #[inline]
    pub unsafe fn call(&self, index: usize, offset: i32) {
        let type_ = self.this_.sig.get_return(index);
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.is_ref() {
            MemoryRepresentation::any_uncompressed_tagged()
        } else {
            MemoryRepresentation::from_machine_type(type_.machine_type())
        };
        rt::base_after!(
            self.this_.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .store_off_heap(*self.result_buffer, *self.returns.index(index), rep, offset);
    }
}

pub unsafe fn get_builtin_call_descriptor(name: Builtin, zone: Ptr<Zone>) -> Ptr<TSCallDescriptor> {
    let interface_descriptor = Builtins::CallInterfaceDescriptorFor(name);
    let call_desc = Linkage::get_stub_call_descriptor(
        /* zone */ zone,
        /* descriptor */ interface_descriptor.p(),
        /* stack parameter count */ interface_descriptor.get_stack_parameter_count(),
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(/* flags */ CallDescriptorFlag::NoFlags),
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
            /* properties */ OperatorProperty::NoProperties,
        ),
        StubCallMode::CallBuiltinPointer,
    ); // stub call mode
    TSCallDescriptor::create(call_desc, CanThrow::new(false), LazyDeoptOnThrow::new(false), zone, Ptr::null())
}

pub unsafe fn build_wasm_wrapper(
    data: Ptr<PipelineData>,
    graph: Ptr<Graph>,
    sig: Ptr<CanonicalSig>,
    wrapper_info: WrapperCompilationInfo,
    callable: DirectHandle<JSReceiver>,
) {
    rt::object!(zone = Zone::construct(data.allocator(), c"BuildWasmWrapper".p()));
    rt::object!(
        assembler = AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::construct(data, graph, graph, zone)
    );
    rt::local!(
        builder = WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct(
            zone,
            assembler,
            sig,
            /* is_inlining_into_js */ false,
            optional_3::new()
        )
    );
    match wrapper_info.code_kind {
        CodeKind::JS_TO_WASM_FUNCTION => {
            builder.build_js_to_wasm_wrapper();
        }
        CodeKind::WASM_TO_JS_FUNCTION => {
            if matches!(wrapper_info.import_kind, ImportCallKind::WasmToJSFastApi) {
                builder.build_js_fast_api_call_wrapper(callable);
                return;
            }
            builder.build_wasm_to_js_wrapper(
                wrapper_info.import_kind,
                wrapper_info.expected_arity,
                wrapper_info.suspend,
            );
        }
        CodeKind::WASM_TO_CAPI_FUNCTION => {
            builder.build_capi_call_wrapper();
        }
        CodeKind::C_WASM_ENTRY => {
            builder.build_c_wasm_entry_wrapper();
        }
        CodeKind::WASM_STACK_ENTRY => {
            builder.build_wasm_stack_entry_wrapper();
        }
        _ => {
            unreachable!();
        }
    }
}
