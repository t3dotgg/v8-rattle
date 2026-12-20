// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/explicit-truncation-reducer.h

use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag};
use crate::lib::optional::optional;
use crate::lib::tuple::{TupleHandle, tuple_1, tuple_1_3, tuple_1_5, tuple_1_6};
use crate::lib::utility::{
    integer_sequence, integer_sequence_0, integer_sequence_1, integer_sequence_2, integer_sequence_4,
    integer_sequence_5,
};
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::template_meta_programming::list::List1;
use crate::src::base::vector::{ConstVector, Vector};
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
    AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerSimplifiedOptimizationReducer,
    EmitProjectionReducer, GraphEmitter, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, EagerFrameState, Float, Float32, Float64, FloatWithBits, LazyFrameState, OpIndex, OptionalOpIndex,
    OptionalV, Simd128, Untagged, V, Word, Word32, Word64, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, ArgumentsLengthOp, ArgumentsLengthOpKind, AtomicRMWOp, AtomicRMWOpBinOp,
    AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntBinopOp, BigIntBinopOpKind, BigIntComparisonOp,
    BigIntComparisonOpKind, BigIntUnaryOp, BigIntUnaryOpKind, BitcastWord32PairToFloat64Op, BranchOp, Call, CallOp,
    CallWith11Args, CallWith2Args, CallWith2ArgsConstantOpKind, CallWith2ArgsOpIndex, CallWith2ArgsOpIndexVector,
    CallWith3Args, CallWith3ArgsI32, CallWith3ArgsOpIndex, CallWith3ArgsOpIndexOpIndex, CallWith3ArgsOpIndexVector,
    CallWith3ArgsOptionalOpIndex, CallWith3ArgsOptionalOpIndexJsStackCheckOpKind, CallWith4Args, CallWith4ArgsOpIndex,
    CallWith4ArgsOptionalOpIndex, CallWith4ArgsRegisterRepresentation, CallWith5Args, CallWith5ArgsJsPrimitiveKind,
    CallWith5ArgsOpIndex, CallWith5ArgsOpIndexGenericUnopOpKind, CallWith6Args, CallWith6ArgsJsPrimitiveKind,
    CallWith6ArgsLazyFrameState, CallWith6ArgsOpIndex, CallWith6ArgsOptionalOpIndex, CallWith7Args,
    CallWith7ArgsOpIndex, CallWith7ArgsOpIndexOpIndex, CallWith7ArgsOpIndexWordBinopDeoptOnOverflowOpKind,
    CallWith7ArgsOptionalOpIndex, CallWith8ArgsOptionalOpIndex, CallWith9Args, CallWith9ArgsOptionalOpIndex,
    CallWithArgs, CallWithArgsOpIndex, CallWithArgsOpIndexVector, CatchBlockBeginOp, ChangeOp, ChangeOpAssumption,
    ChangeOpKind, ChangeOrDeoptOp, ChangeOrDeoptOpKind, CheckEqualsInternalizedStringOp, CheckHomomorphicOp,
    CheckMapsOp, CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ComparisonOpKind,
    ConstantOp, ConstantOpKind, ConstantOpStorage, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp, ConvertOpKind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp, ConvertWordToSmiOrDeoptOpInputInterpretation, DebugBreakOp, DeoptimizeIfOp,
    DeoptimizeOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind, EnsureWritableFastElementsOp, FastApiCallOp,
    FastApiCallParameters, FindOrderedHashEntryOp, FindOrderedHashEntryOpKind, FixedArityOperationT,
    Float64SameValueOp, FloatBinopOp, FloatBinopOpKind, FloatIsOp, FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp,
    FrameConstantOpKind, FrameStateOp, GetContinuationPreservedEmbedderDataOp, GotoOp, IdentityMapper, JSStackCheckOp,
    JSStackCheckOpKind, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp, LoadFieldByIndexOp,
    LoadMessageOp, LoadOp, LoadOpKind, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp,
    LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, Make, MakeShadowyOpIndexChangeOpKind,
    MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind,
    NewConsStringOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp, ObjectIsOpInputAssumptions, ObjectIsOpKind,
    OpEffects, Opcode, Operation, OperationT, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind,
    OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind, ParameterOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp,
    ProjectionOp, RetainOp, ReturnOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOpMode, SelectOp,
    SelectOpImplementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOpKind,
    Simd128BinopOp, Simd128BinopOpKind, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind, Simd128ReplaceLaneOp,
    Simd128ReplaceLaneOpKind, Simd128ShiftOp, Simd128ShiftOpKind, Simd128SplatOp, Simd128SplatOpKind, Simd128TernaryOp,
    Simd128TernaryOpKind, Simd128TestOp, Simd128TestOpKind, Simd128UnaryOp, Simd128UnaryOpKind,
    StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp, StoreDataViewElementOp, StoreMessageOp, StoreOp,
    StoreTypedElementOp, StringAtOp, StringAtOpKind, StringComparisonOp, StringComparisonOpKind, StringConcatOp,
    StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp, StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp,
    StringSubstringOp, StringToCaseIntlOp, StringToCaseIntlOpKind, SwitchOp, SwitchOpCase, TSCallDescriptor,
    TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp, TransitionAndStoreArrayElementOp,
    TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind,
    TypedArrayLengthOp, UnreachableOp, WeakCollectionGetOp, Word32PairBinopOp, Word32PairBinopOpKind,
    WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOp,
    WordUnaryOpKind, create_operation, create_operation_2, create_operation_3, create_operation_4,
    create_operation_arguments_length_op, create_operation_atomic_rmw_op, create_operation_atomic_word32_pair_op,
    create_operation_branch_op, create_operation_call_op, create_operation_change_or_deopt_op,
    create_operation_check_homomorphic_op, create_operation_check_maps_op, create_operation_checked_closure_op,
    create_operation_comment_op, create_operation_compare_maps_op,
    create_operation_convert_js_primitive_to_untagged_or_deopt_op,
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
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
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
    ReduceMajorGCForCompilerTestingContinuationVariableReducer, ReduceMakeTupleContinuationExplicitTruncationReducer,
    ReduceMaybeGrowFastElementsContinuationVariableReducer, ReduceMemoryBarrierContinuationVariableReducer,
    ReduceNewArgumentsElementsContinuationVariableReducer, ReduceNewArrayContinuationVariableReducer,
    ReduceNewConsStringContinuationVariableReducer, ReduceObjectIsContinuationVariableReducer,
    ReduceObjectIsNumericValueContinuationVariableReducer, ReduceOperation, ReduceOperationWith11Args,
    ReduceOperationWith2Args, ReduceOperationWith2ArgsArgumentsLengthOpKind, ReduceOperationWith2ArgsBigint,
    ReduceOperationWith2ArgsBlock, ReduceOperationWith2ArgsEagerFrameState, ReduceOperationWith2ArgsFixedArray,
    ReduceOperationWith2ArgsFloat64, ReduceOperationWith2ArgsJsWeakCollection, ReduceOperationWith2ArgsObject,
    ReduceOperationWith2ArgsObjectWord32, ReduceOperationWith2ArgsOpIndex,
    ReduceOperationWith2ArgsOpIndexDoubleArrayMinMaxOpKind, ReduceOperationWith2ArgsOpIndexElementsKind,
    ReduceOperationWith2ArgsOpIndexElementsTransition, ReduceOperationWith2ArgsOpIndexFeedbackSource,
    ReduceOperationWith2ArgsOpIndexRegisterRepresentation, ReduceOperationWith2ArgsOpIndexSimd128SplatOpKind,
    ReduceOperationWith2ArgsOpIndexSimd128TestOpKind, ReduceOperationWith2ArgsOpIndexSimd128UnaryOpKind,
    ReduceOperationWith2ArgsOpIndexStackCheckKind, ReduceOperationWith2ArgsOpIndexVector,
    ReduceOperationWith2ArgsOpIndex_2, ReduceOperationWith2ArgsOpIndex_3, ReduceOperationWith2ArgsString,
    ReduceOperationWith2ArgsWord32, ReduceOperationWith2ArgsWord32OpIndex, ReduceOperationWith2ArgsWord32Str,
    ReduceOperationWith2ArgsWord64, ReduceOperationWith3Args, ReduceOperationWith3ArgsAny,
    ReduceOperationWith3ArgsBigint, ReduceOperationWith3ArgsContext, ReduceOperationWith3ArgsI32,
    ReduceOperationWith3ArgsI32RegisterRepresentation, ReduceOperationWith3ArgsJsPrimitive,
    ReduceOperationWith3ArgsJsPrimitive_2, ReduceOperationWith3ArgsNumericKind, ReduceOperationWith3ArgsObject,
    ReduceOperationWith3ArgsObjectConvertOpKind, ReduceOperationWith3ArgsObjectObjectIsOpKind,
    ReduceOperationWith3ArgsOpIndexFeedbackCell, ReduceOperationWith3ArgsOpIndexNumericKind,
    ReduceOperationWith3ArgsOpIndexOptionalOpIndex, ReduceOperationWith3ArgsOpIndexOverflowCheckedUnaryOpKind,
    ReduceOperationWith3ArgsOpIndexSameValueOpMode, ReduceOperationWith3ArgsOpIndexSimd128BinopOpKind,
    ReduceOperationWith3ArgsOpIndexSimd128ExtractLaneOpKind, ReduceOperationWith3ArgsOpIndexSimd128ShiftOpKind,
    ReduceOperationWith3ArgsOpIndexVector, ReduceOperationWith3ArgsOpIndexVectorVector,
    ReduceOperationWith3ArgsOpIndex_2, ReduceOperationWith3ArgsSmi, ReduceOperationWith3ArgsSmiCreateArgumentsType,
    ReduceOperationWith3ArgsString, ReduceOperationWith3ArgsStringString, ReduceOperationWith3ArgsStringStringSmi,
    ReduceOperationWith3ArgsStringWord32, ReduceOperationWith3ArgsWord, ReduceOperationWith3ArgsWord32,
    ReduceOperationWith3ArgsWord64, ReduceOperationWith3ArgsWord64NewArrayOpKind, ReduceOperationWith4Args,
    ReduceOperationWith4ArgsAny, ReduceOperationWith4ArgsBigint, ReduceOperationWith4ArgsFloat,
    ReduceOperationWith4ArgsHeapObject, ReduceOperationWith4ArgsJsPrimitive, ReduceOperationWith4ArgsOpIndex,
    ReduceOperationWith4ArgsOpIndexBlock, ReduceOperationWith4ArgsOpIndexOpIndex,
    ReduceOperationWith4ArgsOpIndexOpIndexOpIndex, ReduceOperationWith4ArgsOpIndexOpIndexOpIndexConvertReceiverMode,
    ReduceOperationWith4ArgsOpIndexOptionalOpIndex, ReduceOperationWith4ArgsOpIndexRegisterRepresentation,
    ReduceOperationWith4ArgsWord, ReduceOperationWith4ArgsWord32, ReduceOperationWith4ArgsWord32SwitchOpCase,
    ReduceOperationWith4ArgsWordWord32, ReduceOperationWith4ArgsWordWordBinopOpKind, ReduceOperationWith5Args,
    ReduceOperationWith5ArgsCallTarget, ReduceOperationWith5ArgsEagerFrameState,
    ReduceOperationWith5ArgsJsPrimitiveKind, ReduceOperationWith5ArgsObject, ReduceOperationWith5ArgsOpIndexLoadOpKind,
    ReduceOperationWith5ArgsOpIndexObject, ReduceOperationWith5ArgsOpIndexStringToCaseIntlOpKind,
    ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind, ReduceOperationWith5ArgsWord, ReduceOperationWith6Args,
    ReduceOperationWith6ArgsHeapObject, ReduceOperationWith6ArgsJsArray, ReduceOperationWith6ArgsLazyFrameState,
    ReduceOperationWith6ArgsObject, ReduceOperationWith6ArgsObjectWord64, ReduceOperationWith6ArgsOpIndex,
    ReduceOperationWith7Args, ReduceOperationWith7ArgsHeapObject, ReduceOperationWith7ArgsJsFunction,
    ReduceOperationWith7ArgsObject, ReduceOperationWith7ArgsWord, ReduceOperationWith8ArgsOptionalOpIndex,
    ReduceOperationWith9Args, ReduceOperationWith9ArgsJsReceiver, ReduceOperationWithArgs,
    ReduceOperationWithArgsAbortReason, ReduceOperationWithArgsAtomicMemoryOrder,
    ReduceOperationWithArgsFrameConstantOpKind, ReduceOperationWithArgsI32, ReduceOperationWithArgsObject,
    ReduceOperationWithArgsObject_2, ReduceOperationWithArgsOpIndex, ReduceOperationWithArgsOpIndex_2,
    ReduceOperationWithArgsStr, ReduceOperationWithArgsString, ReduceOperationWithArgsWord64, ReduceOperation_19,
    ReduceOperation_2, ReduceOperation_3, ReduceOperation_4, ReduceOperation_5, ReduceOperation_6,
    ReduceOsrValueContinuationVariableReducer, ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
    ReduceOverflowCheckedUnaryContinuationVariableReducer, ReduceParameterContinuationExplicitTruncationReducer,
    ReducePendingLoopPhiContinuationExplicitTruncationReducer, ReducePhiContinuationExplicitTruncationReducer,
    ReducePrepareForLoopContinuationVariableReducer, ReduceProjectionContinuationExplicitTruncationReducer,
    ReduceRetainContinuationVariableReducer, ReduceReturnContinuationExplicitTruncationReducer,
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
    ReduceStringAtContinuationVariableReducer, ReduceStringComparisonContinuationVariableReducer,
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
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::copies::lib::tuple::{
    TupleAbortReason, TupleAllocationType, TupleArgumentsLengthOpKind, TupleBigIntBinopOpKind,
    TupleBigIntComparisonOpKind, TupleBigIntUnaryOpKind, TupleBlock, TupleBoolDeoptimizeParameters,
    TupleComparisonOpKind, TupleConstantOpKind, TupleConvertOpKind, TupleConvertReceiverMode, TupleCreateArgumentsType,
    TupleDoubleArrayMinMaxOpKind, TupleElementsKind, TupleElementsTransition,
    TupleElementsTransitionWithMultipleSources, TupleExternalPointerTagRange, TupleFeedbackSource,
    TupleFindOrderedHashEntryOpKind, TupleFloatBinopOpKind, TupleFloatUnaryOpKind, TupleFrameConstantOpKind,
    TupleJSPrimitiveKind, TupleModuleTypeIndex, TupleNewArrayOpKind, TupleNumericKind, TupleObjectIsOpKind,
    TupleOverflowCheckedBinopOpKind, TupleOverflowCheckedUnaryOpKind, TupleRegisterRepresentation,
    TupleSameValueOpMode, TupleShiftOpKind, TupleSimd128BinopOpKind, TupleSimd128ExtractLaneOpKind,
    TupleSimd128ReplaceLaneOpKind, TupleSimd128ShiftOpKind, TupleSimd128SplatOpKind, TupleSimd128TernaryOpKind,
    TupleSimd128TestOpKind, TupleSimd128UnaryOpKind, TupleStackCheckKind, TupleStringAtOpKind,
    TupleStringComparisonOpKind, TupleStringToCaseIntlOpKind, TupleU16RegisterRepresentation, TupleUntaggedKind,
    TupleUntaggedKind_2, TupleWord32PairBinopOpKind, TupleWordBinopOpKind, TupleWordUnaryOpKind,
};
use crate::src::copies::lib::utility::integer_sequence_6;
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
use crate::src::objects::union::{JSPrimitive, Union};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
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
    pub base: UniformReducerAdapterExplicitTruncationReducer,
    pub inputs_rep_storage: ZoneVector<MaybeRegisterRepresentation>,
    pub storage: SmallVector<usize, 32>,
}

