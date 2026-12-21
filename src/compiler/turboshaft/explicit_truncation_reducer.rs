// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/explicit-truncation-reducer.h

use std::marker::PhantomData;
use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag};
use crate::lib::optional::optional_2;
use crate::lib::utility::{
    integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_3, integer_sequence_4,
    integer_sequence_5,
};
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::small_vector::{New, SmallVector};
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::template_meta_programming::list::List1AssemblerOpInterface;
use crate::src::base::vector::Vector;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::assembler::{
    AddArgumentsLengthOpKind, AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer,
    AssemblerSimplifiedOptimizationReducer, GraphEmitter, ReduceChange, StackBottom,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, EagerFrameState, Float, Float32, Float64, FloatWithBits, LazyFrameState, OpIndex, OptionalOpIndex,
    OptionalV, Simd128, Untagged, V, Word, Word32, Word64, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, AtomicRMWOpBinOp, AtomicWord32PairOpKind, BigIntBinopOpKind, BigIntComparisonOpKind,
    BigIntUnaryOpKind, CallWith2Args, CallWith3ArgsOpIndex, CallWithArgs, Call_2, ChangeOp, ChangeOpAssumption,
    ChangeOpKind, ChangeOrDeoptOpKind, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind, ConstantOpStorage,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    ConvertOpKind, ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FastApiCallParameters,
    FindOrderedHashEntryOpKind, FloatBinopOpKind, FloatUnaryOpKind, FrameConstantOpKind, IdentityMapper,
    JSStackCheckOpKind, LoadDictionaryFieldOp, LoadOpKind, NewArrayOpKind, NumericKind, ObjectIsOpInputAssumptions,
    ObjectIsOpKind, OpEffects, Opcode, OperationT, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOpKind,
    SameValueOpMode, SelectOp, SelectOpImplementation, ShiftOp, ShiftOpKind, Simd128BinopOpKind,
    Simd128ExtractLaneOpKind, Simd128ReplaceLaneOpKind, Simd128ShiftOpKind, Simd128SplatOpKind, Simd128TernaryOpKind,
    Simd128TestOpKind, Simd128UnaryOpKind, StringAtOpKind, StringComparisonOpKind, StringToCaseIntlOpKind,
    SwitchOpCase, TSCallDescriptor, TaggedBitcastOpKind, TransitionAndStoreArrayElementOpKind,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind, TryChangeOpKind,
    Word32PairBinopOpKind, WordBinopDeoptOnOverflowOpKind, WordBinopOpKind, WordUnaryOpKind,
    create_operation_abort_csa_dcheck_op, create_operation_allocate_op, create_operation_arguments_length_op,
    create_operation_atomic_rmw_op, create_operation_atomic_word32_pair_op, create_operation_bigint_binop_op,
    create_operation_bigint_comparison_op, create_operation_bigint_unary_op,
    create_operation_bitcast_word32_pair_to_float64_op, create_operation_branch_op, create_operation_call_op,
    create_operation_catch_block_begin_op, create_operation_change_or_deopt_op,
    create_operation_check_equals_internalized_string_op, create_operation_check_homomorphic_op,
    create_operation_check_maps_op, create_operation_check_turboshaft_type_of_op, create_operation_checked_closure_op,
    create_operation_comment_op, create_operation_compare_maps_op, create_operation_convert_js_primitive_to_object_op,
    create_operation_convert_js_primitive_to_untagged_op,
    create_operation_convert_js_primitive_to_untagged_or_deopt_op, create_operation_convert_op,
    create_operation_convert_untagged_to_js_primitive_op, create_operation_convert_word_to_smi_or_deopt_op,
    create_operation_debug_break_op, create_operation_deoptimize_if_op, create_operation_deoptimize_op,
    create_operation_double_array_min_max_op, create_operation_ensure_writable_fast_elements_op,
    create_operation_fast_api_call_op, create_operation_find_ordered_hash_entry_op,
    create_operation_float64_same_value_op, create_operation_float_binop_op, create_operation_float_is_op,
    create_operation_float_unary_op, create_operation_frame_constant_op, create_operation_frame_state_op,
    create_operation_get_continuation_preserved_embedder_data_op, create_operation_goto_op,
    create_operation_js_stack_check_op, create_operation_load_data_view_element_op,
    create_operation_load_dictionary_field_op, create_operation_load_external_pointer_op,
    create_operation_load_field_by_index_op, create_operation_load_message_op, create_operation_load_op,
    create_operation_load_root_register_op, create_operation_load_stack_argument_op,
    create_operation_load_stack_pointer_op, create_operation_load_trusted_pointer_op,
    create_operation_load_typed_element_op, create_operation_major_gc_for_compiler_testing_op,
    create_operation_make_tuple_op, create_operation_maybe_grow_fast_elements_op, create_operation_memory_barrier_op,
    create_operation_new_arguments_elements_op, create_operation_new_array_op, create_operation_new_cons_string_op,
    create_operation_object_is_numeric_value_op, create_operation_object_is_op, create_operation_osr_value_op,
    create_operation_overflow_checked_binop_op, create_operation_overflow_checked_unary_op,
    create_operation_parameter_op, create_operation_pending_loop_phi_op, create_operation_phi_op,
    create_operation_prepare_for_loop_op, create_operation_projection_op, create_operation_retain_op,
    create_operation_return_op, create_operation_rtt_canon_op, create_operation_runtime_abort_op,
    create_operation_same_value_op, create_operation_set_continuation_preserved_embedder_data_op,
    create_operation_set_stack_pointer_op, create_operation_simd128_binop_op, create_operation_simd128_extract_lane_op,
    create_operation_simd128_replace_lane_op, create_operation_simd128_shift_op, create_operation_simd128_splat_op,
    create_operation_simd128_ternary_op, create_operation_simd128_test_op, create_operation_simd128_unary_op,
    create_operation_stack_pointer_greater_than_op, create_operation_stack_slot_op, create_operation_static_assert_op,
    create_operation_store_data_view_element_op, create_operation_store_message_op, create_operation_store_op,
    create_operation_store_typed_element_op, create_operation_string_at_op, create_operation_string_comparison_op,
    create_operation_string_concat_op, create_operation_string_from_code_point_at_op,
    create_operation_string_index_of_op, create_operation_string_length_op,
    create_operation_string_locale_compare_intl_op, create_operation_string_or_oddball_strict_equal_op,
    create_operation_string_substring_op, create_operation_string_to_case_intl_op, create_operation_switch_op,
    create_operation_tagged_bitcast_op, create_operation_tail_call_op,
    create_operation_transition_and_store_array_element_op, create_operation_transition_elements_kind_op,
    create_operation_transition_elements_kind_or_check_map_op, create_operation_trap_if_op,
    create_operation_truncate_js_primitive_to_untagged_op,
    create_operation_truncate_js_primitive_to_word32_or_deopt_op, create_operation_try_change_op,
    create_operation_typed_array_length_op, create_operation_unreachable_op, create_operation_weak_collection_get_op,
    create_operation_word32_pair_binop_op, create_operation_word_binop_deopt_on_overflow_op,
    create_operation_word_binop_op, create_operation_word_unary_op,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MaybeRegisterRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
    eq,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuationVariableReducer, ReduceAllocateContinuationExplicitTruncationReducer,
    ReduceArgumentsLengthContinuationVariableReducer, ReduceAtomicRMWContinuationVariableReducer,
    ReduceAtomicWord32PairContinuationVariableReducer, ReduceBigIntBinopContinuationVariableReducer,
    ReduceBigIntComparisonContinuationExplicitTruncationReducer, ReduceBigIntUnaryContinuationVariableReducer,
    ReduceBitcastWord32PairToFloat64ContinuationVariableReducer, ReduceBranchContinuationExplicitTruncationReducer,
    ReduceCallContinuationExplicitTruncationReducer, ReduceCatchBlockBeginContinuationVariableReducer,
    ReduceChangeContinuationExplicitTruncationReducer, ReduceChangeOrDeoptContinuationVariableReducer,
    ReduceCheckEqualsInternalizedStringContinuationVariableReducer, ReduceCheckHomomorphicContinuationVariableReducer,
    ReduceCheckMapsContinuationVariableReducer, ReduceCheckTurboshaftTypeOfContinuationVariableReducer,
    ReduceCheckedClosureContinuationVariableReducer, ReduceCommentContinuationVariableReducer,
    ReduceCompareMapsContinuationVariableReducer, ReduceComparison,
    ReduceComparisonContinuationExplicitTruncationReducer, ReduceConstantContinuationExplicitTruncationReducer,
    ReduceConvertContinuationVariableReducer, ReduceConvertJSPrimitiveToObjectContinuationVariableReducer,
    ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer,
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer,
    ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer,
    ReduceConvertWordToSmiOrDeoptContinuationVariableReducer, ReduceDebugBreakContinuationVariableReducer,
    ReduceDeoptimizeContinuationVariableReducer, ReduceDeoptimizeIfContinuationVariableReducer,
    ReduceDoubleArrayMinMaxContinuationVariableReducer, ReduceEnsureWritableFastElementsContinuationVariableReducer,
    ReduceFastApiCallContinuationVariableReducer, ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer,
    ReduceFloat64SameValueContinuationVariableReducer, ReduceFloatBinopContinuationExplicitTruncationReducer,
    ReduceFloatIsContinuationVariableReducer, ReduceFloatUnaryContinuationVariableReducer,
    ReduceFrameConstantContinuationVariableReducer, ReduceFrameStateContinuationExplicitTruncationReducer,
    ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer,
    ReduceGotoContinuationExplicitTruncationReducer, ReduceJSStackCheckContinuationExplicitTruncationReducer,
    ReduceLoadContinuationExplicitTruncationReducer, ReduceLoadDataViewElementContinuationVariableReducer,
    ReduceLoadDictionaryFieldContinuationVariableReducer,
    ReduceLoadExternalPointerContinuationExplicitTruncationReducer, ReduceLoadFieldByIndexContinuationVariableReducer,
    ReduceLoadMessageContinuationVariableReducer, ReduceLoadRootRegisterContinuationExplicitTruncationReducer,
    ReduceLoadStackArgumentContinuationVariableReducer, ReduceLoadStackPointerContinuationVariableReducer,
    ReduceLoadTrustedPointerContinuationVariableReducer, ReduceLoadTypedElementContinuationVariableReducer,
    ReduceMajorGCForCompilerTestingContinuationExplicitTruncationReducer,
    ReduceMakeTupleContinuationExplicitTruncationReducer, ReduceMaybeGrowFastElementsContinuationVariableReducer,
    ReduceMemoryBarrierContinuationVariableReducer, ReduceNewArgumentsElementsContinuationVariableReducer,
    ReduceNewArrayContinuationVariableReducer, ReduceNewConsStringContinuationVariableReducer,
    ReduceObjectIsContinuationVariableReducer, ReduceObjectIsNumericValueContinuationVariableReducer,
    ReduceOsrValueContinuationVariableReducer, ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
    ReduceOverflowCheckedUnaryContinuationVariableReducer, ReduceParameterContinuationExplicitTruncationReducer,
    ReducePendingLoopPhiContinuationExplicitTruncationReducer, ReducePhiContinuationExplicitTruncationReducer,
    ReducePrepareForLoopContinuationVariableReducer, ReduceProjectionContinuationExplicitTruncationReducer,
    ReduceRetainContinuationExplicitTruncationReducer, ReduceReturnContinuationExplicitTruncationReducer,
    ReduceRttCanonContinuationExplicitTruncationReducer, ReduceRuntimeAbortContinuationVariableReducer,
    ReduceSameValueContinuationVariableReducer, ReduceSelectContinuationExplicitTruncationReducer,
    ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer,
    ReduceSetStackPointerContinuationVariableReducer, ReduceShiftContinuationExplicitTruncationReducer,
    ReduceSimd128BinopContinuationExplicitTruncationReducer,
    ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer, ReduceSimd128ReplaceLaneContinuationVariableReducer,
    ReduceSimd128ShiftContinuationExplicitTruncationReducer, ReduceSimd128SplatContinuationExplicitTruncationReducer,
    ReduceSimd128TernaryContinuationVariableReducer, ReduceSimd128TestContinuationVariableReducer,
    ReduceSimd128UnaryContinuationExplicitTruncationReducer, ReduceStackPointerGreaterThanContinuationVariableReducer,
    ReduceStackSlotContinuationVariableReducer, ReduceStaticAssertContinuationVariableReducer,
    ReduceStoreContinuationExplicitTruncationReducer, ReduceStoreDataViewElementContinuationVariableReducer,
    ReduceStoreMessageContinuationVariableReducer, ReduceStoreTypedElementContinuationVariableReducer,
    ReduceStringAtContinuationExplicitTruncationReducer, ReduceStringComparisonContinuationVariableReducer,
    ReduceStringConcatContinuationVariableReducer, ReduceStringFromCodePointAtContinuationVariableReducer,
    ReduceStringIndexOfContinuationVariableReducer, ReduceStringLengthContinuationExplicitTruncationReducer,
    ReduceStringLocaleCompareIntlContinuationVariableReducer,
    ReduceStringOrOddballStrictEqualContinuationVariableReducer, ReduceStringSubstringContinuationVariableReducer,
    ReduceStringToCaseIntlContinuationVariableReducer, ReduceSwitchContinuationExplicitTruncationReducer,
    ReduceTaggedBitcastContinuationExplicitTruncationReducer, ReduceTailCallContinuationVariableReducer,
    ReduceTransitionAndStoreArrayElementContinuationVariableReducer,
    ReduceTransitionElementsKindContinuationVariableReducer,
    ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer, ReduceTrapIfContinuationVariableReducer,
    ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer,
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer, ReduceTryChangeContinuationVariableReducer,
    ReduceTypedArrayLengthContinuationVariableReducer, ReduceUnreachableContinuationExplicitTruncationReducer,
    ReduceWeakCollectionGetContinuationVariableReducer, ReduceWord32PairBinopContinuationVariableReducer,
    ReduceWordBinopContinuationExplicitTruncationReducer, ReduceWordBinopDeoptOnOverflowContinuationVariableReducer,
    ReduceWordUnaryContinuationVariableReducer, UniformReducerAdapter, UniformReducerAdapterExplicitTruncationReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::utility::integer_sequence_6;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{JSPrimitive, Union};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

/// This reducer adds explicit int64 -> int32 truncation operations. This is
/// needed as Turbofan does not have an explicit truncation operation.
/// TODO(12783): Once the Turboshaft graph is not created from Turbofan, this
/// reducer can be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer {
    pub base: UniformReducerAdapterExplicitTruncationReducer,
    pub inputs_rep_storage: ZoneVector<MaybeRegisterRepresentation>,
    pub storage: SmallVector<usize, 32>,
}

