// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assert-types-reducer.h

use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::CanThrow;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerData, AssemblerOpInterfaceAssertTypesReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, OpIndex, V, Word32};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp,
    ArraySetOp, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicWord32PairOp, BigIntBinopOp, BigIntComparisonOp,
    BigIntUnaryOp, BitcastWord32PairToFloat64Op, BranchOp, CallOp, CatchBlockBeginOp, ChangeOp, ChangeOrDeoptOp,
    CheckEqualsInternalizedStringOp, CheckExceptionOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp,
    CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ConstantOp,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertOp,
    ConvertUntaggedToJSPrimitiveOp, ConvertWordToSmiOrDeoptOp, DeadOp, DebugBreakOp, DebugPrintOp, DeoptimizeIfOp,
    DeoptimizeOp, DidntThrowOp, DoubleArrayMinMaxOp, EnsureWritableFastElementsOp, ExternConvertAnyOp, FastApiCallOp,
    FindOrderedHashEntryOp, Float64SameValueOp, FloatBinopOp, FloatIsOp, FloatUnaryOp, FrameConstantOp, FrameStateOp,
    GenericBinopOp, GenericUnopOp, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp,
    IsRootConstantOp, JSStackCheckOp, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp,
    LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp,
    MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewConsStringOp, NullOp,
    ObjectIsNumericValueOp, ObjectIsOp, OperationT, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedUnaryOp,
    ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp,
    ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SelectOp,
    SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, Simd128BinopOp, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadPairDeinterleaveOp, Simd128LoadTransformOp,
    Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128ShuffleOp, Simd128SplatOp,
    Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256LoadTransformOp, Simd256PermqOp, Simd256ShiftOp, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp,
    Simd256TernaryOp, Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp,
    StaticAssertOp, StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp,
    StringComparisonOp, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp,
    StringSubstringOp, StringToCaseIntlOp, StructAtomicRMWOp, StructGetOp, StructSetOp, SwitchOp, TaggedBitcastOp,
    TailCallOp, ToNumberOrNumericOp, TransitionAndStoreArrayElementOp, TransitionElementsKindOp,
    TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TypedArrayLengthOp, UnreachableOp, WasmAllocateArrayOp,
    WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp, WasmStackCheckOp, WasmTrapOp,
    WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp, Word32PairBinopOp, Word64Add3Op,
    Word64AddSub128BinopOp, Word64MulWideOp, WordBinopDeoptOnOverflowOp, WordBinopOp, WordUnaryOp,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, RegisterRepresentationEnum};
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducer, can_be_typed_abort_csa_dcheck_op, can_be_typed_allocate_op,
    can_be_typed_any_convert_extern_op, can_be_typed_arguments_length_op, can_be_typed_array_atomic_rmw_op,
    can_be_typed_array_get_op, can_be_typed_array_length_op, can_be_typed_array_set_op,
    can_be_typed_assert_not_null_op, can_be_typed_assume_map_op, can_be_typed_atomic_rmw_op,
    can_be_typed_atomic_word32_pair_op, can_be_typed_bigint_binop_op, can_be_typed_bigint_comparison_op,
    can_be_typed_bigint_unary_op, can_be_typed_bitcast_word32_pair_to_float64_op, can_be_typed_branch_op,
    can_be_typed_call_op, can_be_typed_catch_block_begin_op, can_be_typed_change_op, can_be_typed_change_or_deopt_op,
    can_be_typed_check_equals_internalized_string_op, can_be_typed_check_exception_op,
    can_be_typed_check_homomorphic_op, can_be_typed_check_maglev_type_op, can_be_typed_check_maps_op,
    can_be_typed_check_turboshaft_type_of_op, can_be_typed_checked_closure_op, can_be_typed_comment_op,
    can_be_typed_compare_maps_op, can_be_typed_comparison_op, can_be_typed_convert_js_primitive_to_object_op,
    can_be_typed_convert_js_primitive_to_untagged_op, can_be_typed_convert_js_primitive_to_untagged_or_deopt_op,
    can_be_typed_convert_op, can_be_typed_convert_untagged_to_js_primitive_op,
    can_be_typed_convert_word_to_smi_or_deopt_op, can_be_typed_dead_op, can_be_typed_debug_break_op,
    can_be_typed_debug_print_op, can_be_typed_deoptimize_if_op, can_be_typed_deoptimize_op,
    can_be_typed_didnt_throw_op, can_be_typed_double_array_min_max_op, can_be_typed_ensure_writable_fast_elements_op,
    can_be_typed_extern_convert_any_op, can_be_typed_fast_api_call_op, can_be_typed_find_ordered_hash_entry_op,
    can_be_typed_float64_same_value_op, can_be_typed_float_binop_op, can_be_typed_float_is_op,
    can_be_typed_float_unary_op, can_be_typed_frame_constant_op, can_be_typed_frame_state_op,
    can_be_typed_generic_binop_op, can_be_typed_generic_unop_op,
    can_be_typed_get_continuation_preserved_embedder_data_op, can_be_typed_global_get_op, can_be_typed_global_set_op,
    can_be_typed_goto_op, can_be_typed_is_null_op, can_be_typed_is_root_constant_op, can_be_typed_js_stack_check_op,
    can_be_typed_load_data_view_element_op, can_be_typed_load_dictionary_field_op,
    can_be_typed_load_external_pointer_op, can_be_typed_load_field_by_index_op, can_be_typed_load_message_op,
    can_be_typed_load_op, can_be_typed_load_stack_argument_op, can_be_typed_load_stack_pointer_op,
    can_be_typed_load_trusted_pointer_op, can_be_typed_load_typed_element_op,
    can_be_typed_major_gc_for_compiler_testing_op, can_be_typed_make_tuple_op,
    can_be_typed_maybe_grow_fast_elements_op, can_be_typed_memory_barrier_op, can_be_typed_memory_copy_op,
    can_be_typed_memory_fill_op, can_be_typed_new_arguments_elements_op, can_be_typed_new_array_op,
    can_be_typed_new_cons_string_op, can_be_typed_null_op, can_be_typed_object_is_numeric_value_op,
    can_be_typed_object_is_op, can_be_typed_osr_value_op, can_be_typed_overflow_checked_binop_op,
    can_be_typed_overflow_checked_unary_op, can_be_typed_parameter_op, can_be_typed_pause_op,
    can_be_typed_pending_loop_phi_op, can_be_typed_phi_op, can_be_typed_prepare_for_loop_op,
    can_be_typed_process_wasm_argument_op, can_be_typed_projection_op, can_be_typed_retain_op, can_be_typed_return_op,
    can_be_typed_root_constant_op, can_be_typed_rtt_canon_op, can_be_typed_runtime_abort_op,
    can_be_typed_same_value_op, can_be_typed_select_op, can_be_typed_set_continuation_preserved_embedder_data_op,
    can_be_typed_set_stack_pointer_op, can_be_typed_shift_op, can_be_typed_simd128_binop_op,
    can_be_typed_simd128_constant_op, can_be_typed_simd128_extract_lane_op, can_be_typed_simd128_lane_memory_op,
    can_be_typed_simd128_load_pair_deinterleave_op, can_be_typed_simd128_load_transform_op,
    can_be_typed_simd128_move_lane_op, can_be_typed_simd128_reduce_op, can_be_typed_simd128_replace_lane_op,
    can_be_typed_simd128_shift_op, can_be_typed_simd128_shuffle_op, can_be_typed_simd128_splat_op,
    can_be_typed_simd128_ternary_op, can_be_typed_simd128_test_op, can_be_typed_simd128_unary_op,
    can_be_typed_simd256_binop_op, can_be_typed_simd256_constant_op, can_be_typed_simd256_extract128_lane_op,
    can_be_typed_simd256_load_transform_op, can_be_typed_simd256_permq_op, can_be_typed_simd256_shift_op,
    can_be_typed_simd256_shufd_op, can_be_typed_simd256_shufps_op, can_be_typed_simd256_splat_op,
    can_be_typed_simd256_ternary_op, can_be_typed_simd256_unary_op, can_be_typed_simd256_unpack_op,
    can_be_typed_simd_pack128_to256_op, can_be_typed_stack_pointer_greater_than_op, can_be_typed_stack_slot_op,
    can_be_typed_static_assert_op, can_be_typed_store_data_view_element_op, can_be_typed_store_message_op,
    can_be_typed_store_op, can_be_typed_store_typed_element_op, can_be_typed_string_as_wtf16_op,
    can_be_typed_string_at_op, can_be_typed_string_comparison_op, can_be_typed_string_concat_op,
    can_be_typed_string_from_code_point_at_op, can_be_typed_string_index_of_op, can_be_typed_string_length_op,
    can_be_typed_string_locale_compare_intl_op, can_be_typed_string_or_oddball_strict_equal_op,
    can_be_typed_string_prepare_for_get_code_unit_op, can_be_typed_string_slice_op, can_be_typed_string_substring_op,
    can_be_typed_string_to_case_intl_op, can_be_typed_struct_atomic_rmw_op, can_be_typed_struct_get_op,
    can_be_typed_struct_set_op, can_be_typed_switch_op, can_be_typed_tagged_bitcast_op, can_be_typed_tail_call_op,
    can_be_typed_to_number_or_numeric_op, can_be_typed_transition_and_store_array_element_op,
    can_be_typed_transition_elements_kind_op, can_be_typed_transition_elements_kind_or_check_map_op,
    can_be_typed_trap_if_op, can_be_typed_truncate_js_primitive_to_untagged_op,
    can_be_typed_truncate_js_primitive_to_word32_or_deopt_op, can_be_typed_try_change_op,
    can_be_typed_typed_array_length_op, can_be_typed_unreachable_op, can_be_typed_wasm_allocate_array_op,
    can_be_typed_wasm_allocate_struct_op, can_be_typed_wasm_fx_arg_buffer_op,
    can_be_typed_wasm_inc_coverage_counter_op, can_be_typed_wasm_ref_func_op, can_be_typed_wasm_stack_check_op,
    can_be_typed_wasm_trap_op, can_be_typed_wasm_type_annotation_op, can_be_typed_wasm_type_cast_op,
    can_be_typed_wasm_type_check_op, can_be_typed_weak_collection_get_op, can_be_typed_word32_pair_binop_op,
    can_be_typed_word64_add3_op, can_be_typed_word64_add_sub128_binop_op, can_be_typed_word64_mul_wide_op,
    can_be_typed_word_binop_deopt_on_overflow_op, can_be_typed_word_binop_op, can_be_typed_word_unary_op,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation, ReduceAllocateContinuation, ReduceAnyConvertExternContinuation,
    ReduceArgumentsLengthContinuation, ReduceArrayAtomicRMWContinuation, ReduceArrayGetContinuation,
    ReduceArrayLengthContinuation, ReduceArraySetContinuation, ReduceAssertNotNullContinuation,
    ReduceAssumeMapContinuation, ReduceAtomicRMWContinuation, ReduceAtomicWord32PairContinuation,
    ReduceBigIntBinopContinuation, ReduceBigIntComparisonContinuation, ReduceBigIntUnaryContinuation,
    ReduceBitcastWord32PairToFloat64Continuation, ReduceBranchContinuation, ReduceCallContinuation,
    ReduceCatchBlockBeginContinuation, ReduceChangeContinuation, ReduceChangeOrDeoptContinuation,
    ReduceCheckEqualsInternalizedStringContinuation, ReduceCheckExceptionContinuation,
    ReduceCheckHomomorphicContinuation, ReduceCheckMaglevTypeContinuation, ReduceCheckMapsContinuation,
    ReduceCheckTurboshaftTypeOfContinuation, ReduceCheckedClosureContinuation, ReduceCommentContinuation,
    ReduceCompareMapsContinuation, ReduceComparisonContinuation, ReduceConstantContinuation, ReduceConvertContinuation,
    ReduceConvertJSPrimitiveToObjectContinuation, ReduceConvertJSPrimitiveToUntaggedContinuation,
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation, ReduceConvertUntaggedToJSPrimitiveContinuation,
    ReduceConvertWordToSmiOrDeoptContinuation, ReduceDeadContinuation, ReduceDebugBreakContinuation,
    ReduceDebugPrintContinuation, ReduceDeoptimizeContinuation, ReduceDeoptimizeIfContinuation,
    ReduceDidntThrowContinuation, ReduceDoubleArrayMinMaxContinuation, ReduceEnsureWritableFastElementsContinuation,
    ReduceExternConvertAnyContinuation, ReduceFastApiCallContinuation, ReduceFindOrderedHashEntryContinuation,
    ReduceFloat64SameValueContinuation, ReduceFloatBinopContinuation, ReduceFloatIsContinuation,
    ReduceFloatUnaryContinuation, ReduceFrameConstantContinuation, ReduceFrameStateContinuation,
    ReduceGenericBinopContinuation, ReduceGenericUnopContinuation,
    ReduceGetContinuationPreservedEmbedderDataContinuation, ReduceGlobalGetContinuation, ReduceGlobalSetContinuation,
    ReduceGotoContinuation, ReduceIsNullContinuation, ReduceIsRootConstantContinuation, ReduceJSStackCheckContinuation,
    ReduceLoadContinuation, ReduceLoadDataViewElementContinuation, ReduceLoadDictionaryFieldContinuation,
    ReduceLoadExternalPointerContinuation, ReduceLoadFieldByIndexContinuation, ReduceLoadMessageContinuation,
    ReduceLoadRootRegisterContinuation, ReduceLoadStackArgumentContinuation, ReduceLoadStackPointerContinuation,
    ReduceLoadTrustedPointerContinuation, ReduceLoadTypedElementContinuation,
    ReduceMajorGCForCompilerTestingContinuation, ReduceMakeTupleContinuation, ReduceMaybeGrowFastElementsContinuation,
    ReduceMemoryBarrierContinuation, ReduceMemoryCopyContinuation, ReduceMemoryFillContinuation,
    ReduceNewArgumentsElementsContinuation, ReduceNewArrayContinuation, ReduceNewConsStringContinuation,
    ReduceNullContinuation, ReduceObjectIsContinuation, ReduceObjectIsNumericValueContinuation,
    ReduceOsrValueContinuation, ReduceOverflowCheckedBinopContinuation, ReduceOverflowCheckedUnaryContinuation,
    ReduceParameterContinuation, ReducePauseContinuation, ReducePendingLoopPhiContinuation, ReducePhiContinuation,
    ReducePrepareForLoopContinuation, ReduceProcessWasmArgumentContinuation, ReduceProjectionContinuation,
    ReduceRetainContinuation, ReduceReturnContinuation, ReduceRootConstantContinuation, ReduceRttCanonContinuation,
    ReduceRuntimeAbortContinuation, ReduceSameValueContinuation, ReduceSelectContinuation,
    ReduceSetContinuationPreservedEmbedderDataContinuation, ReduceSetStackPointerContinuation, ReduceShiftContinuation,
    ReduceSimd128BinopContinuation, ReduceSimd128ConstantContinuation, ReduceSimd128ExtractLaneContinuation,
    ReduceSimd128LaneMemoryContinuation, ReduceSimd128LoadPairDeinterleaveContinuation,
    ReduceSimd128LoadTransformContinuation, ReduceSimd128MoveLaneContinuation, ReduceSimd128ReduceContinuation,
    ReduceSimd128ReplaceLaneContinuation, ReduceSimd128ShiftContinuation, ReduceSimd128ShuffleContinuation,
    ReduceSimd128SplatContinuation, ReduceSimd128TernaryContinuation, ReduceSimd128TestContinuation,
    ReduceSimd128UnaryContinuation, ReduceSimd256BinopContinuation, ReduceSimd256ConstantContinuation,
    ReduceSimd256Extract128LaneContinuation, ReduceSimd256LoadTransformContinuation, ReduceSimd256PermqContinuation,
    ReduceSimd256ShiftContinuation, ReduceSimd256ShufdContinuation, ReduceSimd256ShufpsContinuation,
    ReduceSimd256SplatContinuation, ReduceSimd256TernaryContinuation, ReduceSimd256UnaryContinuation,
    ReduceSimd256UnpackContinuation, ReduceSimdPack128To256Continuation, ReduceStackPointerGreaterThanContinuation,
    ReduceStackSlotContinuation, ReduceStaticAssertContinuation, ReduceStoreContinuation,
    ReduceStoreDataViewElementContinuation, ReduceStoreMessageContinuation, ReduceStoreTypedElementContinuation,
    ReduceStringAsWtf16Continuation, ReduceStringAtContinuation, ReduceStringComparisonContinuation,
    ReduceStringConcatContinuation, ReduceStringFromCodePointAtContinuation, ReduceStringIndexOfContinuation,
    ReduceStringLengthContinuation, ReduceStringLocaleCompareIntlContinuation,
    ReduceStringOrOddballStrictEqualContinuation, ReduceStringPrepareForGetCodeUnitContinuation,
    ReduceStringSliceContinuation, ReduceStringSubstringContinuation, ReduceStringToCaseIntlContinuation,
    ReduceStructAtomicRMWContinuation, ReduceStructGetContinuation, ReduceStructSetContinuation,
    ReduceSwitchContinuation, ReduceTaggedBitcastContinuation, ReduceTailCallContinuation,
    ReduceToNumberOrNumericContinuation, ReduceTransitionAndStoreArrayElementContinuation,
    ReduceTransitionElementsKindContinuation, ReduceTransitionElementsKindOrCheckMapContinuation,
    ReduceTrapIfContinuation, ReduceTruncateJSPrimitiveToUntaggedContinuation,
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation, ReduceTryChangeContinuation,
    ReduceTypedArrayLengthContinuation, ReduceUnreachableContinuation, ReduceWasmAllocateArrayContinuation,
    ReduceWasmAllocateStructContinuation, ReduceWasmFXArgBufferContinuation, ReduceWasmIncCoverageCounterContinuation,
    ReduceWasmRefFuncContinuation, ReduceWasmStackCheckContinuation, ReduceWasmTrapContinuation,
    ReduceWasmTypeAnnotationContinuation, ReduceWasmTypeCastContinuation, ReduceWasmTypeCheckContinuation,
    ReduceWeakCollectionGetContinuation, ReduceWord32PairBinopContinuation, ReduceWord64Add3Continuation,
    ReduceWord64AddSub128BinopContinuation, ReduceWord64MulWideContinuation, ReduceWordBinopContinuation,
    ReduceWordBinopDeoptOnOverflowContinuation, ReduceWordUnaryContinuation, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::objects::contexts::Context;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertTypesReducer {
    pub base: UniformReducerAdapter<
        EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
    >,
    pub isolate: Ptr<Isolate>,
    /// We cannot emit type assertions in graphs that have lowered fast api
    /// calls that can throw, because a call to the type assertion builtin could
    /// be emitted between the throwing call and the branch to the handler. This
    /// will violate checks that we are not crossing runtime boundaries while an
    /// exception is still pending.
    pub type_assertions_allowed: bool,
}