impl ExplicitTruncationReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapterExplicitTruncationReducer::construct::<
            AssemblerSimplifiedOptimizationReducer,
            List1,
            AssemblerSimplifiedOptimizationReducer,
            List1,
            AssemblerSimplifiedOptimizationReducer,
            List1,
            AssemblerSimplifiedOptimizationReducer,
        >(this as *mut UniformReducerAdapterExplicitTruncationReducer);
        (*this).inputs_rep_storage = ZoneVector::<MaybeRegisterRepresentation>::new(
            AssemblerSimplifiedOptimizationReducer::phase_zone(Self::asm(this)),
        );
        <SmallVector<usize, 32>>::construct::<{ INLINE_SIZE_32 }>(&raw mut (*this).storage);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<usize, 32>>::destroy(&raw mut (*this).storage);
        UniformReducerAdapterExplicitTruncationReducer::destroy(
            this as *mut UniformReducerAdapterExplicitTruncationReducer,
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
        let inputs = OperationT::<AbortCSADcheckOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceAbortCSADcheckContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, AbortCSADcheckOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::AbortCSADcheck as u8 },
                ReduceAbortCSADcheckContinuationVariableReducer,
                V<String>,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_0<usize>,
            IdentityMapper,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, AbortCSADcheckOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::AbortCSADcheck as u8 },
                ReduceAbortCSADcheckContinuationVariableReducer,
                V<String>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate(
        this: *mut Self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            Word64,
            AllocationType,
            AllocationAlignment,
            AllocateOp,
            { OperationT::<AllocateOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = AllocateOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<AllocateOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceAllocateContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, AllocateOp>::explode::<
            ReduceOperationClosureAllocate,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleAllocationType,
            AllocationType,
            AllocationAlignment,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, AllocateOp>,
            ReduceOperationClosureAllocate { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<ArgumentsLengthOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceArgumentsLengthContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, ArgumentsLengthOp>::explode_2::<
            ReduceOperationClosureGraphEmitter<
                { Opcode::ArgumentsLength as u8 },
                ReduceArgumentsLengthContinuationVariableReducer,
                ArgumentsLengthOpKind,
                i32,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_2<usize>,
            IdentityMapper,
            1,
            TupleArgumentsLengthOpKind,
            ArgumentsLengthOpKind,
            i32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, ArgumentsLengthOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::ArgumentsLength as u8 },
                ReduceArgumentsLengthContinuationVariableReducer,
                ArgumentsLengthOpKind,
                i32,
            > {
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
        let inputs = OperationT::<AtomicRMWOp>::inputs_mut_3(operation as *mut OperationT<AtomicRMWOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceAtomicRMWContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Any>, V<Word64>, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(IdentityMapper);
        AtomicRMWOp::explode::<ReduceOperationClosureAtomicRMW, IdentityMapper, (), (), (), (), (), (), (), ()>(
            operation,
            ReduceOperationClosureAtomicRMW { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair(
        this: *mut Self,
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
        let inputs = OperationT::<AtomicWord32PairOp>::inputs_mut_3(operation as *mut OperationT<AtomicWord32PairOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceAtomicWord32PairContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word64>, OptionalV<Word64>, OptionalV<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        }
        let mut mapper = rt::room!(IdentityMapper);
        AtomicWord32PairOp::explode::<
            ReduceOperationClosureAtomicWord32Pair,
            IdentityMapper,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(operation, ReduceOperationClosureAtomicWord32Pair { this_: this }, &raw mut mapper)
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
        let inputs = OperationT::<BigIntBinopOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceBigIntBinopContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<BigInt>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, BigIntBinopOp>::explode_3::<
            ReduceOperationClosureBigIntBinop,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_1,
            1,
            2,
            0,
            TupleBigIntBinopOpKind,
            BigIntBinopOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, BigIntBinopOp>,
            ReduceOperationClosureBigIntBinop { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<BigIntComparisonOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceBigIntComparisonContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<BigInt>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, BigIntComparisonOp>::explode::<
            ReduceOperationClosureBigIntComparison,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_1,
            IdentityMapper,
            1,
            0,
            TupleBigIntComparisonOpKind,
            BigIntComparisonOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, BigIntComparisonOp>,
            ReduceOperationClosureBigIntComparison { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<BigIntUnaryOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceBigIntUnaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<BigInt>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, BigIntUnaryOp>::explode_2::<
            ReduceOperationClosureBigIntUnary,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleBigIntUnaryOpKind,
            BigIntUnaryOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, BigIntUnaryOp>,
            ReduceOperationClosureBigIntUnary { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            Word32,
            Word32,
            BitcastWord32PairToFloat64Op,
            { OperationT::<BitcastWord32PairToFloat64Op>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = BitcastWord32PairToFloat64Op::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<BitcastWord32PairToFloat64Op>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceBitcastWord32PairToFloat64ContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, BitcastWord32PairToFloat64Op>::explode_2::<
            ReduceOperationClosureBitcastWord32PairToFloat64,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, BitcastWord32PairToFloat64Op>,
            ReduceOperationClosureBitcastWord32PairToFloat64 { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_branch_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = BranchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<BranchOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceBranchContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, BranchOp>::explode_3::<
            ReduceOperationClosureBranch,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence<usize>,
            0,
            1,
            2,
            *mut Block,
            *mut Block,
            BranchHint,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, BranchOp>,
            ReduceOperationClosureBranch { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_call_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = CallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CallOp>::inputs_mut_3(operation as *mut OperationT<CallOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceCallContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ConstVector<OpIndex>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        CallOp::explode(
            operation,
            ReduceOperationClosureCall { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<CatchBlockBeginOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceCatchBlockBeginContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, List1, ()>().base;
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, CatchBlockBeginOp>::explode_6::<
            ReduceOperationClosureStackBottom<
                { Opcode::CatchBlockBegin as u8 },
                ReduceCatchBlockBeginContinuationVariableReducer,
            >,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, CatchBlockBeginOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::CatchBlockBegin as u8 },
                ReduceCatchBlockBeginContinuationVariableReducer,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        *mut SmallVector<usize, 32>: CreateOperationFloat32<T, Ts3, Ts4, V<T>>,
        OperationT<ChangeOp>: MakeShadowyOpIndexChangeOpKind<ChangeOpKind, ChangeOpAssumption, Ts3, Ts4, ChangeOp>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperationFloat32<T, Ts3, Ts4, V<T>>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ChangeOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceChangeContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<T>, Ts3, Ts4, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ChangeOp>::explode_4::<
            ReduceOperationClosure_3<
                { Opcode::Change as u8 },
                ReduceChangeContinuationExplicitTruncationReducer,
                V<T>,
                ChangeOpKind,
                ChangeOpAssumption,
                Ts3,
                Ts4,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_4<usize>,
            0,
            1,
            2,
            3,
            ChangeOpKind,
            ChangeOpAssumption,
            RegisterRepresentation,
            RegisterRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ChangeOp>,
            ReduceOperationClosure_3::<
                { Opcode::Change as u8 },
                ReduceChangeContinuationExplicitTruncationReducer,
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt(
        this: *mut Self,
        args: V<Untagged>,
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
        let inputs = OperationT::<ChangeOrDeoptOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceChangeOrDeoptContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_untagged(args, args_2, args_3, args_4, args_5)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ChangeOrDeoptOp>::explode_4::<
            ReduceOperationClosureChangeOrDeopt,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            1,
            0,
            1,
            2,
            ChangeOrDeoptOpKind,
            CheckForMinusZeroMode,
            FeedbackSource,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, ChangeOrDeoptOp>,
            ReduceOperationClosureChangeOrDeopt { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<CheckEqualsInternalizedStringOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceCheckEqualsInternalizedStringContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, CheckEqualsInternalizedStringOp>::explode::<
            ReduceOperationClosureCheckEqualsInternalizedString,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, CheckEqualsInternalizedStringOp>,
            ReduceOperationClosureCheckEqualsInternalizedString { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<CheckHomomorphicOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceCheckHomomorphicContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<HeapObject>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, CheckHomomorphicOp>::explode_8::<
            ReduceOperationClosureCheckHomomorphic,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_5<usize>,
            0,
            1,
            2,
            3,
            4,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, CheckHomomorphicOp>,
            ReduceOperationClosureCheckHomomorphic { this_: this, _of: std::marker::PhantomData },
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
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_check_maps_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5, args_6);
        let reps = CheckMapsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CheckMapsOp>::inputs_mut_3(operation as *mut OperationT<CheckMapsOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceCheckMapsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<HeapObject>, V<EagerFrameState>, OptionalV<Map>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        CheckMapsOp::explode::<ReduceOperationClosureCheckMaps, IdentityMapper, OpIndex, (), (), (), (), (), (), ()>(
            operation,
            ReduceOperationClosureCheckMaps { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<CheckTurboshaftTypeOfOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceCheckTurboshaftTypeOfContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, CheckTurboshaftTypeOfOp>::explode_3::<
            ReduceOperationClosureCheckTurboshaftTypeOf,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence<usize>,
            0,
            1,
            2,
            RegisterRepresentation,
            Type,
            bool,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, CheckTurboshaftTypeOfOp>,
            ReduceOperationClosureCheckTurboshaftTypeOf { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<CheckedClosureOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceCheckedClosureContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, CheckedClosureOp>::explode::<
            ReduceOperationClosureCheckedClosure,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_1,
            IdentityMapper,
            1,
            0,
            TupleHandle<Handle<FeedbackCell>>,
            Handle<FeedbackCell>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, CheckedClosureOp>,
            ReduceOperationClosureCheckedClosure { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_comment(this: *mut Self, args: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_comment_op(&raw mut (*this).storage, args);
        let reps = CommentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<CommentOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceCommentContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, CommentOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::Comment as u8 },
                ReduceCommentContinuationVariableReducer,
                *const i8,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_1,
            IdentityMapper,
            tuple_1<*const i8>,
            *const i8,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, CommentOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::Comment as u8 },
                ReduceCommentContinuationVariableReducer,
                *const i8,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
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
        let inputs = OperationT::<CompareMapsOp>::inputs_mut_3(operation as *mut OperationT<CompareMapsOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceCompareMapsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<HeapObject>, OptionalV<Map>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        CompareMapsOp::explode::<ReduceOperationClosureCompareMaps, IdentityMapper, OpIndex, (), (), (), (), (), (), ()>(
            operation,
            ReduceOperationClosureCompareMaps { this_: this, _of: std::marker::PhantomData },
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
        *mut SmallVector<usize, 32>: CreateOperationWord<Ts0, Ts3>,
        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>:
            ReduceComparison<Ts0, Ts3, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperationWord<Ts0, Ts3>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ComparisonOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceComparisonContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<Ts0, Ts3, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ComparisonOp>::explode_3::<
            ReduceOperationClosure_2<
                { Opcode::Comparison as u8 },
                ReduceComparisonContinuationExplicitTruncationReducer,
                Ts0,
                Ts0,
                ComparisonOpKind,
                Ts3,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            TupleComparisonOpKind,
            ComparisonOpKind,
            RegisterRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, ComparisonOp>,
            ReduceOperationClosure_2::<
                { Opcode::Comparison as u8 },
                ReduceComparisonContinuationExplicitTruncationReducer,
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_constant<Ts1: Copy>(this: *mut Self, args: ConstantOpKind, args_2: Ts1) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperation<Ts1>,
        OperationT<ConstantOp>: Make<ConstantOpKind, Ts1, ConstantOp>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperation<Ts1>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConstantOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceConstantContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<Ts1, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::explode_2::<
            ReduceOperationClosureGraphEmitter<
                { Opcode::Constant as u8 },
                ReduceConstantContinuationExplicitTruncationReducer,
                ConstantOpKind,
                Ts1,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_2<usize>,
            IdentityMapper,
            1,
            TupleConstantOpKind,
            ConstantOpKind,
            ConstantOpStorage,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::Constant as u8 },
                ReduceConstantContinuationExplicitTruncationReducer,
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
        let inputs = OperationT::<ConvertOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceConvertContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_object(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ConvertOp>::explode::<
            ReduceOperationClosureConvert,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleConvertOpKind,
            ConvertOpKind,
            ConvertOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ConvertOp>,
            ReduceOperationClosureConvert { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: V<Context>,
        args_3: V<JSGlobalProxy>,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_4::<
            JSPrimitive,
            Context,
            JSGlobalProxy,
            ConvertReceiverMode,
            ConvertJSPrimitiveToObjectOp,
            { OperationT::<ConvertJSPrimitiveToObjectOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = ConvertJSPrimitiveToObjectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertJSPrimitiveToObjectOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceConvertJSPrimitiveToObjectContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSPrimitive>, V<Context>, V<JSGlobalProxy>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, ConvertJSPrimitiveToObjectOp>::explode_3::<
            ReduceOperationClosureConvertJSPrimitiveToObject,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_1,
            1,
            2,
            0,
            TupleConvertReceiverMode,
            ConvertReceiverMode,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, ConvertJSPrimitiveToObjectOp>,
            ReduceOperationClosureConvertJSPrimitiveToObject { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            JSPrimitive,
            ConvertJSPrimitiveToUntaggedOpUntaggedKind,
            ConvertJSPrimitiveToUntaggedOpInputAssumptions,
            ConvertJSPrimitiveToUntaggedOp,
            { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ConvertJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertJSPrimitiveToUntaggedOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSPrimitive>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ConvertJSPrimitiveToUntaggedOp>::explode::<
            ReduceOperationClosureConvertJSPrimitiveToUntagged,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleUntaggedKind,
            ConvertJSPrimitiveToUntaggedOpUntaggedKind,
            ConvertJSPrimitiveToUntaggedOpInputAssumptions,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ConvertJSPrimitiveToUntaggedOp>,
            ReduceOperationClosureConvertJSPrimitiveToUntagged { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ConvertJSPrimitiveToUntaggedOrDeoptOp>::explode_7::<
            ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_4<usize>,
            0,
            1,
            2,
            3,
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
            CheckForMinusZeroMode,
            FeedbackSource,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, ConvertJSPrimitiveToUntaggedOrDeoptOp>,
            ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: V<Untagged>,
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
        let inputs = OperationT::<ConvertUntaggedToJSPrimitiveOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Untagged>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ConvertUntaggedToJSPrimitiveOp>::explode_4::<
            ReduceOperationClosureConvertUntaggedToJSPrimitive,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_4<usize>,
            0,
            1,
            2,
            3,
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            RegisterRepresentation,
            ConvertUntaggedToJSPrimitiveOpInputInterpretation,
            CheckForMinusZeroMode,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ConvertUntaggedToJSPrimitiveOp>,
            ReduceOperationClosureConvertUntaggedToJSPrimitive { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt(
        this: *mut Self,
        args: V<Word>,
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
        let inputs = OperationT::<ConvertWordToSmiOrDeoptOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceConvertWordToSmiOrDeoptContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ConvertWordToSmiOrDeoptOp>::explode_4::<
            ReduceOperationClosureConvertWordToSmiOrDeopt,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            1,
            0,
            1,
            2,
            RegisterRepresentation,
            ConvertWordToSmiOrDeoptOpInputInterpretation,
            FeedbackSource,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, ConvertWordToSmiOrDeoptOp>,
            ReduceOperationClosureConvertWordToSmiOrDeopt { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<DebugBreakOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceDebugBreakContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, DebugBreakOp>::explode_6::<
            ReduceOperationClosureStackBottom<
                { Opcode::DebugBreak as u8 },
                ReduceDebugBreakContinuationVariableReducer,
            >,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, DebugBreakOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::DebugBreak as u8 },
                ReduceDebugBreakContinuationVariableReducer,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<DeoptimizeOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceDeoptimizeContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, DeoptimizeOp>::explode_2::<
            ReduceOperationClosureDeoptimize,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            tuple_1<*const DeoptimizeParameters>,
            *const DeoptimizeParameters,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, DeoptimizeOp>,
            ReduceOperationClosureDeoptimize { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<EagerFrameState>,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_deoptimize_if_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = DeoptimizeIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<DeoptimizeIfOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceDeoptimizeIfContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, DeoptimizeIfOp>::explode_3::<
            ReduceOperationClosureDeoptimizeIf,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            TupleBoolDeoptimizeParameters,
            bool,
            *const DeoptimizeParameters,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, DeoptimizeIfOp>,
            ReduceOperationClosureDeoptimizeIf { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<DoubleArrayMinMaxOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceDoubleArrayMinMaxContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSArray>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, DoubleArrayMinMaxOp>::explode_2::<
            ReduceOperationClosureDoubleArrayMinMax,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleDoubleArrayMinMaxOpKind,
            DoubleArrayMinMaxOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, DoubleArrayMinMaxOp>,
            ReduceOperationClosureDoubleArrayMinMax { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<EnsureWritableFastElementsOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceEnsureWritableFastElementsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, EnsureWritableFastElementsOp>::explode_2::<
            ReduceOperationClosureEnsureWritableFastElements,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, EnsureWritableFastElementsOp>,
            ReduceOperationClosureEnsureWritableFastElements { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<FastApiCallOp>::inputs_mut_3(operation as *mut OperationT<FastApiCallOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceFastApiCallContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, ConstVector<OpIndex>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FastApiCallOp::explode::<ReduceOperationClosureFastApiCall, IdentityMapper, (), (), (), (), ()>(
            operation,
            ReduceOperationClosureFastApiCall { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<FindOrderedHashEntryOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, FindOrderedHashEntryOp>::explode::<
            ReduceOperationClosureFindOrderedHashEntry,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_1,
            IdentityMapper,
            1,
            0,
            TupleFindOrderedHashEntryOpKind,
            FindOrderedHashEntryOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, FindOrderedHashEntryOp>,
            ReduceOperationClosureFindOrderedHashEntry { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_float64_same_value(
        this: *mut Self,
        args: V<Float64>,
        args_2: V<Float64>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            Float64,
            Float64,
            Float64SameValueOp,
            { OperationT::<Float64SameValueOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Float64SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Float64SameValueOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceFloat64SameValueContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Float64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Float64SameValueOp>::explode_2::<
            ReduceOperationClosureFloat64SameValue,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, Float64SameValueOp>,
            ReduceOperationClosureFloat64SameValue { this_: this, _of: std::marker::PhantomData },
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
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_binop_op::<N>(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = FloatBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FloatBinopOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceFloatBinopContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<FloatWithBits<N>>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, FloatBinopOp>::explode_3::<
            ReduceOperationClosure_2<
                { Opcode::FloatBinop as u8 },
                ReduceFloatBinopContinuationExplicitTruncationReducer,
                V<FloatWithBits<N>>,
                V<FloatWithBits<N>>,
                FloatBinopOpKind,
                FloatRepresentation,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            TupleFloatBinopOpKind,
            FloatBinopOpKind,
            FloatRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, FloatBinopOp>,
            ReduceOperationClosure_2::<
                { Opcode::FloatBinop as u8 },
                ReduceFloatBinopContinuationExplicitTruncationReducer,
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
        args: V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_representation::<
            Float,
            FloatIsOp,
            { OperationT::<FloatIsOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = FloatIsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FloatIsOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceFloatIsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Float>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, FloatIsOp>::explode::<
            ReduceOperationClosureFloatIs,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleNumericKind,
            NumericKind,
            FloatRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, FloatIsOp>,
            ReduceOperationClosureFloatIs { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_unary_op::<N>(&raw mut (*this).storage, args, args_2, args_3);
        let reps = FloatUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FloatUnaryOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceFloatUnaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<FloatWithBits<N>>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, FloatUnaryOp>::explode::<
            ReduceOperationClosure<
                { Opcode::FloatUnary as u8 },
                ReduceFloatUnaryContinuationVariableReducer,
                V<FloatWithBits<N>>,
                FloatUnaryOpKind,
                FloatRepresentation,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleFloatUnaryOpKind,
            FloatUnaryOpKind,
            FloatRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, FloatUnaryOp>,
            ReduceOperationClosure::<
                { Opcode::FloatUnary as u8 },
                ReduceFloatUnaryContinuationVariableReducer,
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
        let inputs = OperationT::<FrameConstantOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceFrameConstantContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, FrameConstantOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::FrameConstant as u8 },
                ReduceFrameConstantContinuationVariableReducer,
                FrameConstantOpKind,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_1,
            IdentityMapper,
            TupleFrameConstantOpKind,
            FrameConstantOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, FrameConstantOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::FrameConstant as u8 },
                ReduceFrameConstantContinuationVariableReducer,
                FrameConstantOpKind,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<FrameStateOp>::inputs_mut_3(operation as *mut OperationT<FrameStateOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceFrameStateContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ConstVector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FrameStateOp::explode(
            operation,
            ReduceOperationClosureFrameState { this_: this, _of: std::marker::PhantomData },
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
        let inputs =
            OperationT::<GetContinuationPreservedEmbedderDataOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, GetContinuationPreservedEmbedderDataOp>::explode_6::<
            ReduceOperationClosureStackBottom<
                { Opcode::GetContinuationPreservedEmbedderData as u8 },
                ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer,
            >,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, GetContinuationPreservedEmbedderDataOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::GetContinuationPreservedEmbedderData as u8 },
                ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_goto_op(&raw mut (*this).storage, args, args_2);
        let reps = GotoOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<GotoOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceGotoContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2).base;
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, GotoOp>::explode_2::<
            ReduceOperationClosureGraphEmitter<
                { Opcode::Goto as u8 },
                ReduceGotoContinuationExplicitTruncationReducer,
                *mut Block,
                bool,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_2<usize>,
            IdentityMapper,
            1,
            TupleBlock,
            *mut Block,
            bool,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, GotoOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::Goto as u8 },
                ReduceGotoContinuationExplicitTruncationReducer,
                *mut Block,
                bool,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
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
        let inputs = OperationT::<JSStackCheckOp>::inputs_mut_3(operation as *mut OperationT<JSStackCheckOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceJSStackCheckContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Context>, OptionalV<LazyFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        JSStackCheckOp::explode::<ReduceOperationClosureJSStackCheck, IdentityMapper, (), (), (), (), (), (), ()>(
            operation,
            ReduceOperationClosureJSStackCheck { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<LoadOp>::inputs_mut_3(operation as *mut OperationT<LoadOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        LoadOp::explode::<ReduceOperationClosureLoad, IdentityMapper, (), ()>(
            operation,
            ReduceOperationClosureLoad { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Word64>,
        args_3: V<Word64>,
        args_4: V<Word32>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_data_view_element_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadDataViewElementOp>::inputs_mut_6(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadDataViewElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word64>, V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, LoadDataViewElementOp>::explode_4::<
            ReduceOperationClosureLoadDataViewElement,
            IdentityMapper,
            OpIndex,
            integer_sequence_4<usize>,
            integer_sequence_1,
            1,
            2,
            3,
            0,
            tuple_1_5,
            ExternalArrayType,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, LoadDataViewElementOp>,
            ReduceOperationClosureLoadDataViewElement { this_: this, _of: std::marker::PhantomData },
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
        args_9: LazyDeoptOnThrow,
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
        let inputs = OperationT::<LoadDictionaryFieldOp>::inputs_mut_6(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadDictionaryFieldContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSReceiver>, V<Object>, V<Context>, V<LazyFrameState>, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, LoadDictionaryFieldOp>::explode_6::<
            ReduceOperationClosureLoadDictionaryField,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, LoadDictionaryFieldOp>,
            ReduceOperationClosureLoadDictionaryField { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer(
        this: *mut Self,
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_external_pointer_op(&raw mut (*this).storage, args, args_2);
        let reps = LoadExternalPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadExternalPointerOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadExternalPointerContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, ExternalPointerTag, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, LoadExternalPointerOp>::explode_2::<
            ReduceOperationClosureLoadExternalPointer,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleExternalPointerTagRange,
            CppHeapPointerTagRange,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, LoadExternalPointerOp>,
            ReduceOperationClosureLoadExternalPointer { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_load_field_by_index(this: *mut Self, args: V<Object>, args_2: V<Word32>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            Word32,
            LoadFieldByIndexOp,
            { OperationT::<LoadFieldByIndexOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = LoadFieldByIndexOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadFieldByIndexOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadFieldByIndexContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, LoadFieldByIndexOp>::explode_2::<
            ReduceOperationClosureLoadFieldByIndex,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadFieldByIndexOp>,
            ReduceOperationClosureLoadFieldByIndex { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_message(this: *mut Self, args: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_3::<Word64, LoadMessageOp, { OperationT::<LoadMessageOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = LoadMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadMessageOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadMessageContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, LoadMessageOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::LoadMessage as u8 },
                ReduceLoadMessageContinuationVariableReducer,
                V<Word64>,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_0<usize>,
            IdentityMapper,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, LoadMessageOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::LoadMessage as u8 },
                ReduceLoadMessageContinuationVariableReducer,
                V<Word64>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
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
        let inputs = OperationT::<LoadRootRegisterOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadRootRegisterContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, LoadRootRegisterOp>::explode_6::<
            ReduceOperationClosureStackBottom<
                { Opcode::LoadRootRegister as u8 },
                ReduceLoadRootRegisterContinuationExplicitTruncationReducer,
            >,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, LoadRootRegisterOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::LoadRootRegister as u8 },
                ReduceLoadRootRegisterContinuationExplicitTruncationReducer,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_load_stack_argument(this: *mut Self, args: V<Object>, args_2: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            Word64,
            LoadStackArgumentOp,
            { OperationT::<LoadStackArgumentOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = LoadStackArgumentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadStackArgumentOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadStackArgumentContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, LoadStackArgumentOp>::explode_2::<
            ReduceOperationClosureLoadStackArgument,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadStackArgumentOp>,
            ReduceOperationClosureLoadStackArgument { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<LoadStackPointerOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadStackPointerContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, LoadStackPointerOp>::explode_6::<
            ReduceOperationClosureStackBottom<
                { Opcode::LoadStackPointer as u8 },
                ReduceLoadStackPointerContinuationVariableReducer,
            >,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, LoadStackPointerOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::LoadStackPointer as u8 },
                ReduceLoadStackPointerContinuationVariableReducer,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_trusted_pointer_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadTrustedPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadTrustedPointerOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadTrustedPointerContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<HeapObject>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, LoadTrustedPointerOp>::explode_4::<
            ReduceOperationClosureLoadTrustedPointer,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            1,
            0,
            1,
            2,
            LoadOpKind,
            CppHeapPointerTagRange,
            i32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadTrustedPointerOp>,
            ReduceOperationClosureLoadTrustedPointer { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_load_typed_element(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<Word64>,
        args_4: V<Word64>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_typed_element_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadTypedElementOp>::inputs_mut_6(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceLoadTypedElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, LoadTypedElementOp>::explode_4::<
            ReduceOperationClosureLoadTypedElement,
            IdentityMapper,
            OpIndex,
            integer_sequence_4<usize>,
            integer_sequence_1,
            1,
            2,
            3,
            0,
            tuple_1_5,
            ExternalArrayType,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, LoadTypedElementOp>,
            ReduceOperationClosureLoadTypedElement { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<
            MajorGCForCompilerTestingOp,
            { OperationT::<MajorGCForCompilerTestingOp>::OPCODE as u8 },
        >(&raw mut (*this).storage);
        let reps = MajorGCForCompilerTestingOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<MajorGCForCompilerTestingOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceMajorGCForCompilerTestingContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, MajorGCForCompilerTestingOp>::explode_6::<
            ReduceOperationClosureStackBottom<
                { Opcode::MajorGCForCompilerTesting as u8 },
                ReduceMajorGCForCompilerTestingContinuationVariableReducer,
            >,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, MajorGCForCompilerTestingOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::MajorGCForCompilerTesting as u8 },
                ReduceMajorGCForCompilerTestingContinuationVariableReducer,
            > {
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
        let inputs = OperationT::<MakeTupleOp>::inputs_mut_3(operation as *mut OperationT<MakeTupleOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceMakeTupleContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ConstVector<V<Any>>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        MakeTupleOp::explode::<ReduceOperationClosureMakeTuple, IdentityMapper, (), (), (), (), (), (), ()>(
            operation,
            ReduceOperationClosureMakeTuple { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements(
        this: *mut Self,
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
        let inputs = OperationT::<MaybeGrowFastElementsOp>::inputs_mut_7(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceMaybeGrowFastElementsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word32>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<5, MaybeGrowFastElementsOp>::explode_8::<
            ReduceOperationClosureMaybeGrowFastElements,
            IdentityMapper,
            OpIndex,
            integer_sequence_5<usize>,
            integer_sequence_2<usize>,
            2,
            3,
            4,
            0,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<5, MaybeGrowFastElementsOp>,
            ReduceOperationClosureMaybeGrowFastElements { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<MemoryBarrierOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceMemoryBarrierContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, MemoryBarrierOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::MemoryBarrier as u8 },
                ReduceMemoryBarrierContinuationVariableReducer,
                AtomicMemoryOrder,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_1,
            IdentityMapper,
            tuple_1_6,
            AtomicMemoryOrder,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, MemoryBarrierOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::MemoryBarrier as u8 },
                ReduceMemoryBarrierContinuationVariableReducer,
                AtomicMemoryOrder,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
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
        let inputs = OperationT::<NewArgumentsElementsOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceNewArgumentsElementsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Smi>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, NewArgumentsElementsOp>::explode::<
            ReduceOperationClosureNewArgumentsElements,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleCreateArgumentsType,
            CreateArgumentsType,
            i32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, NewArgumentsElementsOp>,
            ReduceOperationClosureNewArgumentsElements { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array(
        this: *mut Self,
        args: V<Word64>,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_3::<
            Word64,
            NewArrayOpKind,
            AllocationType,
            NewArrayOp,
            { OperationT::<NewArrayOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = NewArrayOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<NewArrayOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceNewArrayContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, NewArrayOp>::explode::<
            ReduceOperationClosureNewArray,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleNewArrayOpKind,
            NewArrayOpKind,
            AllocationType,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, NewArrayOp>,
            ReduceOperationClosureNewArray { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_new_cons_string(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<String>,
        args_3: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_usize::<
            Word32,
            String,
            String,
            NewConsStringOp,
            { OperationT::<NewConsStringOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = NewConsStringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<NewConsStringOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceNewConsStringContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, V<String>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, NewConsStringOp>::explode::<
            ReduceOperationClosureNewConsString,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, NewConsStringOp>,
            ReduceOperationClosureNewConsString { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<ObjectIsOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceObjectIsContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_object(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ObjectIsOp>::explode::<
            ReduceOperationClosureObjectIs,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleObjectIsOpKind,
            ObjectIsOpKind,
            ObjectIsOpInputAssumptions,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ObjectIsOp>,
            ReduceOperationClosureObjectIs { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<ObjectIsNumericValueOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceObjectIsNumericValueContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ObjectIsNumericValueOp>::explode::<
            ReduceOperationClosureObjectIsNumericValue,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleNumericKind,
            NumericKind,
            FloatRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ObjectIsNumericValueOp>,
            ReduceOperationClosureObjectIsNumericValue { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<OsrValueOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceOsrValueContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, OsrValueOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::OsrValue as u8 },
                ReduceOsrValueContinuationVariableReducer,
                i32,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_1,
            IdentityMapper,
            tuple_1_3,
            i32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, OsrValueOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::OsrValue as u8 },
                ReduceOsrValueContinuationVariableReducer,
                i32,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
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
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_2::<
            N,
            OverflowCheckedBinopOpKind,
            OverflowCheckedBinopOp,
            { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = OverflowCheckedBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<OverflowCheckedBinopOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<WordWithBits<N>>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, OverflowCheckedBinopOp>::explode_3::<
            ReduceOperationClosure_2<
                { Opcode::OverflowCheckedBinop as u8 },
                ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                OverflowCheckedBinopOpKind,
                WordRepresentation,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            TupleOverflowCheckedBinopOpKind,
            OverflowCheckedBinopOpKind,
            WordRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, OverflowCheckedBinopOp>,
            ReduceOperationClosure_2::<
                { Opcode::OverflowCheckedBinop as u8 },
                ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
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
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_representation::<
            N,
            OverflowCheckedUnaryOpKind,
            OverflowCheckedUnaryOp,
            { OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = OverflowCheckedUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<OverflowCheckedUnaryOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceOverflowCheckedUnaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<WordWithBits<N>>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, OverflowCheckedUnaryOp>::explode::<
            ReduceOperationClosure<
                { Opcode::OverflowCheckedUnary as u8 },
                ReduceOverflowCheckedUnaryContinuationVariableReducer,
                V<WordWithBits<N>>,
                OverflowCheckedUnaryOpKind,
                WordRepresentation,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleOverflowCheckedUnaryOpKind,
            OverflowCheckedUnaryOpKind,
            WordRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, OverflowCheckedUnaryOp>,
            ReduceOperationClosure::<
                { Opcode::OverflowCheckedUnary as u8 },
                ReduceOverflowCheckedUnaryContinuationVariableReducer,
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
        let inputs = OperationT::<ParameterOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceParameterContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, ParameterOp>::explode::<
            ReduceOperationClosureParameter,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            2,
            RegisterRepresentation,
            *const i8,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, ParameterOp>,
            ReduceOperationClosureParameter { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<PendingLoopPhiOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReducePendingLoopPhiContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, PendingLoopPhiOp>::explode_2::<
            ReduceOperationClosureGraphEmitter<
                { Opcode::PendingLoopPhi as u8 },
                ReducePendingLoopPhiContinuationExplicitTruncationReducer,
                OpIndex,
                RegisterRepresentation,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleRegisterRepresentation,
            RegisterRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, PendingLoopPhiOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::PendingLoopPhi as u8 },
                ReducePendingLoopPhiContinuationExplicitTruncationReducer,
                OpIndex,
                RegisterRepresentation,
            > {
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
        let inputs = OperationT::<PhiOp>::inputs_mut_3(operation as *mut OperationT<PhiOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReducePhiContinuationExplicitTruncationReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce::<RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
            >, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        PhiOp::explode(
            operation,
            ReduceOperationClosurePhi { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<PrepareForLoopOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReducePrepareForLoopContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, PrepareForLoopOp>::explode_2::<
            ReduceOperationClosurePrepareForLoop,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleFeedbackSource,
            FeedbackSource,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, PrepareForLoopOp>,
            ReduceOperationClosurePrepareForLoop { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<ProjectionOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceProjectionContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Any>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ProjectionOp>::explode::<
            ReduceOperationClosureProjection,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleU16RegisterRepresentation,
            u16,
            RegisterRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ProjectionOp>,
            ReduceOperationClosureProjection { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<RetainOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceRetainContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, RetainOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::Retain as u8 },
                ReduceRetainContinuationVariableReducer,
                V<Object>,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_0<usize>,
            IdentityMapper,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, RetainOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::Retain as u8 },
                ReduceRetainContinuationVariableReducer,
                V<Object>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_return(this: *mut Self, args: V<Word32>, args_2: ConstVector<OpIndex>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            Word32,
            ConstVector<OpIndex>,
            ReturnOp,
            { OperationT::<ReturnOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = ReturnOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ReturnOp>::inputs_mut_3(operation as *mut OperationT<ReturnOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceReturnContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, ConstVector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        ReturnOp::explode::<ReduceOperationClosureReturn, IdentityMapper, (), (), (), (), (), ()>(
            operation,
            ReduceOperationClosureReturn { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<RttCanonOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceRttCanonContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<FixedArray>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, RttCanonOp>::explode_2::<
            ReduceOperationClosureRttCanon,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleModuleTypeIndex,
            ModuleTypeIndex,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, RttCanonOp>,
            ReduceOperationClosureRttCanon { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<RuntimeAbortOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceRuntimeAbortContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, RuntimeAbortOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::RuntimeAbort as u8 },
                ReduceRuntimeAbortContinuationVariableReducer,
                AbortReason,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_1,
            IdentityMapper,
            TupleAbortReason,
            AbortReason,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, RuntimeAbortOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::RuntimeAbort as u8 },
                ReduceRuntimeAbortContinuationVariableReducer,
                AbortReason,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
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
        let inputs = OperationT::<SameValueOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSameValueContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, SameValueOp>::explode::<
            ReduceOperationClosureSameValue,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_1,
            IdentityMapper,
            1,
            0,
            TupleSameValueOpMode,
            SameValueOpMode,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, SameValueOp>,
            ReduceOperationClosureSameValue { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_select<T: Copy, U: Copy>(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<T>,
        args_3: V<U>,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperationWord32Undefined<T, U, V<T>, V<U>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            <*mut SmallVector<usize, 32> as CreateOperationWord32Undefined<T, U, V<T>, V<U>>>::create_operation(
                &raw mut (*this).storage,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            );
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<SelectOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSelectContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, V<T>, V<U>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, SelectOp>::explode_7::<
            ReduceOperationClosureV<
                { Opcode::Select as u8 },
                ReduceSelectContinuationExplicitTruncationReducer,
                V<Word32>,
                V<T>,
                V<U>,
                RegisterRepresentation,
                BranchHint,
                SelectOpImplementation,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence<usize>,
            2,
            0,
            1,
            2,
            RegisterRepresentation,
            BranchHint,
            SelectOpImplementation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, SelectOp>,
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
        let inputs = OperationT::<SetContinuationPreservedEmbedderDataOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, SetContinuationPreservedEmbedderDataOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::SetContinuationPreservedEmbedderData as u8 },
                ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer,
                V<Object>,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_0<usize>,
            IdentityMapper,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, SetContinuationPreservedEmbedderDataOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::SetContinuationPreservedEmbedderData as u8 },
                ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer,
                V<Object>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_set_stack_pointer(this: *mut Self, args: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_set_stack_pointer_op(&raw mut (*this).storage, args);
        let reps = SetStackPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<SetStackPointerOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSetStackPointerContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, SetStackPointerOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::SetStackPointer as u8 },
                ReduceSetStackPointerContinuationVariableReducer,
                V<Word64>,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_0<usize>,
            IdentityMapper,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, SetStackPointerOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::SetStackPointer as u8 },
                ReduceSetStackPointerContinuationVariableReducer,
                V<Word64>,
            > {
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
        args_2: V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperationWord32<T, V<T>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperationWord32<T, V<T>>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ShiftOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceShiftContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<T>, V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ShiftOp>::explode_3::<
            ReduceOperationClosure_2<
                { Opcode::Shift as u8 },
                ReduceShiftContinuationExplicitTruncationReducer,
                V<T>,
                V<Word32>,
                ShiftOpKind,
                WordRepresentation,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            TupleShiftOpKind,
            ShiftOpKind,
            WordRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, ShiftOp>,
            ReduceOperationClosure_2::<
                { Opcode::Shift as u8 },
                ReduceShiftContinuationExplicitTruncationReducer,
                V<T>,
                V<Word32>,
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
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            Simd128,
            Simd128,
            Simd128BinopOpKind,
            Simd128BinopOp,
            { OperationT::<Simd128BinopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = Simd128BinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128BinopOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSimd128BinopContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Simd128>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Simd128BinopOp>::explode::<
            ReduceOperationClosureSimd128Binop,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_1,
            IdentityMapper,
            1,
            0,
            TupleSimd128BinopOpKind,
            Simd128BinopOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, Simd128BinopOp>,
            ReduceOperationClosureSimd128Binop { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            Simd128,
            Simd128ExtractLaneOpKind,
            u8,
            Simd128ExtractLaneOp,
            { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = Simd128ExtractLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128ExtractLaneOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Simd128>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128ExtractLaneOp>::explode::<
            ReduceOperationClosureSimd128ExtractLane,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleSimd128ExtractLaneOpKind,
            Simd128ExtractLaneOpKind,
            u8,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128ExtractLaneOp>,
            ReduceOperationClosureSimd128ExtractLane { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Any>,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_simd128_replace_lane_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = Simd128ReplaceLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128ReplaceLaneOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSimd128ReplaceLaneContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Simd128>, V<Any>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Simd128ReplaceLaneOp>::explode_3::<
            ReduceOperationClosureSimd128ReplaceLane,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            TupleSimd128ReplaceLaneOpKind,
            Simd128ReplaceLaneOpKind,
            u8,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, Simd128ReplaceLaneOp>,
            ReduceOperationClosureSimd128ReplaceLane { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Word32>,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            Simd128,
            Word32,
            Simd128ShiftOpKind,
            Simd128ShiftOp,
            { OperationT::<Simd128ShiftOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = Simd128ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128ShiftOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSimd128ShiftContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Simd128>, V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), (), (), AssemblerSimplifiedOptimizationReducer, (), (), (), (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Simd128ShiftOp>::explode::<
            ReduceOperationClosureSimd128Shift,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_1,
            IdentityMapper,
            1,
            0,
            TupleSimd128ShiftOpKind,
            Simd128ShiftOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, Simd128ShiftOp>,
            ReduceOperationClosureSimd128Shift { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<Simd128SplatOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSimd128SplatContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Any>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), (), (), AssemblerSimplifiedOptimizationReducer, (), (), (), (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128SplatOp>::explode_2::<
            ReduceOperationClosureSimd128Splat,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleSimd128SplatOpKind,
            Simd128SplatOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128SplatOp>,
            ReduceOperationClosureSimd128Splat { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: V<Simd128>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_4::<
            Simd128,
            Simd128,
            Simd128,
            Simd128TernaryOpKind,
            Simd128TernaryOp,
            { OperationT::<Simd128TernaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = Simd128TernaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128TernaryOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSimd128TernaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Simd128>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, Simd128TernaryOp>::explode_3::<
            ReduceOperationClosureSimd128Ternary,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_1,
            1,
            2,
            0,
            TupleSimd128TernaryOpKind,
            Simd128TernaryOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, Simd128TernaryOp>,
            ReduceOperationClosureSimd128Ternary { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_simd128_test(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128TestOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            Simd128,
            Simd128TestOpKind,
            Simd128TestOp,
            { OperationT::<Simd128TestOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Simd128TestOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128TestOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSimd128TestContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Simd128>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128TestOp>::explode_2::<
            ReduceOperationClosureSimd128Test,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleSimd128TestOpKind,
            Simd128TestOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128TestOp>,
            ReduceOperationClosureSimd128Test { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_simd128_unary(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            Simd128,
            Simd128UnaryOpKind,
            Simd128UnaryOp,
            { OperationT::<Simd128UnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Simd128UnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128UnaryOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSimd128UnaryContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Simd128>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128UnaryOp>::explode_2::<
            ReduceOperationClosureSimd128Unary,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleSimd128UnaryOpKind,
            Simd128UnaryOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128UnaryOp>,
            ReduceOperationClosureSimd128Unary { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than(
        this: *mut Self,
        args: V<Word64>,
        args_2: StackCheckKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            Word64,
            StackCheckKind,
            StackPointerGreaterThanOp,
            { OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StackPointerGreaterThanOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StackPointerGreaterThanOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStackPointerGreaterThanContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, StackPointerGreaterThanOp>::explode_2::<
            ReduceOperationClosureStackPointerGreaterThan,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleStackCheckKind,
            StackCheckKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, StackPointerGreaterThanOp>,
            ReduceOperationClosureStackPointerGreaterThan { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_stack_slot_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StackSlotOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StackSlotOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStackSlotContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, StackSlotOp>::explode::<
            ReduceOperationClosureStackSlot,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence<usize>,
            IdentityMapper,
            1,
            2,
            i32,
            bool,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, StackSlotOp>,
            ReduceOperationClosureStackSlot { this_: this, _of: std::marker::PhantomData },
            mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_static_assert(this: *mut Self, args: V<Word32>, args_2: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            Word32,
            *const i8,
            StaticAssertOp,
            { OperationT::<StaticAssertOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StaticAssertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StaticAssertOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStaticAssertContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, StaticAssertOp>::explode_2::<
            ReduceOperationClosureStaticAssert,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            tuple_1<*const i8>,
            *const i8,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, StaticAssertOp>,
            ReduceOperationClosureStaticAssert { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<StoreOp>::inputs_mut_3(operation as *mut OperationT<StoreOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStoreContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
        }
        let mut mapper = rt::room!(IdentityMapper);
        StoreOp::explode::<ReduceOperationClosureStore, IdentityMapper, (), ()>(
            operation,
            ReduceOperationClosureStore { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Word64>,
        args_3: V<Word64>,
        args_4: OpIndex,
        args_5: V<Word32>,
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
        let inputs = OperationT::<StoreDataViewElementOp>::inputs_mut_7(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStoreDataViewElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word64>, V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<5, StoreDataViewElementOp>::explode_7::<
            ReduceOperationClosureStoreDataViewElement,
            IdentityMapper,
            OpIndex,
            integer_sequence_5<usize>,
            integer_sequence_1,
            2,
            3,
            4,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<5, StoreDataViewElementOp>,
            ReduceOperationClosureStoreDataViewElement { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_store_message(this: *mut Self, args: V<Word64>, args_2: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            Word64,
            Object,
            StoreMessageOp,
            { OperationT::<StoreMessageOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StoreMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StoreMessageOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStoreMessageContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word64>, V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StoreMessageOp>::explode_2::<
            ReduceOperationClosureStoreMessage,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StoreMessageOp>,
            ReduceOperationClosureStoreMessage { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<Word64>,
        args_4: V<Word64>,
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
        let inputs = OperationT::<StoreTypedElementOp>::inputs_mut_7(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStoreTypedElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<5, StoreTypedElementOp>::explode_7::<
            ReduceOperationClosureStoreTypedElement,
            IdentityMapper,
            OpIndex,
            integer_sequence_5<usize>,
            integer_sequence_1,
            2,
            3,
            4,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<5, StoreTypedElementOp>,
            ReduceOperationClosureStoreTypedElement { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at(
        this: *mut Self,
        args: V<String>,
        args_2: V<Word64>,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            String,
            Word64,
            StringAtOpKind,
            StringAtOp,
            { OperationT::<StringAtOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringAtOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringAtContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringAtOp>::explode::<
            ReduceOperationClosureStringAt,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_1,
            IdentityMapper,
            1,
            0,
            TupleStringAtOpKind,
            StringAtOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringAtOp>,
            ReduceOperationClosureStringAt { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<StringComparisonOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringComparisonContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringComparisonOp>::explode::<
            ReduceOperationClosureStringComparison,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_1,
            IdentityMapper,
            1,
            0,
            TupleStringComparisonOpKind,
            StringComparisonOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringComparisonOp>,
            ReduceOperationClosureStringComparison { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<StringConcatOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringConcatContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Smi>, V<String>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringConcatOp>::explode::<
            ReduceOperationClosureStringConcat,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringConcatOp>,
            ReduceOperationClosureStringConcat { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_string_from_code_point_at(
        this: *mut Self,
        args: V<String>,
        args_2: V<Word64>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            String,
            Word64,
            StringFromCodePointAtOp,
            { OperationT::<StringFromCodePointAtOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StringFromCodePointAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringFromCodePointAtOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringFromCodePointAtContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringFromCodePointAtOp>::explode_2::<
            ReduceOperationClosureStringFromCodePointAt,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringFromCodePointAtOp>,
            ReduceOperationClosureStringFromCodePointAt { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<StringIndexOfOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringIndexOfContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, V<Smi>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringIndexOfOp>::explode::<
            ReduceOperationClosureStringIndexOf,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringIndexOfOp>,
            ReduceOperationClosureStringIndexOf { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<StringLengthOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringLengthContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, StringLengthOp>::explode_5::<
            ReduceOperationClosureGraphEmitter_2<
                { Opcode::StringLength as u8 },
                ReduceStringLengthContinuationExplicitTruncationReducer,
                V<String>,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_0<usize>,
            IdentityMapper,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, StringLengthOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::StringLength as u8 },
                ReduceStringLengthContinuationExplicitTruncationReducer,
                V<String>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl(
        this: *mut Self,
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
        let inputs = OperationT::<StringLocaleCompareIntlOp>::inputs_mut_string_locale_compare_intl_op(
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringLocaleCompareIntlContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSFunction>, V<Object>, V<Union<String, Undefined>>, V<LazyFrameState>, V<Context>, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<6, StringLocaleCompareIntlOp>::explode_8::<
            ReduceOperationClosureStringLocaleCompareIntl,
            IdentityMapper,
            OpIndex,
            integer_sequence_6,
            integer_sequence_1,
            2,
            3,
            4,
            5,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<6, StringLocaleCompareIntlOp>,
            ReduceOperationClosureStringLocaleCompareIntl { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<StringOrOddballStrictEqualOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringOrOddballStrictEqualContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringOrOddballStrictEqualOp>::explode_2::<
            ReduceOperationClosureStringOrOddballStrictEqual,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringOrOddballStrictEqualOp>,
            ReduceOperationClosureStringOrOddballStrictEqual { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_substring(
        this: *mut Self,
        args: V<String>,
        args_2: V<Word32>,
        args_3: V<Word32>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_usize::<
            String,
            Word32,
            Word32,
            StringSubstringOp,
            { OperationT::<StringSubstringOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringSubstringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringSubstringOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringSubstringContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringSubstringOp>::explode::<
            ReduceOperationClosureStringSubstring,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            2,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringSubstringOp>,
            ReduceOperationClosureStringSubstring { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        this: *mut Self,
        args: V<String>,
        args_2: V<LazyFrameState>,
        args_3: V<Context>,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_string_to_case_intl_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = StringToCaseIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringToCaseIntlOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceStringToCaseIntlContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, V<LazyFrameState>, V<Context>, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringToCaseIntlOp>::explode_4::<
            ReduceOperationClosureStringToCaseIntl,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_2<usize>,
            1,
            2,
            0,
            1,
            TupleStringToCaseIntlOpKind,
            StringToCaseIntlOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringToCaseIntlOp>,
            ReduceOperationClosureStringToCaseIntl { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_switch(
        this: *mut Self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_switch_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = SwitchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<SwitchOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceSwitchContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, SwitchOp>::explode_3::<
            ReduceOperationClosureSwitch,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence<usize>,
            0,
            1,
            2,
            Vector<SwitchOpCase>,
            *mut Block,
            BranchHint,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, SwitchOp>,
            ReduceOperationClosureSwitch { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<TaggedBitcastOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTaggedBitcastContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TaggedBitcastOp>::explode_3::<
            ReduceOperationClosureTaggedBitcast,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence<usize>,
            0,
            1,
            2,
            RegisterRepresentation,
            RegisterRepresentation,
            TaggedBitcastOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TaggedBitcastOp>,
            ReduceOperationClosureTaggedBitcast { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_tail_call_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = TailCallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TailCallOp>::inputs_mut_3(operation as *mut OperationT<TailCallOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTailCallContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<CallTarget>, ConstVector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        TailCallOp::explode::<ReduceOperationClosureTailCall, IdentityMapper, (), (), (), (), (), (), ()>(
            operation,
            ReduceOperationClosureTailCall { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element(
        this: *mut Self,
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
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = TransitionAndStoreArrayElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TransitionAndStoreArrayElementOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTransitionAndStoreArrayElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSArray>, V<Word64>, V<Any>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, TransitionAndStoreArrayElementOp>::explode_7::<
            ReduceOperationClosureTransitionAndStoreArrayElement,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence<usize>,
            2,
            0,
            1,
            2,
            TransitionAndStoreArrayElementOpKind,
            MaybeHandle<Map>,
            MaybeHandle<Map>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, TransitionAndStoreArrayElementOp>,
            ReduceOperationClosureTransitionAndStoreArrayElement { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<TransitionElementsKindOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTransitionElementsKindContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<HeapObject>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TransitionElementsKindOp>::explode_2::<
            ReduceOperationClosureTransitionElementsKind,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleElementsTransition,
            ElementsTransition,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TransitionElementsKindOp>,
            ReduceOperationClosureTransitionElementsKind { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<TransitionElementsKindOrCheckMapOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<HeapObject>, V<Map>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, TransitionElementsKindOrCheckMapOp>::explode_3::<
            ReduceOperationClosureTransitionElementsKindOrCheckMap,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_1,
            1,
            2,
            0,
            TupleElementsTransitionWithMultipleSources,
            ElementsTransitionWithMultipleSources,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, TransitionElementsKindOrCheckMapOp>,
            ReduceOperationClosureTransitionElementsKindOrCheckMap { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if(
        this: *mut Self,
        args: V<Word32>,
        args_2: OptionalV<EagerFrameState>,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_trap_if_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = TrapIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TrapIfOp>::inputs_mut_3(operation as *mut OperationT<TrapIfOp>);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTrapIfContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, OptionalV<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        TrapIfOp::explode::<ReduceOperationClosureTrapIf, IdentityMapper, (), ()>(
            operation,
            ReduceOperationClosureTrapIf { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            JSPrimitive,
            TruncateJSPrimitiveToUntaggedOpUntaggedKind,
            TruncateJSPrimitiveToUntaggedOpInputAssumptions,
            TruncateJSPrimitiveToUntaggedOp,
            { OperationT::<TruncateJSPrimitiveToUntaggedOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = TruncateJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TruncateJSPrimitiveToUntaggedOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_js_primitive(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TruncateJSPrimitiveToUntaggedOp>::explode::<
            ReduceOperationClosureTruncateJSPrimitiveToUntagged,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleUntaggedKind_2,
            TruncateJSPrimitiveToUntaggedOpUntaggedKind,
            TruncateJSPrimitiveToUntaggedOpInputAssumptions,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TruncateJSPrimitiveToUntaggedOp>,
            ReduceOperationClosureTruncateJSPrimitiveToUntagged { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        args: V<JSPrimitive>,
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
        let inputs = OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_js_primitive(args, args_2, args_3, args_4)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, TruncateJSPrimitiveToWord32OrDeoptOp>::explode_3::<
            ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            TupleJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            FeedbackSource,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, TruncateJSPrimitiveToWord32OrDeoptOp>,
            ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change(
        this: *mut Self,
        args: V<Float>,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_try_change_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = TryChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TryChangeOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTryChangeContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Float>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TryChangeOp>::explode_3::<
            ReduceOperationClosureTryChange,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence<usize>,
            0,
            1,
            2,
            TryChangeOpKind,
            FloatRepresentation,
            WordRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TryChangeOp>,
            ReduceOperationClosureTryChange { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<TypedArrayLengthOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceTypedArrayLengthContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSTypedArray>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TypedArrayLengthOp>::explode_2::<
            ReduceOperationClosureTypedArrayLength,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleElementsKind,
            ElementsKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TypedArrayLengthOp>,
            ReduceOperationClosureTypedArrayLength { this_: this, _of: std::marker::PhantomData },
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
        let inputs = OperationT::<UnreachableOp>::inputs_mut_4(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceUnreachableContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, UnreachableOp>::explode_6::<
            ReduceOperationClosureStackBottom<
                { Opcode::Unreachable as u8 },
                ReduceUnreachableContinuationExplicitTruncationReducer,
            >,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, UnreachableOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::Unreachable as u8 },
                ReduceUnreachableContinuationExplicitTruncationReducer,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let inputs = OperationT::<WeakCollectionGetOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceWeakCollectionGetContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSWeakCollection>, V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, WeakCollectionGetOp>::explode_2::<
            ReduceOperationClosureWeakCollectionGet,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, WeakCollectionGetOp>,
            ReduceOperationClosureWeakCollectionGet { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: V<Word32>,
        args_4: V<Word32>,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_word32_pair_binop_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = Word32PairBinopOp::inputs_rep(operation, &raw const (*this).inputs_rep_storage);
        let inputs = OperationT::<Word32PairBinopOp>::inputs_mut_6(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceWord32PairBinopContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, Word32PairBinopOp>::explode_4::<
            ReduceOperationClosureWord32PairBinop,
            IdentityMapper,
            OpIndex,
            integer_sequence_4<usize>,
            integer_sequence_1,
            1,
            2,
            3,
            0,
            TupleWord32PairBinopOpKind,
            Word32PairBinopOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, Word32PairBinopOp>,
            ReduceOperationClosureWord32PairBinop { this_: this, _of: std::marker::PhantomData },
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
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_2::<
            N,
            WordBinopOpKind,
            WordBinopOp,
            { OperationT::<WordBinopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = WordBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<WordBinopOp>::inputs_mut_2(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceWordBinopContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<WordWithBits<N>>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, WordBinopOp>::explode_3::<
            ReduceOperationClosure_2<
                { Opcode::WordBinop as u8 },
                ReduceWordBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                WordBinopOpKind,
                WordRepresentation,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_2<usize>,
            1,
            0,
            1,
            TupleWordBinopOpKind,
            WordBinopOpKind,
            WordRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, WordBinopOp>,
            ReduceOperationClosure_2::<
                { Opcode::WordBinop as u8 },
                ReduceWordBinopContinuationExplicitTruncationReducer,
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
        let inputs = OperationT::<WordBinopDeoptOnOverflowOp>::inputs_mut_5(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceWordBinopDeoptOnOverflowContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_word(args, args_2, args_3, args_4, args_5, args_6, args_7)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, WordBinopDeoptOnOverflowOp>::explode_8::<
            ReduceOperationClosureWordBinopDeoptOnOverflow,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_4<usize>,
            2,
            0,
            1,
            2,
            3,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, WordBinopDeoptOnOverflowOp>,
            ReduceOperationClosureWordBinopDeoptOnOverflow { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_representation::<
            N,
            WordUnaryOpKind,
            WordUnaryOp,
            { OperationT::<WordUnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = WordUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<WordUnaryOp>::inputs_mut(&raw mut (*operation).base.base);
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
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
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
            return ReduceWordUnaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<WordWithBits<N>>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, WordUnaryOp>::explode::<
            ReduceOperationClosure<
                { Opcode::WordUnary as u8 },
                ReduceWordUnaryContinuationVariableReducer,
                V<WordWithBits<N>>,
                WordUnaryOpKind,
                WordRepresentation,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_2<usize>,
            IdentityMapper,
            0,
            1,
            TupleWordUnaryOpKind,
            WordUnaryOpKind,
            WordRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, WordUnaryOp>,
            ReduceOperationClosure::<
                { Opcode::WordUnary as u8 },
                ReduceWordUnaryContinuationVariableReducer,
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
pub struct ReduceOperationClosure<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureGraphEmitter<const OPCODE: u8, Continuation, Ts0, Ts1> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure_3<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure_4<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureV<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure_2<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureGraphEmitter_2<const OPCODE: u8, Continuation, Ts0> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureStackBottom<const OPCODE: u8, Continuation> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<Continuation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureStore {
    pub this_: *mut ExplicitTruncationReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureVV<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureAtomicWord32Pair {
    pub this_: *mut ExplicitTruncationReducer,
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::Unreachable as u8 },
        ReduceUnreachableContinuationExplicitTruncationReducer,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        ReduceUnreachableContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>()
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::CatchBlockBegin as u8 },
        ReduceCatchBlockBeginContinuationVariableReducer,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        ReduceCatchBlockBeginContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, List1, ()>().base
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::LoadStackPointer as u8 },
        ReduceLoadStackPointerContinuationVariableReducer,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        ReduceLoadStackPointerContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>()
    }
}

impl ReduceOperationClosureStackBottom<{ Opcode::DebugBreak as u8 }, ReduceDebugBreakContinuationVariableReducer> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        ReduceDebugBreakContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl
    ReduceOperationClosureStackBottom<
        { Opcode::MajorGCForCompilerTesting as u8 },
        ReduceMajorGCForCompilerTestingContinuationVariableReducer,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        ReduceMajorGCForCompilerTestingContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>()
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::LoadRootRegister as u8 },
        ReduceLoadRootRegisterContinuationExplicitTruncationReducer,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        ReduceLoadRootRegisterContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>()
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::GetContinuationPreservedEmbedderData as u8 },
        ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>()
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<{ Opcode::Comment as u8 }, ReduceCommentContinuationVariableReducer, *const i8>
{
    #[inline]
    pub unsafe fn call(this: *const Self, args: *const i8) -> OpIndex {
        ReduceCommentContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args)
    }
}

impl ReduceOperationClosureGraphEmitter_2<{ Opcode::OsrValue as u8 }, ReduceOsrValueContinuationVariableReducer, i32> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: i32) -> OpIndex {
        ReduceOsrValueContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
    }
}

impl ReduceOperationClosureStackSlot {
    #[inline]
    pub unsafe fn call(this: *const Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        ReduceStackSlotContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureParameter {
    #[inline]
    pub unsafe fn call(this: *const Self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> OpIndex {
        ReduceParameterContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ReduceOperationClosureFrameState {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        ReduceFrameStateContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosurePhi {
    #[inline]
    pub unsafe fn call(this: *const Self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        ReducePhiContinuationExplicitTruncationReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_explicit_truncation_reducer(args, args_2)
    }
}

impl ReduceOperationClosureMakeTuple {
    #[inline]
    pub unsafe fn call(this: *const Self, args: Vector<OpIndex>) -> OpIndex {
        ReduceMakeTupleContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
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
    pub unsafe fn call(this: *const Self, args: AbortReason) -> OpIndex {
        ReduceRuntimeAbortContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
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
    pub unsafe fn call(this: *const Self, args: AtomicMemoryOrder) -> OpIndex {
        ReduceMemoryBarrierContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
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
    pub unsafe fn call(this: *const Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        ReduceArgumentsLengthContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl
    ReduceOperationClosureGraphEmitter<
        { Opcode::Goto as u8 },
        ReduceGotoContinuationExplicitTruncationReducer,
        *mut Block,
        bool,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut Block, args_2: bool) -> OpIndex {
        ReduceGotoContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2).base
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
    pub unsafe fn call(this: *const Self, args: ConstantOpKind, args_2: ConstantOpStorage) -> OpIndex {
        ReduceConstantContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ConstantOpStorage, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2)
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
    pub unsafe fn call(this: *const Self, args: FrameConstantOpKind) -> OpIndex {
        ReduceFrameConstantContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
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
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        ReduceComparisonContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, RegisterRepresentation, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ReduceOperationClosureLoad {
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
        ReduceLoadContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceOperationClosureStore {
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
        ReduceStoreContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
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
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        ReducePendingLoopPhiContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ReduceOperationClosureTaggedBitcast {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        ReduceTaggedBitcastContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureCheckTurboshaftTypeOf {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        ReduceCheckTurboshaftTypeOfContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureLoadTypedElement {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ReduceLoadTypedElementContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperationClosureStoreTypedElement {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ReduceStoreTypedElementContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceOperationClosureBigIntUnary {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        ReduceBigIntUnaryContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureBigIntComparison {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: BigIntComparisonOpKind) -> OpIndex {
        ReduceBigIntComparisonContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureBigIntBinop {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        ReduceBigIntBinopContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureJSStackCheck {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        ReduceJSStackCheckContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureRttCanon {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        ReduceRttCanonContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2)
    }
}

impl ReduceOperationClosureTransitionElementsKind {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        ReduceTransitionElementsKindContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureCompareMaps {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        ReduceCompareMapsContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureTransitionElementsKindOrCheckMap {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureCheckHomomorphic {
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
        ReduceCheckHomomorphicContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceOperationClosureCheckMaps {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ReduceCheckMapsContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceOperationClosureLoadTrustedPointer {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        ReduceLoadTrustedPointerContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperationClosureDoubleArrayMinMax {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        ReduceDoubleArrayMinMaxContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureTransitionAndStoreArrayElement {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        ReduceTransitionAndStoreArrayElementContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceOperationClosureStringLocaleCompareIntl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceStringLocaleCompareIntlContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceOperationClosureLoadDictionaryField {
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
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceLoadDictionaryFieldContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ReduceOperationClosureTypedArrayLength {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        ReduceTypedArrayLengthContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureWeakCollectionGet {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceWeakCollectionGetContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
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
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
    }
}

impl
    ReduceOperationClosureGraphEmitter_2<{ Opcode::Retain as u8 }, ReduceRetainContinuationVariableReducer, V<Object>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ReduceRetainContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
    }
}

impl ReduceOperationClosureConvert {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: ConvertOpKind, args_3: ConvertOpKind) -> OpIndex {
        ReduceConvertContinuationVariableReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_op_index(args, args_2, args_3)
        .base
    }
}

impl ReduceOperationClosureObjectIsNumericValue {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        ReduceObjectIsNumericValueContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureObjectIs {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        ReduceObjectIsContinuationVariableReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_op_index(args, args_2, args_3)
    }
}

impl ReduceOperationClosureFindOrderedHashEntry {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureEnsureWritableFastElements {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceEnsureWritableFastElementsContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureSameValue {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex {
        ReduceSameValueContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureCheckEqualsInternalizedString {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceCheckEqualsInternalizedStringContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureMaybeGrowFastElements {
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
        ReduceMaybeGrowFastElementsContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceOperationClosureCheckedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Handle<FeedbackCell>) -> OpIndex {
        ReduceCheckedClosureContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceOperationClosureLoadFieldByIndex {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceLoadFieldByIndexContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureLoadStackArgument {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceLoadStackArgumentContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureStoreDataViewElement {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        ReduceStoreDataViewElementContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceOperationClosureLoadDataViewElement {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        ReduceLoadDataViewElementContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperationClosureNewArgumentsElements {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex {
        ReduceNewArgumentsElementsContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStringConcat {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceStringConcatContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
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
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ReduceAbortCSADcheckContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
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
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ReduceStringLengthContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
    }
}

impl ReduceOperationClosureStringOrOddballStrictEqual {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceStringOrOddballStrictEqualContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureStringComparison {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: StringComparisonOpKind) -> OpIndex {
        ReduceStringComparisonContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStringIndexOf {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceStringIndexOfContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStringToCaseIntl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        ReduceStringToCaseIntlContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperationClosureStringSubstring {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceStringSubstringContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStringFromCodePointAt {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceStringFromCodePointAtContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureStringAt {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        ReduceStringAtContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureConvertJSPrimitiveToUntagged {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureTruncateJSPrimitiveToUntagged {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_op_index(args, args_2, args_3)
        .base
    }
}

impl ReduceOperationClosureConvertJSPrimitiveToObject {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        ReduceConvertJSPrimitiveToObjectContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_op_index(args, args_2, args_3, args_4)
        .base
    }
}

impl ReduceOperationClosureProjection {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        ReduceProjectionContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureSimd128Splat {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        ReduceSimd128SplatContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureAtomicRMW {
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
        ReduceAtomicRMWContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ReduceOperationClosureDeoptimize {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex {
        ReduceDeoptimizeContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2)
    }
}

impl ReduceOperationClosurePrepareForLoop {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        ReducePrepareForLoopContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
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
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        ReduceChangeContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, RegisterRepresentation, RegisterRepresentation, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5)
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
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        ReduceFloatUnaryContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3)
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
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        ReduceFloatBinopContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureFloat64SameValue {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceFloat64SameValueContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureFastApiCall {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        ReduceFastApiCallContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, Vector<OpIndex>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceOperationClosureFloatIs {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex {
        ReduceFloatIsContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureTryChange {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceTryChangeContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureConvertUntaggedToJSPrimitive {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperationClosureChangeOrDeopt {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ReduceChangeOrDeoptContinuationVariableReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_op_index(args, args_2, args_3, args_4, args_5)
        .base
    }
}

impl ReduceOperationClosureConvertWordToSmiOrDeopt {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ReduceConvertWordToSmiOrDeoptContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperationClosureWordBinopDeoptOnOverflow {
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
        ReduceWordBinopDeoptOnOverflowContinuationVariableReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7)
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
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceShiftContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureTailCall {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        ReduceTailCallContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureCall {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        ReduceCallContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<Vector<OpIndex>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperationClosureSimd128ExtractLane {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex {
        ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureSimd128Test {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        ReduceSimd128TestContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureSimd128Unary {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        ReduceSimd128UnaryContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureSimd128ReplaceLane {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        ReduceSimd128ReplaceLaneContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureSimd128Binop {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex {
        ReduceSimd128BinopContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureSimd128Ternary {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        ReduceSimd128TernaryContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureSimd128Shift {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex {
        ReduceSimd128ShiftContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStaticAssert {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        ReduceStaticAssertContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureReturn {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        ReduceReturnContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureSwitch {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ReduceSwitchContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureLoadExternalPointer {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: CppHeapPointerTagRange) -> OpIndex {
        ReduceLoadExternalPointerContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, CppHeapPointerTagRange, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2)
    }
}

impl ReduceOperationClosureBranch {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        ReduceBranchContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureTrapIf {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        ReduceTrapIfContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4)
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
        this: *const Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ReduceOverflowCheckedUnaryContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureNewConsString {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        ReduceNewConsStringContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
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
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        ReduceSelectContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ReduceOperationClosureDeoptimizeIf {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        ReduceDeoptimizeIfContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureBitcastWord32PairToFloat64 {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceBitcastWord32PairToFloat64ContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2)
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
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
    }
}

impl ReduceOperationClosureWord32PairBinop {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        ReduceWord32PairBinopContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5)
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
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ReduceWordBinopContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4)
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
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ReduceWordUnaryContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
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
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ReduceSetStackPointerContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args)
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
    pub unsafe fn call(this: *const Self, args: OpIndex) -> OpIndex {
        ReduceLoadMessageContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args)
    }
}

impl ReduceOperationClosureAllocate {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        ReduceAllocateContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureStackPointerGreaterThan {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        ReduceStackPointerGreaterThanContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2)
    }
}

impl ReduceOperationClosureNewArray {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: NewArrayOpKind, args_3: AllocationType) -> OpIndex {
        ReduceNewArrayContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3)
    }
}

impl ReduceOperationClosureAtomicWord32Pair {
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
        ReduceAtomicWord32PairContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl ReduceOperationClosureStoreMessage {
    #[inline]
    pub unsafe fn call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        ReduceStoreMessageContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2)
    }
}

pub trait CreateOperationFloat32<T, Args3, Args4, Args0>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: Args0,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Args3,
        args_5: Args4,
    ) -> *mut ChangeOp;
}

pub trait CreateOperationWord<Args0, Args3>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: Args0,
        args_2: Args0,
        args_3: ComparisonOpKind,
        args_4: Args3,
    ) -> *mut ComparisonOp;
}

pub trait CreateOperation<Args1>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: ConstantOpKind,
        args_2: Args1,
    ) -> *mut ConstantOp;
}

pub trait CreateOperationWord32Undefined<T, U, Args1, Args2>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: V<Word32>,
        args_2: Args1,
        args_3: Args2,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> *mut SelectOp;
}

pub trait CreateOperationWord32<T, Args0>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: Args0,
        args_2: V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> *mut ShiftOp;
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsOpIndex_2<V<String>, ReduceAbortCSADcheckContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>) -> OpIndex = Self::reduce_operation_abort_csa_dcheck);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsWord64<V<Word64>, ReduceAllocateContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex = Self::reduce_operation_allocate);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsArgumentsLengthOpKind<ReduceArgumentsLengthContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex = Self::reduce_operation_arguments_length);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith9Args<V<Any>, V<Word64>, OpIndex, ReduceAtomicRMWContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Any>, args_2: V<Word64>, args_3: OpIndex, args_4: OpIndex, args_5: AtomicRMWOpBinOp, args_6: RegisterRepresentation, args_7: MemoryRepresentation, args_8: MemoryAccessKind, args_9: RegisterRepresentation) -> OpIndex = Self::reduce_operation_atomic_rmw);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith8ArgsOptionalOpIndex<V<Word64>, OptionalV<Word64>, OptionalV<Word32>, ReduceAtomicWord32PairContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>, args_2: OptionalV<Word64>, args_3: OptionalV<Word32>, args_4: OptionalV<Word32>, args_5: OptionalV<Word32>, args_6: OptionalV<Word32>, args_7: AtomicWord32PairOpKind, args_8: i32) -> OpIndex = Self::reduce_operation_atomic_word32_pair);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsBigint<V<BigInt>, V<EagerFrameState>, ReduceBigIntBinopContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<BigInt>, args_2: V<BigInt>, args_3: V<EagerFrameState>, args_4: BigIntBinopOpKind) -> OpIndex = Self::reduce_operation_bigint_binop);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsBigint<V<BigInt>, ReduceBigIntComparisonContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<BigInt>, args_2: V<BigInt>, args_3: BigIntComparisonOpKind) -> OpIndex = Self::reduce_operation_bigint_comparison);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsBigint<V<BigInt>, ReduceBigIntUnaryContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<BigInt>, args_2: BigIntUnaryOpKind) -> OpIndex = Self::reduce_operation_bigint_unary);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndex<V<Word32>, ReduceBitcastWord32PairToFloat64ContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: V<Word32>) -> OpIndex = Self::reduce_operation_bitcast_word32_pair_to_float64);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsOpIndexBlock<V<Word32>, ReduceBranchContinuationExplicitTruncationReducer, (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: *mut Block, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::reduce_operation_branch);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5ArgsCallTarget<ConstVector<OpIndex>, ReduceCallContinuationExplicitTruncationReducer, (), ()>: reduce_operation(this: *mut Self, args: V<CallTarget>, args_2: OptionalV<LazyFrameState>, args_3: ConstVector<OpIndex>, args_4: *const TSCallDescriptor, args_5: OpEffects) -> OpIndex = Self::reduce_operation_call);
rt::forward!(ExplicitTruncationReducer as ReduceOperation_19<ReduceCatchBlockBeginContinuationVariableReducer>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_catch_block_begin);

impl<T: Copy, Ts3: Copy, Ts4: Copy>
    ReduceOperationWith5Args<V<T>, Ts3, Ts4, ReduceChangeContinuationExplicitTruncationReducer, (), (), (), (), (), ()>
    for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperationFloat32<T, Ts3, Ts4, V<T>>,
    OperationT<ChangeOp>: MakeShadowyOpIndexChangeOpKind<ChangeOpKind, ChangeOpAssumption, Ts3, Ts4, ChangeOp>,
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

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5ArgsEagerFrameState<V<Untagged>, V<EagerFrameState>, ReduceChangeOrDeoptContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Untagged>, args_2: V<EagerFrameState>, args_3: ChangeOrDeoptOpKind, args_4: CheckForMinusZeroMode, args_5: FeedbackSource) -> OpIndex = Self::reduce_operation_change_or_deopt);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndex_2<V<Object>, V<EagerFrameState>, ReduceCheckEqualsInternalizedStringContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Object>, args_3: V<EagerFrameState>) -> OpIndex = Self::reduce_operation_check_equals_internalized_string);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7ArgsHeapObject<V<HeapObject>, V<EagerFrameState>, ReduceCheckHomomorphicContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: V<EagerFrameState>, args_3: NameRef, args_4: WeakHomomorphicFixedArrayRef, args_5: i32, args_6: bool, args_7: FeedbackSource) -> OpIndex = Self::reduce_operation_check_homomorphic);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6ArgsHeapObject<V<HeapObject>, V<EagerFrameState>, OptionalV<Map>, ReduceCheckMapsContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: V<EagerFrameState>, args_3: OptionalV<Map>, args_4: ZoneCompactSet<MapRef>, args_5: CheckMapsFlags, args_6: FeedbackSource) -> OpIndex = Self::reduce_operation_check_maps);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsOpIndexRegisterRepresentation<ReduceCheckTurboshaftTypeOfContinuationVariableReducer, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation, args_3: Type, args_4: bool) -> OpIndex = Self::reduce_operation_check_turboshaft_type_of);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndexFeedbackCell<V<Object>, V<EagerFrameState>, ReduceCheckedClosureContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<EagerFrameState>, args_3: Handle<FeedbackCell>) -> OpIndex = Self::reduce_operation_checked_closure);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsStr<ReduceCommentContinuationVariableReducer, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: *const i8) -> OpIndex = Self::reduce_operation_comment);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndexOptionalOpIndex<V<HeapObject>, OptionalV<Map>, ReduceCompareMapsContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: OptionalV<Map>, args_3: ZoneCompactSet<MapRef>) -> OpIndex = Self::reduce_operation_compare_maps);

impl<Ts0: Copy, Ts3: Copy>
    ReduceOperationWith4ArgsAny<Ts0, Ts3, ReduceComparisonContinuationExplicitTruncationReducer, (), ()>
    for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperationWord<Ts0, Ts3>,
    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>:
        ReduceComparison<Ts0, Ts3, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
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

impl<Ts1: Copy> ReduceOperationWith2Args<Ts1, ReduceConstantContinuationExplicitTruncationReducer, (), ()>
    for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperation<Ts1>,
    OperationT<ConstantOp>: Make<ConstantOpKind, Ts1, ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ConstantOpKind, args_2: Ts1) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_constant::<Ts1>(this, args, args_2)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsObjectConvertOpKind<V<Object>, ReduceConvertContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: ConvertOpKind, args_3: ConvertOpKind) -> OpIndex = Self::reduce_operation_convert);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsOpIndexOpIndexOpIndexConvertReceiverMode<V<JSPrimitive>, V<Context>, V<JSGlobalProxy>, ReduceConvertJSPrimitiveToObjectContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSPrimitive>, args_2: V<Context>, args_3: V<JSGlobalProxy>, args_4: ConvertReceiverMode) -> OpIndex = Self::reduce_operation_convert_js_primitive_to_object);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsJsPrimitive<V<JSPrimitive>, ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSPrimitive>, args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind, args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> OpIndex = Self::reduce_operation_convert_js_primitive_to_untagged);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6ArgsObject<V<Object>, V<EagerFrameState>, ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<EagerFrameState>, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, args_5: CheckForMinusZeroMode, args_6: FeedbackSource) -> OpIndex = Self::reduce_operation_convert_js_primitive_to_untagged_or_deopt);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5ArgsJsPrimitiveKind<V<Untagged>, ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Untagged>, args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, args_3: RegisterRepresentation, args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation, args_5: CheckForMinusZeroMode) -> OpIndex = Self::reduce_operation_convert_untagged_to_js_primitive);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5ArgsWord<V<Word>, V<EagerFrameState>, ReduceConvertWordToSmiOrDeoptContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word>, args_2: V<EagerFrameState>, args_3: RegisterRepresentation, args_4: ConvertWordToSmiOrDeoptOpInputInterpretation, args_5: FeedbackSource) -> OpIndex = Self::reduce_operation_convert_word_to_smi_or_deopt);
rt::forward!(ExplicitTruncationReducer as ReduceOperation_3<ReduceDebugBreakContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_debug_break);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsEagerFrameState<V<EagerFrameState>, ReduceDeoptimizeContinuationVariableReducer, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<EagerFrameState>, args_2: *const DeoptimizeParameters) -> OpIndex = Self::reduce_operation_deoptimize);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsWord32<V<Word32>, V<EagerFrameState>, ReduceDeoptimizeIfContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: V<EagerFrameState>, args_3: bool, args_4: *const DeoptimizeParameters) -> OpIndex = Self::reduce_operation_deoptimize_if);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexDoubleArrayMinMaxOpKind<V<JSArray>, ReduceDoubleArrayMinMaxContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSArray>, args_2: DoubleArrayMinMaxOpKind) -> OpIndex = Self::reduce_operation_double_array_min_max);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsObject<V<Object>, ReduceEnsureWritableFastElementsContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Object>) -> OpIndex = Self::reduce_operation_ensure_writable_fast_elements);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6ArgsLazyFrameState<V<Object>, ConstVector<OpIndex>, ReduceFastApiCallContinuationVariableReducer, (), ()>: reduce_operation(this: *mut Self, args: V<LazyFrameState>, args_2: V<Object>, args_3: V<Context>, args_4: ConstVector<OpIndex>, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> OpIndex = Self::reduce_operation_fast_api_call);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsObject<V<Object>, ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: OpIndex, args_3: FindOrderedHashEntryOpKind) -> OpIndex = Self::reduce_operation_find_ordered_hash_entry);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsFloat64<V<Float64>, ReduceFloat64SameValueContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Float64>, args_2: V<Float64>) -> OpIndex = Self::reduce_operation_float64_same_value);

impl<const N: usize>
    ReduceOperationWith4ArgsFloat<V<FloatWithBits<N>>, ReduceFloatBinopContinuationExplicitTruncationReducer, (), ()>
    for ExplicitTruncationReducer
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

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsNumericKind<V<Float>, ReduceFloatIsContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Float>, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex = Self::reduce_operation_float_is);

impl<const N: usize>
    ReduceOperationWith3Args<V<FloatWithBits<N>>, ReduceFloatUnaryContinuationVariableReducer, (), (), (), (), (), ()>
    for ExplicitTruncationReducer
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

rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsFrameConstantOpKind<ReduceFrameConstantContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: FrameConstantOpKind) -> OpIndex = Self::reduce_operation_frame_constant);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndexVectorVector<ConstVector<OpIndex>, ReduceFrameStateContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: ConstVector<OpIndex>, args_2: bool, args_3: *const FrameStateData) -> OpIndex = Self::reduce_operation_frame_state);
rt::forward!(ExplicitTruncationReducer as ReduceOperation_5<ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_get_continuation_preserved_embedder_data);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsBlock<ReduceGotoContinuationExplicitTruncationReducer, (), ()>: reduce_operation(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_operation_goto);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsContext<V<Context>, OptionalV<LazyFrameState>, ReduceJSStackCheckContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Context>, args_2: OptionalV<LazyFrameState>, args_3: JSStackCheckOpKind) -> OpIndex = Self::reduce_operation_js_stack_check);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7Args<ReduceLoadContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: LoadOpKind, args_4: MemoryRepresentation, args_5: RegisterRepresentation, args_6: i32, args_7: u8) -> OpIndex = Self::reduce_operation_load);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5ArgsObject<V<Object>, V<Word64>, V<Word32>, ReduceLoadDataViewElementContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Word64>, args_3: V<Word64>, args_4: V<Word32>, args_5: ExternalArrayType) -> OpIndex = Self::reduce_operation_load_data_view_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith9ArgsJsReceiver<V<JSReceiver>, V<Object>, V<Context>, V<LazyFrameState>, ReduceLoadDictionaryFieldContinuationVariableReducer, (), ()>: reduce_operation(this: *mut Self, args: V<JSReceiver>, args_2: V<Object>, args_3: V<Context>, args_4: V<LazyFrameState>, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_load_dictionary_field);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsWord32<V<Word32>, ExternalPointerTag, ReduceLoadExternalPointerContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: ExternalPointerTag) -> OpIndex = Self::reduce_operation_load_external_pointer);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsObjectWord32<V<Object>, V<Word32>, ReduceLoadFieldByIndexContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Word32>) -> OpIndex = Self::reduce_operation_load_field_by_index);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsWord64<V<Word64>, ReduceLoadMessageContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>) -> OpIndex = Self::reduce_operation_load_message);
rt::forward!(ExplicitTruncationReducer as ReduceOperation<ReduceLoadRootRegisterContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_load_root_register);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndex_2<V<Object>, V<Word64>, ReduceLoadStackArgumentContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Word64>) -> OpIndex = Self::reduce_operation_load_stack_argument);
rt::forward!(ExplicitTruncationReducer as ReduceOperation_4<ReduceLoadStackPointerContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_load_stack_pointer);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5ArgsOpIndexLoadOpKind<V<HeapObject>, V<Word64>, ReduceLoadTrustedPointerContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: V<Word64>, args_3: LoadOpKind, args_4: CppHeapPointerTagRange, args_5: i32) -> OpIndex = Self::reduce_operation_load_trusted_pointer);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5ArgsOpIndexObject<V<Object>, V<Word64>, ReduceLoadTypedElementContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: V<Object>, args_3: V<Word64>, args_4: V<Word64>, args_5: ExternalArrayType) -> OpIndex = Self::reduce_operation_load_typed_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_major_gc_for_compiler_testing);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<ConstVector<V<Any>>, ReduceMakeTupleContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex = Self::reduce_operation_make_tuple);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7ArgsObject<V<Object>, V<Word32>, V<EagerFrameState>, ReduceMaybeGrowFastElementsContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Object>, args_3: V<Word32>, args_4: V<Word32>, args_5: V<EagerFrameState>, args_6: GrowFastElementsMode, args_7: FeedbackSource) -> OpIndex = Self::reduce_operation_maybe_grow_fast_elements);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsAtomicMemoryOrder<ReduceMemoryBarrierContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex = Self::reduce_operation_memory_barrier);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsSmiCreateArgumentsType<V<Smi>, ReduceNewArgumentsElementsContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Smi>, args_2: CreateArgumentsType, args_3: i32) -> OpIndex = Self::reduce_operation_new_arguments_elements);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsWord64NewArrayOpKind<V<Word64>, ReduceNewArrayContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>, args_2: NewArrayOpKind, args_3: AllocationType) -> OpIndex = Self::reduce_operation_new_array);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsWord32<V<Word32>, V<String>, ReduceNewConsStringContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: V<String>, args_3: V<String>) -> OpIndex = Self::reduce_operation_new_cons_string);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsObjectObjectIsOpKind<V<Object>, ReduceObjectIsContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: ObjectIsOpKind, args_3: ObjectIsOpInputAssumptions) -> OpIndex = Self::reduce_operation_object_is);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndexNumericKind<V<Object>, ReduceObjectIsNumericValueContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex = Self::reduce_operation_object_is_numeric_value);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsI32<ReduceOsrValueContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: i32) -> OpIndex = Self::reduce_operation_osr_value);

impl<const N: usize>
    ReduceOperationWith4ArgsWord<
        V<WordWithBits<N>>,
        ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
        (),
        (),
    > for ExplicitTruncationReducer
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
    ReduceOperationWith3ArgsOpIndexOverflowCheckedUnaryOpKind<
        V<WordWithBits<N>>,
        ReduceOverflowCheckedUnaryContinuationVariableReducer,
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
        args: V<WordWithBits<N>>,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_overflow_checked_unary::<N>(this, args, args_2, args_3)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsI32RegisterRepresentation<ReduceParameterContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> OpIndex = Self::reduce_operation_parameter);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexRegisterRepresentation<ReducePendingLoopPhiContinuationExplicitTruncationReducer, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex = Self::reduce_operation_pending_loop_phi);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexVector<ReducePhiContinuationExplicitTruncationReducer, (), (), ()>: reduce_operation(this: *mut Self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex = Self::reduce_operation_phi);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexFeedbackSource<V<EagerFrameState>, ReducePrepareForLoopContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<EagerFrameState>, args_2: FeedbackSource) -> OpIndex = Self::reduce_operation_prepare_for_loop);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsAny<V<Any>, ReduceProjectionContinuationExplicitTruncationReducer, (), ()>: reduce_operation(this: *mut Self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex = Self::reduce_operation_projection);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsObject<V<Object>, ReduceRetainContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>) -> OpIndex = Self::reduce_operation_retain);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsWord32OpIndex<V<Word32>, ConstVector<OpIndex>, ReduceReturnContinuationExplicitTruncationReducer, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: ConstVector<OpIndex>) -> OpIndex = Self::reduce_operation_return);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsFixedArray<V<FixedArray>, ReduceRttCanonContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex = Self::reduce_operation_rtt_canon);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsAbortReason<ReduceRuntimeAbortContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: AbortReason) -> OpIndex = Self::reduce_operation_runtime_abort);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndexSameValueOpMode<V<Object>, ReduceSameValueContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Object>, args_3: SameValueOpMode) -> OpIndex = Self::reduce_operation_same_value);

impl<T: Copy, U: Copy>
    ReduceOperationWith6Args<
        V<Word32>,
        V<T>,
        V<U>,
        ReduceSelectContinuationExplicitTruncationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperationWord32Undefined<T, U, V<T>, V<U>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<T>,
        args_3: V<U>,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_select::<T, U>(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsObject_2<V<Object>, ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>) -> OpIndex = Self::reduce_operation_set_continuation_preserved_embedder_data);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsOpIndex<V<Word64>, ReduceSetStackPointerContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>) -> OpIndex = Self::reduce_operation_set_stack_pointer);

impl<T: Copy>
    ReduceOperationWith4ArgsWordWord32<
        V<T>,
        V<Word32>,
        ReduceShiftContinuationExplicitTruncationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperationWord32<T, V<T>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<T>,
        args_2: V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_shift::<T>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndexSimd128BinopOpKind<V<Simd128>, ReduceSimd128BinopContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: V<Simd128>, args_3: Simd128BinopOpKind) -> OpIndex = Self::reduce_operation_simd128_binop);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndexSimd128ExtractLaneOpKind<V<Simd128>, ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex = Self::reduce_operation_simd128_extract_lane);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsOpIndexOpIndex<V<Simd128>, V<Any>, ReduceSimd128ReplaceLaneContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: V<Any>, args_3: Simd128ReplaceLaneOpKind, args_4: u8) -> OpIndex = Self::reduce_operation_simd128_replace_lane);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndexSimd128ShiftOpKind<V<Simd128>, V<Word32>, ReduceSimd128ShiftContinuationExplicitTruncationReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: V<Word32>, args_3: Simd128ShiftOpKind) -> OpIndex = Self::reduce_operation_simd128_shift);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexSimd128SplatOpKind<V<Any>, ReduceSimd128SplatContinuationExplicitTruncationReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex = Self::reduce_operation_simd128_splat);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsOpIndexOpIndexOpIndex<V<Simd128>, ReduceSimd128TernaryContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: V<Simd128>, args_3: V<Simd128>, args_4: Simd128TernaryOpKind) -> OpIndex = Self::reduce_operation_simd128_ternary);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexSimd128TestOpKind<V<Simd128>, ReduceSimd128TestContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: Simd128TestOpKind) -> OpIndex = Self::reduce_operation_simd128_test);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexSimd128UnaryOpKind<V<Simd128>, ReduceSimd128UnaryContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: Simd128UnaryOpKind) -> OpIndex = Self::reduce_operation_simd128_unary);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexStackCheckKind<V<Word64>, ReduceStackPointerGreaterThanContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>, args_2: StackCheckKind) -> OpIndex = Self::reduce_operation_stack_pointer_greater_than);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsI32<ReduceStackSlotContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex = Self::reduce_operation_stack_slot);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsWord32Str<V<Word32>, ReduceStaticAssertContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: *const i8) -> OpIndex = Self::reduce_operation_static_assert);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith11Args<ReduceStoreContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OpIndex, args_4: LoadOpKind, args_5: MemoryRepresentation, args_6: WriteBarrierKind, args_7: optional<u8>, args_8: i32, args_9: u8, args_10: bool, args_11: TrustedPointerTag) -> OpIndex = Self::reduce_operation_store);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6ArgsObjectWord64<V<Object>, V<Word64>, V<Word32>, ReduceStoreDataViewElementContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Word64>, args_3: V<Word64>, args_4: OpIndex, args_5: V<Word32>, args_6: ExternalArrayType) -> OpIndex = Self::reduce_operation_store_data_view_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsWord64<V<Word64>, V<Object>, ReduceStoreMessageContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>, args_2: V<Object>) -> OpIndex = Self::reduce_operation_store_message);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6ArgsOpIndex<V<Object>, V<Word64>, ReduceStoreTypedElementContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: V<Object>, args_3: V<Word64>, args_4: V<Word64>, args_5: OpIndex, args_6: ExternalArrayType) -> OpIndex = Self::reduce_operation_store_typed_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsString<V<String>, V<Word64>, ReduceStringAtContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<Word64>, args_3: StringAtOpKind) -> OpIndex = Self::reduce_operation_string_at);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsStringString<V<String>, ReduceStringComparisonContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<String>, args_3: StringComparisonOpKind) -> OpIndex = Self::reduce_operation_string_comparison);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsSmi<V<Smi>, V<String>, ReduceStringConcatContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Smi>, args_2: V<String>, args_3: V<String>) -> OpIndex = Self::reduce_operation_string_concat);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndex_3<V<String>, V<Word64>, ReduceStringFromCodePointAtContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<Word64>) -> OpIndex = Self::reduce_operation_string_from_code_point_at);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsStringStringSmi<V<String>, V<Smi>, ReduceStringIndexOfContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<String>, args_3: V<Smi>) -> OpIndex = Self::reduce_operation_string_index_of);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgsString<V<String>, ReduceStringLengthContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>) -> OpIndex = Self::reduce_operation_string_length);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7ArgsJsFunction<V<JSFunction>, V<Object>, V<Union<String, Undefined>>, V<LazyFrameState>, V<Context>, ReduceStringLocaleCompareIntlContinuationVariableReducer, (), ()>: reduce_operation(this: *mut Self, args: V<JSFunction>, args_2: V<Object>, args_3: V<Object>, args_4: V<Union<String, Undefined>>, args_5: V<LazyFrameState>, args_6: V<Context>, args_7: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_string_locale_compare_intl);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsString<V<String>, ReduceStringOrOddballStrictEqualContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<String>) -> OpIndex = Self::reduce_operation_string_or_oddball_strict_equal);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsStringWord32<V<String>, V<Word32>, ReduceStringSubstringContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<Word32>, args_3: V<Word32>) -> OpIndex = Self::reduce_operation_string_substring);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5ArgsOpIndexStringToCaseIntlOpKind<V<String>, V<LazyFrameState>, V<Context>, ReduceStringToCaseIntlContinuationVariableReducer, (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<LazyFrameState>, args_3: V<Context>, args_4: StringToCaseIntlOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_string_to_case_intl);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsWord32SwitchOpCase<V<Word32>, ReduceSwitchContinuationExplicitTruncationReducer, (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::reduce_operation_switch);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuationExplicitTruncationReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation, args_3: RegisterRepresentation, args_4: TaggedBitcastOpKind) -> OpIndex = Self::reduce_operation_tagged_bitcast);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsOpIndexVector<V<CallTarget>, ConstVector<OpIndex>, ReduceTailCallContinuationVariableReducer, (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<CallTarget>, args_2: ConstVector<OpIndex>, args_3: *const TSCallDescriptor) -> OpIndex = Self::reduce_operation_tail_call);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6ArgsJsArray<V<JSArray>, V<Word64>, V<Any>, ReduceTransitionAndStoreArrayElementContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSArray>, args_2: V<Word64>, args_3: V<Any>, args_4: TransitionAndStoreArrayElementOpKind, args_5: MaybeHandle<Map>, args_6: MaybeHandle<Map>) -> OpIndex = Self::reduce_operation_transition_and_store_array_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexElementsTransition<V<HeapObject>, ReduceTransitionElementsKindContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: ElementsTransition) -> OpIndex = Self::reduce_operation_transition_elements_kind);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsHeapObject<V<HeapObject>, V<Map>, V<EagerFrameState>, ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: V<Map>, args_3: V<EagerFrameState>, args_4: ElementsTransitionWithMultipleSources) -> OpIndex = Self::reduce_operation_transition_elements_kind_or_check_map);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsOpIndexOptionalOpIndex<V<Word32>, OptionalV<EagerFrameState>, ReduceTrapIfContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: OptionalV<EagerFrameState>, args_3: bool, args_4: TrapId) -> OpIndex = Self::reduce_operation_trap_if);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith3ArgsJsPrimitive_2<V<JSPrimitive>, ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSPrimitive>, args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind, args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> OpIndex = Self::reduce_operation_truncate_js_primitive_to_untagged);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsJsPrimitive<V<JSPrimitive>, V<EagerFrameState>, ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSPrimitive>, args_2: V<EagerFrameState>, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: FeedbackSource) -> OpIndex = Self::reduce_operation_truncate_js_primitive_to_word32_or_deopt);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4ArgsOpIndex<V<Float>, ReduceTryChangeContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Float>, args_2: TryChangeOpKind, args_3: FloatRepresentation, args_4: WordRepresentation) -> OpIndex = Self::reduce_operation_try_change);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsOpIndexElementsKind<V<JSTypedArray>, ReduceTypedArrayLengthContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSTypedArray>, args_2: ElementsKind) -> OpIndex = Self::reduce_operation_typed_array_length);
rt::forward!(ExplicitTruncationReducer as ReduceOperation_2<ReduceUnreachableContinuationExplicitTruncationReducer, (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_unreachable);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2ArgsJsWeakCollection<V<JSWeakCollection>, V<Object>, ReduceWeakCollectionGetContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSWeakCollection>, args_2: V<Object>) -> OpIndex = Self::reduce_operation_weak_collection_get);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind<V<Word32>, ReduceWord32PairBinopContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: V<Word32>, args_3: V<Word32>, args_4: V<Word32>, args_5: Word32PairBinopOpKind) -> OpIndex = Self::reduce_operation_word32_pair_binop);

impl<const N: usize>
    ReduceOperationWith4ArgsWordWordBinopOpKind<
        V<WordWithBits<N>>,
        ReduceWordBinopContinuationExplicitTruncationReducer,
        (),
        (),
    > for ExplicitTruncationReducer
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

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7ArgsWord<V<Word>, V<EagerFrameState>, ReduceWordBinopDeoptOnOverflowContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: V<EagerFrameState>, args_4: WordBinopDeoptOnOverflowOpKind, args_5: WordRepresentation, args_6: FeedbackSource, args_7: CheckForMinusZeroMode) -> OpIndex = Self::reduce_operation_word_binop_deopt_on_overflow);

impl<const N: usize>
    ReduceOperationWith3ArgsWord<V<WordWithBits<N>>, ReduceWordUnaryContinuationVariableReducer, (), (), (), (), (), ()>
    for ExplicitTruncationReducer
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

pub type ReduceOperationClosureOverflowCheckedUnaryWord32 = ReduceOperationClosure<
    { Opcode::OverflowCheckedUnary as u8 },
    ReduceOverflowCheckedUnaryContinuationVariableReducer,
    V<Word32>,
    OverflowCheckedUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureLoadFieldByIndex = ReduceOperationClosureGraphEmitter<
    { Opcode::LoadFieldByIndex as u8 },
    ReduceLoadFieldByIndexContinuationVariableReducer,
    V<Object>,
    V<Word32>,
>;

pub type ReduceOperationClosureCompareMaps = ReduceOperationClosure<
    { Opcode::CompareMaps as u8 },
    ReduceCompareMapsContinuationVariableReducer,
    V<HeapObject>,
    OptionalV<Map>,
    ZoneCompactSet<MapRef>,
>;

pub type ReduceOperationClosureFloatUnaryFloat32 = ReduceOperationClosure<
    { Opcode::FloatUnary as u8 },
    ReduceFloatUnaryContinuationVariableReducer,
    V<Float32>,
    FloatUnaryOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureCall = ReduceOperationClosure_3<
    { Opcode::Call as u8 },
    ReduceCallContinuationExplicitTruncationReducer,
    V<CallTarget>,
    OptionalV<LazyFrameState>,
    ConstVector<OpIndex>,
    *const TSCallDescriptor,
    OpEffects,
>;

pub type ReduceOperationClosureDeoptimize = ReduceOperationClosureGraphEmitter<
    { Opcode::Deoptimize as u8 },
    ReduceDeoptimizeContinuationVariableReducer,
    V<EagerFrameState>,
    *const DeoptimizeParameters,
>;

pub type ReduceOperationClosureBigIntUnary = ReduceOperationClosureGraphEmitter<
    { Opcode::BigIntUnary as u8 },
    ReduceBigIntUnaryContinuationVariableReducer,
    V<BigInt>,
    BigIntUnaryOpKind,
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

pub type ReduceOperationClosureComparisonFloat64 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Float64>,
    V<Float64>,
    ComparisonOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureRttCanon = ReduceOperationClosureGraphEmitter<
    { Opcode::RttCanon as u8 },
    ReduceRttCanonContinuationExplicitTruncationReducer,
    V<FixedArray>,
    ModuleTypeIndex,
>;

pub type ReduceOperationClosureWordUnaryWord64 = ReduceOperationClosure<
    { Opcode::WordUnary as u8 },
    ReduceWordUnaryContinuationVariableReducer,
    V<Word64>,
    WordUnaryOpKind,
    WordRepresentation,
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

pub type ReduceOperationClosureLoadExternalPointer = ReduceOperationClosureGraphEmitter<
    { Opcode::LoadExternalPointer as u8 },
    ReduceLoadExternalPointerContinuationExplicitTruncationReducer,
    V<Word32>,
    ExternalPointerTag,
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

pub type ReduceOperationClosureOverflowCheckedBinopWord64 = ReduceOperationClosure_2<
    { Opcode::OverflowCheckedBinop as u8 },
    ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word64>,
    OverflowCheckedBinopOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureObjectIsNumericValue = ReduceOperationClosure<
    { Opcode::ObjectIsNumericValue as u8 },
    ReduceObjectIsNumericValueContinuationVariableReducer,
    V<Object>,
    NumericKind,
    FloatRepresentation,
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

pub type ReduceOperationClosureProjection = ReduceOperationClosure<
    { Opcode::Projection as u8 },
    ReduceProjectionContinuationExplicitTruncationReducer,
    V<Any>,
    u16,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureSimd128Splat = ReduceOperationClosureGraphEmitter<
    { Opcode::Simd128Splat as u8 },
    ReduceSimd128SplatContinuationExplicitTruncationReducer,
    V<Any>,
    Simd128SplatOpKind,
>;

pub type ReduceOperationClosureComparisonWord32 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    ComparisonOpKind,
    WordRepresentation,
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

pub type ReduceOperationClosureShiftWord = ReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    ReduceShiftContinuationExplicitTruncationReducer,
    V<Word>,
    V<Word32>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureMakeTuple = ReduceOperationClosureGraphEmitter_2<
    { Opcode::MakeTuple as u8 },
    ReduceMakeTupleContinuationExplicitTruncationReducer,
    ConstVector<V<Any>>,
>;

pub type ReduceOperationClosureObjectIs = ReduceOperationClosure<
    { Opcode::ObjectIs as u8 },
    ReduceObjectIsContinuationVariableReducer,
    V<Object>,
    ObjectIsOpKind,
    ObjectIsOpInputAssumptions,
>;

pub type ReduceOperationClosureNewArray = ReduceOperationClosure<
    { Opcode::NewArray as u8 },
    ReduceNewArrayContinuationVariableReducer,
    V<Word64>,
    NewArrayOpKind,
    AllocationType,
>;

pub type ReduceOperationClosureTailCall = ReduceOperationClosure<
    { Opcode::TailCall as u8 },
    ReduceTailCallContinuationVariableReducer,
    V<CallTarget>,
    ConstVector<OpIndex>,
    *const TSCallDescriptor,
>;

pub type ReduceOperationClosureTrapIf = ReduceOperationClosure_2<
    { Opcode::TrapIf as u8 },
    ReduceTrapIfContinuationVariableReducer,
    V<Word32>,
    OptionalV<EagerFrameState>,
    bool,
    TrapId,
>;

pub type ReduceOperationClosureFrameState = ReduceOperationClosure<
    { Opcode::FrameState as u8 },
    ReduceFrameStateContinuationExplicitTruncationReducer,
    ConstVector<OpIndex>,
    bool,
    *const FrameStateData,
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

pub type ReduceOperationClosureConvertWordToSmiOrDeopt = ReduceOperationClosure_3<
    { Opcode::ConvertWordToSmiOrDeopt as u8 },
    ReduceConvertWordToSmiOrDeoptContinuationVariableReducer,
    V<Word>,
    V<EagerFrameState>,
    RegisterRepresentation,
    ConvertWordToSmiOrDeoptOpInputInterpretation,
    FeedbackSource,
>;

pub type ReduceOperationClosureStringConcat = ReduceOperationClosure<
    { Opcode::StringConcat as u8 },
    ReduceStringConcatContinuationVariableReducer,
    V<Smi>,
    V<String>,
    V<String>,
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

pub type ReduceOperationClosureLoadStackArgument = ReduceOperationClosureGraphEmitter<
    { Opcode::LoadStackArgument as u8 },
    ReduceLoadStackArgumentContinuationVariableReducer,
    V<Object>,
    V<Word64>,
>;

pub type ReduceOperationClosurePhi = ReduceOperationClosureGraphEmitter<
    { Opcode::Phi as u8 },
    ReducePhiContinuationExplicitTruncationReducer,
    ConstVector<OpIndex>,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureStringFromCodePointAt = ReduceOperationClosureGraphEmitter<
    { Opcode::StringFromCodePointAt as u8 },
    ReduceStringFromCodePointAtContinuationVariableReducer,
    V<String>,
    V<Word64>,
>;

pub type ReduceOperationClosureJSStackCheck = ReduceOperationClosure<
    { Opcode::JSStackCheck as u8 },
    ReduceJSStackCheckContinuationExplicitTruncationReducer,
    V<Context>,
    OptionalV<LazyFrameState>,
    JSStackCheckOpKind,
>;

pub type ReduceOperationClosureBitcastWord32PairToFloat64 = ReduceOperationClosureGraphEmitter<
    { Opcode::BitcastWord32PairToFloat64 as u8 },
    ReduceBitcastWord32PairToFloat64ContinuationVariableReducer,
    V<Word32>,
    V<Word32>,
>;

pub type ReduceOperationClosureConvert = ReduceOperationClosure<
    { Opcode::Convert as u8 },
    ReduceConvertContinuationVariableReducer,
    V<Object>,
    ConvertOpKind,
    ConvertOpKind,
>;

pub type ReduceOperationClosureComparisonOpIndex = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    OpIndex,
    OpIndex,
    ComparisonOpKind,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureStoreMessage = ReduceOperationClosureGraphEmitter<
    { Opcode::StoreMessage as u8 },
    ReduceStoreMessageContinuationVariableReducer,
    V<Word64>,
    V<Object>,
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

pub type ReduceOperationClosureStringSubstring = ReduceOperationClosure<
    { Opcode::StringSubstring as u8 },
    ReduceStringSubstringContinuationVariableReducer,
    V<String>,
    V<Word32>,
    V<Word32>,
>;

pub type ReduceOperationClosureFloatBinopFloat32 = ReduceOperationClosure_2<
    { Opcode::FloatBinop as u8 },
    ReduceFloatBinopContinuationExplicitTruncationReducer,
    V<Float32>,
    V<Float32>,
    FloatBinopOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureOverflowCheckedBinopWord32 = ReduceOperationClosure_2<
    { Opcode::OverflowCheckedBinop as u8 },
    ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    OverflowCheckedBinopOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureSimd128Binop = ReduceOperationClosure<
    { Opcode::Simd128Binop as u8 },
    ReduceSimd128BinopContinuationExplicitTruncationReducer,
    V<Simd128>,
    V<Simd128>,
    Simd128BinopOpKind,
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

pub type ReduceOperationClosureChangeWord64FloatRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Word64>,
    ChangeOpKind,
    ChangeOpAssumption,
    WordRepresentation,
    FloatRepresentation,
>;

pub type ReduceOperationClosureCheckEqualsInternalizedString = ReduceOperationClosure<
    { Opcode::CheckEqualsInternalizedString as u8 },
    ReduceCheckEqualsInternalizedStringContinuationVariableReducer,
    V<Object>,
    V<Object>,
    V<EagerFrameState>,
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

pub type ReduceOperationClosureSimd128Shift = ReduceOperationClosure<
    { Opcode::Simd128Shift as u8 },
    ReduceSimd128ShiftContinuationExplicitTruncationReducer,
    V<Simd128>,
    V<Word32>,
    Simd128ShiftOpKind,
>;

pub type ReduceOperationClosureSimd128Unary = ReduceOperationClosureGraphEmitter<
    { Opcode::Simd128Unary as u8 },
    ReduceSimd128UnaryContinuationExplicitTruncationReducer,
    V<Simd128>,
    Simd128UnaryOpKind,
>;

pub type ReduceOperationClosureTransitionElementsKind = ReduceOperationClosureGraphEmitter<
    { Opcode::TransitionElementsKind as u8 },
    ReduceTransitionElementsKindContinuationVariableReducer,
    V<HeapObject>,
    ElementsTransition,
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

pub type ReduceOperationClosureTransitionElementsKindOrCheckMap = ReduceOperationClosure_2<
    { Opcode::TransitionElementsKindOrCheckMap as u8 },
    ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer,
    V<HeapObject>,
    V<Map>,
    V<EagerFrameState>,
    ElementsTransitionWithMultipleSources,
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

pub type ReduceOperationClosureDoubleArrayMinMax = ReduceOperationClosureGraphEmitter<
    { Opcode::DoubleArrayMinMax as u8 },
    ReduceDoubleArrayMinMaxContinuationVariableReducer,
    V<JSArray>,
    DoubleArrayMinMaxOpKind,
>;

pub type ReduceOperationClosureComparisonWord64 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word64>,
    ComparisonOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureFindOrderedHashEntry = ReduceOperationClosure<
    { Opcode::FindOrderedHashEntry as u8 },
    ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer,
    V<Object>,
    OpIndex,
    FindOrderedHashEntryOpKind,
>;

pub type ReduceOperationClosureNewArgumentsElements = ReduceOperationClosure<
    { Opcode::NewArgumentsElements as u8 },
    ReduceNewArgumentsElementsContinuationVariableReducer,
    V<Smi>,
    CreateArgumentsType,
    i32,
>;

pub type ReduceOperationClosureConstant = ReduceOperationClosureGraphEmitter<
    { Opcode::Constant as u8 },
    ReduceConstantContinuationExplicitTruncationReducer,
    ConstantOpKind,
    Handle<HeapObject>,
>;

pub type ReduceOperationClosureStaticAssert = ReduceOperationClosureGraphEmitter<
    { Opcode::StaticAssert as u8 },
    ReduceStaticAssertContinuationVariableReducer,
    V<Word32>,
    *const i8,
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

pub type ReduceOperationClosureStringOrOddballStrictEqual = ReduceOperationClosureGraphEmitter<
    { Opcode::StringOrOddballStrictEqual as u8 },
    ReduceStringOrOddballStrictEqualContinuationVariableReducer,
    V<String>,
    V<String>,
>;

pub type ReduceOperationClosureWeakCollectionGet = ReduceOperationClosureGraphEmitter<
    { Opcode::WeakCollectionGet as u8 },
    ReduceWeakCollectionGetContinuationVariableReducer,
    V<JSWeakCollection>,
    V<Object>,
>;

pub type ReduceOperationClosureStackPointerGreaterThan = ReduceOperationClosureGraphEmitter<
    { Opcode::StackPointerGreaterThan as u8 },
    ReduceStackPointerGreaterThanContinuationVariableReducer,
    V<Word64>,
    StackCheckKind,
>;

pub type ReduceOperationClosureTruncateJSPrimitiveToUntagged = ReduceOperationClosure<
    { Opcode::TruncateJSPrimitiveToUntagged as u8 },
    ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer,
    V<JSPrimitive>,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions,
>;

pub type ReduceOperationClosureFloatIs = ReduceOperationClosure<
    { Opcode::FloatIs as u8 },
    ReduceFloatIsContinuationVariableReducer,
    V<Float>,
    NumericKind,
    FloatRepresentation,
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

pub type ReduceOperationClosureEnsureWritableFastElements = ReduceOperationClosureGraphEmitter<
    { Opcode::EnsureWritableFastElements as u8 },
    ReduceEnsureWritableFastElementsContinuationVariableReducer,
    V<Object>,
    V<Object>,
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

pub type ReduceOperationClosureConvertJSPrimitiveToObject = ReduceOperationClosure_2<
    { Opcode::ConvertJSPrimitiveToObject as u8 },
    ReduceConvertJSPrimitiveToObjectContinuationVariableReducer,
    V<JSPrimitive>,
    V<Context>,
    V<JSGlobalProxy>,
    ConvertReceiverMode,
>;

pub type ReduceOperationClosureSameValue = ReduceOperationClosure<
    { Opcode::SameValue as u8 },
    ReduceSameValueContinuationVariableReducer,
    V<Object>,
    V<Object>,
    SameValueOpMode,
>;

pub type ReduceOperationClosureTryChange = ReduceOperationClosure_2<
    { Opcode::TryChange as u8 },
    ReduceTryChangeContinuationVariableReducer,
    V<Float>,
    TryChangeOpKind,
    FloatRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureTypedArrayLength = ReduceOperationClosureGraphEmitter<
    { Opcode::TypedArrayLength as u8 },
    ReduceTypedArrayLengthContinuationVariableReducer,
    V<JSTypedArray>,
    ElementsKind,
>;

pub type ReduceOperationClosureCheckTurboshaftTypeOf = ReduceOperationClosure_2<
    { Opcode::CheckTurboshaftTypeOf as u8 },
    ReduceCheckTurboshaftTypeOfContinuationVariableReducer,
    OpIndex,
    RegisterRepresentation,
    Type,
    bool,
>;

pub type ReduceOperationClosureBigIntComparison = ReduceOperationClosure<
    { Opcode::BigIntComparison as u8 },
    ReduceBigIntComparisonContinuationExplicitTruncationReducer,
    V<BigInt>,
    V<BigInt>,
    BigIntComparisonOpKind,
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

pub type ReduceOperationClosureConvertJSPrimitiveToUntagged = ReduceOperationClosure<
    { Opcode::ConvertJSPrimitiveToUntagged as u8 },
    ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer,
    V<JSPrimitive>,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions,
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

pub type ReduceOperationClosureTaggedBitcast = ReduceOperationClosure_2<
    { Opcode::TaggedBitcast as u8 },
    ReduceTaggedBitcastContinuationExplicitTruncationReducer,
    OpIndex,
    RegisterRepresentation,
    RegisterRepresentation,
    TaggedBitcastOpKind,
>;

pub type ReduceOperationClosureSimd128ExtractLane = ReduceOperationClosure<
    { Opcode::Simd128ExtractLane as u8 },
    ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer,
    V<Simd128>,
    Simd128ExtractLaneOpKind,
    u8,
>;

pub type ReduceOperationClosureDeoptimizeIf = ReduceOperationClosure_2<
    { Opcode::DeoptimizeIf as u8 },
    ReduceDeoptimizeIfContinuationVariableReducer,
    V<Word32>,
    V<EagerFrameState>,
    bool,
    *const DeoptimizeParameters,
>;

pub type ReduceOperationClosureShiftWord32 = ReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    ReduceShiftContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosurePrepareForLoop = ReduceOperationClosureGraphEmitter<
    { Opcode::PrepareForLoop as u8 },
    ReducePrepareForLoopContinuationVariableReducer,
    V<EagerFrameState>,
    FeedbackSource,
>;

pub type ReduceOperationClosureShiftWord64 = ReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    ReduceShiftContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word32>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureBigIntBinop = ReduceOperationClosure_2<
    { Opcode::BigIntBinop as u8 },
    ReduceBigIntBinopContinuationVariableReducer,
    V<BigInt>,
    V<BigInt>,
    V<EagerFrameState>,
    BigIntBinopOpKind,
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

pub type ReduceOperationClosureLoadTrustedPointer = ReduceOperationClosure_3<
    { Opcode::LoadTrustedPointer as u8 },
    ReduceLoadTrustedPointerContinuationVariableReducer,
    V<HeapObject>,
    V<Word64>,
    LoadOpKind,
    CppHeapPointerTagRange,
    i32,
>;

pub type ReduceOperationClosureComparisonFloat32 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Float32>,
    V<Float32>,
    ComparisonOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStringComparison = ReduceOperationClosure<
    { Opcode::StringComparison as u8 },
    ReduceStringComparisonContinuationVariableReducer,
    V<String>,
    V<String>,
    StringComparisonOpKind,
>;

pub type ReduceOperationClosureFastApiCall = ReduceOperationClosureV<
    { Opcode::FastApiCall as u8 },
    ReduceFastApiCallContinuationVariableReducer,
    V<LazyFrameState>,
    V<Object>,
    V<Context>,
    ConstVector<OpIndex>,
    *const FastApiCallParameters,
    ConstVector<RegisterRepresentation>,
>;

pub type ReduceOperationClosureReturn = ReduceOperationClosureGraphEmitter<
    { Opcode::Return as u8 },
    ReduceReturnContinuationExplicitTruncationReducer,
    V<Word32>,
    ConstVector<OpIndex>,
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

pub type ReduceOperationClosureParameter = ReduceOperationClosure<
    { Opcode::Parameter as u8 },
    ReduceParameterContinuationExplicitTruncationReducer,
    i32,
    RegisterRepresentation,
    *const i8,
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

pub type ReduceOperationClosureNewConsString = ReduceOperationClosure<
    { Opcode::NewConsString as u8 },
    ReduceNewConsStringContinuationVariableReducer,
    V<Word32>,
    V<String>,
    V<String>,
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

pub type ReduceOperationClosureBranch = ReduceOperationClosure_2<
    { Opcode::Branch as u8 },
    ReduceBranchContinuationExplicitTruncationReducer,
    V<Word32>,
    *mut Block,
    *mut Block,
    BranchHint,
>;

pub type ReduceOperationClosureOverflowCheckedUnaryWord64 = ReduceOperationClosure<
    { Opcode::OverflowCheckedUnary as u8 },
    ReduceOverflowCheckedUnaryContinuationVariableReducer,
    V<Word64>,
    OverflowCheckedUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureWordBinopWord64 = ReduceOperationClosure_2<
    { Opcode::WordBinop as u8 },
    ReduceWordBinopContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word64>,
    WordBinopOpKind,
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

pub type ReduceOperationClosureWord32PairBinop = ReduceOperationClosure_3<
    { Opcode::Word32PairBinop as u8 },
    ReduceWord32PairBinopContinuationVariableReducer,
    V<Word32>,
    V<Word32>,
    V<Word32>,
    V<Word32>,
    Word32PairBinopOpKind,
>;

pub type ReduceOperationClosureAllocate = ReduceOperationClosure<
    { Opcode::Allocate as u8 },
    ReduceAllocateContinuationExplicitTruncationReducer,
    V<Word64>,
    AllocationType,
    AllocationAlignment,
>;

pub type ReduceOperationClosureSimd128Ternary = ReduceOperationClosure_2<
    { Opcode::Simd128Ternary as u8 },
    ReduceSimd128TernaryContinuationVariableReducer,
    V<Simd128>,
    V<Simd128>,
    V<Simd128>,
    Simd128TernaryOpKind,
>;

pub type ReduceOperationClosureSwitch = ReduceOperationClosure_2<
    { Opcode::Switch as u8 },
    ReduceSwitchContinuationExplicitTruncationReducer,
    V<Word32>,
    Vector<SwitchOpCase>,
    *mut Block,
    BranchHint,
>;

pub type ReduceOperationClosureStringAt = ReduceOperationClosure<
    { Opcode::StringAt as u8 },
    ReduceStringAtContinuationVariableReducer,
    V<String>,
    V<Word64>,
    StringAtOpKind,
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

pub type ReduceOperationClosureStackSlot =
    ReduceOperationClosure<{ Opcode::StackSlot as u8 }, ReduceStackSlotContinuationVariableReducer, i32, i32, bool>;

pub type ReduceOperationClosureSimd128ReplaceLane = ReduceOperationClosure_2<
    { Opcode::Simd128ReplaceLane as u8 },
    ReduceSimd128ReplaceLaneContinuationVariableReducer,
    V<Simd128>,
    V<Any>,
    Simd128ReplaceLaneOpKind,
    u8,
>;

pub type ReduceOperationClosureFloatBinopFloat64 = ReduceOperationClosure_2<
    { Opcode::FloatBinop as u8 },
    ReduceFloatBinopContinuationExplicitTruncationReducer,
    V<Float64>,
    V<Float64>,
    FloatBinopOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStringIndexOf = ReduceOperationClosure<
    { Opcode::StringIndexOf as u8 },
    ReduceStringIndexOfContinuationVariableReducer,
    V<String>,
    V<String>,
    V<Smi>,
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

pub type ReduceOperationClosureCheckedClosure = ReduceOperationClosure<
    { Opcode::CheckedClosure as u8 },
    ReduceCheckedClosureContinuationVariableReducer,
    V<Object>,
    V<EagerFrameState>,
    Handle<FeedbackCell>,
>;

pub type ReduceOperationClosureFloat64SameValue = ReduceOperationClosureGraphEmitter<
    { Opcode::Float64SameValue as u8 },
    ReduceFloat64SameValueContinuationVariableReducer,
    V<Float64>,
    V<Float64>,
>;

pub type ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt = ReduceOperationClosure_2<
    { Opcode::TruncateJSPrimitiveToWord32OrDeopt as u8 },
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer,
    V<JSPrimitive>,
    V<EagerFrameState>,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    FeedbackSource,
>;

pub type ReduceOperationClosureWordUnaryWord32 = ReduceOperationClosure<
    { Opcode::WordUnary as u8 },
    ReduceWordUnaryContinuationVariableReducer,
    V<Word32>,
    WordUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureSimd128Test = ReduceOperationClosureGraphEmitter<
    { Opcode::Simd128Test as u8 },
    ReduceSimd128TestContinuationVariableReducer,
    V<Simd128>,
    Simd128TestOpKind,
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

pub type ReduceOperationClosureFloatUnaryFloat64 = ReduceOperationClosure<
    { Opcode::FloatUnary as u8 },
    ReduceFloatUnaryContinuationVariableReducer,
    V<Float64>,
    FloatUnaryOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureWordBinopWord32 = ReduceOperationClosure_2<
    { Opcode::WordBinop as u8 },
    ReduceWordBinopContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    WordBinopOpKind,
    WordRepresentation,
>;

rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::Unreachable as u8 }, ReduceUnreachableContinuationExplicitTruncationReducer> as Call<OpIndex, (), (), (), (), (), ()>: call(this: *const Self) -> OpIndex = ReduceOperationClosureStackBottom::<{ Opcode::Unreachable as u8 }, ReduceUnreachableContinuationExplicitTruncationReducer>::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::CatchBlockBegin as u8 }, ReduceCatchBlockBeginContinuationVariableReducer> as Call<OpIndex, (), (), (), (), (), ()>: call(this: *const Self) -> OpIndex = ReduceOperationClosureStackBottom::<{ Opcode::CatchBlockBegin as u8 }, ReduceCatchBlockBeginContinuationVariableReducer>::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::LoadStackPointer as u8 }, ReduceLoadStackPointerContinuationVariableReducer> as Call<OpIndex, (), (), (), (), (), ()>: call(this: *const Self) -> OpIndex = ReduceOperationClosureStackBottom::<{ Opcode::LoadStackPointer as u8 }, ReduceLoadStackPointerContinuationVariableReducer>::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::DebugBreak as u8 }, ReduceDebugBreakContinuationVariableReducer> as Call<OpIndex, (), (), (), (), (), ()>: call(this: *const Self) -> OpIndex = ReduceOperationClosureStackBottom::<{ Opcode::DebugBreak as u8 }, ReduceDebugBreakContinuationVariableReducer>::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::MajorGCForCompilerTesting as u8 }, ReduceMajorGCForCompilerTestingContinuationVariableReducer> as Call<OpIndex, (), (), (), (), (), ()>: call(this: *const Self) -> OpIndex = ReduceOperationClosureStackBottom::<{ Opcode::MajorGCForCompilerTesting as u8 }, ReduceMajorGCForCompilerTestingContinuationVariableReducer>::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::LoadRootRegister as u8 }, ReduceLoadRootRegisterContinuationExplicitTruncationReducer> as Call<OpIndex, (), (), (), (), (), ()>: call(this: *const Self) -> OpIndex = ReduceOperationClosureStackBottom::<{ Opcode::LoadRootRegister as u8 }, ReduceLoadRootRegisterContinuationExplicitTruncationReducer>::call);
rt::forward!(ReduceOperationClosureStackBottom<{ Opcode::GetContinuationPreservedEmbedderData as u8 }, ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer> as Call<OpIndex, (), (), (), (), (), ()>: call(this: *const Self) -> OpIndex = ReduceOperationClosureStackBottom::<{ Opcode::GetContinuationPreservedEmbedderData as u8 }, ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer>::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::Comment as u8 }, ReduceCommentContinuationVariableReducer, *const i8> as CallWithArgs<*const i8, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: *const i8) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::Comment as u8 }, ReduceCommentContinuationVariableReducer, *const i8>::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::OsrValue as u8 }, ReduceOsrValueContinuationVariableReducer, i32> as CallWithArgs<i32, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: i32) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::OsrValue as u8 }, ReduceOsrValueContinuationVariableReducer, i32>::call);
rt::forward!(ReduceOperationClosureStackSlot as CallWith3ArgsI32<i32, bool, (), (), (), (), (), ()>: call(this: *const Self, args: i32, args_2: i32, args_3: bool) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureParameter as CallWith3ArgsI32<RegisterRepresentation, *const i8, (), (), (), (), (), ()>: call(this: *const Self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureMakeTuple as CallWithArgsOpIndexVector<(), (), (), (), (), ()>: call(this: *const Self, args: Vector<OpIndex>) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::RuntimeAbort as u8 }, ReduceRuntimeAbortContinuationVariableReducer, AbortReason> as CallWithArgs<AbortReason, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: AbortReason) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::RuntimeAbort as u8 }, ReduceRuntimeAbortContinuationVariableReducer, AbortReason>::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::MemoryBarrier as u8 }, ReduceMemoryBarrierContinuationVariableReducer, AtomicMemoryOrder> as CallWithArgs<AtomicMemoryOrder, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: AtomicMemoryOrder) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::MemoryBarrier as u8 }, ReduceMemoryBarrierContinuationVariableReducer, AtomicMemoryOrder>::call);
rt::forward!(ReduceOperationClosureGraphEmitter<{ Opcode::ArgumentsLength as u8 }, ReduceArgumentsLengthContinuationVariableReducer, ArgumentsLengthOpKind, i32> as CallWith2ArgsConstantOpKind<ArgumentsLengthOpKind, i32, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex = ReduceOperationClosureGraphEmitter::<{ Opcode::ArgumentsLength as u8 }, ReduceArgumentsLengthContinuationVariableReducer, ArgumentsLengthOpKind, i32>::call);
rt::forward!(ReduceOperationClosureGraphEmitter<{ Opcode::Goto as u8 }, ReduceGotoContinuationExplicitTruncationReducer, *mut Block, bool> as CallWith2ArgsConstantOpKind<*mut Block, bool, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: *mut Block, args_2: bool) -> OpIndex = ReduceOperationClosureGraphEmitter::<{ Opcode::Goto as u8 }, ReduceGotoContinuationExplicitTruncationReducer, *mut Block, bool>::call);

