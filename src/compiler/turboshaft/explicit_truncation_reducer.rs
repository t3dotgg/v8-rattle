// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/explicit-truncation-reducer.h

use crate::include::v8_internal::{ExternalPointerTag, TagRange};
use crate::include::v8_local_handle::New;
use crate::lib::optional::optional;
use crate::lib::utility::{
    IntegerSequence0, IntegerSequence0_2, IntegerSequenceUsize, integer_sequence, integer_sequence_2,
    integer_sequence_3,
};
use crate::opaque::LazyDeoptOnThrowTag;
use crate::src::base::flags::Flags;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    CheckMapsFlag, ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::assembler;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerSimplifiedOptimizationReducer, EmitProjectionReducer,
    GraphEmitterSimplifiedOptimizationReducer, ReduceComparison, ReduceOperation_10, ReduceOperation_100,
    ReduceOperation_101, ReduceOperation_102, ReduceOperation_103, ReduceOperation_104, ReduceOperation_105,
    ReduceOperation_106, ReduceOperation_107, ReduceOperation_108, ReduceOperation_109, ReduceOperation_11,
    ReduceOperation_110, ReduceOperation_111, ReduceOperation_112, ReduceOperation_113, ReduceOperation_114,
    ReduceOperation_115, ReduceOperation_116, ReduceOperation_119, ReduceOperation_12, ReduceOperation_120,
    ReduceOperation_121, ReduceOperation_122, ReduceOperation_123, ReduceOperation_125, ReduceOperation_127,
    ReduceOperation_128, ReduceOperation_13, ReduceOperation_14, ReduceOperation_15, ReduceOperation_16,
    ReduceOperation_17, ReduceOperation_18, ReduceOperation_187, ReduceOperation_188, ReduceOperation_19,
    ReduceOperation_2, ReduceOperation_20, ReduceOperation_21, ReduceOperation_22, ReduceOperation_23,
    ReduceOperation_24, ReduceOperation_25, ReduceOperation_26, ReduceOperation_27, ReduceOperation_28,
    ReduceOperation_29, ReduceOperation_3, ReduceOperation_30, ReduceOperation_31, ReduceOperation_32,
    ReduceOperation_33, ReduceOperation_36, ReduceOperation_37, ReduceOperation_38, ReduceOperation_39,
    ReduceOperation_4, ReduceOperation_40, ReduceOperation_41, ReduceOperation_42, ReduceOperation_43,
    ReduceOperation_44, ReduceOperation_45, ReduceOperation_46, ReduceOperation_47, ReduceOperation_48,
    ReduceOperation_49, ReduceOperation_5, ReduceOperation_50, ReduceOperation_51, ReduceOperation_52,
    ReduceOperation_53, ReduceOperation_54, ReduceOperation_55, ReduceOperation_56, ReduceOperation_57,
    ReduceOperation_58, ReduceOperation_59, ReduceOperation_6, ReduceOperation_60, ReduceOperation_61,
    ReduceOperation_62, ReduceOperation_63, ReduceOperation_64, ReduceOperation_65, ReduceOperation_66,
    ReduceOperation_67, ReduceOperation_68, ReduceOperation_69, ReduceOperation_7, ReduceOperation_71,
    ReduceOperation_72, ReduceOperation_73, ReduceOperation_74, ReduceOperation_75, ReduceOperation_76,
    ReduceOperation_77, ReduceOperation_78, ReduceOperation_79, ReduceOperation_8, ReduceOperation_80,
    ReduceOperation_81, ReduceOperation_82, ReduceOperation_83, ReduceOperation_84, ReduceOperation_85,
    ReduceOperation_86, ReduceOperation_87, ReduceOperation_88, ReduceOperation_89, ReduceOperation_9,
    ReduceOperation_90, ReduceOperation_91, ReduceOperation_92, ReduceOperation_93, ReduceOperation_94,
    ReduceOperation_95, ReduceOperation_96, ReduceOperation_97, ReduceOperation_98, ReduceOperation_99, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::{
    Call, Call_10, Call_11, Call_12, Call_13, Call_14, Call_16, Call_17, Call_18, Call_19, Call_2, Call_20, Call_21,
    Call_22, Call_23, Call_24, Call_25, Call_26, Call_27, Call_28, Call_29, Call_3, Call_30, Call_32, Call_33, Call_35,
    Call_36, Call_37, Call_38, Call_4, Call_41, Call_46, Call_5, Call_6, Call_7, Call_8, Call_9,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Add, Add_3, Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, EagerFrameState, FloatWithBits, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, UntaggedUnionFloat32,
    UntaggedUnionWord32, UntaggedUnionWord64, V, VStringUndefined, VUntagged, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, ArgumentsLengthOp, ArgumentsLengthOpKind, AtomicRMWOp, AtomicRMWOpBinOp,
    AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntBinopOp, BigIntBinopOpKind, BigIntComparisonOp,
    BigIntComparisonOpKind, BigIntUnaryOp, BigIntUnaryOpKind, BitcastWord32PairToFloat64Op, BranchOp, CallOp,
    CatchBlockBeginOp, ChangeOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOp, ChangeOrDeoptOpKind,
    CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckMapsOp, CheckTurboshaftTypeOfOp, CheckedClosureOp,
    CommentOp, CompareMapsOp, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind, ConstantOpStorage,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp,
    ConvertOpKind, ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, ConvertWordToSmiOrDeoptOp,
    ConvertWordToSmiOrDeoptOpInputInterpretation, CreateOperation, CreateOperation_2, CreateOperation_3,
    CreateOperation_4, CreateOperation_5, DebugBreakOp, DeoptimizeIfOp, DeoptimizeOp, DoubleArrayMinMaxOp,
    DoubleArrayMinMaxOpKind, EnsureWritableFastElementsOp, FastApiCallOp, FastApiCallParameters,
    FindOrderedHashEntryOp, FindOrderedHashEntryOpKind, FixedArityOperationT, Float64SameValueOp, FloatBinopOp,
    FloatBinopOpKind, FloatIsOp, FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind, FrameStateOp,
    GetContinuationPreservedEmbedderDataOp, GotoOp, IdentityMapper, JSStackCheckOp, JSStackCheckOpKind,
    LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp,
    LoadOpKind, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp,
    MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, NewArgumentsElementsOp,
    NewArrayOp, NewArrayOpKind, NewConsStringOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, Opcode, Operation, OperationT, OsrValueOp,
    OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind,
    ParameterOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProjectionOp, RetainOp, ReturnOp, RttCanonOp,
    RuntimeAbortOp, SameValueOp, SameValueOpMode, SelectOp, SelectOpImplementation,
    SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOpKind, Simd128BinopOp,
    Simd128BinopOpKind, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind,
    Simd128ShiftOp, Simd128ShiftOpKind, Simd128SplatOp, Simd128SplatOpKind, Simd128TernaryOp, Simd128TernaryOpKind,
    Simd128TestOp, Simd128TestOpKind, Simd128UnaryOp, Simd128UnaryOpKind, StackPointerGreaterThanOp, StackSlotOp,
    StaticAssertOp, StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAtOp, StringAtOpKind,
    StringComparisonOp, StringComparisonOpKind, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp,
    StringLengthOp, StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringSubstringOp, StringToCaseIntlOp,
    StringToCaseIntlOpKind, SwitchOp, SwitchOpCase, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp,
    TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp,
    TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind, TypedArrayLengthOp, UnreachableOp,
    WeakCollectionGetOp, Word32PairBinopOp, Word32PairBinopOpKind, WordBinopDeoptOnOverflowOp,
    WordBinopDeoptOnOverflowOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOp, WordUnaryOpKind, create_operation,
    create_operation_2, create_operation_3, create_operation_4, create_operation_arguments_length_op,
    create_operation_atomic_rmw_op, create_operation_atomic_word32_pair_op, create_operation_branch_op,
    create_operation_call_op, create_operation_change_or_deopt_op, create_operation_check_homomorphic_op,
    create_operation_check_maps_op, create_operation_checked_closure_op, create_operation_comment_op,
    create_operation_compare_maps_op, create_operation_convert_js_primitive_to_untagged_or_deopt_op,
    create_operation_convert_untagged_to_js_primitive_op, create_operation_convert_word_to_smi_or_deopt_op,
    create_operation_deoptimize_if_op, create_operation_fast_api_call_op, create_operation_find_ordered_hash_entry_op,
    create_operation_float_binop_op, create_operation_float_representation, create_operation_float_unary_op,
    create_operation_frame_state_op, create_operation_goto_op, create_operation_js_stack_check_op,
    create_operation_load_data_view_element_op, create_operation_load_dictionary_field_op,
    create_operation_load_external_pointer_op, create_operation_load_op, create_operation_load_trusted_pointer_op,
    create_operation_load_typed_element_op, create_operation_make_tuple_op,
    create_operation_maybe_grow_fast_elements_op, create_operation_parameter_op, create_operation_projection_op,
    create_operation_register_representation, create_operation_set_stack_pointer_op,
    create_operation_simd128_replace_lane_op, create_operation_stack_slot_op,
    create_operation_store_data_view_element_op, create_operation_store_op, create_operation_store_typed_element_op,
    create_operation_string_locale_compare_intl_op, create_operation_string_or_oddball_strict_equal_op,
    create_operation_string_to_case_intl_op, create_operation_switch_op, create_operation_tail_call_op,
    create_operation_transition_and_store_array_element_op, create_operation_transition_elements_kind_op,
    create_operation_transition_elements_kind_or_check_map_op, create_operation_trap_if_op,
    create_operation_truncate_js_primitive_to_word32_or_deopt_op, create_operation_try_change_op,
    create_operation_usize, create_operation_usize_object, create_operation_usize_v, create_operation_usize_v_2,
    create_operation_usize_v_3, create_operation_v, create_operation_v_2, create_operation_v_3, create_operation_v_4,
    create_operation_v_usize, create_operation_word32_pair_binop_op, create_operation_word_binop_deopt_on_overflow_op,
    create_operation_word_representation,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MaybeRegisterRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
    eq,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducerStackBottom;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapterReduceAbortCSADcheckContinuation,
    UniformReducerAdapterReduceAllocateContinuation, UniformReducerAdapterReduceArgumentsLengthContinuation,
    UniformReducerAdapterReduceAtomicRMWContinuation, UniformReducerAdapterReduceAtomicWord32PairContinuation,
    UniformReducerAdapterReduceBigIntBinopContinuation, UniformReducerAdapterReduceBigIntComparisonContinuation,
    UniformReducerAdapterReduceBigIntUnaryContinuation,
    UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation, UniformReducerAdapterReduceBranchContinuation,
    UniformReducerAdapterReduceCallContinuation, UniformReducerAdapterReduceCatchBlockBeginContinuation,
    UniformReducerAdapterReduceChangeContinuation, UniformReducerAdapterReduceChangeOrDeoptContinuation,
    UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation,
    UniformReducerAdapterReduceCheckHomomorphicContinuation, UniformReducerAdapterReduceCheckMapsContinuation,
    UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuation,
    UniformReducerAdapterReduceCheckedClosureContinuation, UniformReducerAdapterReduceCommentContinuation,
    UniformReducerAdapterReduceCompareMapsContinuation, UniformReducerAdapterReduceComparisonContinuation,
    UniformReducerAdapterReduceConstantContinuation, UniformReducerAdapterReduceConvertContinuation,
    UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation,
    UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation,
    UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation, UniformReducerAdapterReduceDebugBreakContinuation,
    UniformReducerAdapterReduceDeoptimizeContinuation, UniformReducerAdapterReduceDeoptimizeIfContinuation,
    UniformReducerAdapterReduceDoubleArrayMinMaxContinuation,
    UniformReducerAdapterReduceEnsureWritableFastElementsContinuation,
    UniformReducerAdapterReduceFastApiCallContinuation, UniformReducerAdapterReduceFindOrderedHashEntryContinuation,
    UniformReducerAdapterReduceFloat64SameValueContinuation, UniformReducerAdapterReduceFloatBinopContinuation,
    UniformReducerAdapterReduceFloatIsContinuation, UniformReducerAdapterReduceFloatUnaryContinuation,
    UniformReducerAdapterReduceFrameConstantContinuation, UniformReducerAdapterReduceFrameStateContinuation,
    UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapterReduceGotoContinuation, UniformReducerAdapterReduceJSStackCheckContinuation,
    UniformReducerAdapterReduceLoadContinuation, UniformReducerAdapterReduceLoadDataViewElementContinuation,
    UniformReducerAdapterReduceLoadDictionaryFieldContinuation,
    UniformReducerAdapterReduceLoadExternalPointerContinuation,
    UniformReducerAdapterReduceLoadFieldByIndexContinuation, UniformReducerAdapterReduceLoadMessageContinuation,
    UniformReducerAdapterReduceLoadRootRegisterContinuation, UniformReducerAdapterReduceLoadStackArgumentContinuation,
    UniformReducerAdapterReduceLoadStackPointerContinuation, UniformReducerAdapterReduceLoadTrustedPointerContinuation,
    UniformReducerAdapterReduceLoadTypedElementContinuation,
    UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation, UniformReducerAdapterReduceMakeTupleContinuation,
    UniformReducerAdapterReduceMaybeGrowFastElementsContinuation, UniformReducerAdapterReduceMemoryBarrierContinuation,
    UniformReducerAdapterReduceNewArgumentsElementsContinuation, UniformReducerAdapterReduceNewArrayContinuation,
    UniformReducerAdapterReduceNewConsStringContinuation, UniformReducerAdapterReduceObjectIsContinuation,
    UniformReducerAdapterReduceObjectIsNumericValueContinuation, UniformReducerAdapterReduceOsrValueContinuation,
    UniformReducerAdapterReduceOverflowCheckedBinopContinuation,
    UniformReducerAdapterReduceOverflowCheckedUnaryContinuation, UniformReducerAdapterReduceParameterContinuation,
    UniformReducerAdapterReducePendingLoopPhiContinuation, UniformReducerAdapterReducePhiContinuation,
    UniformReducerAdapterReducePrepareForLoopContinuation, UniformReducerAdapterReduceProjectionContinuation,
    UniformReducerAdapterReduceRetainContinuation, UniformReducerAdapterReduceReturnContinuation,
    UniformReducerAdapterReduceRttCanonContinuation, UniformReducerAdapterReduceRuntimeAbortContinuation,
    UniformReducerAdapterReduceSameValueContinuation, UniformReducerAdapterReduceSelectContinuation,
    UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapterReduceSetStackPointerContinuation, UniformReducerAdapterReduceShiftContinuation,
    UniformReducerAdapterReduceSimd128BinopContinuation, UniformReducerAdapterReduceSimd128ExtractLaneContinuation,
    UniformReducerAdapterReduceSimd128ReplaceLaneContinuation, UniformReducerAdapterReduceSimd128ShiftContinuation,
    UniformReducerAdapterReduceSimd128SplatContinuation, UniformReducerAdapterReduceSimd128TernaryContinuation,
    UniformReducerAdapterReduceSimd128TestContinuation, UniformReducerAdapterReduceSimd128UnaryContinuation,
    UniformReducerAdapterReduceStackPointerGreaterThanContinuation, UniformReducerAdapterReduceStackSlotContinuation,
    UniformReducerAdapterReduceStaticAssertContinuation, UniformReducerAdapterReduceStoreContinuation,
    UniformReducerAdapterReduceStoreDataViewElementContinuation, UniformReducerAdapterReduceStoreMessageContinuation,
    UniformReducerAdapterReduceStoreTypedElementContinuation, UniformReducerAdapterReduceStringAtContinuation,
    UniformReducerAdapterReduceStringComparisonContinuation, UniformReducerAdapterReduceStringConcatContinuation,
    UniformReducerAdapterReduceStringFromCodePointAtContinuation, UniformReducerAdapterReduceStringIndexOfContinuation,
    UniformReducerAdapterReduceStringLengthContinuation,
    UniformReducerAdapterReduceStringLocaleCompareIntlContinuation,
    UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation,
    UniformReducerAdapterReduceStringSubstringContinuation, UniformReducerAdapterReduceStringToCaseIntlContinuation,
    UniformReducerAdapterReduceSwitchContinuation, UniformReducerAdapterReduceTaggedBitcastContinuation,
    UniformReducerAdapterReduceTailCallContinuation,
    UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation,
    UniformReducerAdapterReduceTransitionElementsKindContinuation,
    UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation,
    UniformReducerAdapterReduceTrapIfContinuation,
    UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    UniformReducerAdapterReduceTryChangeContinuation, UniformReducerAdapterReduceTypedArrayLengthContinuation,
    UniformReducerAdapterReduceUnreachableContinuation, UniformReducerAdapterReduceWeakCollectionGetContinuation,
    UniformReducerAdapterReduceWord32PairBinopContinuation, UniformReducerAdapterReduceWordBinopContinuation,
    UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation, UniformReducerAdapterReduceWordUnaryContinuation,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerSimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_4, INLINE_SIZE_8};
use crate::src::copies::lib::utility::IntegerSequenceUsize1;
use crate::src::handles::handles::Handle;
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
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::UnionHeapNumberBigInt_2;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

/// This reducer adds explicit int64 -> int32 truncation operations. This is
/// needed as Turbofan does not have an explicit truncation operation.
/// TODO(12783): Once the Turboshaft graph is not created from Turbofan, this
/// reducer can be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer {
    pub base: UniformReducerAdapter<SimplifiedOptimizationReducerStackBottom>,
    pub inputs_rep_storage: ZoneVector<MaybeRegisterRepresentation>,
    pub storage: SmallVector<usize, 32>,
}