rt::derives!(ExplicitTruncationReducer, base: UniformReducerAdapterExplicitTruncationReducer);

impl ExplicitTruncationReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        UniformReducerAdapterExplicitTruncationReducer::construct(self);
        self.m().inputs_rep_storage = ZoneVector::<MaybeRegisterRepresentation>::new(self.asm().phase_zone());
        self.storage.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.storage.destroy();
        UniformReducerAdapterExplicitTruncationReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerSimplifiedOptimizationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_operation_abort_csa_dcheck(&self, args: V<String>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_abort_csa_dcheck_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceAbortCSADcheckContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::AbortCSADcheck as u8 },
            ReduceAbortCSADcheckContinuationVariableReducer,
            V<String>,
        >, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence<usize>, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::AbortCSADcheck as u8 },
                ReduceAbortCSADcheckContinuationVariableReducer,
                V<String>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate(
        &self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_allocate_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceAllocateContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureAllocate, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureAllocate { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_arguments_length(&self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_arguments_length_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceArgumentsLengthContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureGraphEmitter<
            { Opcode::ArgumentsLength as u8 },
            ReduceArgumentsLengthContinuationVariableReducer,
            ArgumentsLengthOpKind,
            i32,
        >, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_2<usize>, 1, (), (), ()>(
            ReduceOperationClosureGraphEmitter::<
                { Opcode::ArgumentsLength as u8 },
                ReduceArgumentsLengthContinuationVariableReducer,
                ArgumentsLengthOpKind,
                i32,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_rmw(
        &self,
        args: V<Any>,
        args_2: V<Word64>,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_atomic_rmw_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_atomic_rmw_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceAtomicRMWContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation
            .explode_identity_mapper(ReduceOperationClosureAtomicRMW { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair(
        &self,
        args: V<Word64>,
        args_2: OptionalV<Word64>,
        args_3: OptionalV<Word32>,
        args_4: OptionalV<Word32>,
        args_5: OptionalV<Word32>,
        args_6: OptionalV<Word32>,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_atomic_word32_pair_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_atomic_word32_pair_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceAtomicWord32PairContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_identity_mapper(ReduceOperationClosureAtomicWord32Pair { this_: self.p() }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_binop(
        &self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: V<EagerFrameState>,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_bigint_binop_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBigIntBinopContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureBigIntBinop, IdentityMapper, OpIndex, integer_sequence_3<usize>, integer_sequence_1, 1, 2, 0, (), (), (), (), ()>(ReduceOperationClosureBigIntBinop { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison(
        &self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_bigint_comparison_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBigIntComparisonContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureBigIntComparison, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence_1, 1, 0, (), (), ()>(ReduceOperationClosureBigIntComparison { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary(&self, args: V<BigInt>, args_2: BigIntUnaryOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_bigint_unary_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBigIntUnaryContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureBigIntUnary, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureBigIntUnary { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64(
        &self,
        args: V<Word32>,
        args_2: V<Word32>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_bitcast_word32_pair_to_float64_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBitcastWord32PairToFloat64ContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureBitcastWord32PairToFloat64, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence<usize>, 1, (), (), ()>(ReduceOperationClosureBitcastWord32PairToFloat64 { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        &self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_branch_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBranchContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureBranch, IdentityMapper, OpIndex, integer_sequence_1, integer_sequence_3<usize>, 0, 1, 2, (), (), (), (), ()>(ReduceOperationClosureBranch { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_call(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_call_op(self.storage.p(), args, args_2, args_3, args_4, args_5);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_call_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCallContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_3::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode(ReduceOperationClosureCall { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_catch_block_begin(&self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_catch_block_begin_op(self.storage.p());
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCatchBlockBeginContinuationVariableReducer::new(self.p().cast())
                .reduce::<AssemblerSimplifiedOptimizationReducer, List1AssemblerOpInterface>()
                .base;
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_8::<ReduceOperationClosureStackBottom<
            { Opcode::CatchBlockBegin as u8 },
            ReduceCatchBlockBeginContinuationVariableReducer,
        >, IdentityMapper, IdentityMapper, OpIndex, ()>(
            ReduceOperationClosureStackBottom::<
                { Opcode::CatchBlockBegin as u8 },
                ReduceCatchBlockBeginContinuationVariableReducer,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation<Ts3: Copy, Ts4: Copy, T: Copy>(
        &self,
        args: V<T>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Ts3,
        args_5: Ts4,
    ) -> OpIndex
    where
        Ptr<SmallVector<usize, 32>>: CreateOperationFloat32<T, Ts3, Ts4, V<T>>,
        UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>:
            ReduceChange<V<T>, Ts3, Ts4>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <Ptr<SmallVector<usize, 32>> as CreateOperationFloat32<T, Ts3, Ts4, V<T>>>::create_operation(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceChangeContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<V<T>, Ts3, Ts4, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_4::<ReduceOperationClosure_3<
            { Opcode::Change as u8 },
            ReduceChangeContinuationExplicitTruncationReducer,
            V<T>,
            ChangeOpKind,
            ChangeOpAssumption,
            Ts3,
            Ts4,
        >, IdentityMapper, OpIndex, integer_sequence_1, integer_sequence_4<usize>, 0, 1, 2, 3, (), (), ()>(
            ReduceOperationClosure_3::<
                { Opcode::Change as u8 },
                ReduceChangeContinuationExplicitTruncationReducer,
                V<T>,
                ChangeOpKind,
                ChangeOpAssumption,
                Ts3,
                Ts4,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt(
        &self,
        args: V<Untagged>,
        args_2: V<EagerFrameState>,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_change_or_deopt_op(self.storage.p(), args, args_2, args_3, args_4, args_5);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceChangeOrDeoptContinuationVariableReducer::new(self.p().cast())
                .reduce_explicit_truncation_reducer(args, args_2, args_3, args_4, args_5)
                .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_4::<ReduceOperationClosureChangeOrDeopt, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_3<usize>, 1, 0, 1, 2, (), (), ()>(ReduceOperationClosureChangeOrDeopt { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_check_equals_internalized_string(
        &self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<EagerFrameState>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_check_equals_internalized_string_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCheckEqualsInternalizedStringContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureCheckEqualsInternalizedString, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_3<usize>, integer_sequence<usize>, 1, 2, (), (), ()>(ReduceOperationClosureCheckEqualsInternalizedString { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_check_homomorphic(
        &self,
        args: V<HeapObject>,
        args_2: V<EagerFrameState>,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_check_homomorphic_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCheckHomomorphicContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6, args_7,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_7::<ReduceOperationClosureCheckHomomorphic, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_5<usize>, 0, 1, 2, 3, 4, ()>(ReduceOperationClosureCheckHomomorphic { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maps(
        &self,
        args: V<HeapObject>,
        args_2: V<EagerFrameState>,
        args_3: OptionalV<Map>,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_check_maps_op(self.storage.p(), args, args_2, args_3, args_4, args_5, args_6);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_check_maps_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCheckMapsContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation
            .explode_identity_mapper(ReduceOperationClosureCheckMaps { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_check_turboshaft_type_of(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_check_turboshaft_type_of_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCheckTurboshaftTypeOfContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureCheckTurboshaftTypeOf, IdentityMapper, OpIndex, integer_sequence_1, integer_sequence_3<usize>, 0, 1, 2, (), (), (), (), ()>(ReduceOperationClosureCheckTurboshaftTypeOf { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_checked_closure(
        &self,
        args: V<Object>,
        args_2: V<EagerFrameState>,
        args_3: Handle_2<FeedbackCell>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_checked_closure_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCheckedClosureContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureCheckedClosure, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence_1, 1, 0, (), (), ()>(ReduceOperationClosureCheckedClosure { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_comment(&self, args: Ptr<i8>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_comment_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCommentContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::Comment as u8 },
            ReduceCommentContinuationVariableReducer,
            Ptr<i8>,
        >, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_1, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::Comment as u8 },
                ReduceCommentContinuationVariableReducer,
                Ptr<i8>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_compare_maps(
        &self,
        args: V<HeapObject>,
        args_2: OptionalV<Map>,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_compare_maps_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_compare_maps_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCompareMapsContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_identity_mapper(
            ReduceOperationClosureCompareMaps { this_: self.p(), _of: PhantomData },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_comparison<Ts0: Copy, Ts3: Copy>(
        &self,
        args: Ts0,
        args_2: Ts0,
        args_3: ComparisonOpKind,
        args_4: Ts3,
    ) -> OpIndex
    where
        Ptr<SmallVector<usize, 32>>: CreateOperationWord<Ts0, Ts3>,
        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1AssemblerOpInterface>>:
            ReduceComparison<Ts0, Ts3>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <Ptr<SmallVector<usize, 32>> as CreateOperationWord<Ts0, Ts3>>::create_operation(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceComparisonContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosure_2<
            { Opcode::Comparison as u8 },
            ReduceComparisonContinuationExplicitTruncationReducer,
            Ts0,
            Ts0,
            ComparisonOpKind,
            Ts3,
        >, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_2<usize>, 1, 0, 1, (), (), (), (), ()>(
            ReduceOperationClosure_2::<
                { Opcode::Comparison as u8 },
                ReduceComparisonContinuationExplicitTruncationReducer,
                Ts0,
                Ts0,
                ComparisonOpKind,
                Ts3,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_constant<Ts1: Copy>(&self, args: ConstantOpKind, args_2: Ts1) -> OpIndex
    where
        Ptr<SmallVector<usize, 32>>: CreateOperation<Ts1>,
        Graph: AddArgumentsLengthOpKind<ConstantOpKind, Ts1, ConstantOp, 0>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            <Ptr<SmallVector<usize, 32>> as CreateOperation<Ts1>>::create_operation(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConstantContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureGraphEmitter<
            { Opcode::Constant as u8 },
            ReduceConstantContinuationExplicitTruncationReducer,
            ConstantOpKind,
            Ts1,
        >, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_2<usize>, 1, (), (), ()>(
            ReduceOperationClosureGraphEmitter::<
                { Opcode::Constant as u8 },
                ReduceConstantContinuationExplicitTruncationReducer,
                ConstantOpKind,
                Ts1,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert(
        &self,
        args: V<Object>,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertContinuationVariableReducer::new(self.p().cast())
                .reduce_explicit_truncation_reducer(args, args_2, args_3)
                .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureConvert, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureConvert { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object(
        &self,
        args: V<JSPrimitive>,
        args_2: V<Context>,
        args_3: V<JSGlobalProxy>,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_convert_js_primitive_to_object_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertJSPrimitiveToObjectContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureConvertJSPrimitiveToObject, IdentityMapper, OpIndex, integer_sequence_3<usize>, integer_sequence_1, 1, 2, 0, (), (), (), (), ()>(ReduceOperationClosureConvertJSPrimitiveToObject { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged(
        &self,
        args: V<JSPrimitive>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_js_primitive_to_untagged_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureConvertJSPrimitiveToUntagged, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureConvertJSPrimitiveToUntagged { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_or_deopt(
        &self,
        args: V<Object>,
        args_2: V<EagerFrameState>,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_js_primitive_to_untagged_or_deopt_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5, args_6,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_6::<ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_4<usize>, 0, 1, 2, 3, ()>(ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive(
        &self,
        args: V<Untagged>,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_untagged_to_js_primitive_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_4::<ReduceOperationClosureConvertUntaggedToJSPrimitive, IdentityMapper, OpIndex, integer_sequence_1, integer_sequence_4<usize>, 0, 1, 2, 3, (), (), ()>(ReduceOperationClosureConvertUntaggedToJSPrimitive { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt(
        &self,
        args: V<Word>,
        args_2: V<EagerFrameState>,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_convert_word_to_smi_or_deopt_op(self.storage.p(), args, args_2, args_3, args_4, args_5);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertWordToSmiOrDeoptContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_4::<ReduceOperationClosureConvertWordToSmiOrDeopt, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_3<usize>, 1, 0, 1, 2, (), (), ()>(ReduceOperationClosureConvertWordToSmiOrDeopt { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_break(&self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_debug_break_op(self.storage.p());
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDebugBreakContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_8::<ReduceOperationClosureStackBottom<
            { Opcode::DebugBreak as u8 },
            ReduceDebugBreakContinuationVariableReducer,
        >, IdentityMapper, IdentityMapper, OpIndex, ()>(
            ReduceOperationClosureStackBottom::<
                { Opcode::DebugBreak as u8 },
                ReduceDebugBreakContinuationVariableReducer,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize(
        &self,
        args: V<EagerFrameState>,
        args_2: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_deoptimize_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDeoptimizeContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureDeoptimize, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureDeoptimize { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if(
        &self,
        args: V<Word32>,
        args_2: V<EagerFrameState>,
        args_3: bool,
        args_4: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_deoptimize_if_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDeoptimizeIfContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureDeoptimizeIf, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_2<usize>, 1, 0, 1, (), (), (), (), ()>(ReduceOperationClosureDeoptimizeIf { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max(
        &self,
        args: V<JSArray>,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_double_array_min_max_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDoubleArrayMinMaxContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureDoubleArrayMinMax, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureDoubleArrayMinMax { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_ensure_writable_fast_elements(&self, args: V<Object>, args_2: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_ensure_writable_fast_elements_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceEnsureWritableFastElementsContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureEnsureWritableFastElements, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence<usize>, 1, (), (), ()>(ReduceOperationClosureEnsureWritableFastElements { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_fast_api_call(
        &self,
        args: V<LazyFrameState>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: Ptr<FastApiCallParameters>,
        args_6: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_fast_api_call_op(self.storage.p(), args, args_2, args_3, args_4, args_5, args_6);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_fast_api_call_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFastApiCallContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_identity_mapper(
            ReduceOperationClosureFastApiCall { this_: self.p(), _of: PhantomData },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry(
        &self,
        args: V<Object>,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_find_ordered_hash_entry_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureFindOrderedHashEntry, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence_1, 1, 0, (), (), ()>(ReduceOperationClosureFindOrderedHashEntry { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_float64_same_value(&self, args: V<Float64>, args_2: V<Float64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float64_same_value_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFloat64SameValueContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureFloat64SameValue, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence<usize>, 1, (), (), ()>(ReduceOperationClosureFloat64SameValue { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_float_binop<const N: usize>(
        &self,
        args: V<FloatWithBits<N>>,
        args_2: V<FloatWithBits<N>>,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex
    where
        V<Float>: New<V<FloatWithBits<N>>, FloatWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_binop_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFloatBinopContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosure_2<
            { Opcode::FloatBinop as u8 },
            ReduceFloatBinopContinuationExplicitTruncationReducer,
            V<FloatWithBits<N>>,
            V<FloatWithBits<N>>,
            FloatBinopOpKind,
            FloatRepresentation,
        >, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_2<usize>, 1, 0, 1, (), (), (), (), ()>(
            ReduceOperationClosure_2::<
                { Opcode::FloatBinop as u8 },
                ReduceFloatBinopContinuationExplicitTruncationReducer,
                V<FloatWithBits<N>>,
                V<FloatWithBits<N>>,
                FloatBinopOpKind,
                FloatRepresentation,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is(
        &self,
        args: V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_is_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFloatIsContinuationVariableReducer::new(self.p().cast()).reduce_2::<_, ValueNumberingReducer<
                AssemblerOpInterfaceSimplifiedOptimizationReducer,
            >>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureFloatIs, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureFloatIs { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary<const N: usize>(
        &self,
        args: V<FloatWithBits<N>>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        V<Float>: New<V<FloatWithBits<N>>, FloatWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_unary_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFloatUnaryContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosure<{ Opcode::FloatUnary as u8 }, ReduceFloatUnaryContinuationVariableReducer, V<FloatWithBits<N>>, FloatUnaryOpKind, FloatRepresentation>, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosure::<{ Opcode::FloatUnary as u8 }, ReduceFloatUnaryContinuationVariableReducer, V<FloatWithBits<N>>, FloatUnaryOpKind, FloatRepresentation> { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant(&self, args: FrameConstantOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_frame_constant_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFrameConstantContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::FrameConstant as u8 },
            ReduceFrameConstantContinuationVariableReducer,
            FrameConstantOpKind,
        >, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_1, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::FrameConstant as u8 },
                ReduceFrameConstantContinuationVariableReducer,
                FrameConstantOpKind,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_frame_state_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_frame_state_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFrameStateContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_3::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode(ReduceOperationClosureFrameState { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data(&self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_get_continuation_preserved_embedder_data_op(self.storage.p());
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_8::<ReduceOperationClosureStackBottom<
            { Opcode::GetContinuationPreservedEmbedderData as u8 },
            ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer,
        >, IdentityMapper, IdentityMapper, OpIndex, ()>(
            ReduceOperationClosureStackBottom::<
                { Opcode::GetContinuationPreservedEmbedderData as u8 },
                ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_goto(&self, args: Ptr<Block>, args_2: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_goto_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceGotoContinuationExplicitTruncationReducer::new(self.p().cast()).reduce(args, args_2).base;
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureGraphEmitter<
            { Opcode::Goto as u8 },
            ReduceGotoContinuationExplicitTruncationReducer,
            Ptr<Block>,
            bool,
        >, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_2<usize>, 1, (), (), ()>(
            ReduceOperationClosureGraphEmitter::<
                { Opcode::Goto as u8 },
                ReduceGotoContinuationExplicitTruncationReducer,
                Ptr<Block>,
                bool,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_js_stack_check(
        &self,
        args: V<Context>,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_js_stack_check_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_js_stack_check_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceJSStackCheckContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_identity_mapper(
            ReduceOperationClosureJSStackCheck { this_: self.p(), _of: PhantomData },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_op(self.storage.p(), args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_load_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6, args_7,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_identity_mapper(ReduceOperationClosureLoad { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element(
        &self,
        args: V<Object>,
        args_2: V<Word64>,
        args_3: V<Word64>,
        args_4: V<Word32>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_data_view_element_op(self.storage.p(), args, args_2, args_3, args_4, args_5);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_5();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadDataViewElementContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_4::<ReduceOperationClosureLoadDataViewElement, IdentityMapper, OpIndex, integer_sequence_4<usize>, integer_sequence_1, 1, 2, 3, 0, (), (), ()>(ReduceOperationClosureLoadDataViewElement { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field(
        &self,
        args: V<JSReceiver>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: V<LazyFrameState>,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_dictionary_field_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_5();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadDictionaryFieldContinuationVariableReducer::new(self.p().cast()).reduce_2::<_, _, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, { OperationT::<LoadDictionaryFieldOp>::OPCODE as u8 }>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_8::<ReduceOperationClosureLoadDictionaryField, IdentityMapper, OpIndex, ()>(
            ReduceOperationClosureLoadDictionaryField { this_: self.p(), _of: PhantomData },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer(
        &self,
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_external_pointer_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadExternalPointerContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureLoadExternalPointer, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureLoadExternalPointer { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_load_field_by_index(&self, args: V<Object>, args_2: V<Word32>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_field_by_index_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadFieldByIndexContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureLoadFieldByIndex, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence<usize>, 1, (), (), ()>(ReduceOperationClosureLoadFieldByIndex { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_load_message(&self, args: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_message_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadMessageContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::LoadMessage as u8 },
            ReduceLoadMessageContinuationVariableReducer,
            V<Word64>,
        >, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence<usize>, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::LoadMessage as u8 },
                ReduceLoadMessageContinuationVariableReducer,
                V<Word64>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register(&self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_root_register_op(self.storage.p());
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadRootRegisterContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_8::<ReduceOperationClosureStackBottom<
            { Opcode::LoadRootRegister as u8 },
            ReduceLoadRootRegisterContinuationExplicitTruncationReducer,
        >, IdentityMapper, IdentityMapper, OpIndex, ()>(
            ReduceOperationClosureStackBottom::<
                { Opcode::LoadRootRegister as u8 },
                ReduceLoadRootRegisterContinuationExplicitTruncationReducer,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_argument(&self, args: V<Word64>, args_2: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_stack_argument_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadStackArgumentContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureLoadStackArgument, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence<usize>, 1, (), (), ()>(ReduceOperationClosureLoadStackArgument { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_pointer(&self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_stack_pointer_op(self.storage.p());
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadStackPointerContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_8::<ReduceOperationClosureStackBottom<
            { Opcode::LoadStackPointer as u8 },
            ReduceLoadStackPointerContinuationVariableReducer,
        >, IdentityMapper, IdentityMapper, OpIndex, ()>(
            ReduceOperationClosureStackBottom::<
                { Opcode::LoadStackPointer as u8 },
                ReduceLoadStackPointerContinuationVariableReducer,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer(
        &self,
        args: V<HeapObject>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_trusted_pointer_op(self.storage.p(), args, args_2, args_3, args_4, args_5);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadTrustedPointerContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_4::<ReduceOperationClosureLoadTrustedPointer, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_3<usize>, 1, 0, 1, 2, (), (), ()>(ReduceOperationClosureLoadTrustedPointer { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element(
        &self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<Word64>,
        args_4: V<Word64>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_typed_element_op(self.storage.p(), args, args_2, args_3, args_4, args_5);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_5();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadTypedElementContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_4::<ReduceOperationClosureLoadTypedElement, IdentityMapper, OpIndex, integer_sequence_4<usize>, integer_sequence_1, 1, 2, 3, 0, (), (), ()>(ReduceOperationClosureLoadTypedElement { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing(&self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_major_gc_for_compiler_testing_op(self.storage.p());
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceMajorGCForCompilerTestingContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_8::<ReduceOperationClosureStackBottom<
            { Opcode::MajorGCForCompilerTesting as u8 },
            ReduceMajorGCForCompilerTestingContinuationExplicitTruncationReducer,
        >, IdentityMapper, IdentityMapper, OpIndex, ()>(
            ReduceOperationClosureStackBottom::<
                { Opcode::MajorGCForCompilerTesting as u8 },
                ReduceMajorGCForCompilerTestingContinuationExplicitTruncationReducer,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple(&self, args: Vector<V<Any>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_make_tuple_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_make_tuple_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceMakeTupleContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_vector::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation
            .explode_identity_mapper(ReduceOperationClosureMakeTuple { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements(
        &self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<Word32>,
        args_4: V<Word32>,
        args_5: V<EagerFrameState>,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_maybe_grow_fast_elements_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_6();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceMaybeGrowFastElementsContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6, args_7,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_7::<ReduceOperationClosureMaybeGrowFastElements, IdentityMapper, OpIndex, integer_sequence_5<usize>, integer_sequence_2<usize>, 2, 3, 4, 0, 1, ()>(ReduceOperationClosureMaybeGrowFastElements { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_barrier(&self, args: AtomicMemoryOrder) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_memory_barrier_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceMemoryBarrierContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::MemoryBarrier as u8 },
            ReduceMemoryBarrierContinuationVariableReducer,
            AtomicMemoryOrder,
        >, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_1, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::MemoryBarrier as u8 },
                ReduceMemoryBarrierContinuationVariableReducer,
                AtomicMemoryOrder,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_new_arguments_elements(
        &self,
        args: V<Smi>,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_new_arguments_elements_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceNewArgumentsElementsContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureNewArgumentsElements, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureNewArgumentsElements { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array(
        &self,
        args: V<Word64>,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_new_array_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceNewArrayContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureNewArray, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureNewArray { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_new_cons_string(
        &self,
        args: V<Word32>,
        args_2: V<String>,
        args_3: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_new_cons_string_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceNewConsStringContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureNewConsString, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_3<usize>, integer_sequence<usize>, 1, 2, (), (), ()>(ReduceOperationClosureNewConsString { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is(
        &self,
        args: V<Object>,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_object_is_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceObjectIsContinuationVariableReducer::new(self.p().cast())
                .reduce_explicit_truncation_reducer(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureObjectIs, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureObjectIs { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_numeric_value(
        &self,
        args: V<Object>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_object_is_numeric_value_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceObjectIsNumericValueContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureObjectIsNumericValue, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureObjectIsNumericValue { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_osr_value(&self, args: i32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_osr_value_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceOsrValueContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::OsrValue as u8 },
            ReduceOsrValueContinuationVariableReducer,
            i32,
        >, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_1, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::OsrValue as u8 },
                ReduceOsrValueContinuationVariableReducer,
                i32,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop<const N: usize>(
        &self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        V<Word>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_overflow_checked_binop_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosure_2<
            { Opcode::OverflowCheckedBinop as u8 },
            ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
            V<WordWithBits<N>>,
            V<WordWithBits<N>>,
            OverflowCheckedBinopOpKind,
            WordRepresentation,
        >, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_2<usize>, 1, 0, 1, (), (), (), (), ()>(
            ReduceOperationClosure_2::<
                { Opcode::OverflowCheckedBinop as u8 },
                ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                OverflowCheckedBinopOpKind,
                WordRepresentation,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_unary<const N: usize>(
        &self,
        args: V<WordWithBits<N>>,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        V<Word>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_overflow_checked_unary_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceOverflowCheckedUnaryContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosure<{ Opcode::OverflowCheckedUnary as u8 }, ReduceOverflowCheckedUnaryContinuationVariableReducer, V<WordWithBits<N>>, OverflowCheckedUnaryOpKind, WordRepresentation>, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosure::<{ Opcode::OverflowCheckedUnary as u8 }, ReduceOverflowCheckedUnaryContinuationVariableReducer, V<WordWithBits<N>>, OverflowCheckedUnaryOpKind, WordRepresentation> { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter(
        &self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: Ptr<i8>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_parameter_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceParameterContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureParameter, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_3<usize>, 1, 2, (), (), ()>(ReduceOperationClosureParameter { this_: self.p(), _of: PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi(&self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_pending_loop_phi_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReducePendingLoopPhiContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureGraphEmitter<
            { Opcode::PendingLoopPhi as u8 },
            ReducePendingLoopPhiContinuationExplicitTruncationReducer,
            OpIndex,
            RegisterRepresentation,
        >, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(
            ReduceOperationClosureGraphEmitter::<
                { Opcode::PendingLoopPhi as u8 },
                ReducePendingLoopPhiContinuationExplicitTruncationReducer,
                OpIndex,
                RegisterRepresentation,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_phi(&self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_phi_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_phi_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReducePhiContinuationExplicitTruncationReducer::new(self.p().cast()).reduce(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode(ReduceOperationClosurePhi { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop(
        &self,
        args: V<EagerFrameState>,
        args_2: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_prepare_for_loop_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReducePrepareForLoopContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosurePrepareForLoop, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosurePrepareForLoop { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_projection(
        &self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_projection_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceProjectionContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureProjection, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureProjection { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_retain(&self, args: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_retain_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceRetainContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::Retain as u8 },
            ReduceRetainContinuationExplicitTruncationReducer,
            V<Object>,
        >, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence<usize>, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::Retain as u8 },
                ReduceRetainContinuationExplicitTruncationReducer,
                V<Object>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_return(&self, args: V<Word32>, args_2: Vector<OpIndex>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_return_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_return_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceReturnContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation
            .explode_identity_mapper(ReduceOperationClosureReturn { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon(&self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_rtt_canon_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceRttCanonContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureRttCanon, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureRttCanon { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_runtime_abort(&self, args: AbortReason) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_runtime_abort_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceRuntimeAbortContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::RuntimeAbort as u8 },
            ReduceRuntimeAbortContinuationVariableReducer,
            AbortReason,
        >, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_1, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::RuntimeAbort as u8 },
                ReduceRuntimeAbortContinuationVariableReducer,
                AbortReason,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_same_value(
        &self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_same_value_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSameValueContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureSameValue, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence_1, 1, 0, (), (), ()>(ReduceOperationClosureSameValue { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_select<T: Copy, U: Copy>(
        &self,
        args: V<Word32>,
        args_2: V<T>,
        args_3: V<U>,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex
    where
        Ptr<SmallVector<usize, 32>>: CreateOperationWord32Undefined<T, U, V<T>, V<U>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            <Ptr<SmallVector<usize, 32>> as CreateOperationWord32Undefined<T, U, V<T>, V<U>>>::create_operation(
                self.storage.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSelectContinuationExplicitTruncationReducer::new(self.p().cast()).reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, { OperationT::<SelectOp>::OPCODE as u8 }>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_6::<ReduceOperationClosureV<
            { Opcode::Select as u8 },
            ReduceSelectContinuationExplicitTruncationReducer,
            V<Word32>,
            V<T>,
            V<U>,
            RegisterRepresentation,
            BranchHint,
            SelectOpImplementation,
        >, IdentityMapper, OpIndex, integer_sequence_3<usize>, integer_sequence_3<usize>, 2, 0, 1, 2, ()>(
            ReduceOperationClosureV::<
                { Opcode::Select as u8 },
                ReduceSelectContinuationExplicitTruncationReducer,
                V<Word32>,
                V<T>,
                V<U>,
                RegisterRepresentation,
                BranchHint,
                SelectOpImplementation,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_set_continuation_preserved_embedder_data(&self, args: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_set_continuation_preserved_embedder_data_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::SetContinuationPreservedEmbedderData as u8 },
            ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer,
            V<Object>,
        >, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence<usize>, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::SetContinuationPreservedEmbedderData as u8 },
                ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer,
                V<Object>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_set_stack_pointer(&self, args: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_set_stack_pointer_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSetStackPointerContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::SetStackPointer as u8 },
            ReduceSetStackPointerContinuationVariableReducer,
            V<Word64>,
        >, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence<usize>, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::SetStackPointer as u8 },
                ReduceSetStackPointerContinuationVariableReducer,
                V<Word64>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_shift<T: Copy>(
        &self,
        args: V<T>,
        args_2: V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        Ptr<SmallVector<usize, 32>>: CreateOperationWord32<T, V<T>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <Ptr<SmallVector<usize, 32>> as CreateOperationWord32<T, V<T>>>::create_operation(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceShiftContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosure_2<
            { Opcode::Shift as u8 },
            ReduceShiftContinuationExplicitTruncationReducer,
            V<T>,
            V<Word32>,
            ShiftOpKind,
            WordRepresentation,
        >, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_2<usize>, 1, 0, 1, (), (), (), (), ()>(
            ReduceOperationClosure_2::<
                { Opcode::Shift as u8 },
                ReduceShiftContinuationExplicitTruncationReducer,
                V<T>,
                V<Word32>,
                ShiftOpKind,
                WordRepresentation,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_binop(
        &self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_simd128_binop_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128BinopContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureSimd128Binop, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence_1, 1, 0, (), (), ()>(ReduceOperationClosureSimd128Binop { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane(
        &self,
        args: V<Simd128>,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_simd128_extract_lane_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureSimd128ExtractLane, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureSimd128ExtractLane { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane(
        &self,
        args: V<Simd128>,
        args_2: V<Any>,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_simd128_replace_lane_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128ReplaceLaneContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureSimd128ReplaceLane, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_2<usize>, 1, 0, 1, (), (), (), (), ()>(ReduceOperationClosureSimd128ReplaceLane { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift(
        &self,
        args: V<Simd128>,
        args_2: V<Word32>,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_simd128_shift_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128ShiftContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureSimd128Shift, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence_1, 1, 0, (), (), ()>(ReduceOperationClosureSimd128Shift { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat(&self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_simd128_splat_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128SplatContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureSimd128Splat, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureSimd128Splat { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary(
        &self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: V<Simd128>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_simd128_ternary_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128TernaryContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureSimd128Ternary, IdentityMapper, OpIndex, integer_sequence_3<usize>, integer_sequence_1, 1, 2, 0, (), (), (), (), ()>(ReduceOperationClosureSimd128Ternary { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test(&self, args: V<Simd128>, args_2: Simd128TestOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_simd128_test_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128TestContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureSimd128Test, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureSimd128Test { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary(&self, args: V<Simd128>, args_2: Simd128UnaryOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_simd128_unary_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128UnaryContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureSimd128Unary, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureSimd128Unary { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than(
        &self,
        args: V<Word64>,
        args_2: StackCheckKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_stack_pointer_greater_than_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStackPointerGreaterThanContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureStackPointerGreaterThan, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureStackPointerGreaterThan { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot(&self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_stack_slot_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStackSlotContinuationVariableReducer::new(self.p().cast()).reduce_2::<ValueNumberingReducer<
                AssemblerOpInterfaceSimplifiedOptimizationReducer,
            >>(args, args_2, args_3);
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureStackSlot, IdentityMapper, IdentityMapper, OpIndex, integer_sequence<usize>, integer_sequence_3<usize>, 1, 2, (), (), ()>(ReduceOperationClosureStackSlot { this_: self.p(), _of: PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert(&self, args: V<Word32>, args_2: Ptr<i8>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_static_assert_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStaticAssertContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureStaticAssert, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureStaticAssert { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_store(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_store_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_store_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStoreContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_identity_mapper(ReduceOperationClosureStore { this_: self.p() }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element(
        &self,
        args: V<Object>,
        args_2: V<Word64>,
        args_3: V<Word64>,
        args_4: OpIndex,
        args_5: V<Word32>,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_store_data_view_element_op(self.storage.p(), args, args_2, args_3, args_4, args_5, args_6);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_6();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStoreDataViewElementContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_6::<ReduceOperationClosureStoreDataViewElement, IdentityMapper, OpIndex, integer_sequence_5<usize>, integer_sequence_1, 2, 3, 4, 0, ()>(ReduceOperationClosureStoreDataViewElement { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_store_message(&self, args: V<Word64>, args_2: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_store_message_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStoreMessageContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureStoreMessage, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence<usize>, 1, (), (), ()>(ReduceOperationClosureStoreMessage { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element(
        &self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<Word64>,
        args_4: V<Word64>,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_store_typed_element_op(self.storage.p(), args, args_2, args_3, args_4, args_5, args_6);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_6();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStoreTypedElementContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_6::<ReduceOperationClosureStoreTypedElement, IdentityMapper, OpIndex, integer_sequence_5<usize>, integer_sequence_1, 2, 3, 4, 0, ()>(ReduceOperationClosureStoreTypedElement { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at(
        &self,
        args: V<String>,
        args_2: V<Word64>,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_at_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringAtContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureStringAt, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence_1, 1, 0, (), (), ()>(ReduceOperationClosureStringAt { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_string_comparison(
        &self,
        args: V<String>,
        args_2: V<String>,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_comparison_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringComparisonContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureStringComparison, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence_1, 1, 0, (), (), ()>(ReduceOperationClosureStringComparison { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_string_concat(&self, args: V<Smi>, args_2: V<String>, args_3: V<String>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_concat_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringConcatContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureStringConcat, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_3<usize>, integer_sequence<usize>, 1, 2, (), (), ()>(ReduceOperationClosureStringConcat { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_string_from_code_point_at(&self, args: V<String>, args_2: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_from_code_point_at_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringFromCodePointAtContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureStringFromCodePointAt, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence<usize>, 1, (), (), ()>(ReduceOperationClosureStringFromCodePointAt { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_string_index_of(
        &self,
        args: V<String>,
        args_2: V<String>,
        args_3: V<Smi>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_index_of_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringIndexOfContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureStringIndexOf, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_3<usize>, integer_sequence<usize>, 1, 2, (), (), ()>(ReduceOperationClosureStringIndexOf { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_string_length(&self, args: V<String>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_length_op(self.storage.p(), args);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringLengthContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_5::<ReduceOperationClosureGraphEmitter_2<
            { Opcode::StringLength as u8 },
            ReduceStringLengthContinuationExplicitTruncationReducer,
            V<String>,
        >, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence<usize>, ()>(
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::StringLength as u8 },
                ReduceStringLengthContinuationExplicitTruncationReducer,
                V<String>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl(
        &self,
        args: V<JSFunction>,
        args_2: V<Object>,
        args_3: V<Object>,
        args_4: V<Union<String, Undefined>>,
        args_5: V<LazyFrameState>,
        args_6: V<Context>,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_locale_compare_intl_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_string_locale_compare_intl_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringLocaleCompareIntlContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5, args_6, args_7,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_7::<ReduceOperationClosureStringLocaleCompareIntl, IdentityMapper, OpIndex, integer_sequence_6, integer_sequence_1, 2, 3, 4, 5, 0, ()>(ReduceOperationClosureStringLocaleCompareIntl { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_string_or_oddball_strict_equal(
        &self,
        args: V<String>,
        args_2: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_or_oddball_strict_equal_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringOrOddballStrictEqualContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureStringOrOddballStrictEqual, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence<usize>, 1, (), (), ()>(ReduceOperationClosureStringOrOddballStrictEqual { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_string_substring(
        &self,
        args: V<String>,
        args_2: V<Word32>,
        args_3: V<Word32>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_substring_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringSubstringContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureStringSubstring, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_3<usize>, integer_sequence<usize>, 1, 2, (), (), ()>(ReduceOperationClosureStringSubstring { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        &self,
        args: V<String>,
        args_2: V<LazyFrameState>,
        args_3: V<Context>,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_to_case_intl_op(self.storage.p(), args, args_2, args_3, args_4, args_5);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringToCaseIntlContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_4::<ReduceOperationClosureStringToCaseIntl, IdentityMapper, OpIndex, integer_sequence_3<usize>, integer_sequence_2<usize>, 1, 2, 0, 1, (), (), ()>(ReduceOperationClosureStringToCaseIntl { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_switch(
        &self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_switch_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSwitchContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureSwitch, IdentityMapper, OpIndex, integer_sequence_1, integer_sequence_3<usize>, 0, 1, 2, (), (), (), (), ()>(ReduceOperationClosureSwitch { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_tagged_bitcast_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTaggedBitcastContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_op_index_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureTaggedBitcast, IdentityMapper, OpIndex, integer_sequence_1, integer_sequence_3<usize>, 0, 1, 2, (), (), (), (), ()>(ReduceOperationClosureTaggedBitcast { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call(
        &self,
        args: V<CallTarget>,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_tail_call_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_tail_call_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTailCallContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation
            .explode_identity_mapper(ReduceOperationClosureTailCall { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element(
        &self,
        args: V<JSArray>,
        args_2: V<Word64>,
        args_3: V<Any>,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_transition_and_store_array_element_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTransitionAndStoreArrayElementContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5, args_6,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_6::<ReduceOperationClosureTransitionAndStoreArrayElement, IdentityMapper, OpIndex, integer_sequence_3<usize>, integer_sequence_3<usize>, 2, 0, 1, 2, ()>(ReduceOperationClosureTransitionAndStoreArrayElement { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind(
        &self,
        args: V<HeapObject>,
        args_2: ElementsTransition,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_transition_elements_kind_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTransitionElementsKindContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureTransitionElementsKind, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureTransitionElementsKind { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map(
        &self,
        args: V<HeapObject>,
        args_2: V<Map>,
        args_3: V<EagerFrameState>,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_transition_elements_kind_or_check_map_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureTransitionElementsKindOrCheckMap, IdentityMapper, OpIndex, integer_sequence_3<usize>, integer_sequence_1, 1, 2, 0, (), (), (), (), ()>(ReduceOperationClosureTransitionElementsKindOrCheckMap { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if(
        &self,
        args: V<Word32>,
        args_2: OptionalV<EagerFrameState>,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_trap_if_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_trap_if_op();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTrapIfContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation
            .explode_identity_mapper(ReduceOperationClosureTrapIf { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged(
        &self,
        args: V<JSPrimitive>,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_truncate_js_primitive_to_untagged_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer::new(self.p().cast())
                .reduce_explicit_truncation_reducer(args, args_2, args_3)
                .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosureTruncateJSPrimitiveToUntagged, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosureTruncateJSPrimitiveToUntagged { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt(
        &self,
        args: V<JSPrimitive>,
        args_2: V<EagerFrameState>,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_truncate_js_primitive_to_word32_or_deopt_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer::new(self.p().cast())
                .reduce_explicit_truncation_reducer(args, args_2, args_3, args_4)
                .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_2<usize>, 1, 0, 1, (), (), (), (), ()>(ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change(
        &self,
        args: V<Float>,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_try_change_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTryChangeContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosureTryChange, IdentityMapper, OpIndex, integer_sequence_1, integer_sequence_3<usize>, 0, 1, 2, (), (), (), (), ()>(ReduceOperationClosureTryChange { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length(&self, args: V<JSTypedArray>, args_2: ElementsKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_typed_array_length_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTypedArrayLengthContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureTypedArrayLength, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_1, 0, (), (), ()>(ReduceOperationClosureTypedArrayLength { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable(&self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_unreachable_op(self.storage.p());
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_3();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceUnreachableContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        operation.explode_8::<ReduceOperationClosureStackBottom<
            { Opcode::Unreachable as u8 },
            ReduceUnreachableContinuationExplicitTruncationReducer,
        >, IdentityMapper, IdentityMapper, OpIndex, ()>(
            ReduceOperationClosureStackBottom::<
                { Opcode::Unreachable as u8 },
                ReduceUnreachableContinuationExplicitTruncationReducer,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_weak_collection_get(&self, args: V<JSWeakCollection>, args_2: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_weak_collection_get_op(self.storage.p(), args, args_2);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWeakCollectionGetContinuationVariableReducer::new(self.p().cast())
                .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_2::<ReduceOperationClosureWeakCollectionGet, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_2<usize>, integer_sequence<usize>, 1, (), (), ()>(ReduceOperationClosureWeakCollectionGet { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop(
        &self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: V<Word32>,
        args_4: V<Word32>,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word32_pair_binop_op(self.storage.p(), args, args_2, args_3, args_4, args_5);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_5();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWord32PairBinopContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4, args_5,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_4::<ReduceOperationClosureWord32PairBinop, IdentityMapper, OpIndex, integer_sequence_4<usize>, integer_sequence_1, 1, 2, 3, 0, (), (), ()>(ReduceOperationClosureWord32PairBinop { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop<const N: usize>(
        &self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        V<Word>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_binop_op(self.storage.p(), args, args_2, args_3, args_4);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_2();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWordBinopContinuationExplicitTruncationReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3, args_4,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_3::<ReduceOperationClosure_2<
            { Opcode::WordBinop as u8 },
            ReduceWordBinopContinuationExplicitTruncationReducer,
            V<WordWithBits<N>>,
            V<WordWithBits<N>>,
            WordBinopOpKind,
            WordRepresentation,
        >, IdentityMapper, OpIndex, integer_sequence_2<usize>, integer_sequence_2<usize>, 1, 0, 1, (), (), (), (), ()>(
            ReduceOperationClosure_2::<
                { Opcode::WordBinop as u8 },
                ReduceWordBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                WordBinopOpKind,
                WordRepresentation,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            mapper.p(),
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_deopt_on_overflow(
        &self,
        args: V<Word>,
        args_2: V<Word>,
        args_3: V<EagerFrameState>,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_binop_deopt_on_overflow_op(
            self.storage.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut_4();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWordBinopDeoptOnOverflowContinuationVariableReducer::new(self.p().cast())
                .reduce_word(args, args_2, args_3, args_4, args_5, args_6, args_7)
                .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode_7::<ReduceOperationClosureWordBinopDeoptOnOverflow, IdentityMapper, OpIndex, integer_sequence_3<usize>, integer_sequence_4<usize>, 2, 0, 1, 2, 3, ()>(ReduceOperationClosureWordBinopDeoptOnOverflow { this_: self.p(), _of: PhantomData }, mapper.p())
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary<const N: usize>(
        &self,
        args: V<WordWithBits<N>>,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        V<Word>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_unary_op(self.storage.p(), args, args_2, args_3);
        let reps = operation.inputs_rep(self.inputs_rep_storage.p());
        let inputs = operation.inputs_mut();
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = self.asm().input_graph().get(*inputs.index(i)).outputs_rep();
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq(actual_inputs_rep.index(0).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i).m() = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change(
                        self,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWordUnaryContinuationVariableReducer::new(self.p().cast())
                .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                    args, args_2, args_3,
                );
        }
        let mut mapper = rt::room!(IdentityMapper);
        operation.explode::<ReduceOperationClosure<{ Opcode::WordUnary as u8 }, ReduceWordUnaryContinuationVariableReducer, V<WordWithBits<N>>, WordUnaryOpKind, WordRepresentation>, IdentityMapper, Ptr<IdentityMapper>, OpIndex, integer_sequence_1, integer_sequence_2<usize>, 0, 1, (), (), ()>(ReduceOperationClosure::<{ Opcode::WordUnary as u8 }, ReduceWordUnaryContinuationVariableReducer, V<WordWithBits<N>>, WordUnaryOpKind, WordRepresentation> { this_: self.p(), _of: PhantomData }, mapper.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2> {
    pub this_: Ptr<ExplicitTruncationReducer>,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureGraphEmitter_2<const OPCODE: u8, Continuation, Ts0> {
    pub this_: Ptr<ExplicitTruncationReducer>,
    pub _of: PhantomData<(Continuation, Ts0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure_3<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4> {
    pub this_: Ptr<ExplicitTruncationReducer>,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureGraphEmitter<const OPCODE: u8, Continuation, Ts0, Ts1> {
    pub this_: Ptr<ExplicitTruncationReducer>,
    pub _of: PhantomData<(Continuation, Ts0, Ts1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure_2<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3> {
    pub this_: Ptr<ExplicitTruncationReducer>,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureV<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5> {
    pub this_: Ptr<ExplicitTruncationReducer>,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureAtomicWord32Pair {
    pub this_: Ptr<ExplicitTruncationReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureStackBottom<const OPCODE: u8, Continuation> {
    pub this_: Ptr<ExplicitTruncationReducer>,
    pub _of: PhantomData<Continuation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure_4<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6> {
    pub this_: Ptr<ExplicitTruncationReducer>,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureVV<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8> {
    pub this_: Ptr<ExplicitTruncationReducer>,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureStore {
    pub this_: Ptr<ExplicitTruncationReducer>,
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::Unreachable as u8 },
        ReduceUnreachableContinuationExplicitTruncationReducer,
    >
{
    #[inline]
    pub unsafe fn call(&self) -> OpIndex {
        ReduceUnreachableContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>()
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::LoadRootRegister as u8 },
        ReduceLoadRootRegisterContinuationExplicitTruncationReducer,
    >
{
    #[inline]
    pub unsafe fn call(&self) -> OpIndex {
        ReduceLoadRootRegisterContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>()
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::LoadStackPointer as u8 },
        ReduceLoadStackPointerContinuationVariableReducer,
    >
{
    #[inline]
    pub unsafe fn call(&self) -> OpIndex {
        ReduceLoadStackPointerContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>()
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::CatchBlockBegin as u8 },
        ReduceCatchBlockBeginContinuationVariableReducer,
    >
{
    #[inline]
    pub unsafe fn call(&self) -> OpIndex {
        ReduceCatchBlockBeginContinuationVariableReducer::new(self.this_.cast())
            .reduce::<AssemblerSimplifiedOptimizationReducer, List1AssemblerOpInterface>()
            .base
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::GetContinuationPreservedEmbedderData as u8 },
        ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer,
    >
{
    #[inline]
    pub unsafe fn call(&self) -> OpIndex {
        ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>()
    }
}

impl ReduceOperationClosureStackBottom<{ Opcode::DebugBreak as u8 }, ReduceDebugBreakContinuationVariableReducer> {
    #[inline]
    pub unsafe fn call(&self) -> OpIndex {
        ReduceDebugBreakContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>()
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::MajorGCForCompilerTesting as u8 },
        ReduceMajorGCForCompilerTestingContinuationExplicitTruncationReducer,
    >
{
    #[inline]
    pub unsafe fn call(&self) -> OpIndex {
        ReduceMajorGCForCompilerTestingContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>()
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<{ Opcode::Comment as u8 }, ReduceCommentContinuationVariableReducer, Ptr<i8>>
{
    #[inline]
    pub unsafe fn call(&self, args: Ptr<i8>) -> OpIndex {
        ReduceCommentContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl ReduceOperationClosureGraphEmitter_2<{ Opcode::OsrValue as u8 }, ReduceOsrValueContinuationVariableReducer, i32> {
    #[inline]
    pub unsafe fn call(&self, args: i32) -> OpIndex {
        ReduceOsrValueContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl ReduceOperationClosureStackSlot {
    #[inline]
    pub unsafe fn call(&self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        ReduceStackSlotContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureParameter {
    #[inline]
    pub unsafe fn call(&self, args: i32, args_2: RegisterRepresentation, args_3: Ptr<i8>) -> OpIndex {
        ReduceParameterContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureFrameState {
    #[inline]
    pub unsafe fn call(&self, args: Vector<OpIndex>, args_2: bool, args_3: Ptr<FrameStateData>) -> OpIndex {
        ReduceFrameStateContinuationExplicitTruncationReducer::new(self.this_.cast()).reduce(args, args_2, args_3)
    }
}

impl ReduceOperationClosurePhi {
    #[inline]
    pub unsafe fn call(&self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        ReducePhiContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_explicit_truncation_reducer(args, args_2)
    }
}

impl ReduceOperationClosureMakeTuple {
    #[inline]
    pub unsafe fn call(&self, args: Vector<OpIndex>) -> OpIndex {
        ReduceMakeTupleContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_vector::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<
        { Opcode::RuntimeAbort as u8 },
        ReduceRuntimeAbortContinuationVariableReducer,
        AbortReason,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: AbortReason) -> OpIndex {
        ReduceRuntimeAbortContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<
        { Opcode::MemoryBarrier as u8 },
        ReduceMemoryBarrierContinuationVariableReducer,
        AtomicMemoryOrder,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: AtomicMemoryOrder) -> OpIndex {
        ReduceMemoryBarrierContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl
    ReduceOperationClosureGraphEmitter<
        { Opcode::ArgumentsLength as u8 },
        ReduceArgumentsLengthContinuationVariableReducer,
        ArgumentsLengthOpKind,
        i32,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        ReduceArgumentsLengthContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl
    ReduceOperationClosureGraphEmitter<
        { Opcode::Goto as u8 },
        ReduceGotoContinuationExplicitTruncationReducer,
        Ptr<Block>,
        bool,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: Ptr<Block>, args_2: bool) -> OpIndex {
        ReduceGotoContinuationExplicitTruncationReducer::new(self.this_.cast()).reduce(args, args_2).base
    }
}

impl<Ts1: Copy>
    ReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        ReduceConstantContinuationExplicitTruncationReducer,
        ConstantOpKind,
        Ts1,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: ConstantOpKind, args_2: ConstantOpStorage) -> OpIndex {
        ReduceConstantContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<
        { Opcode::FrameConstant as u8 },
        ReduceFrameConstantContinuationVariableReducer,
        FrameConstantOpKind,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: FrameConstantOpKind) -> OpIndex {
        ReduceFrameConstantContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl<Ts0: Copy, Ts3: Copy>
    ReduceOperationClosure_2<
        { Opcode::Comparison as u8 },
        ReduceComparisonContinuationExplicitTruncationReducer,
        Ts0,
        Ts0,
        ComparisonOpKind,
        Ts3,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        ReduceComparisonContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            )
    }
}

impl ReduceOperationClosureLoad {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        ReduceLoadContinuationExplicitTruncationReducer::new(self.this_.cast()).reduce_2::<ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(
            args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl ReduceOperationClosureStore {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        ReduceStoreContinuationExplicitTruncationReducer::new(self.this_.cast()).reduce_2::<ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

impl
    ReduceOperationClosureGraphEmitter<
        { Opcode::PendingLoopPhi as u8 },
        ReducePendingLoopPhiContinuationExplicitTruncationReducer,
        OpIndex,
        RegisterRepresentation,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        ReducePendingLoopPhiContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureTaggedBitcast {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        ReduceTaggedBitcastContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_op_index_2::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            )
    }
}

impl ReduceOperationClosureCheckTurboshaftTypeOf {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: RegisterRepresentation, args_3: Type, args_4: bool) -> OpIndex {
        ReduceCheckTurboshaftTypeOfContinuationVariableReducer::new(self.this_.cast()).reduce_2::<ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(
            args, args_2, args_3, args_4
        )
    }
}

impl ReduceOperationClosureLoadTypedElement {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ReduceLoadTypedElementContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5,
            )
    }
}

impl ReduceOperationClosureStoreTypedElement {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ReduceStoreTypedElementContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5, args_6,
            )
    }
}

impl ReduceOperationClosureBigIntUnary {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        ReduceBigIntUnaryContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureBigIntComparison {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: BigIntComparisonOpKind) -> OpIndex {
        ReduceBigIntComparisonContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureBigIntBinop {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: BigIntBinopOpKind) -> OpIndex {
        ReduceBigIntBinopContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureJSStackCheck {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OptionalOpIndex, args_3: JSStackCheckOpKind) -> OpIndex {
        ReduceJSStackCheckContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureRttCanon {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        ReduceRttCanonContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureTransitionElementsKind {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        ReduceTransitionElementsKindContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureCompareMaps {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OptionalOpIndex, args_3: ZoneCompactSet<MapRef>) -> OpIndex {
        ReduceCompareMapsContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureTransitionElementsKindOrCheckMap {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            )
    }
}

impl ReduceOperationClosureCheckHomomorphic {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ReduceCheckHomomorphicContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
            )
    }
}

impl ReduceOperationClosureCheckMaps {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ReduceCheckMapsContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, _, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(
            args, args_2, args_3, args_4, args_5, args_6
        )
    }
}

impl ReduceOperationClosureLoadTrustedPointer {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        ReduceLoadTrustedPointerContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5,
            )
    }
}

impl ReduceOperationClosureDoubleArrayMinMax {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        ReduceDoubleArrayMinMaxContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureTransitionAndStoreArrayElement {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        ReduceTransitionAndStoreArrayElementContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5, args_6,
            )
    }
}

impl ReduceOperationClosureStringLocaleCompareIntl {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceStringLocaleCompareIntlContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
            )
    }
}

impl ReduceOperationClosureLoadDictionaryField {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceLoadDictionaryFieldContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, 0>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
            )
    }
}

impl ReduceOperationClosureTypedArrayLength {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        ReduceTypedArrayLengthContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureWeakCollectionGet {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceWeakCollectionGetContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<
        { Opcode::SetContinuationPreservedEmbedderData as u8 },
        ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer,
        V<Object>,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: OpIndex) -> OpIndex {
        ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<
        { Opcode::Retain as u8 },
        ReduceRetainContinuationExplicitTruncationReducer,
        V<Object>,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: OpIndex) -> OpIndex {
        ReduceRetainContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl ReduceOperationClosureConvert {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: ConvertOpKind, args_3: ConvertOpKind) -> OpIndex {
        ReduceConvertContinuationVariableReducer::new(self.this_.cast()).reduce(args, args_2, args_3).base
    }
}

impl ReduceOperationClosureObjectIsNumericValue {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        ReduceObjectIsNumericValueContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureObjectIs {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: ObjectIsOpKind, args_3: ObjectIsOpInputAssumptions) -> OpIndex {
        ReduceObjectIsContinuationVariableReducer::new(self.this_.cast()).reduce(args, args_2, args_3)
    }
}

impl ReduceOperationClosureFindOrderedHashEntry {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: FindOrderedHashEntryOpKind) -> OpIndex {
        ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureEnsureWritableFastElements {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceEnsureWritableFastElementsContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureSameValue {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex {
        ReduceSameValueContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureCheckEqualsInternalizedString {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceCheckEqualsInternalizedStringContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureMaybeGrowFastElements {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ReduceMaybeGrowFastElementsContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
            )
    }
}

impl ReduceOperationClosureCheckedClosure {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: Handle_2<FeedbackCell>) -> OpIndex {
        ReduceCheckedClosureContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl ReduceOperationClosureLoadFieldByIndex {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceLoadFieldByIndexContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureStoreDataViewElement {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ReduceStoreDataViewElementContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5, args_6,
            )
    }
}

impl ReduceOperationClosureLoadDataViewElement {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ReduceLoadDataViewElementContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5,
            )
    }
}

impl ReduceOperationClosureNewArgumentsElements {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex {
        ReduceNewArgumentsElementsContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureStringConcat {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceStringConcatContinuationVariableReducer::new(self.this_.cast()).reduce::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<
        { Opcode::AbortCSADcheck as u8 },
        ReduceAbortCSADcheckContinuationVariableReducer,
        V<String>,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: OpIndex) -> OpIndex {
        ReduceAbortCSADcheckContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<
        { Opcode::StringLength as u8 },
        ReduceStringLengthContinuationExplicitTruncationReducer,
        V<String>,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: OpIndex) -> OpIndex {
        ReduceStringLengthContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl ReduceOperationClosureStringOrOddballStrictEqual {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceStringOrOddballStrictEqualContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureStringComparison {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: StringComparisonOpKind) -> OpIndex {
        ReduceStringComparisonContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStringIndexOf {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceStringIndexOfContinuationVariableReducer::new(self.this_.cast()).reduce::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStringToCaseIntl {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceStringToCaseIntlContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5,
            )
    }
}

impl ReduceOperationClosureStringSubstring {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceStringSubstringContinuationVariableReducer::new(self.this_.cast()).reduce::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStringFromCodePointAt {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceStringFromCodePointAtContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureStringAt {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        ReduceStringAtContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureConvertJSPrimitiveToUntagged {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureTruncateJSPrimitiveToUntagged {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer::new(self.this_.cast())
            .reduce(args, args_2, args_3)
            .base
    }
}

impl ReduceOperationClosureConvertJSPrimitiveToObject {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ConvertReceiverMode) -> OpIndex {
        ReduceConvertJSPrimitiveToObjectContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            )
    }
}

impl ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer::new(self.this_.cast())
            .reduce(args, args_2, args_3, args_4)
            .base
    }
}

impl ReduceOperationClosureProjection {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        ReduceProjectionContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureSimd128Splat {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        ReduceSimd128SplatContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureAtomicRMW {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        ReduceAtomicRMWContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, _, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl ReduceOperationClosureDeoptimize {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: Ptr<DeoptimizeParameters>) -> OpIndex {
        ReduceDeoptimizeContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosurePrepareForLoop {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        ReducePrepareForLoopContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl<T: Copy, Ts3: Copy, Ts4: Copy>
    ReduceOperationClosure_3<
        { Opcode::Change as u8 },
        ReduceChangeContinuationExplicitTruncationReducer,
        V<T>,
        ChangeOpKind,
        ChangeOpAssumption,
        Ts3,
        Ts4,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        ReduceChangeContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5,
            )
    }
}

impl<const N: usize>
    ReduceOperationClosure<
        { Opcode::FloatUnary as u8 },
        ReduceFloatUnaryContinuationVariableReducer,
        V<FloatWithBits<N>>,
        FloatUnaryOpKind,
        FloatRepresentation,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> OpIndex {
        ReduceFloatUnaryContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl<const N: usize>
    ReduceOperationClosure_2<
        { Opcode::FloatBinop as u8 },
        ReduceFloatBinopContinuationExplicitTruncationReducer,
        V<FloatWithBits<N>>,
        V<FloatWithBits<N>>,
        FloatBinopOpKind,
        FloatRepresentation,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        ReduceFloatBinopContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            )
    }
}

impl ReduceOperationClosureFloat64SameValue {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceFloat64SameValueContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureFastApiCall {
    #[inline]
    pub unsafe fn call(
        &self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: Ptr<FastApiCallParameters>,
        args_6: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        ReduceFastApiCallContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl ReduceOperationClosureFloatIs {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        ReduceFloatIsContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureTryChange {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceTryChangeContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureConvertUntaggedToJSPrimitive {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5,
            )
    }
}

impl ReduceOperationClosureChangeOrDeopt {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ReduceChangeOrDeoptContinuationVariableReducer::new(self.this_.cast())
            .reduce(args, args_2, args_3, args_4, args_5)
            .base
    }
}

impl ReduceOperationClosureConvertWordToSmiOrDeopt {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ReduceConvertWordToSmiOrDeoptContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5,
            )
    }
}

impl ReduceOperationClosureWordBinopDeoptOnOverflow {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        ReduceWordBinopDeoptOnOverflowContinuationVariableReducer::new(self.this_.cast())
            .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7)
            .base
    }
}

impl<T: Copy>
    ReduceOperationClosure_2<
        { Opcode::Shift as u8 },
        ReduceShiftContinuationExplicitTruncationReducer,
        V<T>,
        V<Word32>,
        ShiftOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceShiftContinuationExplicitTruncationReducer::new(self.this_.cast()).reduce_2::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureTailCall {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: Vector<OpIndex>, args_3: Ptr<TSCallDescriptor>) -> OpIndex {
        ReduceTailCallContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureCall {
    #[inline]
    pub unsafe fn call(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        ReduceCallContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperationClosureSimd128ExtractLane {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex {
        ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureSimd128Test {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        ReduceSimd128TestContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureSimd128Unary {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        ReduceSimd128UnaryContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureSimd128ReplaceLane {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: Simd128ReplaceLaneOpKind, args_4: u8) -> OpIndex {
        ReduceSimd128ReplaceLaneContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            )
    }
}

impl ReduceOperationClosureSimd128Binop {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex {
        ReduceSimd128BinopContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureSimd128Ternary {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        ReduceSimd128TernaryContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureSimd128Shift {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex {
        ReduceSimd128ShiftContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureStaticAssert {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: Ptr<i8>) -> OpIndex {
        ReduceStaticAssertContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureReturn {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        ReduceReturnContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureSwitch {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: Vector<SwitchOpCase>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        ReduceSwitchContinuationExplicitTruncationReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureLoadExternalPointer {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: CppHeapPointerTagRange) -> OpIndex {
        ReduceLoadExternalPointerContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureBranch {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: Ptr<Block>, args_3: Ptr<Block>, args_4: BranchHint) -> OpIndex {
        ReduceBranchContinuationExplicitTruncationReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureTrapIf {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OptionalOpIndex, args_3: bool, args_4: TrapId) -> OpIndex {
        ReduceTrapIfContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3, args_4)
    }
}

impl<const N: usize>
    ReduceOperationClosure<
        { Opcode::OverflowCheckedUnary as u8 },
        ReduceOverflowCheckedUnaryContinuationVariableReducer,
        V<WordWithBits<N>>,
        OverflowCheckedUnaryOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ReduceOverflowCheckedUnaryContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3,
            )
    }
}

impl ReduceOperationClosureNewConsString {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceNewConsStringContinuationVariableReducer::new(self.this_.cast()).reduce::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy>
    ReduceOperationClosureV<
        { Opcode::Select as u8 },
        ReduceSelectContinuationExplicitTruncationReducer,
        V<Word32>,
        V<T>,
        V<U>,
        RegisterRepresentation,
        BranchHint,
        SelectOpImplementation,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        ReduceSelectContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, 0>(
                args, args_2, args_3, args_4, args_5, args_6,
            )
    }
}

impl ReduceOperationClosureDeoptimizeIf {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: Ptr<DeoptimizeParameters>,
    ) -> OpIndex {
        ReduceDeoptimizeIfContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, _, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureBitcastWord32PairToFloat64 {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceBitcastWord32PairToFloat64ContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl<const N: usize>
    ReduceOperationClosure_2<
        { Opcode::OverflowCheckedBinop as u8 },
        ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        OverflowCheckedBinopOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            )
    }
}

impl ReduceOperationClosureWord32PairBinop {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        ReduceWord32PairBinopContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(
            args, args_2, args_3, args_4, args_5
        )
    }
}

impl<const N: usize>
    ReduceOperationClosure_2<
        { Opcode::WordBinop as u8 },
        ReduceWordBinopContinuationExplicitTruncationReducer,
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        WordBinopOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceWordBinopContinuationExplicitTruncationReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4,
            )
    }
}

impl<const N: usize>
    ReduceOperationClosure<
        { Opcode::WordUnary as u8 },
        ReduceWordUnaryContinuationVariableReducer,
        V<WordWithBits<N>>,
        WordUnaryOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: WordUnaryOpKind, args_3: WordRepresentation) -> OpIndex {
        ReduceWordUnaryContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<
        { Opcode::SetStackPointer as u8 },
        ReduceSetStackPointerContinuationVariableReducer,
        V<Word64>,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: OpIndex) -> OpIndex {
        ReduceSetStackPointerContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<
        { Opcode::LoadMessage as u8 },
        ReduceLoadMessageContinuationVariableReducer,
        V<Word64>,
    >
{
    #[inline]
    pub unsafe fn call(&self, args: OpIndex) -> OpIndex {
        ReduceLoadMessageContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args)
    }
}

impl ReduceOperationClosureAllocate {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex {
        ReduceAllocateContinuationExplicitTruncationReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStackPointerGreaterThan {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        ReduceStackPointerGreaterThanContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureNewArray {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: NewArrayOpKind, args_3: AllocationType) -> OpIndex {
        ReduceNewArrayContinuationVariableReducer::new(self.this_.cast()).reduce_2::<_, ValueNumberingReducer<
            AssemblerOpInterfaceSimplifiedOptimizationReducer,
        >>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureAtomicWord32Pair {
    #[inline]
    pub unsafe fn call(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        ReduceAtomicWord32PairContinuationVariableReducer::new(self.this_.cast())
            .reduce_2::<_, _, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
            )
    }
}

impl ReduceOperationClosureStoreMessage {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceStoreMessageContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, _, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ReduceOperationClosureLoadStackArgument {
    #[inline]
    pub unsafe fn call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceLoadStackArgumentContinuationVariableReducer::new(self.this_.cast())
            .reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>(args, args_2)
    }
}

pub trait CreateOperationFloat32<T, Args3, Args4, Args0>: Sized {
    unsafe fn create_operation(
        storage: Ptr<SmallVector<usize, 32>>,
        args: Args0,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Args3,
        args_5: Args4,
    ) -> Ptr<ChangeOp>;
}

pub trait CreateOperationWord<Args0, Args3>: Sized {
    unsafe fn create_operation(
        storage: Ptr<SmallVector<usize, 32>>,
        args: Args0,
        args_2: Args0,
        args_3: ComparisonOpKind,
        args_4: Args3,
    ) -> Ptr<ComparisonOp>;
}

pub trait CreateOperation<Args1>: Sized {
    unsafe fn create_operation(
        storage: Ptr<SmallVector<usize, 32>>,
        args: ConstantOpKind,
        args_2: Args1,
    ) -> Ptr<ConstantOp>;
}

pub trait CreateOperationWord32Undefined<T, U, Args1, Args2>: Sized {
    unsafe fn create_operation(
        storage: Ptr<SmallVector<usize, 32>>,
        args: V<Word32>,
        args_2: Args1,
        args_3: Args2,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> Ptr<SelectOp>;
}

pub trait CreateOperationWord32<T, Args0>: Sized {
    unsafe fn create_operation(
        storage: Ptr<SmallVector<usize, 32>>,
        args: Args0,
        args_2: V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> Ptr<ShiftOp>;
}

pub type ReduceOperationClosureWordUnaryWord32 = ReduceOperationClosure<
    { Opcode::WordUnary as u8 },
    ReduceWordUnaryContinuationVariableReducer,
    V<Word32>,
    WordUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureOverflowCheckedUnaryWord32 = ReduceOperationClosure<
    { Opcode::OverflowCheckedUnary as u8 },
    ReduceOverflowCheckedUnaryContinuationVariableReducer,
    V<Word32>,
    OverflowCheckedUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureChangeFloat64WordRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Float64>,
    ChangeOpKind,
    ChangeOpAssumption,
    FloatRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureDeoptimize = ReduceOperationClosureGraphEmitter<
    { Opcode::Deoptimize as u8 },
    ReduceDeoptimizeContinuationVariableReducer,
    V<EagerFrameState>,
    Ptr<DeoptimizeParameters>,
>;

pub type ReduceOperationClosureFindOrderedHashEntry = ReduceOperationClosure<
    { Opcode::FindOrderedHashEntry as u8 },
    ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer,
    V<Object>,
    OpIndex,
    FindOrderedHashEntryOpKind,
>;

pub type ReduceOperationClosureBigIntBinop = ReduceOperationClosure_2<
    { Opcode::BigIntBinop as u8 },
    ReduceBigIntBinopContinuationVariableReducer,
    V<BigInt>,
    V<BigInt>,
    V<EagerFrameState>,
    BigIntBinopOpKind,
>;

pub type ReduceOperationClosureFloatUnaryFloat64 = ReduceOperationClosure<
    { Opcode::FloatUnary as u8 },
    ReduceFloatUnaryContinuationVariableReducer,
    V<Float64>,
    FloatUnaryOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosurePhi = ReduceOperationClosureGraphEmitter<
    { Opcode::Phi as u8 },
    ReducePhiContinuationExplicitTruncationReducer,
    Vector<OpIndex>,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureTryChange = ReduceOperationClosure_2<
    { Opcode::TryChange as u8 },
    ReduceTryChangeContinuationVariableReducer,
    V<Float>,
    TryChangeOpKind,
    FloatRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureTaggedBitcast = ReduceOperationClosure_2<
    { Opcode::TaggedBitcast as u8 },
    ReduceTaggedBitcastContinuationExplicitTruncationReducer,
    OpIndex,
    RegisterRepresentation,
    RegisterRepresentation,
    TaggedBitcastOpKind,
>;

pub type ReduceOperationClosureShiftWord = ReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    ReduceShiftContinuationExplicitTruncationReducer,
    V<Word>,
    V<Word32>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureRttCanon = ReduceOperationClosureGraphEmitter<
    { Opcode::RttCanon as u8 },
    ReduceRttCanonContinuationExplicitTruncationReducer,
    V<FixedArray>,
    ModuleTypeIndex,
>;

pub type ReduceOperationClosureChangeFloat32FloatRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Float32>,
    ChangeOpKind,
    ChangeOpAssumption,
    FloatRepresentation,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStringConcat = ReduceOperationClosure<
    { Opcode::StringConcat as u8 },
    ReduceStringConcatContinuationVariableReducer,
    V<Smi>,
    V<String>,
    V<String>,
>;

pub type ReduceOperationClosureWordBinopWord64 = ReduceOperationClosure_2<
    { Opcode::WordBinop as u8 },
    ReduceWordBinopContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word64>,
    WordBinopOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureFloatIs = ReduceOperationClosure<
    { Opcode::FloatIs as u8 },
    ReduceFloatIsContinuationVariableReducer,
    V<Float>,
    NumericKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureFastApiCall = ReduceOperationClosureV<
    { Opcode::FastApiCall as u8 },
    ReduceFastApiCallContinuationVariableReducer,
    V<LazyFrameState>,
    V<Object>,
    V<Context>,
    Vector<OpIndex>,
    Ptr<FastApiCallParameters>,
    Vector<RegisterRepresentation>,
>;

pub type ReduceOperationClosureCompareMaps = ReduceOperationClosure<
    { Opcode::CompareMaps as u8 },
    ReduceCompareMapsContinuationVariableReducer,
    V<HeapObject>,
    OptionalV<Map>,
    ZoneCompactSet<MapRef>,
>;

pub type ReduceOperationClosureTruncateJSPrimitiveToUntagged = ReduceOperationClosure<
    { Opcode::TruncateJSPrimitiveToUntagged as u8 },
    ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer,
    V<JSPrimitive>,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions,
>;

pub type ReduceOperationClosureSelectAny = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Any>,
    V<Any>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureSimd128Splat = ReduceOperationClosureGraphEmitter<
    { Opcode::Simd128Splat as u8 },
    ReduceSimd128SplatContinuationExplicitTruncationReducer,
    V<Any>,
    Simd128SplatOpKind,
>;

pub type ReduceOperationClosureWord32PairBinop = ReduceOperationClosure_3<
    { Opcode::Word32PairBinop as u8 },
    ReduceWord32PairBinopContinuationVariableReducer,
    V<Word32>,
    V<Word32>,
    V<Word32>,
    V<Word32>,
    Word32PairBinopOpKind,
>;

pub type ReduceOperationClosureNewArray = ReduceOperationClosure<
    { Opcode::NewArray as u8 },
    ReduceNewArrayContinuationVariableReducer,
    V<Word64>,
    NewArrayOpKind,
    AllocationType,
>;

pub type ReduceOperationClosureJSStackCheck = ReduceOperationClosure<
    { Opcode::JSStackCheck as u8 },
    ReduceJSStackCheckContinuationExplicitTruncationReducer,
    V<Context>,
    OptionalV<LazyFrameState>,
    JSStackCheckOpKind,
>;

pub type ReduceOperationClosureDeoptimizeIf = ReduceOperationClosure_2<
    { Opcode::DeoptimizeIf as u8 },
    ReduceDeoptimizeIfContinuationVariableReducer,
    V<Word32>,
    V<EagerFrameState>,
    bool,
    Ptr<DeoptimizeParameters>,
>;

pub type ReduceOperationClosureCall = ReduceOperationClosure_3<
    { Opcode::Call as u8 },
    ReduceCallContinuationExplicitTruncationReducer,
    V<CallTarget>,
    OptionalV<LazyFrameState>,
    Vector<OpIndex>,
    Ptr<TSCallDescriptor>,
    OpEffects,
>;

pub type ReduceOperationClosureStoreDataViewElement = ReduceOperationClosureV<
    { Opcode::StoreDataViewElement as u8 },
    ReduceStoreDataViewElementContinuationVariableReducer,
    V<Object>,
    V<Word64>,
    V<Word64>,
    OpIndex,
    V<Word32>,
    ExternalArrayType,
>;

pub type ReduceOperationClosureMakeTuple = ReduceOperationClosureGraphEmitter_2<
    { Opcode::MakeTuple as u8 },
    ReduceMakeTupleContinuationExplicitTruncationReducer,
    Vector<V<Any>>,
>;

pub type ReduceOperationClosureTailCall = ReduceOperationClosure<
    { Opcode::TailCall as u8 },
    ReduceTailCallContinuationVariableReducer,
    V<CallTarget>,
    Vector<OpIndex>,
    Ptr<TSCallDescriptor>,
>;

pub type ReduceOperationClosureLoadFieldByIndex = ReduceOperationClosureGraphEmitter<
    { Opcode::LoadFieldByIndex as u8 },
    ReduceLoadFieldByIndexContinuationVariableReducer,
    V<Object>,
    V<Word32>,
>;

pub type ReduceOperationClosureSelectFloat32 = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Float32>,
    V<Float32>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureNewArgumentsElements = ReduceOperationClosure<
    { Opcode::NewArgumentsElements as u8 },
    ReduceNewArgumentsElementsContinuationVariableReducer,
    V<Smi>,
    CreateArgumentsType,
    i32,
>;

pub type ReduceOperationClosureConvertJSPrimitiveToObject = ReduceOperationClosure_2<
    { Opcode::ConvertJSPrimitiveToObject as u8 },
    ReduceConvertJSPrimitiveToObjectContinuationVariableReducer,
    V<JSPrimitive>,
    V<Context>,
    V<JSGlobalProxy>,
    ConvertReceiverMode,
>;

pub type ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt = ReduceOperationClosureV<
    { Opcode::ConvertJSPrimitiveToUntaggedOrDeopt as u8 },
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer,
    V<Object>,
    V<EagerFrameState>,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    CheckForMinusZeroMode,
    FeedbackSource,
>;

pub type ReduceOperationClosureStackSlot =
    ReduceOperationClosure<{ Opcode::StackSlot as u8 }, ReduceStackSlotContinuationVariableReducer, i32, i32, bool>;

pub type ReduceOperationClosureParameter = ReduceOperationClosure<
    { Opcode::Parameter as u8 },
    ReduceParameterContinuationExplicitTruncationReducer,
    i32,
    RegisterRepresentation,
    Ptr<i8>,
>;

pub type ReduceOperationClosureStringLocaleCompareIntl = ReduceOperationClosure_4<
    { Opcode::StringLocaleCompareIntl as u8 },
    ReduceStringLocaleCompareIntlContinuationVariableReducer,
    V<JSFunction>,
    V<Object>,
    V<Object>,
    V<Union<String, Undefined>>,
    V<LazyFrameState>,
    V<Context>,
    LazyDeoptOnThrow,
>;

pub type ReduceOperationClosureConvertUntaggedToJSPrimitive = ReduceOperationClosure_3<
    { Opcode::ConvertUntaggedToJSPrimitive as u8 },
    ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer,
    V<Untagged>,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    RegisterRepresentation,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    CheckForMinusZeroMode,
>;

pub type ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt = ReduceOperationClosure_2<
    { Opcode::TruncateJSPrimitiveToWord32OrDeopt as u8 },
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer,
    V<JSPrimitive>,
    V<EagerFrameState>,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    FeedbackSource,
>;

pub type ReduceOperationClosureLoadDictionaryField = ReduceOperationClosureVV<
    { Opcode::LoadDictionaryField as u8 },
    ReduceLoadDictionaryFieldContinuationVariableReducer,
    V<JSReceiver>,
    V<Object>,
    V<Context>,
    V<LazyFrameState>,
    usize,
    NameRef,
    FeedbackSource,
    bool,
    LazyDeoptOnThrow,
>;

pub type ReduceOperationClosureFloat64SameValue = ReduceOperationClosureGraphEmitter<
    { Opcode::Float64SameValue as u8 },
    ReduceFloat64SameValueContinuationVariableReducer,
    V<Float64>,
    V<Float64>,
>;

pub type ReduceOperationClosureFloatBinopFloat32 = ReduceOperationClosure_2<
    { Opcode::FloatBinop as u8 },
    ReduceFloatBinopContinuationExplicitTruncationReducer,
    V<Float32>,
    V<Float32>,
    FloatBinopOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStackPointerGreaterThan = ReduceOperationClosureGraphEmitter<
    { Opcode::StackPointerGreaterThan as u8 },
    ReduceStackPointerGreaterThanContinuationVariableReducer,
    V<Word64>,
    StackCheckKind,
>;

pub type ReduceOperationClosureChangeWord64WordRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Word64>,
    ChangeOpKind,
    ChangeOpAssumption,
    WordRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureStaticAssert = ReduceOperationClosureGraphEmitter<
    { Opcode::StaticAssert as u8 },
    ReduceStaticAssertContinuationVariableReducer,
    V<Word32>,
    Ptr<i8>,
>;

pub type ReduceOperationClosureComparisonFloat32 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Float32>,
    V<Float32>,
    ComparisonOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStringToCaseIntl = ReduceOperationClosure_3<
    { Opcode::StringToCaseIntl as u8 },
    ReduceStringToCaseIntlContinuationVariableReducer,
    V<String>,
    V<LazyFrameState>,
    V<Context>,
    StringToCaseIntlOpKind,
    LazyDeoptOnThrow,
>;

pub type ReduceOperationClosureObjectIs = ReduceOperationClosure<
    { Opcode::ObjectIs as u8 },
    ReduceObjectIsContinuationVariableReducer,
    V<Object>,
    ObjectIsOpKind,
    ObjectIsOpInputAssumptions,
>;

pub type ReduceOperationClosureSimd128Binop = ReduceOperationClosure<
    { Opcode::Simd128Binop as u8 },
    ReduceSimd128BinopContinuationExplicitTruncationReducer,
    V<Simd128>,
    V<Simd128>,
    Simd128BinopOpKind,
>;

pub type ReduceOperationClosureOverflowCheckedBinopWord32 = ReduceOperationClosure_2<
    { Opcode::OverflowCheckedBinop as u8 },
    ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    OverflowCheckedBinopOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureAtomicRMW = ReduceOperationClosureVV<
    { Opcode::AtomicRMW as u8 },
    ReduceAtomicRMWContinuationVariableReducer,
    V<Any>,
    V<Word64>,
    OpIndex,
    OpIndex,
    AtomicRMWOpBinOp,
    RegisterRepresentation,
    MemoryRepresentation,
    MemoryAccessKind,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureShiftWord32 = ReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    ReduceShiftContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureBigIntComparison = ReduceOperationClosure<
    { Opcode::BigIntComparison as u8 },
    ReduceBigIntComparisonContinuationExplicitTruncationReducer,
    V<BigInt>,
    V<BigInt>,
    BigIntComparisonOpKind,
>;

pub type ReduceOperationClosureComparisonWord64 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word64>,
    ComparisonOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureSimd128Shift = ReduceOperationClosure<
    { Opcode::Simd128Shift as u8 },
    ReduceSimd128ShiftContinuationExplicitTruncationReducer,
    V<Simd128>,
    V<Word32>,
    Simd128ShiftOpKind,
>;

pub type ReduceOperationClosureSelectWord32 = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    V<Word32>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureComparisonWord32 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    ComparisonOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureSimd128Unary = ReduceOperationClosureGraphEmitter<
    { Opcode::Simd128Unary as u8 },
    ReduceSimd128UnaryContinuationExplicitTruncationReducer,
    V<Simd128>,
    Simd128UnaryOpKind,
>;

pub type ReduceOperationClosureProjection = ReduceOperationClosure<
    { Opcode::Projection as u8 },
    ReduceProjectionContinuationExplicitTruncationReducer,
    V<Any>,
    u16,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureOverflowCheckedBinopWord64 = ReduceOperationClosure_2<
    { Opcode::OverflowCheckedBinop as u8 },
    ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word64>,
    OverflowCheckedBinopOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureOverflowCheckedUnaryWord64 = ReduceOperationClosure<
    { Opcode::OverflowCheckedUnary as u8 },
    ReduceOverflowCheckedUnaryContinuationVariableReducer,
    V<Word64>,
    OverflowCheckedUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureStringOrOddballStrictEqual = ReduceOperationClosureGraphEmitter<
    { Opcode::StringOrOddballStrictEqual as u8 },
    ReduceStringOrOddballStrictEqualContinuationVariableReducer,
    V<String>,
    V<String>,
>;

pub type ReduceOperationClosureStringAt = ReduceOperationClosure<
    { Opcode::StringAt as u8 },
    ReduceStringAtContinuationExplicitTruncationReducer,
    V<String>,
    V<Word64>,
    StringAtOpKind,
>;

pub type ReduceOperationClosureStringIndexOf = ReduceOperationClosure<
    { Opcode::StringIndexOf as u8 },
    ReduceStringIndexOfContinuationVariableReducer,
    V<String>,
    V<String>,
    V<Smi>,
>;

pub type ReduceOperationClosureDoubleArrayMinMax = ReduceOperationClosureGraphEmitter<
    { Opcode::DoubleArrayMinMax as u8 },
    ReduceDoubleArrayMinMaxContinuationVariableReducer,
    V<JSArray>,
    DoubleArrayMinMaxOpKind,
>;

pub type ReduceOperationClosureConvert = ReduceOperationClosure<
    { Opcode::Convert as u8 },
    ReduceConvertContinuationVariableReducer,
    V<Object>,
    ConvertOpKind,
    ConvertOpKind,
>;

pub type ReduceOperationClosureWeakCollectionGet = ReduceOperationClosureGraphEmitter<
    { Opcode::WeakCollectionGet as u8 },
    ReduceWeakCollectionGetContinuationVariableReducer,
    V<JSWeakCollection>,
    V<Object>,
>;

pub type ReduceOperationClosureLoadDataViewElement = ReduceOperationClosure_3<
    { Opcode::LoadDataViewElement as u8 },
    ReduceLoadDataViewElementContinuationVariableReducer,
    V<Object>,
    V<Word64>,
    V<Word64>,
    V<Word32>,
    ExternalArrayType,
>;

pub type ReduceOperationClosureChangeWord64FloatRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Word64>,
    ChangeOpKind,
    ChangeOpAssumption,
    WordRepresentation,
    FloatRepresentation,
>;

pub type ReduceOperationClosureObjectIsNumericValue = ReduceOperationClosure<
    { Opcode::ObjectIsNumericValue as u8 },
    ReduceObjectIsNumericValueContinuationVariableReducer,
    V<Object>,
    NumericKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureConvertJSPrimitiveToUntagged = ReduceOperationClosure<
    { Opcode::ConvertJSPrimitiveToUntagged as u8 },
    ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer,
    V<JSPrimitive>,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions,
>;

pub type ReduceOperationClosurePrepareForLoop = ReduceOperationClosureGraphEmitter<
    { Opcode::PrepareForLoop as u8 },
    ReducePrepareForLoopContinuationVariableReducer,
    V<EagerFrameState>,
    FeedbackSource,
>;

pub type ReduceOperationClosureSelectWord64 = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word64>,
    V<Word64>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureNewConsString = ReduceOperationClosure<
    { Opcode::NewConsString as u8 },
    ReduceNewConsStringContinuationVariableReducer,
    V<Word32>,
    V<String>,
    V<String>,
>;

pub type ReduceOperationClosureFloatUnaryFloat32 = ReduceOperationClosure<
    { Opcode::FloatUnary as u8 },
    ReduceFloatUnaryContinuationVariableReducer,
    V<Float32>,
    FloatUnaryOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureLoadTrustedPointer = ReduceOperationClosure_3<
    { Opcode::LoadTrustedPointer as u8 },
    ReduceLoadTrustedPointerContinuationVariableReducer,
    V<HeapObject>,
    V<Word64>,
    LoadOpKind,
    CppHeapPointerTagRange,
    i32,
>;

pub type ReduceOperationClosureStoreTypedElement = ReduceOperationClosureV<
    { Opcode::StoreTypedElement as u8 },
    ReduceStoreTypedElementContinuationVariableReducer,
    OpIndex,
    V<Object>,
    V<Word64>,
    V<Word64>,
    OpIndex,
    ExternalArrayType,
>;

pub type ReduceOperationClosureCheckedClosure = ReduceOperationClosure<
    { Opcode::CheckedClosure as u8 },
    ReduceCheckedClosureContinuationVariableReducer,
    V<Object>,
    V<EagerFrameState>,
    Handle_2<FeedbackCell>,
>;

pub type ReduceOperationClosureChangeFloat32WordRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Float32>,
    ChangeOpKind,
    ChangeOpAssumption,
    FloatRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureSimd128ExtractLane = ReduceOperationClosure<
    { Opcode::Simd128ExtractLane as u8 },
    ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer,
    V<Simd128>,
    Simd128ExtractLaneOpKind,
    u8,
>;

pub type ReduceOperationClosureCheckMaps = ReduceOperationClosureV<
    { Opcode::CheckMaps as u8 },
    ReduceCheckMapsContinuationVariableReducer,
    V<HeapObject>,
    V<EagerFrameState>,
    OptionalV<Map>,
    ZoneCompactSet<MapRef>,
    CheckMapsFlags,
    FeedbackSource,
>;

pub type ReduceOperationClosureChangeOrDeopt = ReduceOperationClosure_3<
    { Opcode::ChangeOrDeopt as u8 },
    ReduceChangeOrDeoptContinuationVariableReducer,
    V<Untagged>,
    V<EagerFrameState>,
    ChangeOrDeoptOpKind,
    CheckForMinusZeroMode,
    FeedbackSource,
>;

pub type ReduceOperationClosureChangeFloat64FloatRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Float64>,
    ChangeOpKind,
    ChangeOpAssumption,
    FloatRepresentation,
    FloatRepresentation,
>;

pub type ReduceOperationClosureLoadExternalPointer = ReduceOperationClosureGraphEmitter<
    { Opcode::LoadExternalPointer as u8 },
    ReduceLoadExternalPointerContinuationExplicitTruncationReducer,
    V<Word32>,
    ExternalPointerTag,
>;

pub type ReduceOperationClosureReturn = ReduceOperationClosureGraphEmitter<
    { Opcode::Return as u8 },
    ReduceReturnContinuationExplicitTruncationReducer,
    V<Word32>,
    Vector<OpIndex>,
>;

pub type ReduceOperationClosureChangeWord32WordRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Word32>,
    ChangeOpKind,
    ChangeOpAssumption,
    WordRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureStringSubstring = ReduceOperationClosure<
    { Opcode::StringSubstring as u8 },
    ReduceStringSubstringContinuationVariableReducer,
    V<String>,
    V<Word32>,
    V<Word32>,
>;

pub type ReduceOperationClosureWordUnaryWord64 = ReduceOperationClosure<
    { Opcode::WordUnary as u8 },
    ReduceWordUnaryContinuationVariableReducer,
    V<Word64>,
    WordUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureLoad = ReduceOperationClosure_4<
    { Opcode::Load as u8 },
    ReduceLoadContinuationExplicitTruncationReducer,
    OpIndex,
    OptionalOpIndex,
    LoadOpKind,
    MemoryRepresentation,
    RegisterRepresentation,
    i32,
    u8,
>;

pub type ReduceOperationClosureSameValue = ReduceOperationClosure<
    { Opcode::SameValue as u8 },
    ReduceSameValueContinuationVariableReducer,
    V<Object>,
    V<Object>,
    SameValueOpMode,
>;

pub type ReduceOperationClosureBitcastWord32PairToFloat64 = ReduceOperationClosureGraphEmitter<
    { Opcode::BitcastWord32PairToFloat64 as u8 },
    ReduceBitcastWord32PairToFloat64ContinuationVariableReducer,
    V<Word32>,
    V<Word32>,
>;

pub type ReduceOperationClosureShiftWord64 = ReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    ReduceShiftContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word32>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureCheckHomomorphic = ReduceOperationClosure_4<
    { Opcode::CheckHomomorphic as u8 },
    ReduceCheckHomomorphicContinuationVariableReducer,
    V<HeapObject>,
    V<EagerFrameState>,
    NameRef,
    WeakHomomorphicFixedArrayRef,
    i32,
    bool,
    FeedbackSource,
>;

pub type ReduceOperationClosureTypedArrayLength = ReduceOperationClosureGraphEmitter<
    { Opcode::TypedArrayLength as u8 },
    ReduceTypedArrayLengthContinuationVariableReducer,
    V<JSTypedArray>,
    ElementsKind,
>;

pub type ReduceOperationClosureWordBinopWord32 = ReduceOperationClosure_2<
    { Opcode::WordBinop as u8 },
    ReduceWordBinopContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    WordBinopOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureBranch = ReduceOperationClosure_2<
    { Opcode::Branch as u8 },
    ReduceBranchContinuationExplicitTruncationReducer,
    V<Word32>,
    Ptr<Block>,
    Ptr<Block>,
    BranchHint,
>;

pub type ReduceOperationClosureWordBinopDeoptOnOverflow = ReduceOperationClosure_4<
    { Opcode::WordBinopDeoptOnOverflow as u8 },
    ReduceWordBinopDeoptOnOverflowContinuationVariableReducer,
    V<Word>,
    V<Word>,
    V<EagerFrameState>,
    WordBinopDeoptOnOverflowOpKind,
    WordRepresentation,
    FeedbackSource,
    CheckForMinusZeroMode,
>;

pub type ReduceOperationClosureSelectUndefined = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Undefined>,
    V<Object>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureStringComparison = ReduceOperationClosure<
    { Opcode::StringComparison as u8 },
    ReduceStringComparisonContinuationVariableReducer,
    V<String>,
    V<String>,
    StringComparisonOpKind,
>;

pub type ReduceOperationClosureTransitionAndStoreArrayElement = ReduceOperationClosureV<
    { Opcode::TransitionAndStoreArrayElement as u8 },
    ReduceTransitionAndStoreArrayElementContinuationVariableReducer,
    V<JSArray>,
    V<Word64>,
    V<Any>,
    TransitionAndStoreArrayElementOpKind,
    MaybeHandle<Map>,
    MaybeHandle<Map>,
>;

pub type ReduceOperationClosureCheckTurboshaftTypeOf = ReduceOperationClosure_2<
    { Opcode::CheckTurboshaftTypeOf as u8 },
    ReduceCheckTurboshaftTypeOfContinuationVariableReducer,
    OpIndex,
    RegisterRepresentation,
    Type,
    bool,
>;

pub type ReduceOperationClosureSimd128Ternary = ReduceOperationClosure_2<
    { Opcode::Simd128Ternary as u8 },
    ReduceSimd128TernaryContinuationVariableReducer,
    V<Simd128>,
    V<Simd128>,
    V<Simd128>,
    Simd128TernaryOpKind,
>;

pub type ReduceOperationClosureFrameState = ReduceOperationClosure<
    { Opcode::FrameState as u8 },
    ReduceFrameStateContinuationExplicitTruncationReducer,
    Vector<OpIndex>,
    bool,
    Ptr<FrameStateData>,
>;

pub type ReduceOperationClosureFloatBinopFloat64 = ReduceOperationClosure_2<
    { Opcode::FloatBinop as u8 },
    ReduceFloatBinopContinuationExplicitTruncationReducer,
    V<Float64>,
    V<Float64>,
    FloatBinopOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureMaybeGrowFastElements = ReduceOperationClosure_4<
    { Opcode::MaybeGrowFastElements as u8 },
    ReduceMaybeGrowFastElementsContinuationVariableReducer,
    V<Object>,
    V<Object>,
    V<Word32>,
    V<Word32>,
    V<EagerFrameState>,
    GrowFastElementsMode,
    FeedbackSource,
>;

pub type ReduceOperationClosureConstant = ReduceOperationClosureGraphEmitter<
    { Opcode::Constant as u8 },
    ReduceConstantContinuationExplicitTruncationReducer,
    ConstantOpKind,
    Handle_2<HeapObject>,
>;

pub type ReduceOperationClosureSwitch = ReduceOperationClosure_2<
    { Opcode::Switch as u8 },
    ReduceSwitchContinuationExplicitTruncationReducer,
    V<Word32>,
    Vector<SwitchOpCase>,
    Ptr<Block>,
    BranchHint,
>;

pub type ReduceOperationClosureTrapIf = ReduceOperationClosure_2<
    { Opcode::TrapIf as u8 },
    ReduceTrapIfContinuationVariableReducer,
    V<Word32>,
    OptionalV<EagerFrameState>,
    bool,
    TrapId,
>;

pub type ReduceOperationClosureConvertWordToSmiOrDeopt = ReduceOperationClosure_3<
    { Opcode::ConvertWordToSmiOrDeopt as u8 },
    ReduceConvertWordToSmiOrDeoptContinuationVariableReducer,
    V<Word>,
    V<EagerFrameState>,
    RegisterRepresentation,
    ConvertWordToSmiOrDeoptOpInputInterpretation,
    FeedbackSource,
>;

pub type ReduceOperationClosureChangeWord32FloatRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Word32>,
    ChangeOpKind,
    ChangeOpAssumption,
    WordRepresentation,
    FloatRepresentation,
>;

pub type ReduceOperationClosureSimd128ReplaceLane = ReduceOperationClosure_2<
    { Opcode::Simd128ReplaceLane as u8 },
    ReduceSimd128ReplaceLaneContinuationVariableReducer,
    V<Simd128>,
    V<Any>,
    Simd128ReplaceLaneOpKind,
    u8,
>;

pub type ReduceOperationClosureLoadStackArgument = ReduceOperationClosureGraphEmitter<
    { Opcode::LoadStackArgument as u8 },
    ReduceLoadStackArgumentContinuationVariableReducer,
    V<Word64>,
    V<Word64>,
>;

pub type ReduceOperationClosureComparisonOpIndex = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    OpIndex,
    OpIndex,
    ComparisonOpKind,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureComparisonFloat64 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Float64>,
    V<Float64>,
    ComparisonOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStoreMessage = ReduceOperationClosureGraphEmitter<
    { Opcode::StoreMessage as u8 },
    ReduceStoreMessageContinuationVariableReducer,
    V<Word64>,
    V<Object>,
>;

pub type ReduceOperationClosureTransitionElementsKindOrCheckMap = ReduceOperationClosure_2<
    { Opcode::TransitionElementsKindOrCheckMap as u8 },
    ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer,
    V<HeapObject>,
    V<Map>,
    V<EagerFrameState>,
    ElementsTransitionWithMultipleSources,
>;

pub type ReduceOperationClosureStringFromCodePointAt = ReduceOperationClosureGraphEmitter<
    { Opcode::StringFromCodePointAt as u8 },
    ReduceStringFromCodePointAtContinuationVariableReducer,
    V<String>,
    V<Word64>,
>;

pub type ReduceOperationClosureSimd128Test = ReduceOperationClosureGraphEmitter<
    { Opcode::Simd128Test as u8 },
    ReduceSimd128TestContinuationVariableReducer,
    V<Simd128>,
    Simd128TestOpKind,
>;

pub type ReduceOperationClosureBigIntUnary = ReduceOperationClosureGraphEmitter<
    { Opcode::BigIntUnary as u8 },
    ReduceBigIntUnaryContinuationVariableReducer,
    V<BigInt>,
    BigIntUnaryOpKind,
>;

pub type ReduceOperationClosureLoadTypedElement = ReduceOperationClosure_3<
    { Opcode::LoadTypedElement as u8 },
    ReduceLoadTypedElementContinuationVariableReducer,
    OpIndex,
    V<Object>,
    V<Word64>,
    V<Word64>,
    ExternalArrayType,
>;

pub type ReduceOperationClosureEnsureWritableFastElements = ReduceOperationClosureGraphEmitter<
    { Opcode::EnsureWritableFastElements as u8 },
    ReduceEnsureWritableFastElementsContinuationVariableReducer,
    V<Object>,
    V<Object>,
>;

pub type ReduceOperationClosureCheckEqualsInternalizedString = ReduceOperationClosure<
    { Opcode::CheckEqualsInternalizedString as u8 },
    ReduceCheckEqualsInternalizedStringContinuationVariableReducer,
    V<Object>,
    V<Object>,
    V<EagerFrameState>,
>;

pub type ReduceOperationClosureAllocate = ReduceOperationClosure<
    { Opcode::Allocate as u8 },
    ReduceAllocateContinuationExplicitTruncationReducer,
    V<Word64>,
    AllocationType,
    AllocationAlignment,
>;

pub type ReduceOperationClosureTransitionElementsKind = ReduceOperationClosureGraphEmitter<
    { Opcode::TransitionElementsKind as u8 },
    ReduceTransitionElementsKindContinuationVariableReducer,
    V<HeapObject>,
    ElementsTransition,
>;

rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::Unreachable as u8 }, ReduceUnreachableContinuationExplicitTruncationReducer> as Call_2: call(&self) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::LoadRootRegister as u8 }, ReduceLoadRootRegisterContinuationExplicitTruncationReducer> as Call_2: call(&self) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::LoadStackPointer as u8 }, ReduceLoadStackPointerContinuationVariableReducer> as Call_2: call(&self) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::CatchBlockBegin as u8 }, ReduceCatchBlockBeginContinuationVariableReducer> as Call_2: call(&self) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::GetContinuationPreservedEmbedderData as u8 }, ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer> as Call_2: call(&self) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::DebugBreak as u8 }, ReduceDebugBreakContinuationVariableReducer> as Call_2: call(&self) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::MajorGCForCompilerTesting as u8 }, ReduceMajorGCForCompilerTestingContinuationExplicitTruncationReducer> as Call_2: call(&self) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureWeakCollectionGet as CallWith2Args: call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::SetContinuationPreservedEmbedderData as u8 }, ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer, V<Object>> as CallWithArgs: call(&self, args: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::Retain as u8 }, ReduceRetainContinuationExplicitTruncationReducer, V<Object>> as CallWithArgs: call(&self, args: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureEnsureWritableFastElements as CallWith2Args: call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureCheckEqualsInternalizedString as CallWith3ArgsOpIndex: call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureLoadFieldByIndex as CallWith2Args: call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringConcat as CallWith3ArgsOpIndex: call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::AbortCSADcheck as u8 }, ReduceAbortCSADcheckContinuationVariableReducer, V<String>> as CallWithArgs: call(&self, args: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::StringLength as u8 }, ReduceStringLengthContinuationExplicitTruncationReducer, V<String>> as CallWithArgs: call(&self, args: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringOrOddballStrictEqual as CallWith2Args: call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringIndexOf as CallWith3ArgsOpIndex: call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringSubstring as CallWith3ArgsOpIndex: call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringFromCodePointAt as CallWith2Args: call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureFloat64SameValue as CallWith2Args: call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureNewConsString as CallWith3ArgsOpIndex: call(&self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureBitcastWord32PairToFloat64 as CallWith2Args: call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::SetStackPointer as u8 }, ReduceSetStackPointerContinuationVariableReducer, V<Word64>> as CallWithArgs: call(&self, args: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::LoadMessage as u8 }, ReduceLoadMessageContinuationVariableReducer, V<Word64>> as CallWithArgs: call(&self, args: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStoreMessage as CallWith2Args: call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureLoadStackArgument as CallWith2Args: call(&self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