impl<Ts1: Copy> CallWith2ArgsConstantOpKind<ConstantOpKind, ConstantOpStorage, OpIndex, (), (), (), (), (), ()>
    for ReduceOperationClosureGraphEmitter<
        { Opcode::Constant as u8 },
        ReduceConstantContinuationExplicitTruncationReducer,
        ConstantOpKind,
        Ts1,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: ConstantOpKind, args_2: ConstantOpStorage) -> OpIndex {
        ReduceOperationClosureGraphEmitter::<
            { Opcode::Constant as u8 },
            ReduceConstantContinuationExplicitTruncationReducer,
            ConstantOpKind,
            Ts1,
        >::call(this, args, args_2)
    }
}

rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::FrameConstant as u8 }, ReduceFrameConstantContinuationVariableReducer, FrameConstantOpKind> as CallWithArgs<FrameConstantOpKind, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: FrameConstantOpKind) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::FrameConstant as u8 }, ReduceFrameConstantContinuationVariableReducer, FrameConstantOpKind>::call);

impl<Ts0: Copy, Ts3: Copy> CallWith4Args<ComparisonOpKind, RegisterRepresentation, OpIndex, (), (), (), (), (), (), ()>
    for ReduceOperationClosure_2<
        { Opcode::Comparison as u8 },
        ReduceComparisonContinuationExplicitTruncationReducer,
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
        ReduceOperationClosure_2::<
            { Opcode::Comparison as u8 },
            ReduceComparisonContinuationExplicitTruncationReducer,
            Ts0,
            Ts0,
            ComparisonOpKind,
            Ts3,
        >::call(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(ReduceOperationClosureLoad as CallWith7ArgsOptionalOpIndex<()>: call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: LoadOpKind, args_4: MemoryRepresentation, args_5: RegisterRepresentation, args_6: i32, args_7: u8) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStore as CallWith11Args<()>: call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OpIndex, args_4: LoadOpKind, args_5: MemoryRepresentation, args_6: WriteBarrierKind, args_7: optional<u8>, args_8: i32, args_9: u8, args_10: bool, args_11: TrustedPointerTag) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter<{ Opcode::PendingLoopPhi as u8 }, ReducePendingLoopPhiContinuationExplicitTruncationReducer, OpIndex, RegisterRepresentation> as CallWith2Args<RegisterRepresentation, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex = ReduceOperationClosureGraphEmitter::<{ Opcode::PendingLoopPhi as u8 }, ReducePendingLoopPhiContinuationExplicitTruncationReducer, OpIndex, RegisterRepresentation>::call);