rt::derives!(AssertTypesReducer, base: UniformReducerAdapter<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>);

impl AssertTypesReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        UniformReducerAdapter::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::construct(self);
        self.m().isolate = self.asm().data().isolate();
        self.m().type_assertions_allowed = !self.asm().data().graph_has_lowered_fast_api_calls();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        UniformReducerAdapter::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerAssertTypesReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn no_context_constant(&self) -> TaggedSmi { Smi::from_int(Context::NO_CONTEXT) }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_abort_csa_dcheck_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AbortCSADcheckOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceAbortCSADcheckContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_abort_csa_dcheck_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AbortCSADcheckOp>::is_block_terminator::<{ OperationT::<AbortCSADcheckOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_allocate_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AllocateOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceAllocateContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_allocate_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AllocateOp>::is_block_terminator::<{ OperationT::<AllocateOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_any_convert_extern_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AnyConvertExternOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceAnyConvertExternContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_any_convert_extern_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AnyConvertExternOp>::is_block_terminator::<{ OperationT::<AnyConvertExternOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_arguments_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceArgumentsLengthContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_arguments_length_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArgumentsLengthOp>::is_block_terminator::<{ OperationT::<ArgumentsLengthOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayAtomicRMWOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceArrayAtomicRMWContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_array_atomic_rmw_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArrayAtomicRMWOp>::is_block_terminator::<{ OperationT::<ArrayAtomicRMWOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayGetOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceArrayGetContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_array_get_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArrayGetOp>::is_block_terminator::<{ OperationT::<ArrayGetOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArrayLengthOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceArrayLengthContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_array_length_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArrayLengthOp>::is_block_terminator::<{ OperationT::<ArrayLengthOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_set_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ArraySetOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceArraySetContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_array_set_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArraySetOp>::is_block_terminator::<{ OperationT::<ArraySetOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assert_not_null_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssertNotNullOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceAssertNotNullContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_assert_not_null_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AssertNotNullOp>::is_block_terminator::<{ OperationT::<AssertNotNullOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assume_map_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AssumeMapOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceAssumeMapContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_assume_map_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AssumeMapOp>::is_block_terminator::<{ OperationT::<AssumeMapOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicRMWOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceAtomicRMWContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_atomic_rmw_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AtomicRMWOp>::is_block_terminator::<{ OperationT::<AtomicRMWOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_word32_pair_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceAtomicWord32PairContinuation::<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>::new(self.p().cast())).reduce_input_graph_atomic_word32_pair_op::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_atomic_word32_pair_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AtomicWord32PairOp>::is_block_terminator::<{ OperationT::<AtomicWord32PairOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntBinopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceBigIntBinopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_bigint_binop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BigIntBinopOp>::is_block_terminator::<{ OperationT::<BigIntBinopOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntComparisonOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceBigIntComparisonContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_bigint_comparison_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BigIntComparisonOp>::is_block_terminator::<{ OperationT::<BigIntComparisonOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BigIntUnaryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceBigIntUnaryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_bigint_unary_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BigIntUnaryOp>::is_block_terminator::<{ OperationT::<BigIntUnaryOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bitcast_word32_pair_to_float64_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BitcastWord32PairToFloat64Op>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceBitcastWord32PairToFloat64Continuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_bitcast_word32_pair_to_float64_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BitcastWord32PairToFloat64Op>::is_block_terminator::<
            { OperationT::<BitcastWord32PairToFloat64Op>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_branch_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<BranchOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceBranchContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_branch_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BranchOp>::is_block_terminator::<{ OperationT::<BranchOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_call_op(&self, ig_index: OpIndex, operation: Ptr<CallOp>) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCallContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_list1(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_call_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CallOp>::is_block_terminator::<{ OperationT::<CallOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_catch_block_begin_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CatchBlockBeginOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCatchBlockBeginContinuation::<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>::new(self.p().cast())).reduce_input_graph_op_index::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, (), ()>(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_catch_block_begin_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CatchBlockBeginOp>::is_block_terminator::<{ OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceChangeContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_change_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ChangeOp>::is_block_terminator::<{ OperationT::<ChangeOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceChangeOrDeoptContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_type_inference_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_change_or_deopt_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ChangeOrDeoptOp>::is_block_terminator::<{ OperationT::<ChangeOrDeoptOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_equals_internalized_string_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCheckEqualsInternalizedStringContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_check_equals_internalized_string_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckEqualsInternalizedStringOp>::is_block_terminator::<
            { OperationT::<CheckEqualsInternalizedStringOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_exception_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckExceptionOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCheckExceptionContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, ()>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_check_exception_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckExceptionOp>::is_block_terminator::<{ OperationT::<CheckExceptionOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_homomorphic_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCheckHomomorphicContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_check_homomorphic_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckHomomorphicOp>::is_block_terminator::<{ OperationT::<CheckHomomorphicOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maglev_type_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMaglevTypeOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCheckMaglevTypeContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_check_maglev_type_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckMaglevTypeOp>::is_block_terminator::<{ OperationT::<CheckMaglevTypeOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckMapsOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCheckMapsContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_check_maps_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckMapsOp>::is_block_terminator::<{ OperationT::<CheckMapsOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_turboshaft_type_of_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckTurboshaftTypeOfOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCheckTurboshaftTypeOfContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_check_turboshaft_type_of_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckTurboshaftTypeOfOp>::is_block_terminator::<
            { OperationT::<CheckTurboshaftTypeOfOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_checked_closure_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CheckedClosureOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCheckedClosureContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_checked_closure_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckedClosureOp>::is_block_terminator::<{ OperationT::<CheckedClosureOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comment_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CommentOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCommentContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_comment_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CommentOp>::is_block_terminator::<{ OperationT::<CommentOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_compare_maps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<CompareMapsOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceCompareMapsContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_compare_maps_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CompareMapsOp>::is_block_terminator::<{ OperationT::<CompareMapsOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ComparisonOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceComparisonContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_comparison_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ComparisonOp>::is_block_terminator::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConstantOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceConstantContinuation::<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>::new(self.p().cast())).reduce_input_graph_constant_op::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(ig_index, operation);
        // Constants are constant by definition, so asserting their types doesn't
        // seem super useful. Additionally, they can appear before Parameters in
        // the graph, which leads to issues because asserting their types requires
        // inserting a Call in the graph, which can overwrite the value of
        // Parameters.
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_object_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceConvertJSPrimitiveToObjectContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_convert_js_primitive_to_object_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertJSPrimitiveToObjectOp>::is_block_terminator::<
            { OperationT::<ConvertJSPrimitiveToObjectOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_convert_js_primitive_to_untagged_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertJSPrimitiveToUntaggedOp>::is_block_terminator::<
            { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_convert_js_primitive_to_untagged_or_deopt_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::is_block_terminator::<
            { OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceConvertContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_type_inference_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_convert_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertOp>::is_block_terminator::<{ OperationT::<ConvertOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_untagged_to_js_primitive_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceConvertUntaggedToJSPrimitiveContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_convert_untagged_to_js_primitive_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertUntaggedToJSPrimitiveOp>::is_block_terminator::<
            { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_word_to_smi_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceConvertWordToSmiOrDeoptContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_convert_word_to_smi_or_deopt_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertWordToSmiOrDeoptOp>::is_block_terminator::<
            { OperationT::<ConvertWordToSmiOrDeoptOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_dead_op(&self, ig_index: OpIndex, operation: Ptr<DeadOp>) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceDeadContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_dead_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DeadOp>::is_block_terminator::<{ OperationT::<DeadOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_break_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugBreakOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceDebugBreakContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_debug_break_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DebugBreakOp>::is_block_terminator::<{ OperationT::<DebugBreakOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_print_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DebugPrintOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceDebugPrintContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_debug_print_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DebugPrintOp>::is_block_terminator::<{ OperationT::<DebugPrintOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_if_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceDeoptimizeIfContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_deoptimize_if_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DeoptimizeIfOp>::is_block_terminator::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DeoptimizeOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceDeoptimizeContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_deoptimize_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DeoptimizeOp>::is_block_terminator::<{ OperationT::<DeoptimizeOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_didnt_throw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DidntThrowOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceDidntThrowContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, ()>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_didnt_throw_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DidntThrowOp>::is_block_terminator::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_double_array_min_max_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceDoubleArrayMinMaxContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_double_array_min_max_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DoubleArrayMinMaxOp>::is_block_terminator::<{ OperationT::<DoubleArrayMinMaxOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_ensure_writable_fast_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceEnsureWritableFastElementsContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_ensure_writable_fast_elements_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<EnsureWritableFastElementsOp>::is_block_terminator::<
            { OperationT::<EnsureWritableFastElementsOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_extern_convert_any_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ExternConvertAnyOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceExternConvertAnyContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_extern_convert_any_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ExternConvertAnyOp>::is_block_terminator::<{ OperationT::<ExternConvertAnyOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_fast_api_call_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FastApiCallOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceFastApiCallContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_fast_api_call_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FastApiCallOp>::is_block_terminator::<{ OperationT::<FastApiCallOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_find_ordered_hash_entry_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceFindOrderedHashEntryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_find_ordered_hash_entry_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FindOrderedHashEntryOp>::is_block_terminator::<
            { OperationT::<FindOrderedHashEntryOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float64_same_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Float64SameValueOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceFloat64SameValueContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_float64_same_value_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Float64SameValueOp>::is_block_terminator::<{ OperationT::<Float64SameValueOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatBinopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceFloatBinopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_stack_bottom_type_inference_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_float_binop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FloatBinopOp>::is_block_terminator::<{ OperationT::<FloatBinopOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_is_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatIsOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceFloatIsContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_float_is_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FloatIsOp>::is_block_terminator::<{ OperationT::<FloatIsOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FloatUnaryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceFloatUnaryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_float_unary_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FloatUnaryOp>::is_block_terminator::<{ OperationT::<FloatUnaryOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameConstantOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceFrameConstantContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_frame_constant_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FrameConstantOp>::is_block_terminator::<{ OperationT::<FrameConstantOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_state_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<FrameStateOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceFrameStateContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_frame_state_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FrameStateOp>::is_block_terminator::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_generic_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericBinopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceGenericBinopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_generic_binop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GenericBinopOp>::is_block_terminator::<{ OperationT::<GenericBinopOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_generic_unop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GenericUnopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceGenericUnopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_generic_unop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GenericUnopOp>::is_block_terminator::<{ OperationT::<GenericUnopOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_get_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceGetContinuationPreservedEmbedderDataContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_get_continuation_preserved_embedder_data_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GetContinuationPreservedEmbedderDataOp>::is_block_terminator::<
            { OperationT::<GetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalGetOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceGlobalGetContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_global_get_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GlobalGetOp>::is_block_terminator::<{ OperationT::<GlobalGetOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_set_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<GlobalSetOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceGlobalSetContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_global_set_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GlobalSetOp>::is_block_terminator::<{ OperationT::<GlobalSetOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op(&self, ig_index: OpIndex, operation: Ptr<GotoOp>) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceGotoContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, ()>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_goto_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GotoOp>::is_block_terminator::<{ OperationT::<GotoOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_null_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsNullOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceIsNullContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_is_null_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<IsNullOp>::is_block_terminator::<{ OperationT::<IsNullOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_root_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<IsRootConstantOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceIsRootConstantContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_is_root_constant_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<IsRootConstantOp>::is_block_terminator::<{ OperationT::<IsRootConstantOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_js_stack_check_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<JSStackCheckOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceJSStackCheckContinuation::<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>::new(self.p().cast())).reduce_input_graph_op_index::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_js_stack_check_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<JSStackCheckOp>::is_block_terminator::<{ OperationT::<JSStackCheckOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_data_view_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDataViewElementOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadDataViewElementContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_data_view_element_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadDataViewElementOp>::is_block_terminator::<
            { OperationT::<LoadDataViewElementOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_dictionary_field_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadDictionaryFieldContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_dictionary_field_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadDictionaryFieldOp>::is_block_terminator::<
            { OperationT::<LoadDictionaryFieldOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_external_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadExternalPointerOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadExternalPointerContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_external_pointer_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadExternalPointerOp>::is_block_terminator::<
            { OperationT::<LoadExternalPointerOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_field_by_index_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadFieldByIndexContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_field_by_index_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadFieldByIndexOp>::is_block_terminator::<{ OperationT::<LoadFieldByIndexOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_message_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadMessageOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadMessageContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_message_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadMessageOp>::is_block_terminator::<{ OperationT::<LoadMessageOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op(&self, ig_index: OpIndex, operation: Ptr<LoadOp>) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadOp>::is_block_terminator::<{ OperationT::<LoadOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_root_register_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadRootRegisterOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadRootRegisterContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        // load_root_register is a bit special and should never be materialized,
        // hence we cannot assert its type.
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_argument_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadStackArgumentContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_stack_argument_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadStackArgumentOp>::is_block_terminator::<{ OperationT::<LoadStackArgumentOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadStackPointerOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadStackPointerContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_stack_pointer_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadStackPointerOp>::is_block_terminator::<{ OperationT::<LoadStackPointerOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_trusted_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTrustedPointerOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadTrustedPointerContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_trusted_pointer_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadTrustedPointerOp>::is_block_terminator::<{ OperationT::<LoadTrustedPointerOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_typed_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<LoadTypedElementOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceLoadTypedElementContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_load_typed_element_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadTypedElementOp>::is_block_terminator::<{ OperationT::<LoadTypedElementOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MajorGCForCompilerTestingOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceMajorGCForCompilerTestingContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_major_gc_for_compiler_testing_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MajorGCForCompilerTestingOp>::is_block_terminator::<
            { OperationT::<MajorGCForCompilerTestingOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_make_tuple_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MakeTupleOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceMakeTupleContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_make_tuple_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MakeTupleOp>::is_block_terminator::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_maybe_grow_fast_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceMaybeGrowFastElementsContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_maybe_grow_fast_elements_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MaybeGrowFastElementsOp>::is_block_terminator::<
            { OperationT::<MaybeGrowFastElementsOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_barrier_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryBarrierOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceMemoryBarrierContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_memory_barrier_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MemoryBarrierOp>::is_block_terminator::<{ OperationT::<MemoryBarrierOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_copy_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryCopyOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceMemoryCopyContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_memory_copy_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MemoryCopyOp>::is_block_terminator::<{ OperationT::<MemoryCopyOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_fill_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<MemoryFillOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceMemoryFillContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_memory_fill_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MemoryFillOp>::is_block_terminator::<{ OperationT::<MemoryFillOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_arguments_elements_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceNewArgumentsElementsContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_new_arguments_elements_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<NewArgumentsElementsOp>::is_block_terminator::<
            { OperationT::<NewArgumentsElementsOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_array_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewArrayOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceNewArrayContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_new_array_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<NewArrayOp>::is_block_terminator::<{ OperationT::<NewArrayOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_cons_string_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<NewConsStringOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceNewConsStringContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_new_cons_string_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<NewConsStringOp>::is_block_terminator::<{ OperationT::<NewConsStringOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_null_op(&self, ig_index: OpIndex, operation: Ptr<NullOp>) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceNullContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_null_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<NullOp>::is_block_terminator::<{ OperationT::<NullOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_numeric_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceObjectIsNumericValueContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_object_is_numeric_value_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ObjectIsNumericValueOp>::is_block_terminator::<
            { OperationT::<ObjectIsNumericValueOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ObjectIsOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceObjectIsContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_type_inference_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_object_is_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ObjectIsOp>::is_block_terminator::<{ OperationT::<ObjectIsOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_osr_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OsrValueOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceOsrValueContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_osr_value_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<OsrValueOp>::is_block_terminator::<{ OperationT::<OsrValueOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedBinopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceOverflowCheckedBinopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_overflow_checked_binop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<OverflowCheckedBinopOp>::is_block_terminator::<
            { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<OverflowCheckedUnaryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceOverflowCheckedUnaryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_overflow_checked_unary_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<OverflowCheckedUnaryOp>::is_block_terminator::<
            { OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ParameterOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceParameterContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, ()>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_parameter_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ParameterOp>::is_block_terminator::<{ OperationT::<ParameterOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pause_op(&self, ig_index: OpIndex, operation: Ptr<PauseOp>) -> OpIndex {
        let og_index = Ptr::to(&mut ReducePauseContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_pause_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<PauseOp>::is_block_terminator::<{ OperationT::<PauseOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pending_loop_phi_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PendingLoopPhiOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReducePendingLoopPhiContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, ()>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_pending_loop_phi_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<PendingLoopPhiOp>::is_block_terminator::<{ OperationT::<PendingLoopPhiOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_phi_op(&self, ig_index: OpIndex, operation: Ptr<PhiOp>) -> OpIndex {
        let og_index = Ptr::to(&mut ReducePhiContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, ()>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_phi_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<PhiOp>::is_block_terminator::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_prepare_for_loop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<PrepareForLoopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReducePrepareForLoopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_prepare_for_loop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<PrepareForLoopOp>::is_block_terminator::<{ OperationT::<PrepareForLoopOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_process_wasm_argument_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProcessWasmArgumentOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceProcessWasmArgumentContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_type_inference_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_process_wasm_argument_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ProcessWasmArgumentOp>::is_block_terminator::<
            { OperationT::<ProcessWasmArgumentOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_projection_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ProjectionOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceProjectionContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, ()>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_projection_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ProjectionOp>::is_block_terminator::<{ OperationT::<ProjectionOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_retain_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RetainOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceRetainContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_retain_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<RetainOp>::is_block_terminator::<{ OperationT::<RetainOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_return_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ReturnOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceReturnContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_return_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ReturnOp>::is_block_terminator::<{ OperationT::<ReturnOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_root_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RootConstantOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceRootConstantContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_root_constant_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<RootConstantOp>::is_block_terminator::<{ OperationT::<RootConstantOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_rtt_canon_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RttCanonOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceRttCanonContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_rtt_canon_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<RttCanonOp>::is_block_terminator::<{ OperationT::<RttCanonOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_runtime_abort_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<RuntimeAbortOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceRuntimeAbortContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_runtime_abort_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<RuntimeAbortOp>::is_block_terminator::<{ OperationT::<RuntimeAbortOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_same_value_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SameValueOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSameValueContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_same_value_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SameValueOp>::is_block_terminator::<{ OperationT::<SameValueOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SelectOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSelectContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_select_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SelectOp>::is_block_terminator::<{ OperationT::<SelectOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_continuation_preserved_embedder_data_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSetContinuationPreservedEmbedderDataContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_set_continuation_preserved_embedder_data_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SetContinuationPreservedEmbedderDataOp>::is_block_terminator::<
            { OperationT::<SetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_stack_pointer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SetStackPointerOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSetStackPointerContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_set_stack_pointer_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SetStackPointerOp>::is_block_terminator::<{ OperationT::<SetStackPointerOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_shift_op(&self, ig_index: OpIndex, operation: Ptr<ShiftOp>) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceShiftContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_shift_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ShiftOp>::is_block_terminator::<{ OperationT::<ShiftOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128BinopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128BinopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_stack_bottom(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_binop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128BinopOp>::is_block_terminator::<{ OperationT::<Simd128BinopOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ConstantOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128ConstantContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_constant_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ConstantOp>::is_block_terminator::<{ OperationT::<Simd128ConstantOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_extract_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ExtractLaneOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128ExtractLaneContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_extract_lane_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ExtractLaneOp>::is_block_terminator::<{ OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_lane_memory_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LaneMemoryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128LaneMemoryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_lane_memory_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128LaneMemoryOp>::is_block_terminator::<{ OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_pair_deinterleave_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadPairDeinterleaveOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128LoadPairDeinterleaveContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_load_pair_deinterleave_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128LoadPairDeinterleaveOp>::is_block_terminator::<
            { OperationT::<Simd128LoadPairDeinterleaveOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128LoadTransformOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128LoadTransformContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_load_transform_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128LoadTransformOp>::is_block_terminator::<
            { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_move_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128MoveLaneOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128MoveLaneContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_move_lane_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128MoveLaneOp>::is_block_terminator::<{ OperationT::<Simd128MoveLaneOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_reduce_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReduceOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128ReduceContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_reduce_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ReduceOp>::is_block_terminator::<{ OperationT::<Simd128ReduceOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_replace_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128ReplaceLaneContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_replace_lane_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ReplaceLaneOp>::is_block_terminator::<{ OperationT::<Simd128ReplaceLaneOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shift_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShiftOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128ShiftContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_shift_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ShiftOp>::is_block_terminator::<{ OperationT::<Simd128ShiftOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shuffle_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128ShuffleContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_shuffle_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ShuffleOp>::is_block_terminator::<{ OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_splat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128SplatOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128SplatContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_splat_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128SplatOp>::is_block_terminator::<{ OperationT::<Simd128SplatOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_ternary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TernaryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128TernaryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_ternary_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128TernaryOp>::is_block_terminator::<{ OperationT::<Simd128TernaryOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_test_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128TestOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128TestContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_test_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128TestOp>::is_block_terminator::<{ OperationT::<Simd128TestOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd128UnaryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd128UnaryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd128_unary_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128UnaryOp>::is_block_terminator::<{ OperationT::<Simd128UnaryOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256BinopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256BinopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_binop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256BinopOp>::is_block_terminator::<{ OperationT::<Simd256BinopOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_constant_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ConstantOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256ConstantContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_constant_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256ConstantOp>::is_block_terminator::<{ OperationT::<Simd256ConstantOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_extract128_lane_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256Extract128LaneOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256Extract128LaneContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_extract128_lane_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256Extract128LaneOp>::is_block_terminator::<
            { OperationT::<Simd256Extract128LaneOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256LoadTransformOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256LoadTransformContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_load_transform_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256LoadTransformOp>::is_block_terminator::<
            { OperationT::<Simd256LoadTransformOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_permq_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256PermqOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256PermqContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_permq_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256PermqOp>::is_block_terminator::<{ OperationT::<Simd256PermqOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shift_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShiftOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256ShiftContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_shift_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256ShiftOp>::is_block_terminator::<{ OperationT::<Simd256ShiftOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufd_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufdOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256ShufdContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_shufd_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256ShufdOp>::is_block_terminator::<{ OperationT::<Simd256ShufdOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufps_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256ShufpsOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256ShufpsContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_shufps_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256ShufpsOp>::is_block_terminator::<{ OperationT::<Simd256ShufpsOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_splat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256SplatOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256SplatContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_splat_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256SplatOp>::is_block_terminator::<{ OperationT::<Simd256SplatOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_ternary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256TernaryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256TernaryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_ternary_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256TernaryOp>::is_block_terminator::<{ OperationT::<Simd256TernaryOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnaryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256UnaryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_unary_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256UnaryOp>::is_block_terminator::<{ OperationT::<Simd256UnaryOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unpack_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Simd256UnpackOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimd256UnpackContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd256_unpack_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256UnpackOp>::is_block_terminator::<{ OperationT::<Simd256UnpackOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd_pack128_to256_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SimdPack128To256Op>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSimdPack128To256Continuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_simd_pack128_to256_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SimdPack128To256Op>::is_block_terminator::<{ OperationT::<SimdPack128To256Op>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_pointer_greater_than_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackPointerGreaterThanOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStackPointerGreaterThanContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_stack_pointer_greater_than_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StackPointerGreaterThanOp>::is_block_terminator::<
            { OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_slot_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StackSlotOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStackSlotContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_stack_slot_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StackSlotOp>::is_block_terminator::<{ OperationT::<StackSlotOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_static_assert_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StaticAssertOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStaticAssertContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_static_assert_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StaticAssertOp>::is_block_terminator::<{ OperationT::<StaticAssertOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_data_view_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreDataViewElementOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStoreDataViewElementContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_store_data_view_element_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StoreDataViewElementOp>::is_block_terminator::<
            { OperationT::<StoreDataViewElementOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_message_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreMessageOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStoreMessageContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_store_message_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StoreMessageOp>::is_block_terminator::<{ OperationT::<StoreMessageOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_op(&self, ig_index: OpIndex, operation: Ptr<StoreOp>) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStoreContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_stack_bottom_type_inference_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_store_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StoreOp>::is_block_terminator::<{ OperationT::<StoreOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_typed_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StoreTypedElementOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStoreTypedElementContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_store_typed_element_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StoreTypedElementOp>::is_block_terminator::<{ OperationT::<StoreTypedElementOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_as_wtf16_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAsWtf16Op>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringAsWtf16Continuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_as_wtf16_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringAsWtf16Op>::is_block_terminator::<{ OperationT::<StringAsWtf16Op>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_at_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringAtOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringAtContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_at_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringAtOp>::is_block_terminator::<{ OperationT::<StringAtOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_comparison_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringComparisonOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringComparisonContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_comparison_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringComparisonOp>::is_block_terminator::<{ OperationT::<StringComparisonOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_concat_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringConcatOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringConcatContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_concat_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringConcatOp>::is_block_terminator::<{ OperationT::<StringConcatOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_from_code_point_at_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringFromCodePointAtContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_from_code_point_at_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringFromCodePointAtOp>::is_block_terminator::<
            { OperationT::<StringFromCodePointAtOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_index_of_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringIndexOfOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringIndexOfContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_index_of_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringIndexOfOp>::is_block_terminator::<{ OperationT::<StringIndexOfOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLengthOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringLengthContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_length_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringLengthOp>::is_block_terminator::<{ OperationT::<StringLengthOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_locale_compare_intl_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringLocaleCompareIntlContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_locale_compare_intl_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringLocaleCompareIntlOp>::is_block_terminator::<
            { OperationT::<StringLocaleCompareIntlOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_or_oddball_strict_equal_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringOrOddballStrictEqualContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_or_oddball_strict_equal_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringOrOddballStrictEqualOp>::is_block_terminator::<
            { OperationT::<StringOrOddballStrictEqualOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_prepare_for_get_code_unit_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringPrepareForGetCodeUnitContinuation::<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>::new(self.p().cast())).reduce_input_graph_op_index::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_prepare_for_get_code_unit_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringPrepareForGetCodeUnitOp>::is_block_terminator::<
            { OperationT::<StringPrepareForGetCodeUnitOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_slice_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSliceOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringSliceContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_slice_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringSliceOp>::is_block_terminator::<{ OperationT::<StringSliceOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_substring_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringSubstringOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringSubstringContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_substring_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringSubstringOp>::is_block_terminator::<{ OperationT::<StringSubstringOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_to_case_intl_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStringToCaseIntlContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_string_to_case_intl_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringToCaseIntlOp>::is_block_terminator::<{ OperationT::<StringToCaseIntlOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_atomic_rmw_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructAtomicRMWOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStructAtomicRMWContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_struct_atomic_rmw_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StructAtomicRMWOp>::is_block_terminator::<{ OperationT::<StructAtomicRMWOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructGetOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStructGetContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_struct_get_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StructGetOp>::is_block_terminator::<{ OperationT::<StructGetOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_set_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<StructSetOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceStructSetContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_struct_set_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StructSetOp>::is_block_terminator::<{ OperationT::<StructSetOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_switch_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<SwitchOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceSwitchContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, ()>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_switch_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SwitchOp>::is_block_terminator::<{ OperationT::<SwitchOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tagged_bitcast_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TaggedBitcastOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTaggedBitcastContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_tagged_bitcast_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TaggedBitcastOp>::is_block_terminator::<{ OperationT::<TaggedBitcastOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tail_call_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TailCallOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTailCallContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_tail_call_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TailCallOp>::is_block_terminator::<{ OperationT::<TailCallOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_to_number_or_numeric_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<ToNumberOrNumericOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceToNumberOrNumericContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_to_number_or_numeric_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ToNumberOrNumericOp>::is_block_terminator::<{ OperationT::<ToNumberOrNumericOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_and_store_array_element_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTransitionAndStoreArrayElementContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_transition_and_store_array_element_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TransitionAndStoreArrayElementOp>::is_block_terminator::<
            { OperationT::<TransitionAndStoreArrayElementOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTransitionElementsKindContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_transition_elements_kind_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TransitionElementsKindOp>::is_block_terminator::<
            { OperationT::<TransitionElementsKindOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_or_check_map_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTransitionElementsKindOrCheckMapContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_transition_elements_kind_or_check_map_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TransitionElementsKindOrCheckMapOp>::is_block_terminator::<
            { OperationT::<TransitionElementsKindOrCheckMapOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_trap_if_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TrapIfOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTrapIfContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_trap_if_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TrapIfOp>::is_block_terminator::<{ OperationT::<TrapIfOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_untagged_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTruncateJSPrimitiveToUntaggedContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_truncate_js_primitive_to_untagged_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TruncateJSPrimitiveToUntaggedOp>::is_block_terminator::<
            { OperationT::<TruncateJSPrimitiveToUntaggedOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_word32_or_deopt_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_truncate_js_primitive_to_word32_or_deopt_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::is_block_terminator::<
            { OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_try_change_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TryChangeOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTryChangeContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_try_change_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TryChangeOp>::is_block_terminator::<{ OperationT::<TryChangeOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_typed_array_length_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceTypedArrayLengthContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_typed_array_length_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TypedArrayLengthOp>::is_block_terminator::<{ OperationT::<TypedArrayLengthOp>::OPCODE as u8 }>()
        {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_unreachable_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<UnreachableOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceUnreachableContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_unreachable_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<UnreachableOp>::is_block_terminator::<{ OperationT::<UnreachableOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_array_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateArrayOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmAllocateArrayContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_allocate_array_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmAllocateArrayOp>::is_block_terminator::<{ OperationT::<WasmAllocateArrayOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_struct_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmAllocateStructOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmAllocateStructContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_allocate_struct_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmAllocateStructOp>::is_block_terminator::<{ OperationT::<WasmAllocateStructOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_fx_arg_buffer_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmFXArgBufferOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmFXArgBufferContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_fx_arg_buffer_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmFXArgBufferOp>::is_block_terminator::<{ OperationT::<WasmFXArgBufferOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_inc_coverage_counter_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmIncCoverageCounterOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmIncCoverageCounterContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_inc_coverage_counter_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmIncCoverageCounterOp>::is_block_terminator::<
            { OperationT::<WasmIncCoverageCounterOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_ref_func_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmRefFuncOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmRefFuncContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_ref_func_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmRefFuncOp>::is_block_terminator::<{ OperationT::<WasmRefFuncOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_stack_check_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmStackCheckOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmStackCheckContinuation::<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>::new(self.p().cast())).reduce_input_graph_op_index::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_stack_check_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmStackCheckOp>::is_block_terminator::<{ OperationT::<WasmStackCheckOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_trap_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTrapOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmTrapContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_trap_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmTrapOp>::is_block_terminator::<{ OperationT::<WasmTrapOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_annotation_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeAnnotationOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmTypeAnnotationContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_type_annotation_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmTypeAnnotationOp>::is_block_terminator::<{ OperationT::<WasmTypeAnnotationOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_cast_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCastOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmTypeCastContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_type_cast_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmTypeCastOp>::is_block_terminator::<{ OperationT::<WasmTypeCastOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_check_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WasmTypeCheckOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWasmTypeCheckContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_wasm_type_check_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmTypeCheckOp>::is_block_terminator::<{ OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_weak_collection_get_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWeakCollectionGetContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            ig_index, operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_weak_collection_get_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WeakCollectionGetOp>::is_block_terminator::<{ OperationT::<WeakCollectionGetOp>::OPCODE as u8 }>(
        ) {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word32_pair_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word32PairBinopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWord32PairBinopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_word32_pair_binop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Word32PairBinopOp>::is_block_terminator::<{ OperationT::<Word32PairBinopOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64Add3Op>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWord64Add3Continuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_word64_add3_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Word64Add3Op>::is_block_terminator::<{ OperationT::<Word64Add3Op>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64AddSub128BinopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWord64AddSub128BinopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_word64_add_sub128_binop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Word64AddSub128BinopOp>::is_block_terminator::<
            { OperationT::<Word64AddSub128BinopOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_mul_wide_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<Word64MulWideOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWord64MulWideContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_word64_mul_wide_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Word64MulWideOp>::is_block_terminator::<{ OperationT::<Word64MulWideOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_deopt_on_overflow_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWordBinopDeoptOnOverflowContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_type_inference_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_word_binop_deopt_on_overflow_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WordBinopDeoptOnOverflowOp>::is_block_terminator::<
            { OperationT::<WordBinopDeoptOnOverflowOp>::OPCODE as u8 },
        >() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordBinopOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWordBinopContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_stack_bottom_type_inference_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_word_binop_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WordBinopOp>::is_block_terminator::<{ OperationT::<WordBinopOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_unary_op(
        &self,
        ig_index: OpIndex,
        operation: Ptr<WordUnaryOp>,
    ) -> OpIndex {
        let og_index = Ptr::to(&mut ReduceWordUnaryContinuation::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assert_types_reducer(ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed_word_unary_op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WordUnaryOp>::is_block_terminator::<{ OperationT::<WordUnaryOp>::OPCODE as u8 }>() {
            return og_index;
        }
        let reps = operation.outputs_rep();
        // DCHECK_GT(reps.size(), 0);
        if reps.size() == 1 {
            let type_ = rt::base_after!(
                self.asm(),
                AssemblerData,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>
            )
            .get_input_graph_type(ig_index);
            self.insert_type_assert(*reps.index(0), og_index, type_.p());
        }
        og_index
    }

    #[inline]
    pub unsafe fn insert_type_assert(&self, rep: RegisterRepresentation, value: OpIndex, type_: Ptr<Type>) {
        if !self.type_assertions_allowed {
            return;
        }
        // DCHECK(!type.is_invalid());
        if type_.is_none() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceAssertTypesReducer).unreachable();
            return;
        }
        if type_.is_any() {
            // Ignore any typed for now.
            return;
        }
        let generate_builtin_call = move |builtin: Builtin,
                                          original_value: OpIndex,
                                          actual_value_indices: Ptr<SmallVector<OpIndex, 6>>,
                                          type_: Ptr<Type>| {
            let op_id = Smi::from_int(original_value.id() as i32);
            // Add expected type and operation id.
            let expected_type = type_.allocate_on_heap(self.factory());
            actual_value_indices.push_back(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceAssertTypesReducer)
                    .heap_constant(expected_type)
                    .base,
            );
            actual_value_indices.push_back(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceAssertTypesReducer)
                    .smi_constant(op_id)
                    .base,
            );
            actual_value_indices.push_back(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceAssertTypesReducer)
                    .smi_constant(self.no_context_constant())
                    .base,
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceAssertTypesReducer).call_builtin_builtin(
                builtin,
                V::from_op_index(OpIndex::invalid()),
                Vector::with_data(actual_value_indices.data_mut(), actual_value_indices.size()),
                CanThrow::new(false),
                self.isolate,
            );
        };
        match rep.value() {
            RegisterRepresentationEnum::Word32 => {
                // DCHECK(type.is_word32());
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::of(&[value]), rt::zeroed!(allocator<OpIndex>)));
                rt::object!(SmallVector<OpIndex, 6>, t = <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 24>(actual_value_indices));
                generate_builtin_call(builtin::CheckTurboshaftWord32Type, value, t, type_);
            }
            RegisterRepresentationEnum::Word64 => {
                // DCHECK(type.is_word64());
                let value_high = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceAssertTypesReducer)
                    .truncate_word64_to_word32(ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceAssertTypesReducer)
                            .word64_shift_right_logical(
                                ConstOrV::from_op_index(value),
                                <ConstOrV<Word32, u32>>::new(32),
                            ),
                    ))
                    .base;
                let value_low = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceAssertTypesReducer)
                    .truncate_word64_to_word32(ConstOrV::from_op_index(value))
                    .base;
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::of(&[value_high, value_low]), rt::zeroed!(allocator<OpIndex>)));
                rt::object!(SmallVector<OpIndex, 6>, t = <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 24>(actual_value_indices));
                generate_builtin_call(builtin::CheckTurboshaftWord64Type, value, t, type_);
            }
            RegisterRepresentationEnum::Float32 => {
                // DCHECK(type.is_float32());
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::of(&[value]), rt::zeroed!(allocator<OpIndex>)));
                rt::object!(SmallVector<OpIndex, 6>, t = <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 24>(actual_value_indices));
                generate_builtin_call(builtin::CheckTurboshaftFloat32Type, value, t, type_);
            }
            RegisterRepresentationEnum::Float64 => {
                // DCHECK(type.is_float64());
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::of(&[value]), rt::zeroed!(allocator<OpIndex>)));
                rt::object!(SmallVector<OpIndex, 6>, t = <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 24>(actual_value_indices));
                generate_builtin_call(builtin::CheckTurboshaftFloat64Type, value, t, type_);
            }
            RegisterRepresentationEnum::Tagged
            | RegisterRepresentationEnum::Compressed
            | RegisterRepresentationEnum::Simd128
            | RegisterRepresentationEnum::Simd256 => {
                // TODO(nicohartmann@): Handle remaining cases.
            }
        }
    }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate.factory() }
}