impl ExplicitTruncationReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapter::<SimplifiedOptimizationReducerStackBottom>::construct::<(), (), (), (), ()>(
            this as *mut UniformReducerAdapter<SimplifiedOptimizationReducerStackBottom>,
        );
        (*this).inputs_rep_storage = ZoneVector::<MaybeRegisterRepresentation>::new(
            AssemblerSimplifiedOptimizationReducer::phase_zone(Self::asm(this)),
        );
        <SmallVector<usize, 32>>::construct_6(&raw mut (*this).storage);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<usize, 32>>::destroy(&raw mut (*this).storage);
        UniformReducerAdapter::<SimplifiedOptimizationReducerStackBottom>::destroy(
            this as *mut UniformReducerAdapter<SimplifiedOptimizationReducerStackBottom>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerSimplifiedOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerSimplifiedOptimizationReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_abort_csa_dcheck(this: *mut Self, args: V<String>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_3::<
            String,
            AbortCSADcheckOp,
            { OperationT::<AbortCSADcheckOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args);
        let reps = AbortCSADcheckOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<AbortCSADcheckOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceAbortCSADcheckContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<String>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, AbortCSADcheckOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureAbortCSADcheck,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence<usize>,
            IdentityMapper,
            (),
        >(
            operation as *const FixedArityOperationT<1, AbortCSADcheckOp>,
            ExplicitTruncationReducerReduceOperationClosureAbortCSADcheck {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            WordWithBits<64>,
            AllocationType,
            AllocationAlignment,
            AllocateOp,
            { OperationT::<AllocateOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = AllocateOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<AllocateOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceAllocateContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, AllocateOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureAllocate,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            AllocationType,
            AllocationAlignment,
        >(
            operation as *const FixedArityOperationT<1, AllocateOp>,
            ExplicitTruncationReducerReduceOperationClosureAllocate { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_arguments_length(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_arguments_length_op(&raw mut (*this).storage, args, args_2);
        let reps = ArgumentsLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ArgumentsLengthOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceArgumentsLengthContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, ArgumentsLengthOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureArgumentsLength,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            IntegerSequence0<usize>,
            IdentityMapper,
            1,
            ArgumentsLengthOpKind,
            i32,
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, ArgumentsLengthOp>,
            ExplicitTruncationReducerReduceOperationClosureArgumentsLength {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_rmw(
        this: *mut Self,
        args: V<Any>,
        args_2: V<WordWithBits<64>>,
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
            &raw mut (*this).storage,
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
        let reps = AtomicRMWOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<AtomicRMWOp>::inputs_3(operation as *mut OperationT<AtomicRMWOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceAtomicRMWContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Any>, V<WordWithBits<64>>, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, 0, { OperationT::<AtomicRMWOp>::OPCODE as u8 }, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), (), { OperationT::<AtomicRMWOp>::OPCODE as u8 }>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(IdentityMapper);
        AtomicRMWOp::explode::<ExplicitTruncationReducerReduceOperationClosureAtomicRMW, IdentityMapper>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureAtomicRMW { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: OptionalV<WordWithBits<64>>,
        args_3: OptionalV<WordWithBits<32>>,
        args_4: OptionalV<WordWithBits<32>>,
        args_5: OptionalV<WordWithBits<32>>,
        args_6: OptionalV<WordWithBits<32>>,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_atomic_word32_pair_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        let reps = AtomicWord32PairOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<AtomicWord32PairOp>::inputs_3(operation as *mut OperationT<AtomicWord32PairOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceAtomicWord32PairContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<64>>, OptionalV<WordWithBits<64>>, OptionalV<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, 0, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), (), 0>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        }
        let mut mapper = rt::room!(IdentityMapper);
        AtomicWord32PairOp::explode::<ExplicitTruncationReducerReduceOperationClosureAtomicWord32Pair, IdentityMapper>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureAtomicWord32Pair { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_binop(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: V<EagerFrameState>,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_4::<
            BigInt,
            BigInt,
            EagerFrameState,
            BigIntBinopOpKind,
            BigIntBinopOp,
            { OperationT::<BigIntBinopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = BigIntBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<BigIntBinopOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceBigIntBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<BigInt>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, BigIntBinopOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureBigIntBinop,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            IntegerSequenceUsize,
            1,
            2,
            0,
            BigIntBinopOpKind,
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, BigIntBinopOp>,
            ExplicitTruncationReducerReduceOperationClosureBigIntBinop { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            BigInt,
            BigInt,
            BigIntComparisonOpKind,
            BigIntComparisonOp,
            { OperationT::<BigIntComparisonOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = BigIntComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<BigIntComparisonOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceBigIntComparisonContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<BigInt>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, BigIntComparisonOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureBigIntComparison,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            1,
            0,
            BigIntComparisonOpKind,
            (),
        >(
            operation as *const FixedArityOperationT<2, BigIntComparisonOp>,
            ExplicitTruncationReducerReduceOperationClosureBigIntComparison {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary(
        this: *mut Self,
        args: V<BigInt>,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            BigInt,
            BigIntUnaryOpKind,
            BigIntUnaryOp,
            { OperationT::<BigIntUnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = BigIntUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<BigIntUnaryOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceBigIntUnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<BigInt>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, BigIntUnaryOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureBigIntUnary,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            BigIntUnaryOpKind,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, BigIntUnaryOp>,
            ExplicitTruncationReducerReduceOperationClosureBigIntUnary { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            WordWithBits<32>,
            WordWithBits<32>,
            BitcastWord32PairToFloat64Op,
            { OperationT::<BitcastWord32PairToFloat64Op>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = BitcastWord32PairToFloat64Op::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<BitcastWord32PairToFloat64Op>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, BitcastWord32PairToFloat64Op>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureBitcastWord32PairToFloat64,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, BitcastWord32PairToFloat64Op>,
            ExplicitTruncationReducerReduceOperationClosureBitcastWord32PairToFloat64 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_branch_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = BranchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<BranchOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceBranchContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, BranchOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureBranch,
            IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence_2<usize>,
            0,
            1,
            2,
            *mut Block,
            *mut Block,
            BranchHint,
        >(
            operation as *const FixedArityOperationT<1, BranchOp>,
            ExplicitTruncationReducerReduceOperationClosureBranch { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_call(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_call_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = CallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CallOp>::inputs_3(operation as *mut OperationT<CallOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceCallContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<ConstVector<OpIndex>, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        CallOp::explode(
            operation,
            ExplicitTruncationReducerReduceOperationClosureCall { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_catch_block_begin(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<CatchBlockBeginOp, { OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
        );
        let reps = CatchBlockBeginOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CatchBlockBeginOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceCatchBlockBeginContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>().base;
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, CatchBlockBeginOp>::explode_ref_2::<
            ExplicitTruncationReducerReduceOperationClosureCatchBlockBegin,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, CatchBlockBeginOp>,
            ExplicitTruncationReducerReduceOperationClosureCatchBlockBegin {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation<T: Copy, Ts3: Copy, Ts4: Copy>(
        this: *mut Self,
        args: V<T>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Ts3,
        args_5: Ts4,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperation_2<T, Ts3, Ts4, V<T>>,
        Graph: Add_3<ChangeOpKind, ChangeOpAssumption, Ts3, Ts4, ChangeOp>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperation_2<T, Ts3, Ts4, V<T>>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ChangeOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceChangeContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<T>, Ts3, Ts4, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ChangeOp>::explode_ref_5::<
            ExplicitTruncationReducerReduceOperationClosure_3<
                { Opcode::Change as u8 },
                UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<T>,
                ChangeOpKind,
                ChangeOpAssumption,
                Ts3,
                Ts4,
            >,
            IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0_2<usize>,
            0,
            1,
            2,
            3,
            ChangeOpKind,
            ChangeOpAssumption,
            RegisterRepresentation,
            RegisterRepresentation,
        >(
            operation as *const FixedArityOperationT<1, ChangeOp>,
            ExplicitTruncationReducerReduceOperationClosure_3::<
                { Opcode::Change as u8 },
                UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<T>,
                ChangeOpKind,
                ChangeOpAssumption,
                Ts3,
                Ts4,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt(
        this: *mut Self,
        args: VUntagged,
        args_2: V<EagerFrameState>,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_change_or_deopt_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ChangeOrDeoptOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceChangeOrDeoptContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce_untagged(args, args_2, args_3, args_4, args_5).base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ChangeOrDeoptOp>::explode_ref_5::<
            ExplicitTruncationReducerReduceOperationClosureChangeOrDeopt,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            2,
            ChangeOrDeoptOpKind,
            CheckForMinusZeroMode,
            FeedbackSource,
            (),
        >(
            operation as *const FixedArityOperationT<2, ChangeOrDeoptOp>,
            ExplicitTruncationReducerReduceOperationClosureChangeOrDeopt { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_check_equals_internalized_string(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<EagerFrameState>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_usize::<
            Object,
            Object,
            EagerFrameState,
            CheckEqualsInternalizedStringOp,
            { OperationT::<CheckEqualsInternalizedStringOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = CheckEqualsInternalizedStringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CheckEqualsInternalizedStringOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, CheckEqualsInternalizedStringOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureCheckEqualsInternalizedString,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, CheckEqualsInternalizedStringOp>,
            ExplicitTruncationReducerReduceOperationClosureCheckEqualsInternalizedString {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_check_homomorphic(
        this: *mut Self,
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
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = CheckHomomorphicOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CheckHomomorphicOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceCheckHomomorphicContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<HeapObject>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, CheckHomomorphicOp>::explode_ref_7::<
            ExplicitTruncationReducerReduceOperationClosureCheckHomomorphic,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence_3<usize>,
            0,
            1,
            2,
            3,
            4,
        >(
            operation as *const FixedArityOperationT<2, CheckHomomorphicOp>,
            ExplicitTruncationReducerReduceOperationClosureCheckHomomorphic {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maps(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<EagerFrameState>,
        args_3: OptionalV<Map>,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_check_maps_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5, args_6);
        let reps = CheckMapsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CheckMapsOp>::inputs_3(operation as *mut OperationT<CheckMapsOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceCheckMapsContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<HeapObject>, V<EagerFrameState>, OptionalV<Map>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        CheckMapsOp::explode::<ExplicitTruncationReducerReduceOperationClosureCheckMaps, IdentityMapper, OpIndex>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureCheckMaps { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_check_turboshaft_type_of(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_register_representation::<
            Type,
            bool,
            CheckTurboshaftTypeOfOp,
            { OperationT::<CheckTurboshaftTypeOfOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = CheckTurboshaftTypeOfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CheckTurboshaftTypeOfOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, CheckTurboshaftTypeOfOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureCheckTurboshaftTypeOf,
            IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence_2<usize>,
            0,
            1,
            2,
            RegisterRepresentation,
            Type,
            bool,
        >(
            operation as *const FixedArityOperationT<1, CheckTurboshaftTypeOfOp>,
            ExplicitTruncationReducerReduceOperationClosureCheckTurboshaftTypeOf {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_checked_closure(
        this: *mut Self,
        args: V<Object>,
        args_2: V<EagerFrameState>,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_checked_closure_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = CheckedClosureOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CheckedClosureOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceCheckedClosureContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, CheckedClosureOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureCheckedClosure,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            1,
            0,
            Handle<FeedbackCell>,
            (),
        >(
            operation as *const FixedArityOperationT<2, CheckedClosureOp>,
            ExplicitTruncationReducerReduceOperationClosureCheckedClosure {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_comment(this: *mut Self, args: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_comment_op(&raw mut (*this).storage, args);
        let reps = CommentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CommentOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceCommentContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, CommentOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureComment,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            *const i8,
        >(
            operation as *const FixedArityOperationT<0, CommentOp>,
            ExplicitTruncationReducerReduceOperationClosureComment { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_compare_maps(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: OptionalV<Map>,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_compare_maps_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = CompareMapsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CompareMapsOp>::inputs_3(operation as *mut OperationT<CompareMapsOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceCompareMapsContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<HeapObject>, OptionalV<Map>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        CompareMapsOp::explode::<ExplicitTruncationReducerReduceOperationClosureCompareMaps, IdentityMapper, OpIndex>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureCompareMaps { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_comparison<Ts0: Copy, Ts3: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: Ts0,
        args_3: ComparisonOpKind,
        args_4: Ts3,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperation_4<Ts0, Ts3>,
        GraphEmitterSimplifiedOptimizationReducer: ReduceComparison<Ts0, Ts3, (), ()>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperation_4<Ts0, Ts3>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ComparisonOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceComparisonContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<Ts0, Ts3, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ComparisonOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosure_2<
                { Opcode::Comparison as u8 },
                UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
                Ts0,
                Ts0,
                ComparisonOpKind,
                Ts3,
            >,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequence0<usize>,
            1,
            0,
            1,
            ComparisonOpKind,
            RegisterRepresentation,
            (),
        >(
            operation as *const FixedArityOperationT<2, ComparisonOp>,
            ExplicitTruncationReducerReduceOperationClosure_2::<
                { Opcode::Comparison as u8 },
                UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
                Ts0,
                Ts0,
                ComparisonOpKind,
                Ts3,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_constant<Ts1: Copy>(this: *mut Self, args: ConstantOpKind, args_2: Ts1) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperation<Ts1>,
        Graph: Add<ConstantOpKind, Ts1, ConstantOp>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperation<Ts1>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConstantOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceConstantContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
                this as *mut SimplifiedOptimizationReducerStackBottom,
            )
            .reduce::<Ts1, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
                { Opcode::Constant as u8 },
                UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
                ConstantOpKind,
                Ts1,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            IntegerSequence0<usize>,
            IdentityMapper,
            1,
            ConstantOpKind,
            ConstantOpStorage,
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ExplicitTruncationReducerReduceOperationClosureGraphEmitter::<
                { Opcode::Constant as u8 },
                UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
                ConstantOpKind,
                Ts1,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert(
        this: *mut Self,
        args: V<Object>,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            Object,
            ConvertOpKind,
            ConvertOpKind,
            ConvertOp,
            { OperationT::<ConvertOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ConvertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceConvertContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
                this as *mut SimplifiedOptimizationReducerStackBottom,
            )
            .reduce_object(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ConvertOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureConvert,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            ConvertOpKind,
            ConvertOpKind,
        >(
            operation as *const FixedArityOperationT<1, ConvertOp>,
            ExplicitTruncationReducerReduceOperationClosureConvert { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object(
        this: *mut Self,
        args: V<UnionHeapNumberBigInt_2>,
        args_2: V<Context>,
        args_3: V<JSGlobalProxy>,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_4::<
            UnionHeapNumberBigInt_2,
            Context,
            JSGlobalProxy,
            ConvertReceiverMode,
            ConvertJSPrimitiveToObjectOp,
            { OperationT::<ConvertJSPrimitiveToObjectOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = ConvertJSPrimitiveToObjectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertJSPrimitiveToObjectOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<UnionHeapNumberBigInt_2>, V<Context>, V<JSGlobalProxy>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, ConvertJSPrimitiveToObjectOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToObject,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            IntegerSequenceUsize,
            1,
            2,
            0,
            ConvertReceiverMode,
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, ConvertJSPrimitiveToObjectOp>,
            ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToObject {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged(
        this: *mut Self,
        args: V<UnionHeapNumberBigInt_2>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            UnionHeapNumberBigInt_2,
            ConvertJSPrimitiveToUntaggedOpUntaggedKind,
            ConvertJSPrimitiveToUntaggedOpInputAssumptions,
            ConvertJSPrimitiveToUntaggedOp,
            { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ConvertJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertJSPrimitiveToUntaggedOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<UnionHeapNumberBigInt_2>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ConvertJSPrimitiveToUntaggedOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntagged,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            ConvertJSPrimitiveToUntaggedOpUntaggedKind,
            ConvertJSPrimitiveToUntaggedOpInputAssumptions,
        >(
            operation as *const FixedArityOperationT<1, ConvertJSPrimitiveToUntaggedOp>,
            ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntagged {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_or_deopt(
        this: *mut Self,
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
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = ConvertJSPrimitiveToUntaggedOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ConvertJSPrimitiveToUntaggedOrDeoptOp>::explode_ref_6::<
            ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequence0_2<usize>,
            0,
            1,
            2,
            3,
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
            CheckForMinusZeroMode,
            FeedbackSource,
        >(
            operation as *const FixedArityOperationT<2, ConvertJSPrimitiveToUntaggedOrDeoptOp>,
            ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: VUntagged,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_untagged_to_js_primitive_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ConvertUntaggedToJSPrimitiveOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertUntaggedToJSPrimitiveOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<VUntagged, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ConvertUntaggedToJSPrimitiveOp>::explode_ref_5::<
            ExplicitTruncationReducerReduceOperationClosureConvertUntaggedToJSPrimitive,
            IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0_2<usize>,
            0,
            1,
            2,
            3,
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            RegisterRepresentation,
            ConvertUntaggedToJSPrimitiveOpInputInterpretation,
            CheckForMinusZeroMode,
        >(
            operation as *const FixedArityOperationT<1, ConvertUntaggedToJSPrimitiveOp>,
            ExplicitTruncationReducerReduceOperationClosureConvertUntaggedToJSPrimitive {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt(
        this: *mut Self,
        args: V<UntaggedUnionWord32>,
        args_2: V<EagerFrameState>,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_word_to_smi_or_deopt_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ConvertWordToSmiOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertWordToSmiOrDeoptOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<UntaggedUnionWord32>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ConvertWordToSmiOrDeoptOp>::explode_ref_5::<
            ExplicitTruncationReducerReduceOperationClosureConvertWordToSmiOrDeopt,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            2,
            RegisterRepresentation,
            ConvertWordToSmiOrDeoptOpInputInterpretation,
            FeedbackSource,
            (),
        >(
            operation as *const FixedArityOperationT<2, ConvertWordToSmiOrDeoptOp>,
            ExplicitTruncationReducerReduceOperationClosureConvertWordToSmiOrDeopt {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_break(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation::<DebugBreakOp, { OperationT::<DebugBreakOp>::OPCODE as u8 }>(&raw mut (*this).storage);
        let reps = DebugBreakOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<DebugBreakOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceDebugBreakContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, DebugBreakOp>::explode_ref_2::<
            ExplicitTruncationReducerReduceOperationClosureDebugBreak,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, DebugBreakOp>,
            ExplicitTruncationReducerReduceOperationClosureDebugBreak { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize(
        this: *mut Self,
        args: V<EagerFrameState>,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            EagerFrameState,
            *const DeoptimizeParameters,
            DeoptimizeOp,
            { OperationT::<DeoptimizeOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = DeoptimizeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<DeoptimizeOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceDeoptimizeContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, DeoptimizeOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureDeoptimize,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            *const DeoptimizeParameters,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, DeoptimizeOp>,
            ExplicitTruncationReducerReduceOperationClosureDeoptimize { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<EagerFrameState>,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_deoptimize_if_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = DeoptimizeIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<DeoptimizeIfOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceDeoptimizeIfContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, DeoptimizeIfOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureDeoptimizeIf,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequence0<usize>,
            1,
            0,
            1,
            bool,
            *const DeoptimizeParameters,
            (),
        >(
            operation as *const FixedArityOperationT<2, DeoptimizeIfOp>,
            ExplicitTruncationReducerReduceOperationClosureDeoptimizeIf { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max(
        this: *mut Self,
        args: V<JSArray>,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            JSArray,
            DoubleArrayMinMaxOpKind,
            DoubleArrayMinMaxOp,
            { OperationT::<DoubleArrayMinMaxOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = DoubleArrayMinMaxOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<DoubleArrayMinMaxOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceDoubleArrayMinMaxContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<JSArray>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, DoubleArrayMinMaxOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureDoubleArrayMinMax,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            DoubleArrayMinMaxOpKind,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, DoubleArrayMinMaxOp>,
            ExplicitTruncationReducerReduceOperationClosureDoubleArrayMinMax {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_ensure_writable_fast_elements(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            Object,
            EnsureWritableFastElementsOp,
            { OperationT::<EnsureWritableFastElementsOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = EnsureWritableFastElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<EnsureWritableFastElementsOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceEnsureWritableFastElementsContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, EnsureWritableFastElementsOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureEnsureWritableFastElements,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, EnsureWritableFastElementsOp>,
            ExplicitTruncationReducerReduceOperationClosureEnsureWritableFastElements {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_fast_api_call(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: ConstVector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_fast_api_call_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5, args_6);
        let reps = FastApiCallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FastApiCallOp>::inputs_3(operation as *mut OperationT<FastApiCallOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceFastApiCallContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, ConstVector<OpIndex>, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FastApiCallOp::explode::<
            ExplicitTruncationReducerReduceOperationClosureFastApiCall,
            IdentityMapper,
            { INLINE_SIZE_8 },
        >(
            operation,
            ExplicitTruncationReducerReduceOperationClosureFastApiCall { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry(
        this: *mut Self,
        args: V<Object>,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_find_ordered_hash_entry_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = FindOrderedHashEntryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FindOrderedHashEntryOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceFindOrderedHashEntryContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, FindOrderedHashEntryOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureFindOrderedHashEntry,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            1,
            0,
            FindOrderedHashEntryOpKind,
            (),
        >(
            operation as *const FixedArityOperationT<2, FindOrderedHashEntryOp>,
            ExplicitTruncationReducerReduceOperationClosureFindOrderedHashEntry {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float64_same_value(
        this: *mut Self,
        args: V<FloatWithBits<64>>,
        args_2: V<FloatWithBits<64>>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            FloatWithBits<64>,
            FloatWithBits<64>,
            Float64SameValueOp,
            { OperationT::<Float64SameValueOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Float64SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Float64SameValueOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceFloat64SameValueContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<FloatWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Float64SameValueOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureFloat64SameValue,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, Float64SameValueOp>,
            ExplicitTruncationReducerReduceOperationClosureFloat64SameValue {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float_binop<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: V<FloatWithBits<N>>,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex
    where
        V<UntaggedUnionFloat32>: New<V<FloatWithBits<N>>, FloatWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_binop_op::<N>(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = FloatBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FloatBinopOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceFloatBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<FloatWithBits<N>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, FloatBinopOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosure_2<
                { Opcode::FloatBinop as u8 },
                UniformReducerAdapterReduceFloatBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<FloatWithBits<N>>,
                V<FloatWithBits<N>>,
                FloatBinopOpKind,
                FloatRepresentation,
            >,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequence0<usize>,
            1,
            0,
            1,
            FloatBinopOpKind,
            FloatRepresentation,
            (),
        >(
            operation as *const FixedArityOperationT<2, FloatBinopOp>,
            ExplicitTruncationReducerReduceOperationClosure_2::<
                { Opcode::FloatBinop as u8 },
                UniformReducerAdapterReduceFloatBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<FloatWithBits<N>>,
                V<FloatWithBits<N>>,
                FloatBinopOpKind,
                FloatRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is(
        this: *mut Self,
        args: V<UntaggedUnionFloat32>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_representation::<
            UntaggedUnionFloat32,
            FloatIsOp,
            { OperationT::<FloatIsOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = FloatIsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FloatIsOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceFloatIsContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<UntaggedUnionFloat32>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, FloatIsOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureFloatIs,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            NumericKind,
            FloatRepresentation,
        >(
            operation as *const FixedArityOperationT<1, FloatIsOp>,
            ExplicitTruncationReducerReduceOperationClosureFloatIs { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        V<UntaggedUnionFloat32>: New<V<FloatWithBits<N>>, FloatWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_unary_op::<N>(&raw mut (*this).storage, args, args_2, args_3);
        let reps = FloatUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FloatUnaryOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceFloatUnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<FloatWithBits<N>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, FloatUnaryOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosure<
                { Opcode::FloatUnary as u8 },
                UniformReducerAdapterReduceFloatUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<FloatWithBits<N>>,
                FloatUnaryOpKind,
                FloatRepresentation,
            >,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            FloatUnaryOpKind,
            FloatRepresentation,
        >(
            operation as *const FixedArityOperationT<1, FloatUnaryOp>,
            ExplicitTruncationReducerReduceOperationClosure::<
                { Opcode::FloatUnary as u8 },
                UniformReducerAdapterReduceFloatUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<FloatWithBits<N>>,
                FloatUnaryOpKind,
                FloatRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_4::<
            FrameConstantOpKind,
            FrameConstantOp,
            { OperationT::<FrameConstantOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args);
        let reps = FrameConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FrameConstantOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceFrameConstantContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, FrameConstantOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureFrameConstant,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            FrameConstantOpKind,
        >(
            operation as *const FixedArityOperationT<0, FrameConstantOp>,
            ExplicitTruncationReducerReduceOperationClosureFrameConstant { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_frame_state_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = FrameStateOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FrameStateOp>::inputs_3(operation as *mut OperationT<FrameStateOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceFrameStateContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<ConstVector<OpIndex>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FrameStateOp::explode(
            operation,
            ExplicitTruncationReducerReduceOperationClosureFrameState { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<
            GetContinuationPreservedEmbedderDataOp,
            { OperationT::<GetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
        >(&raw mut (*this).storage);
        let reps = GetContinuationPreservedEmbedderDataOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<GetContinuationPreservedEmbedderDataOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, GetContinuationPreservedEmbedderDataOp>::explode_ref_2::<
            ExplicitTruncationReducerReduceOperationClosureGetContinuationPreservedEmbedderData,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, GetContinuationPreservedEmbedderDataOp>,
            ExplicitTruncationReducerReduceOperationClosureGetContinuationPreservedEmbedderData {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_goto_op(&raw mut (*this).storage, args, args_2);
        let reps = GotoOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<GotoOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceGotoContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2).base;
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, GotoOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureGoto,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            IntegerSequence0<usize>,
            IdentityMapper,
            1,
            *mut Block,
            bool,
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, GotoOp>,
            ExplicitTruncationReducerReduceOperationClosureGoto { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_js_stack_check(
        this: *mut Self,
        args: V<Context>,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_js_stack_check_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = JSStackCheckOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<JSStackCheckOp>::inputs_3(operation as *mut OperationT<JSStackCheckOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceJSStackCheckContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Context>, OptionalV<LazyFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        JSStackCheckOp::explode::<ExplicitTruncationReducerReduceOperationClosureJSStackCheck, IdentityMapper, OpIndex>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureJSStackCheck { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load(
        this: *mut Self,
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
            create_operation_load_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = LoadOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadOp>::inputs_3(operation as *mut OperationT<LoadOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, 0, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, { OperationT::<LoadOp>::OPCODE as u8 }, (), (), (), { OperationT::<LoadOp>::OPCODE as u8 }>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        LoadOp::explode::<ExplicitTruncationReducerReduceOperationClosureLoad, IdentityMapper>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureLoad { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element(
        this: *mut Self,
        args: V<Object>,
        args_2: V<WordWithBits<64>>,
        args_3: V<WordWithBits<64>>,
        args_4: V<WordWithBits<32>>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_data_view_element_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadDataViewElementOp>::inputs_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadDataViewElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<WordWithBits<64>>, V<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, LoadDataViewElementOp>::explode_ref_5::<
            ExplicitTruncationReducerReduceOperationClosureLoadDataViewElement,
            IdentityMapper,
            OpIndex,
            IntegerSequence0_2<usize>,
            IntegerSequenceUsize,
            1,
            2,
            3,
            0,
            ExternalArrayType,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, LoadDataViewElementOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadDataViewElement {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field(
        this: *mut Self,
        args: V<JSReceiver>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: V<LazyFrameState>,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_dictionary_field_op(
            &raw mut (*this).storage,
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
        let reps = LoadDictionaryFieldOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadDictionaryFieldOp>::inputs_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadDictionaryFieldContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<JSReceiver>, V<Object>, V<Context>, V<LazyFrameState>, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, { OperationT::<LoadDictionaryFieldOp>::OPCODE as u8 }, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, LoadDictionaryFieldOp>::explode_ref_8::<
            ExplicitTruncationReducerReduceOperationClosureLoadDictionaryField,
            IdentityMapper,
            OpIndex,
        >(
            operation as *const FixedArityOperationT<4, LoadDictionaryFieldOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadDictionaryField {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_external_pointer_op(&raw mut (*this).storage, args, args_2);
        let reps = LoadExternalPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadExternalPointerOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadExternalPointerContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, ExternalPointerTag, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, LoadExternalPointerOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureLoadExternalPointer,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            TagRange,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, LoadExternalPointerOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadExternalPointer {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_field_by_index(
        this: *mut Self,
        args: V<Object>,
        args_2: V<WordWithBits<32>>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            WordWithBits<32>,
            LoadFieldByIndexOp,
            { OperationT::<LoadFieldByIndexOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = LoadFieldByIndexOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadFieldByIndexOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadFieldByIndexContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, LoadFieldByIndexOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureLoadFieldByIndex,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadFieldByIndexOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadFieldByIndex {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_message(this: *mut Self, args: V<WordWithBits<64>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_3::<
            WordWithBits<64>,
            LoadMessageOp,
            { OperationT::<LoadMessageOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args);
        let reps = LoadMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadMessageOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadMessageContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, LoadMessageOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureLoadMessage,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence<usize>,
            IdentityMapper,
            (),
        >(
            operation as *const FixedArityOperationT<1, LoadMessageOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadMessage { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<LoadRootRegisterOp, { OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
        );
        let reps = LoadRootRegisterOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadRootRegisterOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadRootRegisterContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, LoadRootRegisterOp>::explode_ref_2::<
            ExplicitTruncationReducerReduceOperationClosureLoadRootRegister,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, LoadRootRegisterOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadRootRegister {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_argument(
        this: *mut Self,
        args: V<Object>,
        args_2: V<WordWithBits<64>>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            WordWithBits<64>,
            LoadStackArgumentOp,
            { OperationT::<LoadStackArgumentOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = LoadStackArgumentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadStackArgumentOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadStackArgumentContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, LoadStackArgumentOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureLoadStackArgument,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadStackArgumentOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadStackArgument {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_pointer(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<LoadStackPointerOp, { OperationT::<LoadStackPointerOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
        );
        let reps = LoadStackPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadStackPointerOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadStackPointerContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, LoadStackPointerOp>::explode_ref_2::<
            ExplicitTruncationReducerReduceOperationClosureLoadStackPointer,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, LoadStackPointerOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadStackPointer {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<WordWithBits<64>>,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_trusted_pointer_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadTrustedPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadTrustedPointerOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadTrustedPointerContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<HeapObject>, V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, LoadTrustedPointerOp>::explode_ref_5::<
            ExplicitTruncationReducerReduceOperationClosureLoadTrustedPointer,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            2,
            LoadOpKind,
            TagRange,
            i32,
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadTrustedPointerOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadTrustedPointer {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<WordWithBits<64>>,
        args_4: V<WordWithBits<64>>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_typed_element_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadTypedElementOp>::inputs_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceLoadTypedElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, LoadTypedElementOp>::explode_ref_5::<
            ExplicitTruncationReducerReduceOperationClosureLoadTypedElement,
            IdentityMapper,
            OpIndex,
            IntegerSequence0_2<usize>,
            IntegerSequenceUsize,
            1,
            2,
            3,
            0,
            ExternalArrayType,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, LoadTypedElementOp>,
            ExplicitTruncationReducerReduceOperationClosureLoadTypedElement {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<
            MajorGCForCompilerTestingOp,
            { OperationT::<MajorGCForCompilerTestingOp>::OPCODE as u8 },
        >(&raw mut (*this).storage);
        let reps = MajorGCForCompilerTestingOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<MajorGCForCompilerTestingOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, MajorGCForCompilerTestingOp>::explode_ref_2::<
            ExplicitTruncationReducerReduceOperationClosureMajorGCForCompilerTesting,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, MajorGCForCompilerTestingOp>,
            ExplicitTruncationReducerReduceOperationClosureMajorGCForCompilerTesting {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_make_tuple_op(&raw mut (*this).storage, args);
        let reps = MakeTupleOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<MakeTupleOp>::inputs_3(operation as *mut OperationT<MakeTupleOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceMakeTupleContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<ConstVector<V<Any>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        MakeTupleOp::explode::<
            ExplicitTruncationReducerReduceOperationClosureMakeTuple,
            IdentityMapper,
            { INLINE_SIZE_4 },
        >(
            operation,
            ExplicitTruncationReducerReduceOperationClosureMakeTuple { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<WordWithBits<32>>,
        args_4: V<WordWithBits<32>>,
        args_5: V<EagerFrameState>,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_maybe_grow_fast_elements_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = MaybeGrowFastElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<MaybeGrowFastElementsOp>::inputs_7(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceMaybeGrowFastElementsContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<WordWithBits<32>>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<5, MaybeGrowFastElementsOp>::explode_ref_7::<
            ExplicitTruncationReducerReduceOperationClosureMaybeGrowFastElements,
            IdentityMapper,
            OpIndex,
            integer_sequence_3<usize>,
            IntegerSequence0<usize>,
            2,
            3,
            4,
            0,
            1,
        >(
            operation as *const FixedArityOperationT<5, MaybeGrowFastElementsOp>,
            ExplicitTruncationReducerReduceOperationClosureMaybeGrowFastElements {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_barrier(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_4::<
            AtomicMemoryOrder,
            MemoryBarrierOp,
            { OperationT::<MemoryBarrierOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args);
        let reps = MemoryBarrierOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<MemoryBarrierOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceMemoryBarrierContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, MemoryBarrierOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureMemoryBarrier,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            AtomicMemoryOrder,
        >(
            operation as *const FixedArityOperationT<0, MemoryBarrierOp>,
            ExplicitTruncationReducerReduceOperationClosureMemoryBarrier { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_new_arguments_elements(
        this: *mut Self,
        args: V<Smi>,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_3::<
            Smi,
            CreateArgumentsType,
            i32,
            NewArgumentsElementsOp,
            { OperationT::<NewArgumentsElementsOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = NewArgumentsElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<NewArgumentsElementsOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceNewArgumentsElementsContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Smi>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, NewArgumentsElementsOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureNewArgumentsElements,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            CreateArgumentsType,
            i32,
        >(
            operation as *const FixedArityOperationT<1, NewArgumentsElementsOp>,
            ExplicitTruncationReducerReduceOperationClosureNewArgumentsElements {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_3::<
            WordWithBits<64>,
            NewArrayOpKind,
            AllocationType,
            NewArrayOp,
            { OperationT::<NewArrayOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = NewArrayOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<NewArrayOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceNewArrayContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, NewArrayOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureNewArray,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            NewArrayOpKind,
            AllocationType,
        >(
            operation as *const FixedArityOperationT<1, NewArrayOp>,
            ExplicitTruncationReducerReduceOperationClosureNewArray { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_new_cons_string(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<String>,
        args_3: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_usize::<
            WordWithBits<32>,
            String,
            String,
            NewConsStringOp,
            { OperationT::<NewConsStringOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = NewConsStringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<NewConsStringOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceNewConsStringContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, V<String>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, NewConsStringOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureNewConsString,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, NewConsStringOp>,
            ExplicitTruncationReducerReduceOperationClosureNewConsString { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is(
        this: *mut Self,
        args: V<Object>,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            Object,
            ObjectIsOpKind,
            ObjectIsOpInputAssumptions,
            ObjectIsOp,
            { OperationT::<ObjectIsOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ObjectIsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ObjectIsOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceObjectIsContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
                this as *mut SimplifiedOptimizationReducerStackBottom,
            )
            .reduce_object(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ObjectIsOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureObjectIs,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            ObjectIsOpKind,
            ObjectIsOpInputAssumptions,
        >(
            operation as *const FixedArityOperationT<1, ObjectIsOp>,
            ExplicitTruncationReducerReduceOperationClosureObjectIs { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_numeric_value(
        this: *mut Self,
        args: V<Object>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_representation::<
            Object,
            ObjectIsNumericValueOp,
            { OperationT::<ObjectIsNumericValueOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ObjectIsNumericValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ObjectIsNumericValueOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceObjectIsNumericValueContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ObjectIsNumericValueOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureObjectIsNumericValue,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            NumericKind,
            FloatRepresentation,
        >(
            operation as *const FixedArityOperationT<1, ObjectIsNumericValueOp>,
            ExplicitTruncationReducerReduceOperationClosureObjectIsNumericValue {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_osr_value(this: *mut Self, args: i32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_4::<i32, OsrValueOp, { OperationT::<OsrValueOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = OsrValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<OsrValueOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceOsrValueContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, OsrValueOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureOsrValue,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            i32,
        >(
            operation as *const FixedArityOperationT<0, OsrValueOp>,
            ExplicitTruncationReducerReduceOperationClosureOsrValue { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        V<UntaggedUnionWord32>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_2::<
            N,
            OverflowCheckedBinopOpKind,
            OverflowCheckedBinopOp,
            { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = OverflowCheckedBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<OverflowCheckedBinopOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceOverflowCheckedBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<N>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, OverflowCheckedBinopOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosure_2<
                { Opcode::OverflowCheckedBinop as u8 },
                UniformReducerAdapterReduceOverflowCheckedBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                OverflowCheckedBinopOpKind,
                WordRepresentation,
            >,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequence0<usize>,
            1,
            0,
            1,
            OverflowCheckedBinopOpKind,
            WordRepresentation,
            (),
        >(
            operation as *const FixedArityOperationT<2, OverflowCheckedBinopOp>,
            ExplicitTruncationReducerReduceOperationClosure_2::<
                { Opcode::OverflowCheckedBinop as u8 },
                UniformReducerAdapterReduceOverflowCheckedBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                OverflowCheckedBinopOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_unary<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        V<UntaggedUnionWord32>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_representation::<
            N,
            OverflowCheckedUnaryOpKind,
            OverflowCheckedUnaryOp,
            { OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = OverflowCheckedUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<OverflowCheckedUnaryOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceOverflowCheckedUnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<N>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, OverflowCheckedUnaryOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosure<
                { Opcode::OverflowCheckedUnary as u8 },
                UniformReducerAdapterReduceOverflowCheckedUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<N>>,
                OverflowCheckedUnaryOpKind,
                WordRepresentation,
            >,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            OverflowCheckedUnaryOpKind,
            WordRepresentation,
        >(
            operation as *const FixedArityOperationT<1, OverflowCheckedUnaryOp>,
            ExplicitTruncationReducerReduceOperationClosure::<
                { Opcode::OverflowCheckedUnary as u8 },
                UniformReducerAdapterReduceOverflowCheckedUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<N>>,
                OverflowCheckedUnaryOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_parameter_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ParameterOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ParameterOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceParameterContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, ParameterOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureParameter,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_2<usize>,
            IdentityMapper,
            1,
            2,
            RegisterRepresentation,
            *const i8,
        >(
            operation as *const FixedArityOperationT<0, ParameterOp>,
            ExplicitTruncationReducerReduceOperationClosureParameter { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize::<
            OpIndex,
            PendingLoopPhiOp,
            { OperationT::<PendingLoopPhiOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = PendingLoopPhiOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<PendingLoopPhiOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReducePendingLoopPhiContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<ValueNumberingReducerSimplifiedOptimizationReducer, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, PendingLoopPhiOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosurePendingLoopPhi,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            RegisterRepresentation,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, PendingLoopPhiOp>,
            ExplicitTruncationReducerReduceOperationClosurePendingLoopPhi {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_phi(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize::<ConstVector<OpIndex>, PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = PhiOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<PhiOp>::inputs_3(operation as *mut OperationT<PhiOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReducePhiContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
                this as *mut SimplifiedOptimizationReducerStackBottom,
            )
            .reduce::<RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
            >>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        PhiOp::explode(
            operation,
            ExplicitTruncationReducerReduceOperationClosurePhi { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop(
        this: *mut Self,
        args: V<EagerFrameState>,
        args_2: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            EagerFrameState,
            FeedbackSource,
            PrepareForLoopOp,
            { OperationT::<PrepareForLoopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = PrepareForLoopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<PrepareForLoopOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReducePrepareForLoopContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, PrepareForLoopOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosurePrepareForLoop,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            FeedbackSource,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, PrepareForLoopOp>,
            ExplicitTruncationReducerReduceOperationClosurePrepareForLoop {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_projection(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_projection_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ProjectionOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ProjectionOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceProjectionContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Any>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ProjectionOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureProjection,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            u16,
            RegisterRepresentation,
        >(
            operation as *const FixedArityOperationT<1, ProjectionOp>,
            ExplicitTruncationReducerReduceOperationClosureProjection { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_retain(this: *mut Self, args: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_3::<Object, RetainOp, { OperationT::<RetainOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = RetainOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<RetainOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceRetainContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, RetainOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureRetain,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence<usize>,
            IdentityMapper,
            (),
        >(
            operation as *const FixedArityOperationT<1, RetainOp>,
            ExplicitTruncationReducerReduceOperationClosureRetain { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_return(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ConstVector<OpIndex>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            WordWithBits<32>,
            ConstVector<OpIndex>,
            ReturnOp,
            { OperationT::<ReturnOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = ReturnOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ReturnOp>::inputs_3(operation as *mut OperationT<ReturnOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceReturnContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, ConstVector<OpIndex>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        ReturnOp::explode::<ExplicitTruncationReducerReduceOperationClosureReturn, IdentityMapper, { INLINE_SIZE_4 }>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureReturn { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            FixedArray,
            ModuleTypeIndex,
            RttCanonOp,
            { OperationT::<RttCanonOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = RttCanonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<RttCanonOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceRttCanonContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<FixedArray>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, RttCanonOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureRttCanon,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            ModuleTypeIndex,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, RttCanonOp>,
            ExplicitTruncationReducerReduceOperationClosureRttCanon { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_runtime_abort(this: *mut Self, args: AbortReason) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_4::<AbortReason, RuntimeAbortOp, { OperationT::<RuntimeAbortOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = RuntimeAbortOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<RuntimeAbortOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceRuntimeAbortContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, RuntimeAbortOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureRuntimeAbort,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            AbortReason,
        >(
            operation as *const FixedArityOperationT<0, RuntimeAbortOp>,
            ExplicitTruncationReducerReduceOperationClosureRuntimeAbort { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_same_value(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            Object,
            Object,
            SameValueOpMode,
            SameValueOp,
            { OperationT::<SameValueOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<SameValueOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSameValueContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, SameValueOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureSameValue,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            1,
            0,
            SameValueOpMode,
            (),
        >(
            operation as *const FixedArityOperationT<2, SameValueOp>,
            ExplicitTruncationReducerReduceOperationClosureSameValue { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_select<T: Copy, U: Copy>(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<T>,
        args_3: V<U>,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperation_3<T, U, V<T>, V<U>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperation_3<T, U, V<T>, V<U>>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<SelectOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSelectContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, V<T>, V<U>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, 0, { OperationT::<SelectOp>::OPCODE as u8 }, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, SelectOp>::explode_ref_6::<
            ExplicitTruncationReducerReduceOperationClosureV<
                { Opcode::Select as u8 },
                UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<32>>,
                V<T>,
                V<U>,
                RegisterRepresentation,
                BranchHint,
                SelectOpImplementation,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            2,
            0,
            1,
            2,
            RegisterRepresentation,
            BranchHint,
            SelectOpImplementation,
            (),
        >(
            operation as *const FixedArityOperationT<3, SelectOp>,
            ExplicitTruncationReducerReduceOperationClosureV::<
                { Opcode::Select as u8 },
                UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<32>>,
                V<T>,
                V<U>,
                RegisterRepresentation,
                BranchHint,
                SelectOpImplementation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_set_continuation_preserved_embedder_data(
        this: *mut Self,
        args: V<Object>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_3::<
            Object,
            SetContinuationPreservedEmbedderDataOp,
            { OperationT::<SetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args);
        let reps = SetContinuationPreservedEmbedderDataOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<SetContinuationPreservedEmbedderDataOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, SetContinuationPreservedEmbedderDataOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureSetContinuationPreservedEmbedderData,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence<usize>,
            IdentityMapper,
            (),
        >(
            operation as *const FixedArityOperationT<1, SetContinuationPreservedEmbedderDataOp>,
            ExplicitTruncationReducerReduceOperationClosureSetContinuationPreservedEmbedderData {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_set_stack_pointer(this: *mut Self, args: V<WordWithBits<64>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_set_stack_pointer_op(&raw mut (*this).storage, args);
        let reps = SetStackPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<SetStackPointerOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSetStackPointerContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, SetStackPointerOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureSetStackPointer,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence<usize>,
            IdentityMapper,
            (),
        >(
            operation as *const FixedArityOperationT<1, SetStackPointerOp>,
            ExplicitTruncationReducerReduceOperationClosureSetStackPointer {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_shift<T: Copy>(
        this: *mut Self,
        args: V<T>,
        args_2: V<WordWithBits<32>>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperation_5<T, V<T>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperation_5<T, V<T>>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ShiftOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceShiftContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<T>, V<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ShiftOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosure_2<
                { Opcode::Shift as u8 },
                UniformReducerAdapterReduceShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<T>,
                V<WordWithBits<32>>,
                ShiftOpKind,
                WordRepresentation,
            >,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequence0<usize>,
            1,
            0,
            1,
            ShiftOpKind,
            WordRepresentation,
            (),
        >(
            operation as *const FixedArityOperationT<2, ShiftOp>,
            ExplicitTruncationReducerReduceOperationClosure_2::<
                { Opcode::Shift as u8 },
                UniformReducerAdapterReduceShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<T>,
                V<WordWithBits<32>>,
                ShiftOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_binop(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<128>>,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            WordWithBits<128>,
            WordWithBits<128>,
            Simd128BinopOpKind,
            Simd128BinopOp,
            { OperationT::<Simd128BinopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = Simd128BinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128BinopOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSimd128BinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<128>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Simd128BinopOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureSimd128Binop,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            1,
            0,
            Simd128BinopOpKind,
            (),
        >(
            operation as *const FixedArityOperationT<2, Simd128BinopOp>,
            ExplicitTruncationReducerReduceOperationClosureSimd128Binop { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            WordWithBits<128>,
            Simd128ExtractLaneOpKind,
            u8,
            Simd128ExtractLaneOp,
            { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = Simd128ExtractLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128ExtractLaneOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSimd128ExtractLaneContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<128>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128ExtractLaneOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureSimd128ExtractLane,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            Simd128ExtractLaneOpKind,
            u8,
        >(
            operation as *const FixedArityOperationT<1, Simd128ExtractLaneOp>,
            ExplicitTruncationReducerReduceOperationClosureSimd128ExtractLane {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<Any>,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_simd128_replace_lane_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = Simd128ReplaceLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128ReplaceLaneOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSimd128ReplaceLaneContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<128>>, V<Any>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Simd128ReplaceLaneOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureSimd128ReplaceLane,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequence0<usize>,
            1,
            0,
            1,
            Simd128ReplaceLaneOpKind,
            u8,
            (),
        >(
            operation as *const FixedArityOperationT<2, Simd128ReplaceLaneOp>,
            ExplicitTruncationReducerReduceOperationClosureSimd128ReplaceLane {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<32>>,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            WordWithBits<128>,
            WordWithBits<32>,
            Simd128ShiftOpKind,
            Simd128ShiftOp,
            { OperationT::<Simd128ShiftOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = Simd128ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128ShiftOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSimd128ShiftContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<128>>, V<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Simd128ShiftOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureSimd128Shift,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            1,
            0,
            Simd128ShiftOpKind,
            (),
        >(
            operation as *const FixedArityOperationT<2, Simd128ShiftOp>,
            ExplicitTruncationReducerReduceOperationClosureSimd128Shift { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat(this: *mut Self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            Any,
            Simd128SplatOpKind,
            Simd128SplatOp,
            { OperationT::<Simd128SplatOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Simd128SplatOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128SplatOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSimd128SplatContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Any>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128SplatOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureSimd128Splat,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            Simd128SplatOpKind,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128SplatOp>,
            ExplicitTruncationReducerReduceOperationClosureSimd128Splat { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<128>>,
        args_3: V<WordWithBits<128>>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_4::<
            WordWithBits<128>,
            WordWithBits<128>,
            WordWithBits<128>,
            Simd128TernaryOpKind,
            Simd128TernaryOp,
            { OperationT::<Simd128TernaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = Simd128TernaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128TernaryOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSimd128TernaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<128>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, Simd128TernaryOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureSimd128Ternary,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            IntegerSequenceUsize,
            1,
            2,
            0,
            Simd128TernaryOpKind,
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, Simd128TernaryOp>,
            ExplicitTruncationReducerReduceOperationClosureSimd128Ternary {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: Simd128TestOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            WordWithBits<128>,
            Simd128TestOpKind,
            Simd128TestOp,
            { OperationT::<Simd128TestOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Simd128TestOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128TestOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSimd128TestContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<128>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128TestOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureSimd128Test,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            Simd128TestOpKind,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128TestOp>,
            ExplicitTruncationReducerReduceOperationClosureSimd128Test { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            WordWithBits<128>,
            Simd128UnaryOpKind,
            Simd128UnaryOp,
            { OperationT::<Simd128UnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Simd128UnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128UnaryOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSimd128UnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<128>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128UnaryOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureSimd128Unary,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            Simd128UnaryOpKind,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128UnaryOp>,
            ExplicitTruncationReducerReduceOperationClosureSimd128Unary { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: StackCheckKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            WordWithBits<64>,
            StackCheckKind,
            StackPointerGreaterThanOp,
            { OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StackPointerGreaterThanOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StackPointerGreaterThanOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStackPointerGreaterThanContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, StackPointerGreaterThanOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureStackPointerGreaterThan,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            StackCheckKind,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, StackPointerGreaterThanOp>,
            ExplicitTruncationReducerReduceOperationClosureStackPointerGreaterThan {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_stack_slot_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StackSlotOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StackSlotOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStackSlotContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, StackSlotOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureStackSlot,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_2<usize>,
            IdentityMapper,
            1,
            2,
            i32,
            bool,
        >(
            operation as *const FixedArityOperationT<0, StackSlotOp>,
            ExplicitTruncationReducerReduceOperationClosureStackSlot { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *const i8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            WordWithBits<32>,
            *const i8,
            StaticAssertOp,
            { OperationT::<StaticAssertOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StaticAssertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StaticAssertOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStaticAssertContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, StaticAssertOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureStaticAssert,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            *const i8,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, StaticAssertOp>,
            ExplicitTruncationReducerReduceOperationClosureStaticAssert { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_store_op(
            &raw mut (*this).storage,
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
        let reps = StoreOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StoreOp>::inputs_3(operation as *mut OperationT<StoreOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStoreContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
        }
        let mut mapper = rt::room!(IdentityMapper);
        StoreOp::explode::<ExplicitTruncationReducerReduceOperationClosureStore, IdentityMapper, OpIndex>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureStore { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element(
        this: *mut Self,
        args: V<Object>,
        args_2: V<WordWithBits<64>>,
        args_3: V<WordWithBits<64>>,
        args_4: OpIndex,
        args_5: V<WordWithBits<32>>,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_store_data_view_element_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = StoreDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StoreDataViewElementOp>::inputs_7(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStoreDataViewElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<WordWithBits<64>>, V<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<5, StoreDataViewElementOp>::explode_ref_6::<
            ExplicitTruncationReducerReduceOperationClosureStoreDataViewElement,
            IdentityMapper,
            OpIndex,
            integer_sequence_3<usize>,
            IntegerSequenceUsize,
            2,
            3,
            4,
            0,
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<5, StoreDataViewElementOp>,
            ExplicitTruncationReducerReduceOperationClosureStoreDataViewElement {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_message(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: V<Object>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            WordWithBits<64>,
            Object,
            StoreMessageOp,
            { OperationT::<StoreMessageOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StoreMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StoreMessageOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStoreMessageContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<64>>, V<Object>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StoreMessageOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureStoreMessage,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StoreMessageOp>,
            ExplicitTruncationReducerReduceOperationClosureStoreMessage { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<WordWithBits<64>>,
        args_4: V<WordWithBits<64>>,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_store_typed_element_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = StoreTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StoreTypedElementOp>::inputs_7(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStoreTypedElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Object>, V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<5, StoreTypedElementOp>::explode_ref_6::<
            ExplicitTruncationReducerReduceOperationClosureStoreTypedElement,
            IdentityMapper,
            OpIndex,
            integer_sequence_3<usize>,
            IntegerSequenceUsize,
            2,
            3,
            4,
            0,
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<5, StoreTypedElementOp>,
            ExplicitTruncationReducerReduceOperationClosureStoreTypedElement {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at(
        this: *mut Self,
        args: V<String>,
        args_2: V<WordWithBits<64>>,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            String,
            WordWithBits<64>,
            StringAtOpKind,
            StringAtOp,
            { OperationT::<StringAtOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringAtOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringAtContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<String>, V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringAtOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureStringAt,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            1,
            0,
            StringAtOpKind,
            (),
        >(
            operation as *const FixedArityOperationT<2, StringAtOp>,
            ExplicitTruncationReducerReduceOperationClosureStringAt { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_comparison(
        this: *mut Self,
        args: V<String>,
        args_2: V<String>,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            String,
            String,
            StringComparisonOpKind,
            StringComparisonOp,
            { OperationT::<StringComparisonOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringComparisonOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringComparisonContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<String>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringComparisonOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureStringComparison,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequenceUsize,
            IdentityMapper,
            1,
            0,
            StringComparisonOpKind,
            (),
        >(
            operation as *const FixedArityOperationT<2, StringComparisonOp>,
            ExplicitTruncationReducerReduceOperationClosureStringComparison {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_concat(
        this: *mut Self,
        args: V<Smi>,
        args_2: V<String>,
        args_3: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_usize::<
            Smi,
            String,
            String,
            StringConcatOp,
            { OperationT::<StringConcatOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringConcatOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringConcatOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringConcatContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<Smi>, V<String>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringConcatOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureStringConcat,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringConcatOp>,
            ExplicitTruncationReducerReduceOperationClosureStringConcat { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_from_code_point_at(
        this: *mut Self,
        args: V<String>,
        args_2: V<WordWithBits<64>>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            String,
            WordWithBits<64>,
            StringFromCodePointAtOp,
            { OperationT::<StringFromCodePointAtOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StringFromCodePointAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringFromCodePointAtOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringFromCodePointAtContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<String>, V<WordWithBits<64>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringFromCodePointAtOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureStringFromCodePointAt,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringFromCodePointAtOp>,
            ExplicitTruncationReducerReduceOperationClosureStringFromCodePointAt {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_index_of(
        this: *mut Self,
        args: V<String>,
        args_2: V<String>,
        args_3: V<Smi>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_usize::<
            String,
            String,
            Smi,
            StringIndexOfOp,
            { OperationT::<StringIndexOfOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringIndexOfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringIndexOfOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringIndexOfContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<String>, V<Smi>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringIndexOfOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureStringIndexOf,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringIndexOfOp>,
            ExplicitTruncationReducerReduceOperationClosureStringIndexOf { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_length(this: *mut Self, args: V<String>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_3::<String, StringLengthOp, { OperationT::<StringLengthOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = StringLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringLengthOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringLengthContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<String>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, StringLengthOp>::explode_ref_3::<
            ExplicitTruncationReducerReduceOperationClosureStringLength,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence<usize>,
            IdentityMapper,
            (),
        >(
            operation as *const FixedArityOperationT<1, StringLengthOp>,
            ExplicitTruncationReducerReduceOperationClosureStringLength { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl(
        this: *mut Self,
        args: V<JSFunction>,
        args_2: V<Object>,
        args_3: V<Object>,
        args_4: VStringUndefined,
        args_5: V<LazyFrameState>,
        args_6: V<Context>,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_locale_compare_intl_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = StringLocaleCompareIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringLocaleCompareIntlOp>::inputs_string_locale_compare_intl_op(
            &raw mut (*operation).base.base,
        );
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringLocaleCompareIntlContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<JSFunction>, V<Object>, VStringUndefined, V<LazyFrameState>, V<Context>, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<6, StringLocaleCompareIntlOp>::explode_ref_7::<
            ExplicitTruncationReducerReduceOperationClosureStringLocaleCompareIntl,
            IdentityMapper,
            OpIndex,
            IntegerSequenceUsize1,
            IntegerSequenceUsize,
            2,
            3,
            4,
            5,
            0,
        >(
            operation as *const FixedArityOperationT<6, StringLocaleCompareIntlOp>,
            ExplicitTruncationReducerReduceOperationClosureStringLocaleCompareIntl {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_or_oddball_strict_equal(
        this: *mut Self,
        args: V<String>,
        args_2: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_or_oddball_strict_equal_op(&raw mut (*this).storage, args, args_2);
        let reps = StringOrOddballStrictEqualOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringOrOddballStrictEqualOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<String>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringOrOddballStrictEqualOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureStringOrOddballStrictEqual,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringOrOddballStrictEqualOp>,
            ExplicitTruncationReducerReduceOperationClosureStringOrOddballStrictEqual {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_substring(
        this: *mut Self,
        args: V<String>,
        args_2: V<WordWithBits<32>>,
        args_3: V<WordWithBits<32>>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_usize::<
            String,
            WordWithBits<32>,
            WordWithBits<32>,
            StringSubstringOp,
            { OperationT::<StringSubstringOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringSubstringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringSubstringOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringSubstringContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<String>, V<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringSubstringOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureStringSubstring,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringSubstringOp>,
            ExplicitTruncationReducerReduceOperationClosureStringSubstring {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        this: *mut Self,
        args: V<String>,
        args_2: V<LazyFrameState>,
        args_3: V<Context>,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_string_to_case_intl_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = StringToCaseIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringToCaseIntlOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceStringToCaseIntlContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<String>, V<LazyFrameState>, V<Context>, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringToCaseIntlOp>::explode_ref_5::<
            ExplicitTruncationReducerReduceOperationClosureStringToCaseIntl,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            IntegerSequence0<usize>,
            1,
            2,
            0,
            1,
            StringToCaseIntlOpKind,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringToCaseIntlOp>,
            ExplicitTruncationReducerReduceOperationClosureStringToCaseIntl {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_switch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_switch_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = SwitchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<SwitchOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceSwitchContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, SwitchOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureSwitch,
            IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence_2<usize>,
            0,
            1,
            2,
            Vector<SwitchOpCase>,
            *mut Block,
            BranchHint,
        >(
            operation as *const FixedArityOperationT<1, SwitchOp>,
            ExplicitTruncationReducerReduceOperationClosureSwitch { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_register_representation::<
            RegisterRepresentation,
            TaggedBitcastOpKind,
            TaggedBitcastOp,
            { OperationT::<TaggedBitcastOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = TaggedBitcastOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TaggedBitcastOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTaggedBitcastContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TaggedBitcastOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureTaggedBitcast,
            IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence_2<usize>,
            0,
            1,
            2,
            RegisterRepresentation,
            RegisterRepresentation,
            TaggedBitcastOpKind,
        >(
            operation as *const FixedArityOperationT<1, TaggedBitcastOp>,
            ExplicitTruncationReducerReduceOperationClosureTaggedBitcast { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_tail_call_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = TailCallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TailCallOp>::inputs_3(operation as *mut OperationT<TailCallOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTailCallContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<UntaggedUnionWord64>, ConstVector<OpIndex>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        TailCallOp::explode::<ExplicitTruncationReducerReduceOperationClosureTailCall, IdentityMapper, { INLINE_SIZE_16 }>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureTailCall { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element(
        this: *mut Self,
        args: V<JSArray>,
        args_2: V<WordWithBits<64>>,
        args_3: V<Any>,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_transition_and_store_array_element_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = TransitionAndStoreArrayElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TransitionAndStoreArrayElementOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<JSArray>, V<WordWithBits<64>>, V<Any>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, TransitionAndStoreArrayElementOp>::explode_ref_6::<
            ExplicitTruncationReducerReduceOperationClosureTransitionAndStoreArrayElement,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            2,
            0,
            1,
            2,
            TransitionAndStoreArrayElementOpKind,
            MaybeHandle<Map>,
            MaybeHandle<Map>,
            (),
        >(
            operation as *const FixedArityOperationT<3, TransitionAndStoreArrayElementOp>,
            ExplicitTruncationReducerReduceOperationClosureTransitionAndStoreArrayElement {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: ElementsTransition,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_transition_elements_kind_op(&raw mut (*this).storage, args, args_2);
        let reps = TransitionElementsKindOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TransitionElementsKindOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTransitionElementsKindContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<HeapObject>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TransitionElementsKindOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureTransitionElementsKind,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            ElementsTransition,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TransitionElementsKindOp>,
            ExplicitTruncationReducerReduceOperationClosureTransitionElementsKind {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<Map>,
        args_3: V<EagerFrameState>,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_transition_elements_kind_or_check_map_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = TransitionElementsKindOrCheckMapOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TransitionElementsKindOrCheckMapOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<HeapObject>, V<Map>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, TransitionElementsKindOrCheckMapOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureTransitionElementsKindOrCheckMap,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            IntegerSequenceUsize,
            1,
            2,
            0,
            ElementsTransitionWithMultipleSources,
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, TransitionElementsKindOrCheckMapOp>,
            ExplicitTruncationReducerReduceOperationClosureTransitionElementsKindOrCheckMap {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: OptionalV<EagerFrameState>,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_trap_if_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = TrapIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TrapIfOp>::inputs_3(operation as *mut OperationT<TrapIfOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTrapIfContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, OptionalV<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        TrapIfOp::explode::<ExplicitTruncationReducerReduceOperationClosureTrapIf, IdentityMapper, OpIndex>(
            operation,
            ExplicitTruncationReducerReduceOperationClosureTrapIf { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged(
        this: *mut Self,
        args: V<UnionHeapNumberBigInt_2>,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            UnionHeapNumberBigInt_2,
            TruncateJSPrimitiveToUntaggedOpUntaggedKind,
            TruncateJSPrimitiveToUntaggedOpInputAssumptions,
            TruncateJSPrimitiveToUntaggedOp,
            { OperationT::<TruncateJSPrimitiveToUntaggedOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = TruncateJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TruncateJSPrimitiveToUntaggedOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation::<
                SimplifiedOptimizationReducerStackBottom,
            >::new(this as *mut SimplifiedOptimizationReducerStackBottom)
            .reduce_js_primitive(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TruncateJSPrimitiveToUntaggedOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToUntagged,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            TruncateJSPrimitiveToUntaggedOpUntaggedKind,
            TruncateJSPrimitiveToUntaggedOpInputAssumptions,
        >(
            operation as *const FixedArityOperationT<1, TruncateJSPrimitiveToUntaggedOp>,
            ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToUntagged {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        args: V<UnionHeapNumberBigInt_2>,
        args_2: V<EagerFrameState>,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_truncate_js_primitive_to_word32_or_deopt_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = TruncateJSPrimitiveToWord32OrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<
                SimplifiedOptimizationReducerStackBottom,
            >::new(this as *mut SimplifiedOptimizationReducerStackBottom)
            .reduce_js_primitive(args, args_2, args_3, args_4)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, TruncateJSPrimitiveToWord32OrDeoptOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequence0<usize>,
            1,
            0,
            1,
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            FeedbackSource,
            (),
        >(
            operation as *const FixedArityOperationT<2, TruncateJSPrimitiveToWord32OrDeoptOp>,
            ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change(
        this: *mut Self,
        args: V<UntaggedUnionFloat32>,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_try_change_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = TryChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TryChangeOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTryChangeContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<UntaggedUnionFloat32>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TryChangeOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosureTryChange,
            IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            integer_sequence_2<usize>,
            0,
            1,
            2,
            TryChangeOpKind,
            FloatRepresentation,
            WordRepresentation,
        >(
            operation as *const FixedArityOperationT<1, TryChangeOp>,
            ExplicitTruncationReducerReduceOperationClosureTryChange { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length(
        this: *mut Self,
        args: V<JSTypedArray>,
        args_2: ElementsKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            JSTypedArray,
            ElementsKind,
            TypedArrayLengthOp,
            { OperationT::<TypedArrayLengthOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = TypedArrayLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TypedArrayLengthOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceTypedArrayLengthContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<JSTypedArray>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TypedArrayLengthOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureTypedArrayLength,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequenceUsize,
            IdentityMapper,
            0,
            ElementsKind,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TypedArrayLengthOp>,
            ExplicitTruncationReducerReduceOperationClosureTypedArrayLength {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation::<UnreachableOp, { OperationT::<UnreachableOp>::OPCODE as u8 }>(&raw mut (*this).storage);
        let reps = UnreachableOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<UnreachableOp>::inputs_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceUnreachableContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, UnreachableOp>::explode_ref_2::<
            ExplicitTruncationReducerReduceOperationClosureUnreachable,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, UnreachableOp>,
            ExplicitTruncationReducerReduceOperationClosureUnreachable { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_weak_collection_get(
        this: *mut Self,
        args: V<JSWeakCollection>,
        args_2: V<Object>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            JSWeakCollection,
            Object,
            WeakCollectionGetOp,
            { OperationT::<WeakCollectionGetOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = WeakCollectionGetOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<WeakCollectionGetOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceWeakCollectionGetContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<JSWeakCollection>, V<Object>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, WeakCollectionGetOp>::explode_ref::<
            ExplicitTruncationReducerReduceOperationClosureWeakCollectionGet,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, WeakCollectionGetOp>,
            ExplicitTruncationReducerReduceOperationClosureWeakCollectionGet {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: V<WordWithBits<32>>,
        args_4: V<WordWithBits<32>>,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_word32_pair_binop_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = Word32PairBinopOp::inputs_rep(operation, &raw const (*this).inputs_rep_storage);
        let inputs = OperationT::<Word32PairBinopOp>::inputs_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceWord32PairBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<32>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, Word32PairBinopOp>::explode_ref_5::<
            ExplicitTruncationReducerReduceOperationClosureWord32PairBinop,
            IdentityMapper,
            OpIndex,
            IntegerSequence0_2<usize>,
            IntegerSequenceUsize,
            1,
            2,
            3,
            0,
            Word32PairBinopOpKind,
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, Word32PairBinopOp>,
            ExplicitTruncationReducerReduceOperationClosureWord32PairBinop {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        V<UntaggedUnionWord32>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_2::<
            N,
            WordBinopOpKind,
            WordBinopOp,
            { OperationT::<WordBinopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = WordBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<WordBinopOp>::inputs_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceWordBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<N>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, WordBinopOp>::explode_ref_4::<
            ExplicitTruncationReducerReduceOperationClosure_2<
                { Opcode::WordBinop as u8 },
                UniformReducerAdapterReduceWordBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                WordBinopOpKind,
                WordRepresentation,
            >,
            IdentityMapper,
            OpIndex,
            IntegerSequence0<usize>,
            IntegerSequence0<usize>,
            1,
            0,
            1,
            WordBinopOpKind,
            WordRepresentation,
            (),
        >(
            operation as *const FixedArityOperationT<2, WordBinopOp>,
            ExplicitTruncationReducerReduceOperationClosure_2::<
                { Opcode::WordBinop as u8 },
                UniformReducerAdapterReduceWordBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                WordBinopOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_deopt_on_overflow(
        this: *mut Self,
        args: V<UntaggedUnionWord32>,
        args_2: V<UntaggedUnionWord32>,
        args_3: V<EagerFrameState>,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_binop_deopt_on_overflow_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = WordBinopDeoptOnOverflowOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<WordBinopDeoptOnOverflowOp>::inputs_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation::<
                SimplifiedOptimizationReducerStackBottom,
            >::new(this as *mut SimplifiedOptimizationReducerStackBottom)
            .reduce_word(args, args_2, args_3, args_4, args_5, args_6, args_7)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, WordBinopDeoptOnOverflowOp>::explode_ref_7::<
            ExplicitTruncationReducerReduceOperationClosureWordBinopDeoptOnOverflow,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            IntegerSequence0_2<usize>,
            2,
            0,
            1,
            2,
            3,
        >(
            operation as *const FixedArityOperationT<3, WordBinopDeoptOnOverflowOp>,
            ExplicitTruncationReducerReduceOperationClosureWordBinopDeoptOnOverflow {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        V<UntaggedUnionWord32>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_representation::<
            N,
            WordUnaryOpKind,
            WordUnaryOp,
            { OperationT::<WordUnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = WordUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<WordUnaryOp>::inputs(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) =
                        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change::<
                            OpIndex,
                            RegisterRepresentation,
                            RegisterRepresentation,
                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                            AssemblerSimplifiedOptimizationReducer,
                            GraphEmitterSimplifiedOptimizationReducer,
                            (),
                            (),
                            (),
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >(
                            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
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
            return UniformReducerAdapterReduceWordUnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new(this as *mut SimplifiedOptimizationReducerStackBottom).reduce::<V<WordWithBits<N>>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, WordUnaryOp>::explode::<
            ExplicitTruncationReducerReduceOperationClosure<
                { Opcode::WordUnary as u8 },
                UniformReducerAdapterReduceWordUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<N>>,
                WordUnaryOpKind,
                WordRepresentation,
            >,
            *mut IdentityMapper,
            OpIndex,
            IntegerSequenceUsize,
            IntegerSequence0<usize>,
            IdentityMapper,
            0,
            1,
            WordUnaryOpKind,
            WordRepresentation,
        >(
            operation as *const FixedArityOperationT<1, WordUnaryOp>,
            ExplicitTruncationReducerReduceOperationClosure::<
                { Opcode::WordUnary as u8 },
                UniformReducerAdapterReduceWordUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
                V<WordWithBits<N>>,
                WordUnaryOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosure<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosureGraphEmitter<const OPCODE: u8, Continuation, Ts0, Ts1> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosure_3<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosure_4<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
    Ts2,
    Ts3,
    Ts4,
    Ts5,
    Ts6,
> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosureV<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
    Ts2,
    Ts3,
    Ts4,
    Ts5,
> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosure_2<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<const OPCODE: u8, Continuation, Ts0> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosureStackBottom<const OPCODE: u8, Continuation> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<Continuation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosureStore {
    pub this_: *mut ExplicitTruncationReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosureVV<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
    Ts2,
    Ts3,
    Ts4,
    Ts5,
    Ts6,
    Ts7,
    Ts8,
> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducerReduceOperationClosureAtomicWord32Pair {
    pub this_: *mut ExplicitTruncationReducer,
}

impl ExplicitTruncationReducerReduceOperationClosureUnreachable {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapterReduceUnreachableContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>()
    }
}

impl ExplicitTruncationReducerReduceOperationClosureCatchBlockBegin {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapterReduceCatchBlockBeginContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducerStackBottom,
        )
        .reduce::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>()
        .base
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadStackPointer {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapterReduceLoadStackPointerContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>()
    }
}

impl ExplicitTruncationReducerReduceOperationClosureDebugBreak {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapterReduceDebugBreakContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>()
    }
}

impl ExplicitTruncationReducerReduceOperationClosureMajorGCForCompilerTesting {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>()
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadRootRegister {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapterReduceLoadRootRegisterContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>()
    }
}

impl ExplicitTruncationReducerReduceOperationClosureGetContinuationPreservedEmbedderData {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>()
    }
}

impl ExplicitTruncationReducerReduceOperationClosureComment {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *const i8) -> OpIndex {
        UniformReducerAdapterReduceCommentContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureOsrValue {
    #[inline]
    pub unsafe fn call(this: *const Self, args: i32) -> OpIndex {
        UniformReducerAdapterReduceOsrValueContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStackSlot {
    #[inline]
    pub unsafe fn call_reduce_stack_slot_continuation(
        this: *const Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex {
        UniformReducerAdapterReduceStackSlotContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureParameter {
    #[inline]
    pub unsafe fn call_reduce_parameter_continuation(
        this: *const Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        UniformReducerAdapterReduceParameterContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureFrameState {
    #[inline]
    pub unsafe fn call_reduce_frame_state_continuation(
        this: *const Self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        UniformReducerAdapterReduceFrameStateContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosurePhi {
    #[inline]
    pub unsafe fn call_phi(this: *const Self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        UniformReducerAdapterReducePhiContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducerStackBottom,
        )
        .reduce_explicit_truncation_reducer(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureMakeTuple {
    #[inline]
    pub unsafe fn call(this: *const Self, args: Vector<OpIndex>) -> OpIndex {
        UniformReducerAdapterReduceMakeTupleContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureRuntimeAbort {
    #[inline]
    pub unsafe fn call(this: *const Self, args: AbortReason) -> OpIndex {
        UniformReducerAdapterReduceRuntimeAbortContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureMemoryBarrier {
    #[inline]
    pub unsafe fn call(this: *const Self, args: AtomicMemoryOrder) -> OpIndex {
        UniformReducerAdapterReduceMemoryBarrierContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureArgumentsLength {
    #[inline]
    pub unsafe fn call_arguments_length(this: *const Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        UniformReducerAdapterReduceArgumentsLengthContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureGoto {
    #[inline]
    pub unsafe fn call_goto(this: *const Self, args: *mut Block, args_2: bool) -> OpIndex {
        UniformReducerAdapterReduceGotoContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2).base
    }
}

impl<Ts1: Copy>
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstantOpKind,
        Ts1,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, args: ConstantOpKind, args_2: ConstantOpStorage) -> OpIndex {
        UniformReducerAdapterReduceConstantContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducerStackBottom,
        )
        .reduce::<ConstantOpStorage, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>>(
            args, args_2,
        )
    }
}

impl ExplicitTruncationReducerReduceOperationClosureFrameConstant {
    #[inline]
    pub unsafe fn call(this: *const Self, args: FrameConstantOpKind) -> OpIndex {
        UniformReducerAdapterReduceFrameConstantContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl<Ts0: Copy, Ts3: Copy>
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Comparison as u8 },
        UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        Ts0,
        Ts0,
        ComparisonOpKind,
        Ts3,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceComparisonContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, RegisterRepresentation, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoad {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, 0, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, { OperationT::<LoadOp>::OPCODE as u8 }, (), (), (), { OperationT::<LoadOp>::OPCODE as u8 }>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStore {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        UniformReducerAdapterReduceStoreContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }
}

impl ExplicitTruncationReducerReduceOperationClosurePendingLoopPhi {
    #[inline]
    pub unsafe fn call_pending_loop_phi(this: *const Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        UniformReducerAdapterReducePendingLoopPhiContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<ValueNumberingReducerSimplifiedOptimizationReducer, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTaggedBitcast {
    #[inline]
    pub unsafe fn call_tagged_bitcast_op_kind(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceTaggedBitcastContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureCheckTurboshaftTypeOf {
    #[inline]
    pub unsafe fn call_bool(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadTypedElement {
    #[inline]
    pub unsafe fn call_load_typed_element(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadTypedElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStoreTypedElement {
    #[inline]
    pub unsafe fn call_store_typed_element(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapterReduceStoreTypedElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureBigIntUnary {
    #[inline]
    pub unsafe fn call_bigint_unary(this: *const Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        UniformReducerAdapterReduceBigIntUnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureBigIntComparison {
    #[inline]
    pub unsafe fn call_reduce_bigint_comparison_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceBigIntComparisonContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureBigIntBinop {
    #[inline]
    pub unsafe fn call_bigint_binop_op_kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceBigIntBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureJSStackCheck {
    #[inline]
    pub unsafe fn call_reduce_js_stack_check_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceJSStackCheckContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureRttCanon {
    #[inline]
    pub unsafe fn call_rtt_canon(this: *const Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        UniformReducerAdapterReduceRttCanonContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTransitionElementsKind {
    #[inline]
    pub unsafe fn call_transition_elements_kind(
        this: *const Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        UniformReducerAdapterReduceTransitionElementsKindContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureCompareMaps {
    #[inline]
    pub unsafe fn call_reduce_compare_maps_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        UniformReducerAdapterReduceCompareMapsContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTransitionElementsKindOrCheckMap {
    #[inline]
    pub unsafe fn call_elements_transition_with_multiple_sources(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureCheckHomomorphic {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckHomomorphicContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureCheckMaps {
    #[inline]
    pub unsafe fn call_check_maps(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckMapsContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadTrustedPointer {
    #[inline]
    pub unsafe fn call_load_trusted_pointer(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadTrustedPointerContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureDoubleArrayMinMax {
    #[inline]
    pub unsafe fn call_double_array_min_max(
        this: *const Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceDoubleArrayMinMaxContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTransitionAndStoreArrayElement {
    #[inline]
    pub unsafe fn call_transition_and_store_array_element(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringLocaleCompareIntl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringLocaleCompareIntlContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadDictionaryField {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadDictionaryFieldContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, 0, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTypedArrayLength {
    #[inline]
    pub unsafe fn call_typed_array_length(this: *const Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        UniformReducerAdapterReduceTypedArrayLengthContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureWeakCollectionGet {
    #[inline]
    pub unsafe fn call_weak_collection_get(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceWeakCollectionGetContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSetContinuationPreservedEmbedderData {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureRetain {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceRetainContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureConvert {
    #[inline]
    pub unsafe fn call_reduce_convert_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducerStackBottom,
        )
        .reduce_op_index(args, args_2, args_3)
        .base
    }
}

impl ExplicitTruncationReducerReduceOperationClosureObjectIsNumericValue {
    #[inline]
    pub unsafe fn call_reduce_object_is_numeric_value_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceObjectIsNumericValueContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureObjectIs {
    #[inline]
    pub unsafe fn call_reduce_object_is_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        UniformReducerAdapterReduceObjectIsContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducerStackBottom,
        )
        .reduce_op_index(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureFindOrderedHashEntry {
    #[inline]
    pub unsafe fn call_reduce_find_ordered_hash_entry_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceFindOrderedHashEntryContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureEnsureWritableFastElements {
    #[inline]
    pub unsafe fn call_ensure_writable_fast_elements(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceEnsureWritableFastElementsContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSameValue {
    #[inline]
    pub unsafe fn call_reduce_same_value_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        UniformReducerAdapterReduceSameValueContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureCheckEqualsInternalizedString {
    #[inline]
    pub unsafe fn call_reduce_check_equals_internalized_string_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureMaybeGrowFastElements {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceMaybeGrowFastElementsContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureCheckedClosure {
    #[inline]
    pub unsafe fn call_reduce_checked_closure_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        UniformReducerAdapterReduceCheckedClosureContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt {
    #[inline]
    pub unsafe fn call_convert_js_primitive_to_untagged_or_deopt(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadFieldByIndex {
    #[inline]
    pub unsafe fn call_load_field_by_index(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceLoadFieldByIndexContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadStackArgument {
    #[inline]
    pub unsafe fn call_load_stack_argument(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceLoadStackArgumentContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStoreDataViewElement {
    #[inline]
    pub unsafe fn call_store_data_view_element(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapterReduceStoreDataViewElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadDataViewElement {
    #[inline]
    pub unsafe fn call_load_data_view_element(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapterReduceLoadDataViewElementContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureNewArgumentsElements {
    #[inline]
    pub unsafe fn call_reduce_new_arguments_elements_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        UniformReducerAdapterReduceNewArgumentsElementsContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringConcat {
    #[inline]
    pub unsafe fn call_reduce_string_concat_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringConcatContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureAbortCSADcheck {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceAbortCSADcheckContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringLength {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceStringLengthContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringOrOddballStrictEqual {
    #[inline]
    pub unsafe fn call_string_or_oddball_strict_equal(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringComparison {
    #[inline]
    pub unsafe fn call_reduce_string_comparison_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringComparisonContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringIndexOf {
    #[inline]
    pub unsafe fn call_reduce_string_index_of_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringIndexOfContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringToCaseIntl {
    #[inline]
    pub unsafe fn call_string_to_case_intl(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringToCaseIntlContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringSubstring {
    #[inline]
    pub unsafe fn call_reduce_string_substring_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringSubstringContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringFromCodePointAt {
    #[inline]
    pub unsafe fn call_string_from_code_point_at(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceStringFromCodePointAtContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStringAt {
    #[inline]
    pub unsafe fn call_reduce_string_at_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceStringAtContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntagged {
    #[inline]
    pub unsafe fn call_reduce_convert_js_primitive_to_untagged_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToUntagged {
    #[inline]
    pub unsafe fn call_reduce_truncate_js_primitive_to_untagged_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce_op_index(args, args_2, args_3).base
    }
}

impl ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToObject {
    #[inline]
    pub unsafe fn call_convert_receiver_mode(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt {
    #[inline]
    pub unsafe fn call_feedback_source(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<
            SimplifiedOptimizationReducerStackBottom,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom)
        .reduce_op_index(args, args_2, args_3, args_4)
        .base
    }
}

impl ExplicitTruncationReducerReduceOperationClosureProjection {
    #[inline]
    pub unsafe fn call_reduce_projection_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceProjectionContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSimd128Splat {
    #[inline]
    pub unsafe fn call_simd128_splat(this: *const Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        UniformReducerAdapterReduceSimd128SplatContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureAtomicRMW {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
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
        UniformReducerAdapterReduceAtomicRMWContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, 0, { OperationT::<AtomicRMWOp>::OPCODE as u8 }, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), (), { OperationT::<AtomicRMWOp>::OPCODE as u8 }>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureDeoptimize {
    #[inline]
    pub unsafe fn call_deoptimize(this: *const Self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex {
        UniformReducerAdapterReduceDeoptimizeContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosurePrepareForLoop {
    #[inline]
    pub unsafe fn call_prepare_for_loop(this: *const Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        UniformReducerAdapterReducePrepareForLoopContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl<T: Copy, Ts3: Copy, Ts4: Copy>
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<T>,
        ChangeOpKind,
        ChangeOpAssumption,
        Ts3,
        Ts4,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceChangeContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, RegisterRepresentation, RegisterRepresentation, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::FloatUnary as u8 },
        UniformReducerAdapterReduceFloatUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<N>>,
        FloatUnaryOpKind,
        FloatRepresentation,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceFloatUnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl<const N: usize>
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::FloatBinop as u8 },
        UniformReducerAdapterReduceFloatBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<N>>,
        V<FloatWithBits<N>>,
        FloatBinopOpKind,
        FloatRepresentation,
    >
{
    #[inline]
    pub unsafe fn call_float_representation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceFloatBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureFloat64SameValue {
    #[inline]
    pub unsafe fn call_float64_same_value(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceFloat64SameValueContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureFastApiCall {
    #[inline]
    pub unsafe fn call_fast_api_call(
        this: *const Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        UniformReducerAdapterReduceFastApiCallContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, Vector<OpIndex>, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureFloatIs {
    #[inline]
    pub unsafe fn call_reduce_float_is_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceFloatIsContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTryChange {
    #[inline]
    pub unsafe fn call_word_representation_float_representation(
        this: *const Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceTryChangeContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureConvertUntaggedToJSPrimitive {
    #[inline]
    pub unsafe fn call_convert_untagged_to_js_primitive(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureChangeOrDeopt {
    #[inline]
    pub unsafe fn call_change_or_deopt(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceChangeOrDeoptContinuation::<SimplifiedOptimizationReducerStackBottom>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducerStackBottom,
        )
        .reduce_op_index(args, args_2, args_3, args_4, args_5)
        .base
    }
}

impl ExplicitTruncationReducerReduceOperationClosureConvertWordToSmiOrDeopt {
    #[inline]
    pub unsafe fn call_convert_word_to_smi_or_deopt(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureWordBinopDeoptOnOverflow {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7).base
    }
}

impl<T: Copy>
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Shift as u8 },
        UniformReducerAdapterReduceShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<T>,
        V<WordWithBits<32>>,
        ShiftOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call_word_representation_shift_op_kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceShiftContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTailCall {
    #[inline]
    pub unsafe fn call_reduce_tail_call_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        UniformReducerAdapterReduceTailCallContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureCall {
    #[inline]
    pub unsafe fn call_call(
        this: *const Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        UniformReducerAdapterReduceCallContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<Vector<OpIndex>, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSimd128ExtractLane {
    #[inline]
    pub unsafe fn call_reduce_simd128_extract_lane_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128ExtractLaneContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSimd128Test {
    #[inline]
    pub unsafe fn call_simd128_test(this: *const Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        UniformReducerAdapterReduceSimd128TestContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSimd128Unary {
    #[inline]
    pub unsafe fn call_simd128_unary(this: *const Self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        UniformReducerAdapterReduceSimd128UnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSimd128ReplaceLane {
    #[inline]
    pub unsafe fn call_u8(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128ReplaceLaneContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSimd128Binop {
    #[inline]
    pub unsafe fn call_reduce_simd128_binop_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128BinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSimd128Ternary {
    #[inline]
    pub unsafe fn call_simd128_ternary_op_kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128TernaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSimd128Shift {
    #[inline]
    pub unsafe fn call_reduce_simd128_shift_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceSimd128ShiftContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStaticAssert {
    #[inline]
    pub unsafe fn call_static_assert(this: *const Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        UniformReducerAdapterReduceStaticAssertContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureReturn {
    #[inline]
    pub unsafe fn call_return(this: *const Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        UniformReducerAdapterReduceReturnContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), ()>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSwitch {
    #[inline]
    pub unsafe fn call_branch_hint(
        this: *const Self,
        args: OpIndex,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        UniformReducerAdapterReduceSwitchContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadExternalPointer {
    #[inline]
    pub unsafe fn call_load_external_pointer(this: *const Self, args: OpIndex, args_2: TagRange) -> OpIndex {
        UniformReducerAdapterReduceLoadExternalPointerContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, TagRange, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureBranch {
    #[inline]
    pub unsafe fn call_branch_hint(
        this: *const Self,
        args: OpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        UniformReducerAdapterReduceBranchContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, ValueNumberingReducerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureTrapIf {
    #[inline]
    pub unsafe fn call_trap_id(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        UniformReducerAdapterReduceTrapIfContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4)
    }
}

impl<const N: usize>
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::OverflowCheckedUnary as u8 },
        UniformReducerAdapterReduceOverflowCheckedUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<N>>,
        OverflowCheckedUnaryOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call_overflow_checked_unary_op_kind(
        this: *const Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceOverflowCheckedUnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureNewConsString {
    #[inline]
    pub unsafe fn call_reduce_new_cons_string_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapterReduceNewConsStringContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy>
    ExplicitTruncationReducerReduceOperationClosureV<
        { Opcode::Select as u8 },
        UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<T>,
        V<U>,
        RegisterRepresentation,
        BranchHint,
        SelectOpImplementation,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        UniformReducerAdapterReduceSelectContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, 0, 0, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureDeoptimizeIf {
    #[inline]
    pub unsafe fn call_deoptimize_parameters(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        UniformReducerAdapterReduceDeoptimizeIfContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), ()>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureBitcastWord32PairToFloat64 {
    #[inline]
    pub unsafe fn call_bitcast_word32_pair_to_float64(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl<const N: usize>
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::OverflowCheckedBinop as u8 },
        UniformReducerAdapterReduceOverflowCheckedBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        OverflowCheckedBinopOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call_word_representation_overflow_checked_binop_op_kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceOverflowCheckedBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureWord32PairBinop {
    #[inline]
    pub unsafe fn call_word32_pair_binop(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        UniformReducerAdapterReduceWord32PairBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::WordBinop as u8 },
        UniformReducerAdapterReduceWordBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        WordBinopOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call_word_representation_word_binop_op_kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceWordBinopContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl<const N: usize>
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::WordUnary as u8 },
        UniformReducerAdapterReduceWordUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<N>>,
        WordUnaryOpKind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn call_word_unary_op_kind(
        this: *const Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapterReduceWordUnaryContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureSetStackPointer {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceSetStackPointerContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureLoadMessage {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceLoadMessageContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), GraphEmitterSimplifiedOptimizationReducer, (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureAllocate {
    #[inline]
    pub unsafe fn call_reduce_allocate_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        UniformReducerAdapterReduceAllocateContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStackPointerGreaterThan {
    #[inline]
    pub unsafe fn call_stack_pointer_greater_than(this: *const Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        UniformReducerAdapterReduceStackPointerGreaterThanContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureNewArray {
    #[inline]
    pub unsafe fn call_reduce_new_array_continuation(
        this: *const Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        UniformReducerAdapterReduceNewArrayContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureAtomicWord32Pair {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        UniformReducerAdapterReduceAtomicWord32PairContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, 0, ReducerBase<GraphEmitterSimplifiedOptimizationReducer>, (), (), (), 0>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl ExplicitTruncationReducerReduceOperationClosureStoreMessage {
    #[inline]
    pub unsafe fn call_store_message(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapterReduceStoreMessageContinuation::<SimplifiedOptimizationReducerStackBottom>::new((*this).this_ as *mut SimplifiedOptimizationReducerStackBottom).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(args, args_2)
    }
}

pub trait ReduceOperation<Continuation>: Sized {
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex;
}

impl
    ReduceOperation_79<
        V<String>,
        UniformReducerAdapterReduceAbortCSADcheckContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<String>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_abort_csa_dcheck(this, args)
    }
}

impl
    ReduceOperation_12<
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceAllocateContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_allocate(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_13<
        UniformReducerAdapterReduceArgumentsLengthContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_arguments_length(this, args, args_2)
    }
}

impl
    ReduceOperation_80<
        V<Any>,
        V<WordWithBits<64>>,
        OpIndex,
        UniformReducerAdapterReduceAtomicRMWContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        0,
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Any>,
        args_2: V<WordWithBits<64>>,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_atomic_rmw(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    ReduceOperation_81<
        V<WordWithBits<64>>,
        OptionalV<WordWithBits<64>>,
        OptionalV<WordWithBits<32>>,
        UniformReducerAdapterReduceAtomicWord32PairContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        0,
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: OptionalV<WordWithBits<64>>,
        args_3: OptionalV<WordWithBits<32>>,
        args_4: OptionalV<WordWithBits<32>>,
        args_5: OptionalV<WordWithBits<32>>,
        args_6: OptionalV<WordWithBits<32>>,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_atomic_word32_pair(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl
    ReduceOperation_14<
        V<BigInt>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceBigIntBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: V<EagerFrameState>,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_bigint_binop(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_15<
        V<BigInt>,
        UniformReducerAdapterReduceBigIntComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_bigint_comparison(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_16<
        V<BigInt>,
        UniformReducerAdapterReduceBigIntUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<BigInt>, args_2: BigIntUnaryOpKind) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_bigint_unary(this, args, args_2)
    }
}

impl
    ReduceOperation_82<
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<32>>, args_2: V<WordWithBits<32>>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_bitcast_word32_pair_to_float64(this, args, args_2)
    }
}

impl
    ReduceOperation_3<
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceBranchContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_branch(this, args, args_2, args_3, args_4)
    }
}

impl
    assembler::ReduceOperation<
        ConstVector<OpIndex>,
        UniformReducerAdapterReduceCallContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_call(this, args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperation<UniformReducerAdapterReduceCatchBlockBeginContinuation<SimplifiedOptimizationReducerStackBottom>>
    for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_catch_block_begin(this)
    }
}

impl<T: Copy, Ts3: Copy, Ts4: Copy>
    ReduceOperation_17<
        V<T>,
        Ts3,
        Ts4,
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperation_2<T, Ts3, Ts4, V<T>>,
    Graph: Add_3<ChangeOpKind, ChangeOpAssumption, Ts3, Ts4, ChangeOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<T>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Ts3,
        args_5: Ts4,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation::<T, Ts3, Ts4>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_18<
        VUntagged,
        V<EagerFrameState>,
        UniformReducerAdapterReduceChangeOrDeoptContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: VUntagged,
        args_2: V<EagerFrameState>,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_change_or_deopt(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_83<
        V<Object>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<EagerFrameState>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_check_equals_internalized_string(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_19<
        V<HeapObject>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceCheckHomomorphicContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<EagerFrameState>,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_check_homomorphic(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl
    ReduceOperation_20<
        V<HeapObject>,
        V<EagerFrameState>,
        OptionalV<Map>,
        UniformReducerAdapterReduceCheckMapsContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<EagerFrameState>,
        args_3: OptionalV<Map>,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_check_maps(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceOperation_128<
        UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_check_turboshaft_type_of(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_84<
        V<Object>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceCheckedClosureContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: V<EagerFrameState>,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_checked_closure(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_85<
        UniformReducerAdapterReduceCommentContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: *const i8) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_comment(this, args)
    }
}

impl
    ReduceOperation_86<
        V<HeapObject>,
        OptionalV<Map>,
        UniformReducerAdapterReduceCompareMapsContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: OptionalV<Map>,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_compare_maps(this, args, args_2, args_3)
    }
}

impl<Ts0: Copy, Ts3: Copy>
    ReduceOperation_119<
        Ts0,
        Ts3,
        UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperation_4<Ts0, Ts3>,
    GraphEmitterSimplifiedOptimizationReducer: ReduceComparison<Ts0, Ts3, (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Ts0,
        args_2: Ts0,
        args_3: ComparisonOpKind,
        args_4: Ts3,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_comparison::<Ts0, Ts3>(this, args, args_2, args_3, args_4)
    }
}

impl<Ts1: Copy>
    ReduceOperation_188<
        Ts1,
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperation<Ts1>,
    Graph: Add<ConstantOpKind, Ts1, ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ConstantOpKind, args_2: Ts1) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_constant::<Ts1>(this, args, args_2)
    }
}

impl
    ReduceOperation_87<
        V<Object>,
        UniformReducerAdapterReduceConvertContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_convert(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_88<
        V<UnionHeapNumberBigInt_2>,
        V<Context>,
        V<JSGlobalProxy>,
        UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UnionHeapNumberBigInt_2>,
        args_2: V<Context>,
        args_3: V<JSGlobalProxy>,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_convert_js_primitive_to_object(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_21<
        V<UnionHeapNumberBigInt_2>,
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UnionHeapNumberBigInt_2>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_convert_js_primitive_to_untagged(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_22<
        V<Object>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: V<EagerFrameState>,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_convert_js_primitive_to_untagged_or_deopt(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_23<
        VUntagged,
        UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: VUntagged,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_convert_untagged_to_js_primitive(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    ReduceOperation_24<
        V<UntaggedUnionWord32>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UntaggedUnionWord32>,
        args_2: V<EagerFrameState>,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_convert_word_to_smi_or_deopt(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    ReduceOperation_25<
        UniformReducerAdapterReduceDebugBreakContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_debug_break(this)
    }
}

impl
    ReduceOperation_26<
        V<EagerFrameState>,
        UniformReducerAdapterReduceDeoptimizeContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<EagerFrameState>,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_deoptimize(this, args, args_2)
    }
}

impl
    ReduceOperation_27<
        V<WordWithBits<32>>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceDeoptimizeIfContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<EagerFrameState>,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_deoptimize_if(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_89<
        V<JSArray>,
        UniformReducerAdapterReduceDoubleArrayMinMaxContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<JSArray>, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_double_array_min_max(this, args, args_2)
    }
}

impl
    ReduceOperation_28<
        V<Object>,
        UniformReducerAdapterReduceEnsureWritableFastElementsContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Object>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_ensure_writable_fast_elements(this, args, args_2)
    }
}

impl
    ReduceOperation_10<
        V<Object>,
        ConstVector<OpIndex>,
        UniformReducerAdapterReduceFastApiCallContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: ConstVector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_fast_api_call(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceOperation_29<
        V<Object>,
        UniformReducerAdapterReduceFindOrderedHashEntryContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_find_ordered_hash_entry(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_30<
        V<FloatWithBits<64>>,
        UniformReducerAdapterReduceFloat64SameValueContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<FloatWithBits<64>>, args_2: V<FloatWithBits<64>>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_float64_same_value(this, args, args_2)
    }
}

impl<const N: usize>
    ReduceOperation_120<
        V<FloatWithBits<N>>,
        UniformReducerAdapterReduceFloatBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
where
    V<UntaggedUnionFloat32>: New<V<FloatWithBits<N>>, FloatWithBits<N>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: V<FloatWithBits<N>>,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_float_binop::<N>(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_31<
        V<UntaggedUnionFloat32>,
        UniformReducerAdapterReduceFloatIsContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UntaggedUnionFloat32>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_float_is(this, args, args_2, args_3)
    }
}

impl<const N: usize>
    ReduceOperation_32<
        V<FloatWithBits<N>>,
        UniformReducerAdapterReduceFloatUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
where
    V<UntaggedUnionFloat32>: New<V<FloatWithBits<N>>, FloatWithBits<N>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_float_unary::<N>(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_90<
        UniformReducerAdapterReduceFrameConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_frame_constant(this, args)
    }
}

impl
    ReduceOperation_33<
        ConstVector<OpIndex>,
        UniformReducerAdapterReduceFrameStateContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_frame_state(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_36<
        UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_get_continuation_preserved_embedder_data(this)
    }
}

impl ReduceOperation_2<UniformReducerAdapterReduceGotoContinuation<SimplifiedOptimizationReducerStackBottom>, ()>
    for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_goto(this, args, args_2)
    }
}

impl
    ReduceOperation_37<
        V<Context>,
        OptionalV<LazyFrameState>,
        UniformReducerAdapterReduceJSStackCheckContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Context>,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_js_stack_check(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_38<
        UniformReducerAdapterReduceLoadContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        0,
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ReduceOperation_39<
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceLoadDataViewElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: V<WordWithBits<64>>,
        args_3: V<WordWithBits<64>>,
        args_4: V<WordWithBits<32>>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_data_view_element(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_4<
        V<JSReceiver>,
        V<Object>,
        V<Context>,
        V<LazyFrameState>,
        UniformReducerAdapterReduceLoadDictionaryFieldContinuation<SimplifiedOptimizationReducerStackBottom>,
        0,
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<JSReceiver>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: V<LazyFrameState>,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_dictionary_field(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    ReduceOperation_40<
        V<WordWithBits<32>>,
        ExternalPointerTag,
        UniformReducerAdapterReduceLoadExternalPointerContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<32>>, args_2: ExternalPointerTag) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_external_pointer(this, args, args_2)
    }
}

impl
    ReduceOperation_41<
        V<Object>,
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceLoadFieldByIndexContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Object>, args_2: V<WordWithBits<32>>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_field_by_index(this, args, args_2)
    }
}

impl
    ReduceOperation_42<
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceLoadMessageContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<64>>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_message(this, args)
    }
}

impl
    ReduceOperation_43<
        UniformReducerAdapterReduceLoadRootRegisterContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_root_register(this)
    }
}

impl
    ReduceOperation_91<
        V<Object>,
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceLoadStackArgumentContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Object>, args_2: V<WordWithBits<64>>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_stack_argument(this, args, args_2)
    }
}

impl
    ReduceOperation_92<
        UniformReducerAdapterReduceLoadStackPointerContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_stack_pointer(this)
    }
}

impl
    ReduceOperation_93<
        V<HeapObject>,
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceLoadTrustedPointerContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<WordWithBits<64>>,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_trusted_pointer(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_44<
        V<Object>,
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceLoadTypedElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<WordWithBits<64>>,
        args_4: V<WordWithBits<64>>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_load_typed_element(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_5<
        UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_major_gc_for_compiler_testing(this)
    }
}

impl
    ReduceOperation_45<
        ConstVector<V<Any>>,
        UniformReducerAdapterReduceMakeTupleContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_make_tuple(this, args)
    }
}

impl
    ReduceOperation_46<
        V<Object>,
        V<WordWithBits<32>>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceMaybeGrowFastElementsContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<WordWithBits<32>>,
        args_4: V<WordWithBits<32>>,
        args_5: V<EagerFrameState>,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_maybe_grow_fast_elements(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl
    ReduceOperation_94<
        UniformReducerAdapterReduceMemoryBarrierContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_memory_barrier(this, args)
    }
}

impl
    ReduceOperation_47<
        V<Smi>,
        UniformReducerAdapterReduceNewArgumentsElementsContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Smi>, args_2: CreateArgumentsType, args_3: i32) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_new_arguments_elements(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_48<
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceNewArrayContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_new_array(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_49<
        V<WordWithBits<32>>,
        V<String>,
        UniformReducerAdapterReduceNewConsStringContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<String>,
        args_3: V<String>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_new_cons_string(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_50<
        V<Object>,
        UniformReducerAdapterReduceObjectIsContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_object_is(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_95<
        V<Object>,
        UniformReducerAdapterReduceObjectIsNumericValueContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_object_is_numeric_value(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_51<
        UniformReducerAdapterReduceOsrValueContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: i32) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_osr_value(this, args)
    }
}

impl<const N: usize>
    ReduceOperation_121<
        V<WordWithBits<N>>,
        UniformReducerAdapterReduceOverflowCheckedBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
where
    V<UntaggedUnionWord32>: New<V<WordWithBits<N>>, WordWithBits<N>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_overflow_checked_binop::<N>(this, args, args_2, args_3, args_4)
    }
}

impl<const N: usize>
    ReduceOperation_96<
        V<WordWithBits<N>>,
        UniformReducerAdapterReduceOverflowCheckedUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
where
    V<UntaggedUnionWord32>: New<V<WordWithBits<N>>, WordWithBits<N>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_overflow_checked_unary::<N>(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_122<
        UniformReducerAdapterReduceParameterContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_parameter(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_123<
        UniformReducerAdapterReducePendingLoopPhiContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_pending_loop_phi(this, args, args_2)
    }
}

impl ReduceOperation_52<UniformReducerAdapterReducePhiContinuation<SimplifiedOptimizationReducerStackBottom>, (), ()>
    for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_phi(this, args, args_2)
    }
}

impl
    ReduceOperation_97<
        V<EagerFrameState>,
        UniformReducerAdapterReducePrepareForLoopContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<EagerFrameState>, args_2: FeedbackSource) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_prepare_for_loop(this, args, args_2)
    }
}

impl
    ReduceOperation_125<
        V<Any>,
        UniformReducerAdapterReduceProjectionContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_projection(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_53<
        V<Object>,
        UniformReducerAdapterReduceRetainContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Object>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_retain(this, args)
    }
}

impl
    ReduceOperation_54<
        V<WordWithBits<32>>,
        ConstVector<OpIndex>,
        UniformReducerAdapterReduceReturnContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<32>>, args_2: ConstVector<OpIndex>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_return(this, args, args_2)
    }
}

impl
    ReduceOperation_187<
        V<FixedArray>,
        UniformReducerAdapterReduceRttCanonContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_rtt_canon(this, args, args_2)
    }
}

impl
    ReduceOperation_55<
        UniformReducerAdapterReduceRuntimeAbortContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: AbortReason) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_runtime_abort(this, args)
    }
}

impl
    ReduceOperation_98<
        V<Object>,
        UniformReducerAdapterReduceSameValueContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_same_value(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy>
    ReduceOperation_6<
        V<WordWithBits<32>>,
        V<T>,
        V<U>,
        UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        0,
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperation_3<T, U, V<T>, V<U>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<T>,
        args_3: V<U>,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_select::<T, U>(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ReduceOperation_56<
        V<Object>,
        UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Object>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_set_continuation_preserved_embedder_data(this, args)
    }
}

impl
    ReduceOperation_99<
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceSetStackPointerContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<64>>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_set_stack_pointer(this, args)
    }
}

impl<T: Copy>
    ReduceOperation_57<
        V<T>,
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperation_5<T, V<T>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<T>,
        args_2: V<WordWithBits<32>>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_shift::<T>(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_100<
        V<WordWithBits<128>>,
        UniformReducerAdapterReduceSimd128BinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<128>>,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_simd128_binop(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_101<
        V<WordWithBits<128>>,
        UniformReducerAdapterReduceSimd128ExtractLaneContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_simd128_extract_lane(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_102<
        V<WordWithBits<128>>,
        V<Any>,
        UniformReducerAdapterReduceSimd128ReplaceLaneContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<Any>,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_simd128_replace_lane(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_103<
        V<WordWithBits<128>>,
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceSimd128ShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<32>>,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_simd128_shift(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_104<
        V<Any>,
        UniformReducerAdapterReduceSimd128SplatContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_simd128_splat(this, args, args_2)
    }
}

impl
    ReduceOperation_105<
        V<WordWithBits<128>>,
        UniformReducerAdapterReduceSimd128TernaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<128>>,
        args_3: V<WordWithBits<128>>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_simd128_ternary(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_106<
        V<WordWithBits<128>>,
        UniformReducerAdapterReduceSimd128TestContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<128>>, args_2: Simd128TestOpKind) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_simd128_test(this, args, args_2)
    }
}

impl
    ReduceOperation_107<
        V<WordWithBits<128>>,
        UniformReducerAdapterReduceSimd128UnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<128>>, args_2: Simd128UnaryOpKind) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_simd128_unary(this, args, args_2)
    }
}

impl
    ReduceOperation_108<
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceStackPointerGreaterThanContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<64>>, args_2: StackCheckKind) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_stack_pointer_greater_than(this, args, args_2)
    }
}

impl
    ReduceOperation_109<
        UniformReducerAdapterReduceStackSlotContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_stack_slot(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_7<
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceStaticAssertContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<32>>, args_2: *const i8) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_static_assert(this, args, args_2)
    }
}

impl
    ReduceOperation_58<
        UniformReducerAdapterReduceStoreContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_store(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

impl
    ReduceOperation_59<
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceStoreDataViewElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Object>,
        args_2: V<WordWithBits<64>>,
        args_3: V<WordWithBits<64>>,
        args_4: OpIndex,
        args_5: V<WordWithBits<32>>,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_store_data_view_element(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_60<
        V<WordWithBits<64>>,
        V<Object>,
        UniformReducerAdapterReduceStoreMessageContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<WordWithBits<64>>, args_2: V<Object>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_store_message(this, args, args_2)
    }
}

impl
    ReduceOperation_61<
        V<Object>,
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceStoreTypedElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<WordWithBits<64>>,
        args_4: V<WordWithBits<64>>,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_store_typed_element(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_62<
        V<String>,
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceStringAtContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<String>,
        args_2: V<WordWithBits<64>>,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_at(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_63<
        V<String>,
        UniformReducerAdapterReduceStringComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<String>,
        args_2: V<String>,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_comparison(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_64<
        V<Smi>,
        V<String>,
        UniformReducerAdapterReduceStringConcatContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<Smi>, args_2: V<String>, args_3: V<String>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_concat(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_110<
        V<String>,
        V<WordWithBits<64>>,
        UniformReducerAdapterReduceStringFromCodePointAtContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<String>, args_2: V<WordWithBits<64>>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_from_code_point_at(this, args, args_2)
    }
}

impl
    ReduceOperation_65<
        V<String>,
        V<Smi>,
        UniformReducerAdapterReduceStringIndexOfContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<String>, args_2: V<String>, args_3: V<Smi>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_index_of(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_66<
        V<String>,
        UniformReducerAdapterReduceStringLengthContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<String>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_length(this, args)
    }
}

impl
    ReduceOperation_8<
        V<JSFunction>,
        V<Object>,
        VStringUndefined,
        V<LazyFrameState>,
        V<Context>,
        UniformReducerAdapterReduceStringLocaleCompareIntlContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<JSFunction>,
        args_2: V<Object>,
        args_3: V<Object>,
        args_4: VStringUndefined,
        args_5: V<LazyFrameState>,
        args_6: V<Context>,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_locale_compare_intl(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl
    ReduceOperation_67<
        V<String>,
        UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<String>, args_2: V<String>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_or_oddball_strict_equal(this, args, args_2)
    }
}

impl
    ReduceOperation_68<
        V<String>,
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceStringSubstringContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<String>,
        args_2: V<WordWithBits<32>>,
        args_3: V<WordWithBits<32>>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_substring(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_11<
        V<String>,
        V<LazyFrameState>,
        V<Context>,
        UniformReducerAdapterReduceStringToCaseIntlContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<String>,
        args_2: V<LazyFrameState>,
        args_3: V<Context>,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_string_to_case_intl(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ReduceOperation_9<
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceSwitchContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_switch(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_69<
        OpIndex,
        UniformReducerAdapterReduceTaggedBitcastContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_tagged_bitcast(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_111<
        V<UntaggedUnionWord64>,
        ConstVector<OpIndex>,
        UniformReducerAdapterReduceTailCallContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_tail_call(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_71<
        V<JSArray>,
        V<WordWithBits<64>>,
        V<Any>,
        UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<JSArray>,
        args_2: V<WordWithBits<64>>,
        args_3: V<Any>,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_transition_and_store_array_element(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_112<
        V<HeapObject>,
        UniformReducerAdapterReduceTransitionElementsKindContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: ElementsTransition) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_transition_elements_kind(this, args, args_2)
    }
}

impl
    ReduceOperation_72<
        V<HeapObject>,
        V<Map>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<Map>,
        args_3: V<EagerFrameState>,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_transition_elements_kind_or_check_map(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl
    ReduceOperation_113<
        V<WordWithBits<32>>,
        OptionalV<EagerFrameState>,
        UniformReducerAdapterReduceTrapIfContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: OptionalV<EagerFrameState>,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_trap_if(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_73<
        V<UnionHeapNumberBigInt_2>,
        UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UnionHeapNumberBigInt_2>,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_truncate_js_primitive_to_untagged(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_74<
        V<UnionHeapNumberBigInt_2>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UnionHeapNumberBigInt_2>,
        args_2: V<EagerFrameState>,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_truncate_js_primitive_to_word32_or_deopt(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl
    ReduceOperation_114<
        V<UntaggedUnionFloat32>,
        UniformReducerAdapterReduceTryChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UntaggedUnionFloat32>,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_try_change(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_115<
        V<JSTypedArray>,
        UniformReducerAdapterReduceTypedArrayLengthContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<JSTypedArray>, args_2: ElementsKind) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_typed_array_length(this, args, args_2)
    }
}

impl
    ReduceOperation_75<
        UniformReducerAdapterReduceUnreachableContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_unreachable(this)
    }
}

impl
    ReduceOperation_76<
        V<JSWeakCollection>,
        V<Object>,
        UniformReducerAdapterReduceWeakCollectionGetContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: V<JSWeakCollection>, args_2: V<Object>) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_weak_collection_get(this, args, args_2)
    }
}

impl
    ReduceOperation_116<
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceWord32PairBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: V<WordWithBits<32>>,
        args_4: V<WordWithBits<32>>,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_word32_pair_binop(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceOperation_127<
        V<WordWithBits<N>>,
        UniformReducerAdapterReduceWordBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
    > for ExplicitTruncationReducer
where
    V<UntaggedUnionWord32>: New<V<WordWithBits<N>>, WordWithBits<N>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_word_binop::<N>(this, args, args_2, args_3, args_4)
    }
}

impl
    ReduceOperation_77<
        V<UntaggedUnionWord32>,
        V<EagerFrameState>,
        UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UntaggedUnionWord32>,
        args_2: V<UntaggedUnionWord32>,
        args_3: V<EagerFrameState>,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_word_binop_deopt_on_overflow(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<const N: usize>
    ReduceOperation_78<
        V<WordWithBits<N>>,
        UniformReducerAdapterReduceWordUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
where
    V<UntaggedUnionWord32>: New<V<WordWithBits<N>>, WordWithBits<N>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_word_unary::<N>(this, args, args_2, args_3)
    }
}

pub type ExplicitTruncationReducerReduceOperationClosureOverflowCheckedUnaryWord32 =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::OverflowCheckedUnary as u8 },
        UniformReducerAdapterReduceOverflowCheckedUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        OverflowCheckedUnaryOpKind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoadFieldByIndex =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::LoadFieldByIndex as u8 },
        UniformReducerAdapterReduceLoadFieldByIndexContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        V<WordWithBits<32>>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureCompareMaps = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::CompareMaps as u8 },
    UniformReducerAdapterReduceCompareMapsContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<HeapObject>,
    OptionalV<Map>,
    ZoneCompactSet<MapRef>,
>;

pub type ExplicitTruncationReducerReduceOperationClosureFloatUnaryFloat32 =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::FloatUnary as u8 },
        UniformReducerAdapterReduceFloatUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<32>>,
        FloatUnaryOpKind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureCall = ExplicitTruncationReducerReduceOperationClosure_3<
    { Opcode::Call as u8 },
    UniformReducerAdapterReduceCallContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<UntaggedUnionWord64>,
    OptionalV<LazyFrameState>,
    ConstVector<OpIndex>,
    *const TSCallDescriptor,
    OpEffects,
>;

pub type ExplicitTruncationReducerReduceOperationClosureDeoptimize =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Deoptimize as u8 },
        UniformReducerAdapterReduceDeoptimizeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<EagerFrameState>,
        *const DeoptimizeParameters,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureBigIntUnary =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::BigIntUnary as u8 },
        UniformReducerAdapterReduceBigIntUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<BigInt>,
        BigIntUnaryOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureWordBinopDeoptOnOverflow =
    ExplicitTruncationReducerReduceOperationClosure_4<
        { Opcode::WordBinopDeoptOnOverflow as u8 },
        UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<UntaggedUnionWord32>,
        V<UntaggedUnionWord32>,
        V<EagerFrameState>,
        WordBinopDeoptOnOverflowOpKind,
        WordRepresentation,
        FeedbackSource,
        CheckForMinusZeroMode,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSelectFloat32 =
    ExplicitTruncationReducerReduceOperationClosureV<
        { Opcode::Select as u8 },
        UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<FloatWithBits<32>>,
        V<FloatWithBits<32>>,
        RegisterRepresentation,
        BranchHint,
        SelectOpImplementation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureComparisonFloat64 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Comparison as u8 },
        UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<64>>,
        V<FloatWithBits<64>>,
        ComparisonOpKind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureRttCanon =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::RttCanon as u8 },
        UniformReducerAdapterReduceRttCanonContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FixedArray>,
        ModuleTypeIndex,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureWordUnaryWord64 =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::WordUnary as u8 },
        UniformReducerAdapterReduceWordUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
        WordUnaryOpKind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureChangeFloat32FloatRepresentation =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<32>>,
        ChangeOpKind,
        ChangeOpAssumption,
        FloatRepresentation,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoadExternalPointer =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::LoadExternalPointer as u8 },
        UniformReducerAdapterReduceLoadExternalPointerContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        ExternalPointerTag,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureChangeFloat32WordRepresentation =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<32>>,
        ChangeOpKind,
        ChangeOpAssumption,
        FloatRepresentation,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSelectAny = ExplicitTruncationReducerReduceOperationClosureV<
    { Opcode::Select as u8 },
    UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<32>>,
    V<Any>,
    V<Any>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ExplicitTruncationReducerReduceOperationClosureOverflowCheckedBinopWord64 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::OverflowCheckedBinop as u8 },
        UniformReducerAdapterReduceOverflowCheckedBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        OverflowCheckedBinopOpKind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureObjectIsNumericValue =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::ObjectIsNumericValue as u8 },
        UniformReducerAdapterReduceObjectIsNumericValueContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        NumericKind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosurePendingLoopPhi =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::PendingLoopPhi as u8 },
        UniformReducerAdapterReducePendingLoopPhiContinuation<SimplifiedOptimizationReducerStackBottom>,
        OpIndex,
        RegisterRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureChangeWord32FloatRepresentation =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        ChangeOpKind,
        ChangeOpAssumption,
        WordRepresentation,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureProjection = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::Projection as u8 },
    UniformReducerAdapterReduceProjectionContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<Any>,
    u16,
    RegisterRepresentation,
>;

pub type ExplicitTruncationReducerReduceOperationClosureSimd128Splat =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Simd128Splat as u8 },
        UniformReducerAdapterReduceSimd128SplatContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Any>,
        Simd128SplatOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureComparisonWord32 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Comparison as u8 },
        UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        ComparisonOpKind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureGoto =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Goto as u8 },
        UniformReducerAdapterReduceGotoContinuation<SimplifiedOptimizationReducerStackBottom>,
        *mut Block,
        bool,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoadDataViewElement =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::LoadDataViewElement as u8 },
        UniformReducerAdapterReduceLoadDataViewElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        V<WordWithBits<32>>,
        ExternalArrayType,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureShiftWord = ExplicitTruncationReducerReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    UniformReducerAdapterReduceShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<UntaggedUnionWord32>,
    V<WordWithBits<32>>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ExplicitTruncationReducerReduceOperationClosureFrameConstant =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::FrameConstant as u8 },
        UniformReducerAdapterReduceFrameConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        FrameConstantOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureMakeTuple =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::MakeTuple as u8 },
        UniformReducerAdapterReduceMakeTupleContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstVector<V<Any>>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureObjectIs = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::ObjectIs as u8 },
    UniformReducerAdapterReduceObjectIsContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<Object>,
    ObjectIsOpKind,
    ObjectIsOpInputAssumptions,
>;

pub type ExplicitTruncationReducerReduceOperationClosureConstantExternalReference =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstantOpKind,
        ExternalReference,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureNewArray = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::NewArray as u8 },
    UniformReducerAdapterReduceNewArrayContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<64>>,
    NewArrayOpKind,
    AllocationType,
>;

pub type ExplicitTruncationReducerReduceOperationClosureTailCall = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::TailCall as u8 },
    UniformReducerAdapterReduceTailCallContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<UntaggedUnionWord64>,
    ConstVector<OpIndex>,
    *const TSCallDescriptor,
>;

pub type ExplicitTruncationReducerReduceOperationClosureTrapIf = ExplicitTruncationReducerReduceOperationClosure_2<
    { Opcode::TrapIf as u8 },
    UniformReducerAdapterReduceTrapIfContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<32>>,
    OptionalV<EagerFrameState>,
    bool,
    TrapId,
>;

pub type ExplicitTruncationReducerReduceOperationClosureFrameState = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::FrameState as u8 },
    UniformReducerAdapterReduceFrameStateContinuation<SimplifiedOptimizationReducerStackBottom>,
    ConstVector<OpIndex>,
    bool,
    *const FrameStateData,
>;

pub type ExplicitTruncationReducerReduceOperationClosureConvertUntaggedToJSPrimitive =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::ConvertUntaggedToJSPrimitive as u8 },
        UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation<SimplifiedOptimizationReducerStackBottom>,
        VUntagged,
        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        RegisterRepresentation,
        ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        CheckForMinusZeroMode,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureUnreachable =
    ExplicitTruncationReducerReduceOperationClosureStackBottom<
        { Opcode::Unreachable as u8 },
        UniformReducerAdapterReduceUnreachableContinuation<SimplifiedOptimizationReducerStackBottom>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureConvertWordToSmiOrDeopt =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::ConvertWordToSmiOrDeopt as u8 },
        UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<UntaggedUnionWord32>,
        V<EagerFrameState>,
        RegisterRepresentation,
        ConvertWordToSmiOrDeoptOpInputInterpretation,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStringConcat = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::StringConcat as u8 },
    UniformReducerAdapterReduceStringConcatContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<Smi>,
    V<String>,
    V<String>,
>;

pub type ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt =
    ExplicitTruncationReducerReduceOperationClosureV<
        { Opcode::ConvertJSPrimitiveToUntaggedOrDeopt as u8 },
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
        V<Object>,
        V<EagerFrameState>,
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSetContinuationPreservedEmbedderData =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::SetContinuationPreservedEmbedderData as u8 },
        UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
        V<Object>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureRuntimeAbort =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::RuntimeAbort as u8 },
        UniformReducerAdapterReduceRuntimeAbortContinuation<SimplifiedOptimizationReducerStackBottom>,
        AbortReason,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoadStackArgument =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::LoadStackArgument as u8 },
        UniformReducerAdapterReduceLoadStackArgumentContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        V<WordWithBits<64>>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosurePhi =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Phi as u8 },
        UniformReducerAdapterReducePhiContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstVector<OpIndex>,
        RegisterRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStringFromCodePointAt =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::StringFromCodePointAt as u8 },
        UniformReducerAdapterReduceStringFromCodePointAtContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<String>,
        V<WordWithBits<64>>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureOsrValue =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::OsrValue as u8 },
        UniformReducerAdapterReduceOsrValueContinuation<SimplifiedOptimizationReducerStackBottom>,
        i32,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureJSStackCheck = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::JSStackCheck as u8 },
    UniformReducerAdapterReduceJSStackCheckContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<Context>,
    OptionalV<LazyFrameState>,
    JSStackCheckOpKind,
>;

pub type ExplicitTruncationReducerReduceOperationClosureBitcastWord32PairToFloat64 =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::BitcastWord32PairToFloat64 as u8 },
        UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureConvert = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::Convert as u8 },
    UniformReducerAdapterReduceConvertContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<Object>,
    ConvertOpKind,
    ConvertOpKind,
>;

pub type ExplicitTruncationReducerReduceOperationClosureComparisonOpIndex =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Comparison as u8 },
        UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        OpIndex,
        OpIndex,
        ComparisonOpKind,
        RegisterRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStoreMessage =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::StoreMessage as u8 },
        UniformReducerAdapterReduceStoreMessageContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
        V<Object>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSelectWord32 = ExplicitTruncationReducerReduceOperationClosureV<
    { Opcode::Select as u8 },
    UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<32>>,
    V<WordWithBits<32>>,
    V<WordWithBits<32>>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ExplicitTruncationReducerReduceOperationClosureRetain =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::Retain as u8 },
        UniformReducerAdapterReduceRetainContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStringSubstring =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::StringSubstring as u8 },
        UniformReducerAdapterReduceStringSubstringContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<String>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureFloatBinopFloat32 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::FloatBinop as u8 },
        UniformReducerAdapterReduceFloatBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<32>>,
        V<FloatWithBits<32>>,
        FloatBinopOpKind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureAbortCSADcheck =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::AbortCSADcheck as u8 },
        UniformReducerAdapterReduceAbortCSADcheckContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<String>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureOverflowCheckedBinopWord32 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::OverflowCheckedBinop as u8 },
        UniformReducerAdapterReduceOverflowCheckedBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        OverflowCheckedBinopOpKind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSimd128Binop = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::Simd128Binop as u8 },
    UniformReducerAdapterReduceSimd128BinopContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<128>>,
    V<WordWithBits<128>>,
    Simd128BinopOpKind,
>;

pub type ExplicitTruncationReducerReduceOperationClosureStringToCaseIntl =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::StringToCaseIntl as u8 },
        UniformReducerAdapterReduceStringToCaseIntlContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<String>,
        V<LazyFrameState>,
        V<Context>,
        StringToCaseIntlOpKind,
        StrongAlias<LazyDeoptOnThrowTag, bool>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureConstantConstantOpStorage =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstantOpKind,
        ConstantOpStorage,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureCatchBlockBegin =
    ExplicitTruncationReducerReduceOperationClosureStackBottom<
        { Opcode::CatchBlockBegin as u8 },
        UniformReducerAdapterReduceCatchBlockBeginContinuation<SimplifiedOptimizationReducerStackBottom>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureConstantSmi =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstantOpKind,
        TaggedSmi,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureChangeWord64FloatRepresentation =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
        ChangeOpKind,
        ChangeOpAssumption,
        WordRepresentation,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureCheckEqualsInternalizedString =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::CheckEqualsInternalizedString as u8 },
        UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        V<Object>,
        V<EagerFrameState>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoadStackPointer =
    ExplicitTruncationReducerReduceOperationClosureStackBottom<
        { Opcode::LoadStackPointer as u8 },
        UniformReducerAdapterReduceLoadStackPointerContinuation<SimplifiedOptimizationReducerStackBottom>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStringLength =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::StringLength as u8 },
        UniformReducerAdapterReduceStringLengthContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<String>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSelectWord64 = ExplicitTruncationReducerReduceOperationClosureV<
    { Opcode::Select as u8 },
    UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<32>>,
    V<WordWithBits<64>>,
    V<WordWithBits<64>>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ExplicitTruncationReducerReduceOperationClosureSimd128Shift = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::Simd128Shift as u8 },
    UniformReducerAdapterReduceSimd128ShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<128>>,
    V<WordWithBits<32>>,
    Simd128ShiftOpKind,
>;

pub type ExplicitTruncationReducerReduceOperationClosureSimd128Unary =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Simd128Unary as u8 },
        UniformReducerAdapterReduceSimd128UnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<128>>,
        Simd128UnaryOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureTransitionElementsKind =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::TransitionElementsKind as u8 },
        UniformReducerAdapterReduceTransitionElementsKindContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<HeapObject>,
        ElementsTransition,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStoreTypedElement =
    ExplicitTruncationReducerReduceOperationClosureV<
        { Opcode::StoreTypedElement as u8 },
        UniformReducerAdapterReduceStoreTypedElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        OpIndex,
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        OpIndex,
        ExternalArrayType,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureDebugBreak =
    ExplicitTruncationReducerReduceOperationClosureStackBottom<
        { Opcode::DebugBreak as u8 },
        UniformReducerAdapterReduceDebugBreakContinuation<SimplifiedOptimizationReducerStackBottom>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureTransitionElementsKindOrCheckMap =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::TransitionElementsKindOrCheckMap as u8 },
        UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
        V<HeapObject>,
        V<Map>,
        V<EagerFrameState>,
        ElementsTransitionWithMultipleSources,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoadDictionaryField =
    ExplicitTruncationReducerReduceOperationClosureVV<
        { Opcode::LoadDictionaryField as u8 },
        UniformReducerAdapterReduceLoadDictionaryFieldContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<JSReceiver>,
        V<Object>,
        V<Context>,
        V<LazyFrameState>,
        usize,
        NameRef,
        FeedbackSource,
        bool,
        StrongAlias<LazyDeoptOnThrowTag, bool>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureDoubleArrayMinMax =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::DoubleArrayMinMax as u8 },
        UniformReducerAdapterReduceDoubleArrayMinMaxContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<JSArray>,
        DoubleArrayMinMaxOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureComparisonWord64 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Comparison as u8 },
        UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        ComparisonOpKind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureFindOrderedHashEntry =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::FindOrderedHashEntry as u8 },
        UniformReducerAdapterReduceFindOrderedHashEntryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        OpIndex,
        FindOrderedHashEntryOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureNewArgumentsElements =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::NewArgumentsElements as u8 },
        UniformReducerAdapterReduceNewArgumentsElementsContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Smi>,
        CreateArgumentsType,
        i32,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureConstantHeapObject =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstantOpKind,
        Handle<HeapObject>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureMajorGCForCompilerTesting =
    ExplicitTruncationReducerReduceOperationClosureStackBottom<
        { Opcode::MajorGCForCompilerTesting as u8 },
        UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation<SimplifiedOptimizationReducerStackBottom>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStaticAssert =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::StaticAssert as u8 },
        UniformReducerAdapterReduceStaticAssertContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        *const i8,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureChangeFloat64FloatRepresentation =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<64>>,
        ChangeOpKind,
        ChangeOpAssumption,
        FloatRepresentation,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStringOrOddballStrictEqual =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::StringOrOddballStrictEqual as u8 },
        UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<String>,
        V<String>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureWeakCollectionGet =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::WeakCollectionGet as u8 },
        UniformReducerAdapterReduceWeakCollectionGetContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<JSWeakCollection>,
        V<Object>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStackPointerGreaterThan =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::StackPointerGreaterThan as u8 },
        UniformReducerAdapterReduceStackPointerGreaterThanContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
        StackCheckKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToUntagged =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::TruncateJSPrimitiveToUntagged as u8 },
        UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<UnionHeapNumberBigInt_2>,
        TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureFloatIs = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::FloatIs as u8 },
    UniformReducerAdapterReduceFloatIsContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<UntaggedUnionFloat32>,
    NumericKind,
    FloatRepresentation,
>;

pub type ExplicitTruncationReducerReduceOperationClosureStringLocaleCompareIntl =
    ExplicitTruncationReducerReduceOperationClosure_4<
        { Opcode::StringLocaleCompareIntl as u8 },
        UniformReducerAdapterReduceStringLocaleCompareIntlContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<JSFunction>,
        V<Object>,
        V<Object>,
        VStringUndefined,
        V<LazyFrameState>,
        V<Context>,
        StrongAlias<LazyDeoptOnThrowTag, bool>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureEnsureWritableFastElements =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::EnsureWritableFastElements as u8 },
        UniformReducerAdapterReduceEnsureWritableFastElementsContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        V<Object>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStoreDataViewElement =
    ExplicitTruncationReducerReduceOperationClosureV<
        { Opcode::StoreDataViewElement as u8 },
        UniformReducerAdapterReduceStoreDataViewElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        OpIndex,
        V<WordWithBits<32>>,
        ExternalArrayType,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToObject =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::ConvertJSPrimitiveToObject as u8 },
        UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<UnionHeapNumberBigInt_2>,
        V<Context>,
        V<JSGlobalProxy>,
        ConvertReceiverMode,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSameValue = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::SameValue as u8 },
    UniformReducerAdapterReduceSameValueContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<Object>,
    V<Object>,
    SameValueOpMode,
>;

pub type ExplicitTruncationReducerReduceOperationClosureTryChange = ExplicitTruncationReducerReduceOperationClosure_2<
    { Opcode::TryChange as u8 },
    UniformReducerAdapterReduceTryChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<UntaggedUnionFloat32>,
    TryChangeOpKind,
    FloatRepresentation,
    WordRepresentation,
>;

pub type ExplicitTruncationReducerReduceOperationClosureSetStackPointer =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::SetStackPointer as u8 },
        UniformReducerAdapterReduceSetStackPointerContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureTypedArrayLength =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::TypedArrayLength as u8 },
        UniformReducerAdapterReduceTypedArrayLengthContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<JSTypedArray>,
        ElementsKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureCheckTurboshaftTypeOf =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::CheckTurboshaftTypeOf as u8 },
        UniformReducerAdapterReduceCheckTurboshaftTypeOfContinuation<SimplifiedOptimizationReducerStackBottom>,
        OpIndex,
        RegisterRepresentation,
        Type,
        bool,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureBigIntComparison =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::BigIntComparison as u8 },
        UniformReducerAdapterReduceBigIntComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<BigInt>,
        V<BigInt>,
        BigIntComparisonOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureCheckMaps = ExplicitTruncationReducerReduceOperationClosureV<
    { Opcode::CheckMaps as u8 },
    UniformReducerAdapterReduceCheckMapsContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<HeapObject>,
    V<EagerFrameState>,
    OptionalV<Map>,
    ZoneCompactSet<MapRef>,
    Flags<CheckMapsFlag, u8>,
    FeedbackSource,
>;

pub type ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntagged =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::ConvertJSPrimitiveToUntagged as u8 },
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<UnionHeapNumberBigInt_2>,
        ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureChangeFloat64WordRepresentation =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<64>>,
        ChangeOpKind,
        ChangeOpAssumption,
        FloatRepresentation,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureTaggedBitcast =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::TaggedBitcast as u8 },
        UniformReducerAdapterReduceTaggedBitcastContinuation<SimplifiedOptimizationReducerStackBottom>,
        OpIndex,
        RegisterRepresentation,
        RegisterRepresentation,
        TaggedBitcastOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSimd128ExtractLane =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::Simd128ExtractLane as u8 },
        UniformReducerAdapterReduceSimd128ExtractLaneContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<128>>,
        Simd128ExtractLaneOpKind,
        u8,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureDeoptimizeIf =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::DeoptimizeIf as u8 },
        UniformReducerAdapterReduceDeoptimizeIfContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<EagerFrameState>,
        bool,
        *const DeoptimizeParameters,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureShiftWord32 = ExplicitTruncationReducerReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    UniformReducerAdapterReduceShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<32>>,
    V<WordWithBits<32>>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ExplicitTruncationReducerReduceOperationClosurePrepareForLoop =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::PrepareForLoop as u8 },
        UniformReducerAdapterReducePrepareForLoopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<EagerFrameState>,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoadRootRegister =
    ExplicitTruncationReducerReduceOperationClosureStackBottom<
        { Opcode::LoadRootRegister as u8 },
        UniformReducerAdapterReduceLoadRootRegisterContinuation<SimplifiedOptimizationReducerStackBottom>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureShiftWord64 = ExplicitTruncationReducerReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    UniformReducerAdapterReduceShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<64>>,
    V<WordWithBits<32>>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ExplicitTruncationReducerReduceOperationClosureBigIntBinop = ExplicitTruncationReducerReduceOperationClosure_2<
    { Opcode::BigIntBinop as u8 },
    UniformReducerAdapterReduceBigIntBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<BigInt>,
    V<BigInt>,
    V<EagerFrameState>,
    BigIntBinopOpKind,
>;

pub type ExplicitTruncationReducerReduceOperationClosureLoadMessage =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::LoadMessage as u8 },
        UniformReducerAdapterReduceLoadMessageContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureComment =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::Comment as u8 },
        UniformReducerAdapterReduceCommentContinuation<SimplifiedOptimizationReducerStackBottom>,
        *const i8,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureTransitionAndStoreArrayElement =
    ExplicitTruncationReducerReduceOperationClosureV<
        { Opcode::TransitionAndStoreArrayElement as u8 },
        UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<JSArray>,
        V<WordWithBits<64>>,
        V<Any>,
        TransitionAndStoreArrayElementOpKind,
        MaybeHandle<Map>,
        MaybeHandle<Map>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoadTrustedPointer =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::LoadTrustedPointer as u8 },
        UniformReducerAdapterReduceLoadTrustedPointerContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<HeapObject>,
        V<WordWithBits<64>>,
        LoadOpKind,
        TagRange,
        i32,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureComparisonFloat32 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Comparison as u8 },
        UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<32>>,
        V<FloatWithBits<32>>,
        ComparisonOpKind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureArgumentsLength =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::ArgumentsLength as u8 },
        UniformReducerAdapterReduceArgumentsLengthContinuation<SimplifiedOptimizationReducerStackBottom>,
        ArgumentsLengthOpKind,
        i32,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStringComparison =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::StringComparison as u8 },
        UniformReducerAdapterReduceStringComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<String>,
        V<String>,
        StringComparisonOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureFastApiCall = ExplicitTruncationReducerReduceOperationClosureV<
    { Opcode::FastApiCall as u8 },
    UniformReducerAdapterReduceFastApiCallContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<LazyFrameState>,
    V<Object>,
    V<Context>,
    ConstVector<OpIndex>,
    *const FastApiCallParameters,
    ConstVector<RegisterRepresentation>,
>;

pub type ExplicitTruncationReducerReduceOperationClosureReturn =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Return as u8 },
        UniformReducerAdapterReduceReturnContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        ConstVector<OpIndex>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureChangeWord64WordRepresentation =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
        ChangeOpKind,
        ChangeOpAssumption,
        WordRepresentation,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureParameter = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::Parameter as u8 },
    UniformReducerAdapterReduceParameterContinuation<SimplifiedOptimizationReducerStackBottom>,
    i32,
    RegisterRepresentation,
    *const i8,
>;

pub type ExplicitTruncationReducerReduceOperationClosureConstantFloat64 =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstantOpKind,
        Float64,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoadTypedElement =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::LoadTypedElement as u8 },
        UniformReducerAdapterReduceLoadTypedElementContinuation<SimplifiedOptimizationReducerStackBottom>,
        OpIndex,
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        ExternalArrayType,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureMemoryBarrier =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter_2<
        { Opcode::MemoryBarrier as u8 },
        UniformReducerAdapterReduceMemoryBarrierContinuation<SimplifiedOptimizationReducerStackBottom>,
        AtomicMemoryOrder,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureNewConsString = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::NewConsString as u8 },
    UniformReducerAdapterReduceNewConsStringContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<32>>,
    V<String>,
    V<String>,
>;

pub type ExplicitTruncationReducerReduceOperationClosureSelectUndefined =
    ExplicitTruncationReducerReduceOperationClosureV<
        { Opcode::Select as u8 },
        UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<Undefined>,
        V<Object>,
        RegisterRepresentation,
        BranchHint,
        SelectOpImplementation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureBranch = ExplicitTruncationReducerReduceOperationClosure_2<
    { Opcode::Branch as u8 },
    UniformReducerAdapterReduceBranchContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<32>>,
    *mut Block,
    *mut Block,
    BranchHint,
>;

pub type ExplicitTruncationReducerReduceOperationClosureOverflowCheckedUnaryWord64 =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::OverflowCheckedUnary as u8 },
        UniformReducerAdapterReduceOverflowCheckedUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
        OverflowCheckedUnaryOpKind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureWordBinopWord64 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::WordBinop as u8 },
        UniformReducerAdapterReduceWordBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        WordBinopOpKind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureLoad = ExplicitTruncationReducerReduceOperationClosure_4<
    { Opcode::Load as u8 },
    UniformReducerAdapterReduceLoadContinuation<SimplifiedOptimizationReducerStackBottom>,
    OpIndex,
    OptionalOpIndex,
    LoadOpKind,
    MemoryRepresentation,
    RegisterRepresentation,
    i32,
    u8,
>;

pub type ExplicitTruncationReducerReduceOperationClosureWord32PairBinop =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Word32PairBinop as u8 },
        UniformReducerAdapterReduceWord32PairBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        Word32PairBinopOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureAllocate = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::Allocate as u8 },
    UniformReducerAdapterReduceAllocateContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<64>>,
    AllocationType,
    AllocationAlignment,
>;

pub type ExplicitTruncationReducerReduceOperationClosureSimd128Ternary =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Simd128Ternary as u8 },
        UniformReducerAdapterReduceSimd128TernaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<128>>,
        V<WordWithBits<128>>,
        V<WordWithBits<128>>,
        Simd128TernaryOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSwitch = ExplicitTruncationReducerReduceOperationClosure_2<
    { Opcode::Switch as u8 },
    UniformReducerAdapterReduceSwitchContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<WordWithBits<32>>,
    Vector<SwitchOpCase>,
    *mut Block,
    BranchHint,
>;

pub type ExplicitTruncationReducerReduceOperationClosureGetContinuationPreservedEmbedderData =
    ExplicitTruncationReducerReduceOperationClosureStackBottom<
        { Opcode::GetContinuationPreservedEmbedderData as u8 },
        UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureConstantUsize =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstantOpKind,
        usize,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStringAt = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::StringAt as u8 },
    UniformReducerAdapterReduceStringAtContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<String>,
    V<WordWithBits<64>>,
    StringAtOpKind,
>;

pub type ExplicitTruncationReducerReduceOperationClosureChangeOrDeopt =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::ChangeOrDeopt as u8 },
        UniformReducerAdapterReduceChangeOrDeoptContinuation<SimplifiedOptimizationReducerStackBottom>,
        VUntagged,
        V<EagerFrameState>,
        ChangeOrDeoptOpKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStackSlot = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::StackSlot as u8 },
    UniformReducerAdapterReduceStackSlotContinuation<SimplifiedOptimizationReducerStackBottom>,
    i32,
    i32,
    bool,
>;

pub type ExplicitTruncationReducerReduceOperationClosureSimd128ReplaceLane =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Simd128ReplaceLane as u8 },
        UniformReducerAdapterReduceSimd128ReplaceLaneContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<128>>,
        V<Any>,
        Simd128ReplaceLaneOpKind,
        u8,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureFloatBinopFloat64 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::FloatBinop as u8 },
        UniformReducerAdapterReduceFloatBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<64>>,
        V<FloatWithBits<64>>,
        FloatBinopOpKind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureStringIndexOf = ExplicitTruncationReducerReduceOperationClosure<
    { Opcode::StringIndexOf as u8 },
    UniformReducerAdapterReduceStringIndexOfContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<String>,
    V<String>,
    V<Smi>,
>;

pub type ExplicitTruncationReducerReduceOperationClosureMaybeGrowFastElements =
    ExplicitTruncationReducerReduceOperationClosure_4<
        { Opcode::MaybeGrowFastElements as u8 },
        UniformReducerAdapterReduceMaybeGrowFastElementsContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        V<Object>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        V<EagerFrameState>,
        GrowFastElementsMode,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureCheckHomomorphic =
    ExplicitTruncationReducerReduceOperationClosure_4<
        { Opcode::CheckHomomorphic as u8 },
        UniformReducerAdapterReduceCheckHomomorphicContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<HeapObject>,
        V<EagerFrameState>,
        NameRef,
        WeakHomomorphicFixedArrayRef,
        i32,
        bool,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureAtomicRMW = ExplicitTruncationReducerReduceOperationClosureVV<
    { Opcode::AtomicRMW as u8 },
    UniformReducerAdapterReduceAtomicRMWContinuation<SimplifiedOptimizationReducerStackBottom>,
    V<Any>,
    V<WordWithBits<64>>,
    OpIndex,
    OpIndex,
    AtomicRMWOpBinOp,
    RegisterRepresentation,
    MemoryRepresentation,
    MemoryAccessKind,
    RegisterRepresentation,
>;

pub type ExplicitTruncationReducerReduceOperationClosureCheckedClosure =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::CheckedClosure as u8 },
        UniformReducerAdapterReduceCheckedClosureContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<Object>,
        V<EagerFrameState>,
        Handle<FeedbackCell>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureFloat64SameValue =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Float64SameValue as u8 },
        UniformReducerAdapterReduceFloat64SameValueContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<64>>,
        V<FloatWithBits<64>>,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::TruncateJSPrimitiveToWord32OrDeopt as u8 },
        UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation<
            SimplifiedOptimizationReducerStackBottom,
        >,
        V<UnionHeapNumberBigInt_2>,
        V<EagerFrameState>,
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureWordUnaryWord32 =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::WordUnary as u8 },
        UniformReducerAdapterReduceWordUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        WordUnaryOpKind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureSimd128Test =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Simd128Test as u8 },
        UniformReducerAdapterReduceSimd128TestContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<128>>,
        Simd128TestOpKind,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureChangeWord32WordRepresentation =
    ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        ChangeOpKind,
        ChangeOpAssumption,
        WordRepresentation,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureConstantFloat32 =
    ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstantOpKind,
        Float32,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureFloatUnaryFloat64 =
    ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::FloatUnary as u8 },
        UniformReducerAdapterReduceFloatUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<64>>,
        FloatUnaryOpKind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducerReduceOperationClosureWordBinopWord32 =
    ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::WordBinop as u8 },
        UniformReducerAdapterReduceWordBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        WordBinopOpKind,
        WordRepresentation,
    >;

impl Call_11<OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureUnreachable {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureUnreachable::call(this)
    }
}

impl Call_11<OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureCatchBlockBegin {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureCatchBlockBegin::call(this)
    }
}

impl Call_11<OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureLoadStackPointer {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadStackPointer::call(this)
    }
}

impl Call_11<OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureDebugBreak {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureDebugBreak::call(this)
    }
}

impl Call_11<OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureMajorGCForCompilerTesting {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureMajorGCForCompilerTesting::call(this)
    }
}

impl Call_11<OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureLoadRootRegister {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadRootRegister::call(this)
    }
}

impl Call_11<OpIndex, (), (), ()>
    for ExplicitTruncationReducerReduceOperationClosureGetContinuationPreservedEmbedderData
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureGetContinuationPreservedEmbedderData::call(this)
    }
}

impl Call_4<*const i8, OpIndex> for ExplicitTruncationReducerReduceOperationClosureComment {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *const i8) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureComment::call(this, args)
    }
}

impl Call_4<i32, OpIndex> for ExplicitTruncationReducerReduceOperationClosureOsrValue {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: i32) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureOsrValue::call(this, args)
    }
}

impl Call_21<i32, bool> for ExplicitTruncationReducerReduceOperationClosureStackSlot {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStackSlot::call_reduce_stack_slot_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_21<RegisterRepresentation, *const i8> for ExplicitTruncationReducerReduceOperationClosureParameter {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureParameter::call_reduce_parameter_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_27 for ExplicitTruncationReducerReduceOperationClosureMakeTuple {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: Vector<OpIndex>) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureMakeTuple::call(this, args)
    }
}

impl Call_4<AbortReason, OpIndex> for ExplicitTruncationReducerReduceOperationClosureRuntimeAbort {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: AbortReason) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureRuntimeAbort::call(this, args)
    }
}

impl Call_4<AtomicMemoryOrder, OpIndex> for ExplicitTruncationReducerReduceOperationClosureMemoryBarrier {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: AtomicMemoryOrder) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureMemoryBarrier::call(this, args)
    }
}

impl Call_16<ArgumentsLengthOpKind, i32, OpIndex, (), (), ()>
    for ExplicitTruncationReducerReduceOperationClosureArgumentsLength
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureArgumentsLength::call_arguments_length(this, args, args_2)
    }
}

impl Call_16<*mut Block, bool, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureGoto {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut Block, args_2: bool) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureGoto::call_goto(this, args, args_2)
    }
}

impl<Ts1: Copy> Call_16<ConstantOpKind, ConstantOpStorage, OpIndex, (), (), ()>
    for ExplicitTruncationReducerReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
        ConstantOpKind,
        Ts1,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: ConstantOpKind, args_2: ConstantOpStorage) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureGraphEmitter::<
            { Opcode::Constant as u8 },
            UniformReducerAdapterReduceConstantContinuation<SimplifiedOptimizationReducerStackBottom>,
            ConstantOpKind,
            Ts1,
        >::call(this, args, args_2)
    }
}

impl Call_4<FrameConstantOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureFrameConstant {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: FrameConstantOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureFrameConstant::call(this, args)
    }
}

impl<Ts0: Copy, Ts3: Copy> Call_5<ComparisonOpKind, RegisterRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Comparison as u8 },
        UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
        Ts0,
        Ts0,
        ComparisonOpKind,
        Ts3,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosure_2::<
            { Opcode::Comparison as u8 },
            UniformReducerAdapterReduceComparisonContinuation<SimplifiedOptimizationReducerStackBottom>,
            Ts0,
            Ts0,
            ComparisonOpKind,
            Ts3,
        >::call(this, args, args_2, args_3, args_4)
    }
}

impl Call_38 for ExplicitTruncationReducerReduceOperationClosureLoad {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoad::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl Call_33<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStore {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStore::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

impl Call<RegisterRepresentation, OpIndex, (), (), ()>
    for ExplicitTruncationReducerReduceOperationClosurePendingLoopPhi
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosurePendingLoopPhi::call_pending_loop_phi(this, args, args_2)
    }
}

impl Call_8<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureTaggedBitcast
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTaggedBitcast::call_tagged_bitcast_op_kind(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Call_8<RegisterRepresentation, Type, bool, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureCheckTurboshaftTypeOf
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureCheckTurboshaftTypeOf::call_bool(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Call_9<ExternalArrayType, OpIndex> for ExplicitTruncationReducerReduceOperationClosureLoadTypedElement {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadTypedElement::call_load_typed_element(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl Call_20<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStoreTypedElement {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStoreTypedElement::call_store_typed_element(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl Call<BigIntUnaryOpKind, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureBigIntUnary {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureBigIntUnary::call_bigint_unary(this, args, args_2)
    }
}

impl Call_2<BigIntComparisonOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureBigIntComparison {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: BigIntComparisonOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureBigIntComparison::call_reduce_bigint_comparison_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_7<BigIntBinopOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureBigIntBinop {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureBigIntBinop::call_bigint_binop_op_kind(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Call_46<OpIndex> for ExplicitTruncationReducerReduceOperationClosureJSStackCheck {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: JSStackCheckOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureJSStackCheck::call_reduce_js_stack_check_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call<ModuleTypeIndex, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureRttCanon {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureRttCanon::call_rtt_canon(this, args, args_2)
    }
}

impl Call<ElementsTransition, OpIndex, (), (), ()>
    for ExplicitTruncationReducerReduceOperationClosureTransitionElementsKind
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTransitionElementsKind::call_transition_elements_kind(
            this, args, args_2,
        )
    }
}

impl Call_37<OpIndex> for ExplicitTruncationReducerReduceOperationClosureCompareMaps {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureCompareMaps::call_reduce_compare_maps_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_7<ElementsTransitionWithMultipleSources, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureTransitionElementsKindOrCheckMap
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTransitionElementsKindOrCheckMap::call_elements_transition_with_multiple_sources(this, args, args_2, args_3, args_4)
    }
}

impl Call_23<OpIndex> for ExplicitTruncationReducerReduceOperationClosureCheckHomomorphic {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureCheckHomomorphic::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl Call_36<OpIndex> for ExplicitTruncationReducerReduceOperationClosureCheckMaps {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureCheckMaps::call_check_maps(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl Call_6<LoadOpKind, TagRange, i32, OpIndex> for ExplicitTruncationReducerReduceOperationClosureLoadTrustedPointer {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadTrustedPointer::call_load_trusted_pointer(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl Call<DoubleArrayMinMaxOpKind, OpIndex, (), (), ()>
    for ExplicitTruncationReducerReduceOperationClosureDoubleArrayMinMax
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureDoubleArrayMinMax::call_double_array_min_max(this, args, args_2)
    }
}

impl Call_13<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureTransitionAndStoreArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTransitionAndStoreArrayElement::call_transition_and_store_array_element(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl Call_26<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringLocaleCompareIntl {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringLocaleCompareIntl::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl Call_24<OpIndex> for ExplicitTruncationReducerReduceOperationClosureLoadDictionaryField {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadDictionaryField::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl Call<ElementsKind, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureTypedArrayLength {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTypedArrayLength::call_typed_array_length(this, args, args_2)
    }
}

impl Call_17<OpIndex> for ExplicitTruncationReducerReduceOperationClosureWeakCollectionGet {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureWeakCollectionGet::call_weak_collection_get(this, args, args_2)
    }
}

impl Call_18<OpIndex> for ExplicitTruncationReducerReduceOperationClosureSetContinuationPreservedEmbedderData {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSetContinuationPreservedEmbedderData::call(this, args)
    }
}

impl Call_18<OpIndex> for ExplicitTruncationReducerReduceOperationClosureRetain {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureRetain::call(this, args)
    }
}

impl Call_3<ConvertOpKind, ConvertOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureConvert {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: ConvertOpKind, args_3: ConvertOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureConvert::call_reduce_convert_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_3<NumericKind, FloatRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureObjectIsNumericValue
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureObjectIsNumericValue::call_reduce_object_is_numeric_value_continuation(this, args, args_2, args_3)
    }
}

impl Call_3<ObjectIsOpKind, ObjectIsOpInputAssumptions, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureObjectIs
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureObjectIs::call_reduce_object_is_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_2<FindOrderedHashEntryOpKind, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureFindOrderedHashEntry
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: FindOrderedHashEntryOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureFindOrderedHashEntry::call_reduce_find_ordered_hash_entry_continuation(this, args, args_2, args_3)
    }
}

impl Call_17<OpIndex> for ExplicitTruncationReducerReduceOperationClosureEnsureWritableFastElements {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureEnsureWritableFastElements::call_ensure_writable_fast_elements(
            this, args, args_2,
        )
    }
}

impl Call_2<SameValueOpMode, OpIndex> for ExplicitTruncationReducerReduceOperationClosureSameValue {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSameValue::call_reduce_same_value_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_19<OpIndex> for ExplicitTruncationReducerReduceOperationClosureCheckEqualsInternalizedString {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureCheckEqualsInternalizedString::call_reduce_check_equals_internalized_string_continuation(this, args, args_2, args_3)
    }
}

impl Call_25<OpIndex> for ExplicitTruncationReducerReduceOperationClosureMaybeGrowFastElements {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureMaybeGrowFastElements::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl Call_2<Handle<FeedbackCell>, OpIndex> for ExplicitTruncationReducerReduceOperationClosureCheckedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Handle<FeedbackCell>) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureCheckedClosure::call_reduce_checked_closure_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl
    Call_14<
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
        OpIndex,
    > for ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt::call_convert_js_primitive_to_untagged_or_deopt(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl Call_17<OpIndex> for ExplicitTruncationReducerReduceOperationClosureLoadFieldByIndex {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadFieldByIndex::call_load_field_by_index(this, args, args_2)
    }
}

impl Call_17<OpIndex> for ExplicitTruncationReducerReduceOperationClosureLoadStackArgument {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadStackArgument::call_load_stack_argument(this, args, args_2)
    }
}

impl Call_20<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStoreDataViewElement {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStoreDataViewElement::call_store_data_view_element(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl Call_9<ExternalArrayType, OpIndex> for ExplicitTruncationReducerReduceOperationClosureLoadDataViewElement {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadDataViewElement::call_load_data_view_element(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl Call_3<CreateArgumentsType, i32, OpIndex> for ExplicitTruncationReducerReduceOperationClosureNewArgumentsElements {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureNewArgumentsElements::call_reduce_new_arguments_elements_continuation(this, args, args_2, args_3)
    }
}

impl Call_19<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringConcat {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringConcat::call_reduce_string_concat_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_18<OpIndex> for ExplicitTruncationReducerReduceOperationClosureAbortCSADcheck {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureAbortCSADcheck::call(this, args)
    }
}

impl Call_18<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringLength {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringLength::call(this, args)
    }
}

impl Call_17<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringOrOddballStrictEqual {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringOrOddballStrictEqual::call_string_or_oddball_strict_equal(
            this, args, args_2,
        )
    }
}

impl Call_2<StringComparisonOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringComparison {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: StringComparisonOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringComparison::call_reduce_string_comparison_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_19<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringIndexOf {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringIndexOf::call_reduce_string_index_of_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_10<StringToCaseIntlOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringToCaseIntl {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringToCaseIntl::call_string_to_case_intl(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl Call_19<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringSubstring {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringSubstring::call_reduce_string_substring_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_17<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringFromCodePointAt {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringFromCodePointAt::call_string_from_code_point_at(
            this, args, args_2,
        )
    }
}

impl Call_2<StringAtOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureStringAt {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStringAt::call_reduce_string_at_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_3<ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntagged
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToUntagged::call_reduce_convert_js_primitive_to_untagged_continuation(this, args, args_2, args_3)
    }
}

impl Call_3<TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToUntagged
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToUntagged::call_reduce_truncate_js_primitive_to_untagged_continuation(this, args, args_2, args_3)
    }
}

impl Call_7<ConvertReceiverMode, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToObject
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureConvertJSPrimitiveToObject::call_convert_receiver_mode(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Call_5<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FeedbackSource, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt::call_feedback_source(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Call_3<u16, RegisterRepresentation, OpIndex> for ExplicitTruncationReducerReduceOperationClosureProjection {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureProjection::call_reduce_projection_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call<Simd128SplatOpKind, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureSimd128Splat {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSimd128Splat::call_simd128_splat(this, args, args_2)
    }
}

impl Call_32 for ExplicitTruncationReducerReduceOperationClosureAtomicRMW {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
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
        ExplicitTruncationReducerReduceOperationClosureAtomicRMW::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl Call<*const DeoptimizeParameters, OpIndex, (), (), ()>
    for ExplicitTruncationReducerReduceOperationClosureDeoptimize
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureDeoptimize::call_deoptimize(this, args, args_2)
    }
}

impl Call<FeedbackSource, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosurePrepareForLoop {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosurePrepareForLoop::call_prepare_for_loop(this, args, args_2)
    }
}

impl<T: Copy, Ts3: Copy, Ts4: Copy>
    Call_12<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosure_3<
        { Opcode::Change as u8 },
        UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<T>,
        ChangeOpKind,
        ChangeOpAssumption,
        Ts3,
        Ts4,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosure_3::<
            { Opcode::Change as u8 },
            UniformReducerAdapterReduceChangeContinuation<SimplifiedOptimizationReducerStackBottom>,
            V<T>,
            ChangeOpKind,
            ChangeOpAssumption,
            Ts3,
            Ts4,
        >::call(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize> Call_3<FloatUnaryOpKind, FloatRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::FloatUnary as u8 },
        UniformReducerAdapterReduceFloatUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<N>>,
        FloatUnaryOpKind,
        FloatRepresentation,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosure::<
            { Opcode::FloatUnary as u8 },
            UniformReducerAdapterReduceFloatUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
            V<FloatWithBits<N>>,
            FloatUnaryOpKind,
            FloatRepresentation,
        >::call(this, args, args_2, args_3)
    }
}

impl<const N: usize> Call_5<FloatBinopOpKind, FloatRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::FloatBinop as u8 },
        UniformReducerAdapterReduceFloatBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<FloatWithBits<N>>,
        V<FloatWithBits<N>>,
        FloatBinopOpKind,
        FloatRepresentation,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosure_2::<
            { Opcode::FloatBinop as u8 },
            UniformReducerAdapterReduceFloatBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
            V<FloatWithBits<N>>,
            V<FloatWithBits<N>>,
            FloatBinopOpKind,
            FloatRepresentation,
        >::call_float_representation(this, args, args_2, args_3, args_4)
    }
}

impl Call_17<OpIndex> for ExplicitTruncationReducerReduceOperationClosureFloat64SameValue {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureFloat64SameValue::call_float64_same_value(this, args, args_2)
    }
}

impl Call_41 for ExplicitTruncationReducerReduceOperationClosureFastApiCall {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureFastApiCall::call_fast_api_call(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl Call_3<NumericKind, FloatRepresentation, OpIndex> for ExplicitTruncationReducerReduceOperationClosureFloatIs {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureFloatIs::call_reduce_float_is_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_8<TryChangeOpKind, FloatRepresentation, WordRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureTryChange
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTryChange::call_word_representation_float_representation(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl
    Call_12<
        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        RegisterRepresentation,
        ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        CheckForMinusZeroMode,
        OpIndex,
    > for ExplicitTruncationReducerReduceOperationClosureConvertUntaggedToJSPrimitive
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureConvertUntaggedToJSPrimitive::call_convert_untagged_to_js_primitive(this, args, args_2, args_3, args_4, args_5)
    }
}

impl Call_6<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureChangeOrDeopt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureChangeOrDeopt::call_change_or_deopt(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl Call_6<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureConvertWordToSmiOrDeopt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureConvertWordToSmiOrDeopt::call_convert_word_to_smi_or_deopt(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl Call_22<OpIndex> for ExplicitTruncationReducerReduceOperationClosureWordBinopDeoptOnOverflow {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureWordBinopDeoptOnOverflow::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<T: Copy> Call_5<ShiftOpKind, WordRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::Shift as u8 },
        UniformReducerAdapterReduceShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<T>,
        V<WordWithBits<32>>,
        ShiftOpKind,
        WordRepresentation,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosure_2::<
            { Opcode::Shift as u8 },
            UniformReducerAdapterReduceShiftContinuation<SimplifiedOptimizationReducerStackBottom>,
            V<T>,
            V<WordWithBits<32>>,
            ShiftOpKind,
            WordRepresentation,
        >::call_word_representation_shift_op_kind(this, args, args_2, args_3, args_4)
    }
}

impl Call_28 for ExplicitTruncationReducerReduceOperationClosureTailCall {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTailCall::call_reduce_tail_call_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_3<Simd128ExtractLaneOpKind, u8, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureSimd128ExtractLane
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSimd128ExtractLane::call_reduce_simd128_extract_lane_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call<Simd128TestOpKind, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureSimd128Test {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSimd128Test::call_simd128_test(this, args, args_2)
    }
}

impl Call<Simd128UnaryOpKind, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureSimd128Unary {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSimd128Unary::call_simd128_unary(this, args, args_2)
    }
}

impl Call_5<Simd128ReplaceLaneOpKind, u8, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureSimd128ReplaceLane
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSimd128ReplaceLane::call_u8(this, args, args_2, args_3, args_4)
    }
}

impl Call_2<Simd128BinopOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureSimd128Binop {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSimd128Binop::call_reduce_simd128_binop_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_7<Simd128TernaryOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureSimd128Ternary {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSimd128Ternary::call_simd128_ternary_op_kind(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Call_2<Simd128ShiftOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureSimd128Shift {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSimd128Shift::call_reduce_simd128_shift_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call<*const i8, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureStaticAssert {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStaticAssert::call_static_assert(this, args, args_2)
    }
}

impl Call_29 for ExplicitTruncationReducerReduceOperationClosureReturn {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureReturn::call_return(this, args, args_2)
    }
}

impl Call_8<Vector<SwitchOpCase>, *mut Block, BranchHint, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureSwitch
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSwitch::call_branch_hint(this, args, args_2, args_3, args_4)
    }
}

impl Call<TagRange, OpIndex, (), (), ()> for ExplicitTruncationReducerReduceOperationClosureLoadExternalPointer {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: TagRange) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadExternalPointer::call_load_external_pointer(
            this, args, args_2,
        )
    }
}

impl Call_8<*mut Block, *mut Block, BranchHint, OpIndex> for ExplicitTruncationReducerReduceOperationClosureBranch {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureBranch::call_branch_hint(this, args, args_2, args_3, args_4)
    }
}

impl Call_30<OpIndex> for ExplicitTruncationReducerReduceOperationClosureTrapIf {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: bool, args_4: TrapId) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureTrapIf::call_trap_id(this, args, args_2, args_3, args_4)
    }
}

impl<const N: usize> Call_3<OverflowCheckedUnaryOpKind, WordRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::OverflowCheckedUnary as u8 },
        UniformReducerAdapterReduceOverflowCheckedUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<N>>,
        OverflowCheckedUnaryOpKind,
        WordRepresentation,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosure::<
            { Opcode::OverflowCheckedUnary as u8 },
            UniformReducerAdapterReduceOverflowCheckedUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
            V<WordWithBits<N>>,
            OverflowCheckedUnaryOpKind,
            WordRepresentation,
        >::call_overflow_checked_unary_op_kind(this, args, args_2, args_3)
    }
}

impl Call_19<OpIndex> for ExplicitTruncationReducerReduceOperationClosureNewConsString {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureNewConsString::call_reduce_new_cons_string_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl<T: Copy, U: Copy> Call_13<RegisterRepresentation, BranchHint, SelectOpImplementation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureV<
        { Opcode::Select as u8 },
        UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<32>>,
        V<T>,
        V<U>,
        RegisterRepresentation,
        BranchHint,
        SelectOpImplementation,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureV::<
            { Opcode::Select as u8 },
            UniformReducerAdapterReduceSelectContinuation<SimplifiedOptimizationReducerStackBottom>,
            V<WordWithBits<32>>,
            V<T>,
            V<U>,
            RegisterRepresentation,
            BranchHint,
            SelectOpImplementation,
        >::call(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl Call_5<bool, *const DeoptimizeParameters, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosureDeoptimizeIf
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureDeoptimizeIf::call_deoptimize_parameters(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Call_17<OpIndex> for ExplicitTruncationReducerReduceOperationClosureBitcastWord32PairToFloat64 {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureBitcastWord32PairToFloat64::call_bitcast_word32_pair_to_float64(
            this, args, args_2,
        )
    }
}

impl<const N: usize> Call_5<OverflowCheckedBinopOpKind, WordRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::OverflowCheckedBinop as u8 },
        UniformReducerAdapterReduceOverflowCheckedBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        OverflowCheckedBinopOpKind,
        WordRepresentation,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosure_2::<
            { Opcode::OverflowCheckedBinop as u8 },
            UniformReducerAdapterReduceOverflowCheckedBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
            V<WordWithBits<N>>,
            V<WordWithBits<N>>,
            OverflowCheckedBinopOpKind,
            WordRepresentation,
        >::call_word_representation_overflow_checked_binop_op_kind(this, args, args_2, args_3, args_4)
    }
}

impl Call_9<Word32PairBinopOpKind, OpIndex> for ExplicitTruncationReducerReduceOperationClosureWord32PairBinop {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureWord32PairBinop::call_word32_pair_binop(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<const N: usize> Call_5<WordBinopOpKind, WordRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosure_2<
        { Opcode::WordBinop as u8 },
        UniformReducerAdapterReduceWordBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        WordBinopOpKind,
        WordRepresentation,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosure_2::<
            { Opcode::WordBinop as u8 },
            UniformReducerAdapterReduceWordBinopContinuation<SimplifiedOptimizationReducerStackBottom>,
            V<WordWithBits<N>>,
            V<WordWithBits<N>>,
            WordBinopOpKind,
            WordRepresentation,
        >::call_word_representation_word_binop_op_kind(this, args, args_2, args_3, args_4)
    }
}

impl<const N: usize> Call_3<WordUnaryOpKind, WordRepresentation, OpIndex>
    for ExplicitTruncationReducerReduceOperationClosure<
        { Opcode::WordUnary as u8 },
        UniformReducerAdapterReduceWordUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
        V<WordWithBits<N>>,
        WordUnaryOpKind,
        WordRepresentation,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: WordUnaryOpKind, args_3: WordRepresentation) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosure::<
            { Opcode::WordUnary as u8 },
            UniformReducerAdapterReduceWordUnaryContinuation<SimplifiedOptimizationReducerStackBottom>,
            V<WordWithBits<N>>,
            WordUnaryOpKind,
            WordRepresentation,
        >::call_word_unary_op_kind(this, args, args_2, args_3)
    }
}

impl Call_18<OpIndex> for ExplicitTruncationReducerReduceOperationClosureSetStackPointer {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureSetStackPointer::call(this, args)
    }
}

impl Call_18<OpIndex> for ExplicitTruncationReducerReduceOperationClosureLoadMessage {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureLoadMessage::call(this, args)
    }
}

impl Call_3<AllocationType, AllocationAlignment, OpIndex> for ExplicitTruncationReducerReduceOperationClosureAllocate {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureAllocate::call_reduce_allocate_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call<StackCheckKind, OpIndex, (), (), ()>
    for ExplicitTruncationReducerReduceOperationClosureStackPointerGreaterThan
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStackPointerGreaterThan::call_stack_pointer_greater_than(
            this, args, args_2,
        )
    }
}

impl Call_3<NewArrayOpKind, AllocationType, OpIndex> for ExplicitTruncationReducerReduceOperationClosureNewArray {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: NewArrayOpKind, args_3: AllocationType) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureNewArray::call_reduce_new_array_continuation(
            this, args, args_2, args_3,
        )
    }
}

impl Call_35 for ExplicitTruncationReducerReduceOperationClosureAtomicWord32Pair {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureAtomicWord32Pair::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl Call_17<OpIndex> for ExplicitTruncationReducerReduceOperationClosureStoreMessage {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ExplicitTruncationReducerReduceOperationClosureStoreMessage::call_store_message(this, args, args_2)
    }
}