rt::forward!(ReduceOperationClosureTaggedBitcast as CallWith4ArgsRegisterRepresentation<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: RegisterRepresentation, args_3: RegisterRepresentation, args_4: TaggedBitcastOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureCheckTurboshaftTypeOf as CallWith4ArgsRegisterRepresentation<RegisterRepresentation, Type, bool, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: RegisterRepresentation, args_3: Type, args_4: bool) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureLoadTypedElement as CallWith5ArgsOpIndex<ExternalArrayType, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: ExternalArrayType) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStoreTypedElement as CallWith6ArgsOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: ExternalArrayType) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureBigIntUnary as CallWith2Args<BigIntUnaryOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureBigIntComparison as CallWith3ArgsOpIndex<BigIntComparisonOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: BigIntComparisonOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureBigIntBinop as CallWith4ArgsOpIndex<BigIntBinopOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: BigIntBinopOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureJSStackCheck as CallWith3ArgsOptionalOpIndexJsStackCheckOpKind<(), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: JSStackCheckOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureRttCanon as CallWith2Args<ModuleTypeIndex, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureTransitionElementsKind as CallWith2Args<ElementsTransition, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: ElementsTransition) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureCompareMaps as CallWith3ArgsOptionalOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: ZoneCompactSet<MapRef>) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureTransitionElementsKindOrCheckMap as CallWith4ArgsOpIndex<ElementsTransitionWithMultipleSources, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ElementsTransitionWithMultipleSources) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureCheckHomomorphic as CallWith7Args<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: NameRef, args_4: WeakHomomorphicFixedArrayRef, args_5: i32, args_6: bool, args_7: FeedbackSource) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureCheckMaps as CallWith6ArgsOptionalOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OptionalOpIndex, args_4: ZoneCompactSet<MapRef>, args_5: CheckMapsFlags, args_6: FeedbackSource) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureLoadTrustedPointer as CallWith5Args<LoadOpKind, CppHeapPointerTagRange, i32, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: LoadOpKind, args_4: CppHeapPointerTagRange, args_5: i32) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureDoubleArrayMinMax as CallWith2Args<DoubleArrayMinMaxOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureTransitionAndStoreArrayElement as CallWith6Args<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: TransitionAndStoreArrayElementOpKind, args_5: MaybeHandle<Map>, args_6: MaybeHandle<Map>) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringLocaleCompareIntl as CallWith7ArgsOpIndexOpIndex<OpIndex, (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: OpIndex, args_7: LazyDeoptOnThrow) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureLoadDictionaryField as CallWith9Args<OpIndex, (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureTypedArrayLength as CallWith2Args<ElementsKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: ElementsKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureWeakCollectionGet as CallWith2ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::SetContinuationPreservedEmbedderData as u8 }, ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer, V<Object>> as CallWithArgsOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::SetContinuationPreservedEmbedderData as u8 }, ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer, V<Object>>::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::Retain as u8 }, ReduceRetainContinuationVariableReducer, V<Object>> as CallWithArgsOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::Retain as u8 }, ReduceRetainContinuationVariableReducer, V<Object>>::call);
rt::forward!(ReduceOperationClosureConvert as CallWith3Args<ConvertOpKind, ConvertOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: ConvertOpKind, args_3: ConvertOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureObjectIsNumericValue as CallWith3Args<NumericKind, FloatRepresentation, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureObjectIs as CallWith3Args<ObjectIsOpKind, ObjectIsOpInputAssumptions, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: ObjectIsOpKind, args_3: ObjectIsOpInputAssumptions) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureFindOrderedHashEntry as CallWith3ArgsOpIndex<FindOrderedHashEntryOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: FindOrderedHashEntryOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureEnsureWritableFastElements as CallWith2ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSameValue as CallWith3ArgsOpIndex<SameValueOpMode, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureCheckEqualsInternalizedString as CallWith3ArgsOpIndexOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureMaybeGrowFastElements as CallWith7ArgsOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: GrowFastElementsMode, args_7: FeedbackSource) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureCheckedClosure as CallWith3ArgsOpIndex<Handle<FeedbackCell>, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Handle<FeedbackCell>) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt as CallWith6ArgsJsPrimitiveKind<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, args_5: CheckForMinusZeroMode, args_6: FeedbackSource) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureLoadFieldByIndex as CallWith2ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureLoadStackArgument as CallWith2ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStoreDataViewElement as CallWith6ArgsOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: ExternalArrayType) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureLoadDataViewElement as CallWith5ArgsOpIndex<ExternalArrayType, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: ExternalArrayType) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureNewArgumentsElements as CallWith3Args<CreateArgumentsType, i32, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringConcat as CallWith3ArgsOpIndexOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::AbortCSADcheck as u8 }, ReduceAbortCSADcheckContinuationVariableReducer, V<String>> as CallWithArgsOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::AbortCSADcheck as u8 }, ReduceAbortCSADcheckContinuationVariableReducer, V<String>>::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::StringLength as u8 }, ReduceStringLengthContinuationExplicitTruncationReducer, V<String>> as CallWithArgsOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::StringLength as u8 }, ReduceStringLengthContinuationExplicitTruncationReducer, V<String>>::call);
rt::forward!(ReduceOperationClosureStringOrOddballStrictEqual as CallWith2ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringComparison as CallWith3ArgsOpIndex<StringComparisonOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: StringComparisonOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringIndexOf as CallWith3ArgsOpIndexOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringToCaseIntl as CallWith5ArgsOpIndexGenericUnopOpKind<StringToCaseIntlOpKind, OpIndex, (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: StringToCaseIntlOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringSubstring as CallWith3ArgsOpIndexOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringFromCodePointAt as CallWith2ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStringAt as CallWith3ArgsOpIndex<StringAtOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureConvertJSPrimitiveToUntagged as CallWith3Args<ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind, args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureTruncateJSPrimitiveToUntagged as CallWith3Args<TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind, args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureConvertJSPrimitiveToObject as CallWith4ArgsOpIndex<ConvertReceiverMode, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ConvertReceiverMode) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt as CallWith4Args<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FeedbackSource, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: FeedbackSource) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureProjection as CallWith3Args<u16, RegisterRepresentation, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: u16, args_3: RegisterRepresentation) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSimd128Splat as CallWith2Args<Simd128SplatOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureAtomicRMW as CallWith9ArgsOptionalOpIndex<(), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OptionalOpIndex, args_5: AtomicRMWOpBinOp, args_6: RegisterRepresentation, args_7: MemoryRepresentation, args_8: MemoryAccessKind, args_9: RegisterRepresentation) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureDeoptimize as CallWith2Args<*const DeoptimizeParameters, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosurePrepareForLoop as CallWith2Args<FeedbackSource, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex = Self::call);

impl<T: Copy, Ts3: Copy, Ts4: Copy>
    CallWith5ArgsJsPrimitiveKind<
        ChangeOpKind,
        ChangeOpAssumption,
        RegisterRepresentation,
        RegisterRepresentation,
        OpIndex,
        (),
        (),
        (),
        (),
        (),
        (),
    >
    for ReduceOperationClosure_3<
        { Opcode::Change as u8 },
        ReduceChangeContinuationExplicitTruncationReducer,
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
        ReduceOperationClosure_3::<
            { Opcode::Change as u8 },
            ReduceChangeContinuationExplicitTruncationReducer,
            V<T>,
            ChangeOpKind,
            ChangeOpAssumption,
            Ts3,
            Ts4,
        >::call(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize> CallWith3Args<FloatUnaryOpKind, FloatRepresentation, OpIndex, (), (), (), (), (), (), ()>
    for ReduceOperationClosure<
        { Opcode::FloatUnary as u8 },
        ReduceFloatUnaryContinuationVariableReducer,
        V<FloatWithBits<N>>,
        FloatUnaryOpKind,
        FloatRepresentation,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> OpIndex {
        ReduceOperationClosure::<
            { Opcode::FloatUnary as u8 },
            ReduceFloatUnaryContinuationVariableReducer,
            V<FloatWithBits<N>>,
            FloatUnaryOpKind,
            FloatRepresentation,
        >::call(this, args, args_2, args_3)
    }
}

impl<const N: usize> CallWith4Args<FloatBinopOpKind, FloatRepresentation, OpIndex, (), (), (), (), (), (), ()>
    for ReduceOperationClosure_2<
        { Opcode::FloatBinop as u8 },
        ReduceFloatBinopContinuationExplicitTruncationReducer,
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
        ReduceOperationClosure_2::<
            { Opcode::FloatBinop as u8 },
            ReduceFloatBinopContinuationExplicitTruncationReducer,
            V<FloatWithBits<N>>,
            V<FloatWithBits<N>>,
            FloatBinopOpKind,
            FloatRepresentation,
        >::call(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(ReduceOperationClosureFloat64SameValue as CallWith2ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureFastApiCall as CallWith6ArgsLazyFrameState<(), (), (), ()>: call(this: *const Self, args: V<LazyFrameState>, args_2: OpIndex, args_3: V<Context>, args_4: Vector<OpIndex>, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureFloatIs as CallWith3Args<NumericKind, FloatRepresentation, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureTryChange as CallWith4ArgsRegisterRepresentation<TryChangeOpKind, FloatRepresentation, WordRepresentation, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: TryChangeOpKind, args_3: FloatRepresentation, args_4: WordRepresentation) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureConvertUntaggedToJSPrimitive as CallWith5ArgsJsPrimitiveKind<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, args_3: RegisterRepresentation, args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation, args_5: CheckForMinusZeroMode) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureChangeOrDeopt as CallWith5Args<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: ChangeOrDeoptOpKind, args_4: CheckForMinusZeroMode, args_5: FeedbackSource) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureConvertWordToSmiOrDeopt as CallWith5Args<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: RegisterRepresentation, args_4: ConvertWordToSmiOrDeoptOpInputInterpretation, args_5: FeedbackSource) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureWordBinopDeoptOnOverflow as CallWith7ArgsOpIndexWordBinopDeoptOnOverflowOpKind<OpIndex, (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: WordBinopDeoptOnOverflowOpKind, args_5: WordRepresentation, args_6: FeedbackSource, args_7: CheckForMinusZeroMode) -> OpIndex = Self::call);

impl<T: Copy> CallWith4Args<ShiftOpKind, WordRepresentation, OpIndex, (), (), (), (), (), (), ()>
    for ReduceOperationClosure_2<
        { Opcode::Shift as u8 },
        ReduceShiftContinuationExplicitTruncationReducer,
        V<T>,
        V<Word32>,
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
        ReduceOperationClosure_2::<
            { Opcode::Shift as u8 },
            ReduceShiftContinuationExplicitTruncationReducer,
            V<T>,
            V<Word32>,
            ShiftOpKind,
            WordRepresentation,
        >::call(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(ReduceOperationClosureTailCall as CallWith3ArgsOpIndexVector<(), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: Vector<OpIndex>, args_3: *const TSCallDescriptor) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSimd128ExtractLane as CallWith3Args<Simd128ExtractLaneOpKind, u8, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSimd128Test as CallWith2Args<Simd128TestOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSimd128Unary as CallWith2Args<Simd128UnaryOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSimd128ReplaceLane as CallWith4Args<Simd128ReplaceLaneOpKind, u8, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ReplaceLaneOpKind, args_4: u8) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSimd128Binop as CallWith3ArgsOpIndex<Simd128BinopOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSimd128Ternary as CallWith4ArgsOpIndex<Simd128TernaryOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: Simd128TernaryOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSimd128Shift as CallWith3ArgsOpIndex<Simd128ShiftOpKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStaticAssert as CallWith2Args<*const i8, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: *const i8) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureReturn as CallWith2ArgsOpIndexVector<(), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureSwitch as CallWith4ArgsRegisterRepresentation<Vector<SwitchOpCase>, *mut Block, BranchHint, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureLoadExternalPointer as CallWith2Args<CppHeapPointerTagRange, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: CppHeapPointerTagRange) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureBranch as CallWith4ArgsRegisterRepresentation<*mut Block, *mut Block, BranchHint, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: *mut Block, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureTrapIf as CallWith4ArgsOptionalOpIndex<()>: call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: bool, args_4: TrapId) -> OpIndex = Self::call);

impl<const N: usize> CallWith3Args<OverflowCheckedUnaryOpKind, WordRepresentation, OpIndex, (), (), (), (), (), (), ()>
    for ReduceOperationClosure<
        { Opcode::OverflowCheckedUnary as u8 },
        ReduceOverflowCheckedUnaryContinuationVariableReducer,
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
        ReduceOperationClosure::<
            { Opcode::OverflowCheckedUnary as u8 },
            ReduceOverflowCheckedUnaryContinuationVariableReducer,
            V<WordWithBits<N>>,
            OverflowCheckedUnaryOpKind,
            WordRepresentation,
        >::call(this, args, args_2, args_3)
    }
}

rt::forward!(ReduceOperationClosureNewConsString as CallWith3ArgsOpIndexOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex = Self::call);

impl<T: Copy, U: Copy>
    CallWith6Args<RegisterRepresentation, BranchHint, SelectOpImplementation, OpIndex, (), (), (), (), (), ()>
    for ReduceOperationClosureV<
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
        ReduceOperationClosureV::<
            { Opcode::Select as u8 },
            ReduceSelectContinuationExplicitTruncationReducer,
            V<Word32>,
            V<T>,
            V<U>,
            RegisterRepresentation,
            BranchHint,
            SelectOpImplementation,
        >::call(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

rt::forward!(ReduceOperationClosureDeoptimizeIf as CallWith4Args<bool, *const DeoptimizeParameters, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: bool, args_4: *const DeoptimizeParameters) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureBitcastWord32PairToFloat64 as CallWith2ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);

impl<const N: usize> CallWith4Args<OverflowCheckedBinopOpKind, WordRepresentation, OpIndex, (), (), (), (), (), (), ()>
    for ReduceOperationClosure_2<
        { Opcode::OverflowCheckedBinop as u8 },
        ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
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
        ReduceOperationClosure_2::<
            { Opcode::OverflowCheckedBinop as u8 },
            ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
            V<WordWithBits<N>>,
            V<WordWithBits<N>>,
            OverflowCheckedBinopOpKind,
            WordRepresentation,
        >::call(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(ReduceOperationClosureWord32PairBinop as CallWith5ArgsOpIndex<Word32PairBinopOpKind, OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: Word32PairBinopOpKind) -> OpIndex = Self::call);

impl<const N: usize> CallWith4Args<WordBinopOpKind, WordRepresentation, OpIndex, (), (), (), (), (), (), ()>
    for ReduceOperationClosure_2<
        { Opcode::WordBinop as u8 },
        ReduceWordBinopContinuationExplicitTruncationReducer,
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
        ReduceOperationClosure_2::<
            { Opcode::WordBinop as u8 },
            ReduceWordBinopContinuationExplicitTruncationReducer,
            V<WordWithBits<N>>,
            V<WordWithBits<N>>,
            WordBinopOpKind,
            WordRepresentation,
        >::call(this, args, args_2, args_3, args_4)
    }
}

impl<const N: usize> CallWith3Args<WordUnaryOpKind, WordRepresentation, OpIndex, (), (), (), (), (), (), ()>
    for ReduceOperationClosure<
        { Opcode::WordUnary as u8 },
        ReduceWordUnaryContinuationVariableReducer,
        V<WordWithBits<N>>,
        WordUnaryOpKind,
        WordRepresentation,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: OpIndex, args_2: WordUnaryOpKind, args_3: WordRepresentation) -> OpIndex {
        ReduceOperationClosure::<
            { Opcode::WordUnary as u8 },
            ReduceWordUnaryContinuationVariableReducer,
            V<WordWithBits<N>>,
            WordUnaryOpKind,
            WordRepresentation,
        >::call(this, args, args_2, args_3)
    }
}

rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::SetStackPointer as u8 }, ReduceSetStackPointerContinuationVariableReducer, V<Word64>> as CallWithArgsOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::SetStackPointer as u8 }, ReduceSetStackPointerContinuationVariableReducer, V<Word64>>::call);
rt::forward!(ReduceOperationClosureGraphEmitter_2<{ Opcode::LoadMessage as u8 }, ReduceLoadMessageContinuationVariableReducer, V<Word64>> as CallWithArgsOpIndex<OpIndex, (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex) -> OpIndex = ReduceOperationClosureGraphEmitter_2::<{ Opcode::LoadMessage as u8 }, ReduceLoadMessageContinuationVariableReducer, V<Word64>>::call);
rt::forward!(ReduceOperationClosureAllocate as CallWith3Args<AllocationType, AllocationAlignment, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStackPointerGreaterThan as CallWith2Args<StackCheckKind, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureNewArray as CallWith3Args<NewArrayOpKind, AllocationType, OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: NewArrayOpKind, args_3: AllocationType) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureAtomicWord32Pair as CallWith8ArgsOptionalOpIndex<(), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OptionalOpIndex, args_4: OptionalOpIndex, args_5: OptionalOpIndex, args_6: OptionalOpIndex, args_7: AtomicWord32PairOpKind, args_8: i32) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureStoreMessage as CallWith2ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex = Self::call);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/explicit_truncation_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
